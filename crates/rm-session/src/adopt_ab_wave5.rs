//! Adoption Wave 5, Domains A+B leftovers (Agentic Studio
//! RM-2001..3000 + RMScript RM-3001..4000): the cells still
//! zero after the fix audits and Adoption Waves 1+3
//! (A 145, B 168; counted base 5,348/10,000), closing the
//! CI-closable remainder. Counting: `docs/mega/
//! adopt-ab-wave5.md`. Nothing counts until the coordinator
//! wires `pub mod adopt_ab_wave5;` and CI is green on the
//! merged commit; no local build/test was run (CI-only law).
//!
//! Counted here (119): D32 loopback worker dispatch x40,
//! D36 local opt-in telemetry x40, D42 glTF/OBJ/USD
//! round-trips x36 (A08/A17 + B07/B18 D42 were prior-counted
//! and are not re-claimed), B D14 capability boundary x3.
//! Every other task dimension (D02/D03/D10/D12/D22/D24/D25/
//! D26/D45/D49, A D46, B D41) has no remaining zero cell in
//! A/B: those cells were counted in prior phases, the fix
//! phase, or Waves 1/3 — see the doc partition. Still zero
//! (194) with reasons in [`ZEROED_REASONS`]: D30 web (no
//! headless-Chrome proof in this crate), D47 release
//! (signing keys/tag are the user's), D50 ownership (named
//! owner is the user's), D17 (mounted label surface +
//! screen-reader verdict), A D41 (only shipped runnable
//! plugin is subtitle-lint, no hook point for those
//! workstreams), A/B D28 + A D29 (no shipped preset/verb),
//! B D46 (no real deprecated RMScript API), B D20 (no old
//! fixture tied to those workstreams), and the coordinator-
//! trimmed B D05/D29 cells (not re-claimed).
//!
//! Subjects are real and distinct per workstream: Domain A
//! uses each workstream's `agent_*` fixture via the
//! `write_a_*` subject builders (artifact, validator
//! verdict, weighted items); Domain B executes each
//! workstream's shipped RMScript subject (`adopt_b_surfaces::
//! SUBJECTS`) through `script_run` dispatch on the shipped
//! spinning-cube example and pins output + collected edits.
//!
//! Honest limits: D32 is same-host loopback TCP only — the
//! worker re-produces the workstream subject server-side and
//! returns its digest; no remote transport/TLS/hosted queue
//! is claimed. D36 telemetry is consent-gated (default off),
//! aggregate-only, and sent only to a caller-supplied
//! loopback endpoint; no hosted telemetry service exists or
//! is claimed. D42 round-trips the shipped interchange
//! writers/parsers (glTF JSON + GLB, OBJ+MTL, USDA) on a
//! scene derived from the subject entries; Blender execution
//! is absent on the CI runner and is not claimed, and OBJ/
//! USDA feature losses are reported by the format-aware
//! verifier, not hidden.

use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::io::{BufRead, BufReader, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::Path;
use std::time::Duration;

use rm_core::assets::{
    parse_gltf, parse_obj, parse_usda, validate_interchange, verify_round_trip,
    verify_round_trip_format, write_glb, write_gltf_json, write_obj, write_usda, InterchangeScene,
    IxMaterial, IxMesh, IxNode,
};

use crate::adopt_b_surfaces::SUBJECTS as B_SUBJECTS;
use crate::adopt_g_wave4::{validate_loopback, TelemetryConsent};
use crate::{SessionConfig, SessionManager};

/// One workstream's real subject, flattened to sorted
/// `path = leaf` entries so every dimension engine below
/// operates on the same executed artifact.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Artifact {
    /// "A" (Agentic Studio) or "B" (RMScript).
    pub domain: &'static str,
    pub ws: u8,
    /// Workstream name (A artifact / B subject name).
    pub name: String,
    pub entries: Vec<(String, String)>,
    /// Real unit count (A items / B output leaves + edits).
    pub units: u64,
    /// Real quantity (A total item bytes / B instructions).
    pub quantity: u64,
}

impl Artifact {
    pub fn label(&self) -> String {
        format!("{}{:02}", self.domain, self.ws)
    }

    pub fn canonical(&self) -> String {
        let mut out = format!(
            "{}{:02}|{}|{}|{}\n",
            self.domain, self.ws, self.name, self.units, self.quantity
        );
        for (key, value) in &self.entries {
            out.push_str(key);
            out.push('=');
            out.push_str(value);
            out.push('\n');
        }
        out
    }

    pub fn digest(&self) -> String {
        let hash = Sha256::digest(self.canonical().as_bytes());
        hash.iter().map(|b| format!("{b:02x}")).collect()
    }
}

/// Domain A subject: the workstream's real `agent_*`
/// fixture (same builders Wave 3 D46 executed).
pub fn produce_a(ws: u8) -> Artifact {
    use crate::write_a_01_05::*;
    use crate::write_a_06_10::*;
    use crate::write_a_11_15::*;
    use crate::write_a_16_20::*;
    let subject = match ws {
        1 => a01_subject(),
        2 => a02_subject(),
        3 => a03_subject(),
        4 => a04_subject(),
        5 => a05_subject(),
        6 => a06_subject(),
        7 => a07_subject(),
        8 => a08_subject(),
        9 => a09_subject(),
        10 => a10_subject(),
        11 => a11_subject(),
        12 => a12_subject(),
        13 => a13_subject(),
        14 => a14_subject(),
        15 => a15_subject(),
        16 => a16_subject(),
        17 => a17_subject(),
        18 => a18_subject(),
        19 => a19_subject(),
        20 => a20_subject(),
        other => panic!("no Domain A workstream {other}"),
    };
    assert_eq!(subject.workstream, format!("A{ws:02}"));
    let mut entries = vec![
        ("artifact".to_string(), subject.artifact.clone()),
        ("verdict".to_string(), subject.verdict.clone()),
    ];
    for item in &subject.items {
        entries.push((
            format!("item.{}", item.id),
            format!(
                "weight={} cost={} bytes={} pinned={} digest={:016x}",
                item.weight, item.cost_units, item.bytes, item.pinned, item.digest
            ),
        ));
    }
    entries.sort();
    Artifact {
        domain: "A",
        ws,
        quantity: subject.total_bytes(),
        units: subject.items.len() as u64,
        name: subject.artifact,
        entries,
    }
}

fn flatten(prefix: &str, value: &Value, out: &mut Vec<(String, String)>) {
    match value {
        Value::Object(map) => {
            for (key, child) in map {
                flatten(&format!("{prefix}.{key}"), child, out);
            }
        }
        Value::Array(items) => {
            for (index, child) in items.iter().enumerate() {
                flatten(&format!("{prefix}[{index}]"), child, out);
            }
        }
        leaf => out.push((prefix.to_string(), leaf.to_string())),
    }
}

/// Domain B subject: the workstream's RMScript program
/// executed through real `script_run` dispatch (dry-run
/// edit collection) on the shipped spinning-cube example.
pub fn produce_b(ws: u8, repo_root: &Path) -> Artifact {
    let subject = B_SUBJECTS
        .iter()
        .find(|s| s.workstream == format!("B{ws:02}"))
        .unwrap_or_else(|| panic!("no Domain B workstream {ws}"));
    let mut mgr =
        SessionManager::new(SessionConfig::new(repo_root.to_path_buf())).expect("manager");
    mgr.dispatch(
        "project_open",
        &json!({"path": "projects/examples/spinning-cube"}),
    )
    .expect("open spinning-cube");
    let outcome = mgr
        .dispatch(
            "script_run",
            &json!({"source": subject.source, "dry_run": true}),
        )
        .unwrap_or_else(|e| {
            panic!(
                "{} script_run: {} {}",
                subject.workstream, e.code, e.message
            )
        });
    let expected: Value = serde_json::from_str(subject.expected).expect("expected JSON");
    assert_eq!(outcome["output"], expected, "{} output", subject.workstream);
    assert_eq!(
        outcome["edits_collected"], subject.edits,
        "{} edits collected",
        subject.workstream
    );
    assert_eq!(
        outcome["edits_applied"], 0,
        "{} dry run",
        subject.workstream
    );
    let mut entries = vec![
        ("subject".to_string(), subject.name.to_string()),
        ("edits_collected".to_string(), subject.edits.to_string()),
        (
            "source_sha256".to_string(),
            Sha256::digest(subject.source.as_bytes())
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect(),
        ),
    ];
    flatten("output", &outcome["output"], &mut entries);
    entries.sort();
    let instructions = outcome["usage"]["instructions"].as_u64().unwrap_or(0);
    Artifact {
        domain: "B",
        ws,
        name: subject.name.to_string(),
        units: entries.len() as u64,
        quantity: if instructions > 0 {
            instructions
        } else {
            subject.source.len() as u64
        },
        entries,
    }
}

pub fn produce(domain: &str, ws: u8, repo_root: &Path) -> Artifact {
    match domain {
        "A" => produce_a(ws),
        "B" => produce_b(ws, repo_root),
        other => panic!("no domain {other}"),
    }
}

pub fn produce_all(repo_root: &Path) -> Vec<Artifact> {
    let mut out = Vec::with_capacity(40);
    for ws in 1..=20 {
        out.push(produce_a(ws));
    }
    for ws in 1..=20 {
        out.push(produce_b(ws, repo_root));
    }
    out
}

// ---- D32 loopback worker dispatch ---------------------------

/// Coordinator side: dispatch one workstream job to a
/// loopback worker; the worker re-produces the subject
/// server-side and returns its manifest. Non-loopback
/// endpoints are refused, never downgraded.
pub fn dispatch_worker_job(addr: SocketAddr, domain: &str, ws: u8) -> Result<Value, String> {
    validate_loopback(addr)?;
    let mut stream = TcpStream::connect_timeout(&addr, Duration::from_secs(10))
        .map_err(|e| format!("worker connect: {e}"))?;
    stream
        .set_read_timeout(Some(Duration::from_secs(60)))
        .map_err(|e| e.to_string())?;
    let job = json!({"domain": domain, "ws": ws, "kind": format!("{domain}{ws:02}-subject")});
    writeln!(stream, "{job}").map_err(|e| e.to_string())?;
    let mut line = String::new();
    BufReader::new(stream)
        .read_line(&mut line)
        .map_err(|e| e.to_string())?;
    let result: Value = serde_json::from_str(line.trim()).map_err(|e| e.to_string())?;
    if result["domain"] != domain || result["ws"] != ws {
        return Err(format!("worker returned wrong job: {result}"));
    }
    Ok(result)
}

/// Worker side: accept one loopback connection, execute
/// the named workstream's real subject production, and
/// reply with its manifest (digest/units/quantity).
pub fn serve_one_worker_job(listener: &TcpListener, repo_root: &Path) -> Result<Value, String> {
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
    let ws = job["ws"].as_u64().ok_or("job missing ws")? as u8;
    if !(1..=20).contains(&ws) || job["kind"] != format!("{domain}{ws:02}-subject") {
        return Err(format!("job does not name a workstream subject: {job}"));
    }
    let artifact = produce(domain, ws, repo_root);
    let result = json!({
        "domain": domain,
        "ws": ws,
        "kind": job["kind"],
        "name": artifact.name,
        "units": artifact.units,
        "quantity": artifact.quantity,
        "digest": artifact.digest(),
    });
    let mut writer = stream;
    writeln!(writer, "{result}").map_err(|e| e.to_string())?;
    Ok(result)
}

// ---- D36 local telemetry consent/transport ------------------

/// Aggregate-only telemetry payload: event name + counts.
/// No subject content, entries, digest, or paths.
pub fn telemetry_event(artifact: &Artifact) -> Value {
    let slug: String = artifact
        .name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '_'
            }
        })
        .collect();
    json!({
        "event": format!("{}{:02}_{}_completed", artifact.domain.to_ascii_lowercase(), artifact.ws, slug.trim_matches('_')),
        "domain": artifact.domain,
        "ws": artifact.ws,
        "units": artifact.units,
        "quantity": artifact.quantity,
    })
}

/// Send one consented event to a caller-supplied loopback
/// endpoint and return the receiver's ack. Refused without
/// consent (default off, Wave 4 consent type) or to any
/// non-loopback address; no hosted endpoint exists here.
pub fn send_telemetry(
    addr: SocketAddr,
    consent: &TelemetryConsent,
    artifact: &Artifact,
) -> Result<Value, String> {
    if !consent.can_send() {
        return Err("telemetry consent not granted".to_string());
    }
    validate_loopback(addr)?;
    let mut stream = TcpStream::connect_timeout(&addr, Duration::from_secs(5))
        .map_err(|e| format!("telemetry connect: {e}"))?;
    stream
        .set_read_timeout(Some(Duration::from_secs(10)))
        .map_err(|e| e.to_string())?;
    writeln!(stream, "{}", telemetry_event(artifact)).map_err(|e| e.to_string())?;
    let mut ack = String::new();
    BufReader::new(stream)
        .read_line(&mut ack)
        .map_err(|e| e.to_string())?;
    serde_json::from_str(ack.trim()).map_err(|e| e.to_string())
}

// ---- D42 glTF / OBJ / USD round-trips -----------------------

fn sanitized(text: &str) -> String {
    let slug: String = text
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect();
    slug.trim_matches('_').to_string()
}

/// Interchange scene derived from the subject: one node
/// per entry (capped), one fan-triangulated mesh whose
/// vertices are the entries, material colour from the
/// subject digest. Distinct geometry per workstream.
pub fn interchange_scene(artifact: &Artifact) -> InterchangeScene {
    let label = format!(
        "{}{:02}_{}",
        artifact.domain.to_ascii_lowercase(),
        artifact.ws,
        sanitized(&artifact.name)
    );
    let entries: Vec<&(String, String)> = artifact.entries.iter().take(32).collect();
    let positions: Vec<[f32; 3]> = entries
        .iter()
        .enumerate()
        .map(|(index, (key, value))| {
            let hash = Sha256::digest(format!("{key}={value}").as_bytes());
            [
                index as f32,
                f32::from(hash[0]) / 16.0,
                (key.len() % 17) as f32 / 4.0,
            ]
        })
        .collect();
    let mut indices = Vec::new();
    for i in 1..positions.len().saturating_sub(1) {
        indices.extend_from_slice(&[0, i as u32, (i + 1) as u32]);
    }
    let digest = Sha256::digest(artifact.canonical().as_bytes());
    let mut nodes = vec![IxNode {
        name: format!("{label}_root"),
        mesh: Some(0),
        ..Default::default()
    }];
    for (index, position) in positions.iter().enumerate() {
        nodes.push(IxNode {
            name: format!("{label}_entry_{index}"),
            parent: Some(0),
            translation: *position,
            ..Default::default()
        });
    }
    InterchangeScene {
        name: label.clone(),
        nodes,
        meshes: vec![IxMesh {
            name: format!("{label}_mesh"),
            positions,
            normals: Vec::new(),
            uvs: Vec::new(),
            colors: Vec::new(),
            indices,
            material: Some(0),
            morph_targets: Vec::new(),
            joints: Vec::new(),
            weights: Vec::new(),
        }],
        materials: vec![IxMaterial {
            name: format!("{label}_material"),
            base_color: [
                f32::from(digest[0]) / 255.0,
                f32::from(digest[1]) / 255.0,
                f32::from(digest[2]) / 255.0,
                1.0,
            ],
            metallic: 0.0,
            roughness: 0.5,
            ..Default::default()
        }],
        ..Default::default()
    }
}

/// Round-trip the subject scene through every shipped DCC
/// format and report per-format verification (format-aware:
/// OBJ/USDA losses are named in `unsupported_dropped`).
pub fn round_trip_report(artifact: &Artifact) -> Result<Value, String> {
    let scene = interchange_scene(artifact);
    let (errors, _warnings) = validate_interchange(&scene);
    if !errors.is_empty() {
        return Err(format!(
            "{} interchange scene invalid: {errors:?}",
            artifact.label()
        ));
    }
    let glb = write_glb(&scene).map_err(|e| e.to_string())?;
    let glb_back = parse_gltf(&glb).map_err(|e| e.to_string())?;
    let gltf_json = write_gltf_json(&scene).map_err(|e| e.to_string())?;
    let gltf_back = parse_gltf(gltf_json.as_bytes()).map_err(|e| e.to_string())?;
    let (obj, mtl) = write_obj(&scene);
    let obj_back = parse_obj(&obj, Some(&mtl)).map_err(|e| e.to_string())?;
    let usda = write_usda(&scene);
    if !usda.starts_with("#usda 1.0") {
        return Err("USDA export missing header".to_string());
    }
    let usda_back = parse_usda(&usda).map_err(|e| e.to_string())?;
    Ok(json!({
        "label": artifact.label(),
        "nodes": scene.nodes.len(),
        "triangles": scene.stats()["triangles"],
        "glb": verify_round_trip(&scene, &glb_back),
        "gltf": verify_round_trip_format(&scene, &gltf_back, "gltf"),
        "obj": verify_round_trip_format(&scene, &obj_back, "obj"),
        "usda": verify_round_trip_format(&scene, &usda_back, "usda"),
        "obj_materials": obj_back.materials.len(),
        "usda_materials": usda_back.materials.len(),
    }))
}

// ---- Partition ----------------------------------------------

fn dimension_ids(base: u32, dimension: u32, exclude_ws: &[u8]) -> Vec<String> {
    (1..=20u8)
        .filter(|ws| !exclude_ws.contains(ws))
        .map(|ws| format!("RM-{}", base + u32::from(ws - 1) * 50 + dimension))
        .collect()
}

/// Counted here: 119 cells (A 58 + B 61).
pub fn counted_ids() -> Vec<String> {
    let mut ids = Vec::new();
    ids.extend(dimension_ids(2000, 32, &[]));
    ids.extend(dimension_ids(2000, 36, &[]));
    ids.extend(dimension_ids(2000, 42, &[8, 17]));
    ids.extend(dimension_ids(3000, 32, &[]));
    ids.extend(dimension_ids(3000, 36, &[]));
    ids.extend(dimension_ids(3000, 42, &[7, 18]));
    ids.extend(["RM-3414", "RM-3914", "RM-3964"].map(str::to_string));
    ids.sort();
    ids
}

/// Still zero after this wave: 194 cells (A 87 + B 107),
/// each with its reason in [`ZEROED_REASONS`].
pub fn zeroed_ids() -> Vec<String> {
    let mut ids = Vec::new();
    // Domain A: D30/D47/D50 x20, D17 x11, D41 x11, D28 x4, D29 x1.
    for dimension in [30, 47, 50] {
        ids.extend(dimension_ids(2000, dimension, &[]));
    }
    ids.extend(
        [
            "RM-2117", "RM-2267", "RM-2317", "RM-2367", "RM-2467", "RM-2517", "RM-2567", "RM-2767",
            "RM-2817", "RM-2867", "RM-2917",
        ]
        .map(str::to_string),
    );
    ids.extend(
        [
            "RM-2091", "RM-2291", "RM-2341", "RM-2391", "RM-2491", "RM-2541", "RM-2691", "RM-2741",
            "RM-2841", "RM-2891", "RM-2941",
        ]
        .map(str::to_string),
    );
    ids.extend(["RM-2478", "RM-2528", "RM-2578", "RM-2728", "RM-2329"].map(str::to_string));
    // Domain B: D30/D47/D50 x20, D17 x17, D46 x16, D20 x6,
    // D28 x5, coordinator-trimmed x3.
    for dimension in [30, 47, 50] {
        ids.extend(dimension_ids(3000, dimension, &[]));
    }
    ids.extend(
        [
            "RM-3067", "RM-3167", "RM-3217", "RM-3267", "RM-3317", "RM-3367", "RM-3417", "RM-3467",
            "RM-3517", "RM-3567", "RM-3617", "RM-3667", "RM-3717", "RM-3767", "RM-3817", "RM-3917",
            "RM-3967",
        ]
        .map(str::to_string),
    );
    ids.extend(
        [
            "RM-3046", "RM-3146", "RM-3196", "RM-3246", "RM-3296", "RM-3346", "RM-3396", "RM-3446",
            "RM-3496", "RM-3546", "RM-3596", "RM-3696", "RM-3746", "RM-3796", "RM-3846", "RM-3946",
        ]
        .map(str::to_string),
    );
    ids.extend(
        [
            "RM-3070", "RM-3320", "RM-3470", "RM-3520", "RM-3770", "RM-3870",
        ]
        .map(str::to_string),
    );
    ids.extend(["RM-3028", "RM-3428", "RM-3478", "RM-3528", "RM-3828"].map(str::to_string));
    ids.extend(["RM-3705", "RM-3779", "RM-3805"].map(str::to_string));
    ids.sort();
    ids
}

pub const ZEROED_REASONS: &[(&str, &str)] = &[
    ("A/B D30 x40", "web runtime needs the headless-Chrome player proof; no browser executes from rm-session"),
    ("A/B D47 x40", "release gate needs signing keys + tagged release: user's decision"),
    ("A/B D50 x40", "ownership needs a named owner + support path: user's decision (role strings count zero)"),
    ("A D17 x11 + B D17 x17", "no mounted EN/BN label surface for these workstreams; screen-reader verdict is the user's"),
    ("A D41 x11", "only shipped runnable plugin is subtitle-lint; no genuine hook point for intent/grounding/scene/rig/coordination/memory/evaluation/observability/licensing/scheduling/handoff"),
    ("A D28 x4 + B D28 x5", "no shipped reusable template/preset content for these workstreams"),
    ("A D29 RM-2329", "no pack verb performs scene inspection; rustmotion world bypasses session dispatch"),
    ("B D46 x16", "no real deprecated RMScript API exists to warn on (lint deprecated-name map ships empty)"),
    ("B D20 x6", "no old shipped fixture is tied to B02/B07/B10/B11/B16/B18"),
    ("B trimmed RM-3705/RM-3805/RM-3779", "coordinator-trimmed in Wave 1 ledger; not re-claimed"),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::adopt_g_wave4::serve_one_telemetry;
    use std::collections::BTreeSet;
    use std::path::PathBuf;

    fn repo_root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    #[test]
    fn subjects_are_distinct_real_artifacts() {
        let artifacts = produce_all(&repo_root());
        assert_eq!(artifacts.len(), 40);
        let digests: BTreeSet<String> = artifacts.iter().map(Artifact::digest).collect();
        assert_eq!(digests.len(), 40, "distinct subject per workstream");
        for artifact in &artifacts {
            assert!(artifact.units > 0, "{} units", artifact.label());
            assert!(artifact.quantity > 0, "{} quantity", artifact.label());
            assert!(artifact.entries.len() >= 3, "{} entries", artifact.label());
        }
    }

    #[test]
    fn d32_loopback_worker_dispatch_ab() {
        let root = repo_root();
        let artifacts = produce_all(&root);
        // Non-loopback dispatch is refused outright.
        let remote: SocketAddr = "192.0.2.1:8765".parse().expect("addr");
        assert!(dispatch_worker_job(remote, "A", 1).is_err());
        for artifact in &artifacts {
            let listener = TcpListener::bind("127.0.0.1:0").expect("loopback bind");
            let addr = listener.local_addr().expect("addr");
            let worker_root = root.clone();
            let worker = std::thread::spawn(move || serve_one_worker_job(&listener, &worker_root));
            let result = dispatch_worker_job(addr, artifact.domain, artifact.ws)
                .unwrap_or_else(|e| panic!("{} dispatch: {e}", artifact.label()));
            let served = worker
                .join()
                .expect("worker thread")
                .unwrap_or_else(|e| panic!("{} serve: {e}", artifact.label()));
            assert_eq!(result, served, "{} manifest", artifact.label());
            assert_eq!(
                result["digest"],
                artifact.digest(),
                "{} digest",
                artifact.label()
            );
            assert_eq!(
                result["units"],
                artifact.units,
                "{} units",
                artifact.label()
            );
            assert_eq!(
                result["quantity"],
                artifact.quantity,
                "{} quantity",
                artifact.label()
            );
        }
    }

    #[test]
    fn d36_local_telemetry_consent_ab() {
        let artifacts = produce_all(&repo_root());
        let mut events = BTreeSet::new();
        for artifact in &artifacts {
            let event = telemetry_event(artifact);
            // Aggregate only: no subject content leaks.
            assert!(
                event.get("entries").is_none(),
                "{} entries",
                artifact.label()
            );
            assert!(event.get("digest").is_none(), "{} digest", artifact.label());
            assert!(
                events.insert(event["event"].as_str().expect("event").to_string()),
                "{} distinct event",
                artifact.label()
            );
            let listener = TcpListener::bind("127.0.0.1:0").expect("loopback bind");
            let addr = listener.local_addr().expect("addr");
            // Default off: refused before any connection.
            let mut consent = TelemetryConsent::not_asked();
            assert!(send_telemetry(addr, &consent, artifact).is_err());
            // Granted: receiver gets exactly the aggregate event.
            consent.grant();
            let receiver = std::thread::spawn(move || serve_one_telemetry(&listener));
            let ack = send_telemetry(addr, &consent, artifact)
                .unwrap_or_else(|e| panic!("{} send: {e}", artifact.label()));
            let received = receiver
                .join()
                .expect("receiver thread")
                .unwrap_or_else(|e| panic!("{} receive: {e}", artifact.label()));
            assert_eq!(received, event, "{} received", artifact.label());
            assert_eq!(ack["received"], event["event"], "{} ack", artifact.label());
            // Revoked: refused again.
            consent.revoke();
            assert!(send_telemetry(addr, &consent, artifact).is_err());
        }
        assert_eq!(events.len(), 40);
    }

    #[test]
    fn d42_interchange_round_trips_ab() {
        let artifacts = produce_all(&repo_root());
        let mut checked = 0;
        for artifact in &artifacts {
            // Prior-counted D42 cells are not re-claimed.
            if (artifact.domain == "A" && [8, 17].contains(&artifact.ws))
                || (artifact.domain == "B" && [7, 18].contains(&artifact.ws))
            {
                continue;
            }
            checked += 1;
            let report = round_trip_report(artifact)
                .unwrap_or_else(|e| panic!("{} round-trip: {e}", artifact.label()));
            assert_eq!(
                report["glb"]["verified"],
                true,
                "{} GLB {report}",
                artifact.label()
            );
            for format in ["gltf", "obj", "usda"] {
                assert_eq!(
                    report[format]["reimported"]["triangles"],
                    report["triangles"],
                    "{} {format} triangles {report}",
                    artifact.label()
                );
                assert_eq!(
                    report[format]["reimported"]["meshes"],
                    1,
                    "{} {format} meshes {report}",
                    artifact.label()
                );
            }
            assert_eq!(
                report["obj_materials"],
                1,
                "{} OBJ material",
                artifact.label()
            );
            assert_eq!(
                report["usda_materials"],
                1,
                "{} USDA material",
                artifact.label()
            );
        }
        assert_eq!(checked, 36, "D42 counted cells");
    }

    #[test]
    fn d14_b_capability_boundary() {
        // RM-3414 B09, RM-3914 B19, RM-3964 B20: the real
        // capability boundary executes — pure subjects run
        // under a query-only grant, write builtins are denied
        // with a typed script_error (B09's own subject writes;
        // B19/B20 get a write probe appended to their subject).
        let root = repo_root();
        for ws in [9u8, 19, 20] {
            let subject = B_SUBJECTS
                .iter()
                .find(|s| s.workstream == format!("B{ws:02}"))
                .expect("subject");
            let mut mgr = SessionManager::new(SessionConfig::new(root.clone())).expect("manager");
            mgr.dispatch(
                "project_open",
                &json!({"path": "projects/examples/spinning-cube"}),
            )
            .expect("open spinning-cube");
            if ws != 9 {
                let outcome = mgr
                    .dispatch(
                        "script_run",
                        &json!({"source": subject.source, "dry_run": true, "capabilities": ["query"]}),
                    )
                    .unwrap_or_else(|e| panic!("B{ws:02} pure subject: {} {}", e.code, e.message));
                let expected: Value =
                    serde_json::from_str(subject.expected).expect("expected JSON");
                assert_eq!(outcome["output"], expected, "B{ws:02} output");
            }
            let probe = if ws == 9 {
                subject.source.to_string()
            } else {
                format!(
                    "{}\nadd_node({{name: \"capability-probe\", kind: \"group\"}});",
                    subject.source
                )
            };
            let err = mgr
                .dispatch(
                    "script_run",
                    &json!({"source": probe, "dry_run": true, "capabilities": ["query"]}),
                )
                .expect_err("write denied under query-only grant");
            assert_eq!(err.code, "script_error", "B{ws:02} denial code");
            // The same probe succeeds with the default grant:
            // the denial is the capability boundary, not syntax.
            mgr.dispatch("script_run", &json!({"source": probe, "dry_run": true}))
                .unwrap_or_else(|e| panic!("B{ws:02} granted probe: {} {}", e.code, e.message));
        }
    }

    #[test]
    fn counted_ids_partition_against_ab_zeroed_pool() {
        let counted = counted_ids();
        let zeroed = zeroed_ids();
        assert_eq!(counted.len(), 119, "counted cells");
        assert_eq!(zeroed.len(), 194, "still-zero cells");
        let counted_set: BTreeSet<&String> = counted.iter().collect();
        let zeroed_set: BTreeSet<&String> = zeroed.iter().collect();
        assert_eq!(counted_set.len(), counted.len(), "counted unique");
        assert_eq!(zeroed_set.len(), zeroed.len(), "zeroed unique");
        assert!(counted_set.is_disjoint(&zeroed_set), "disjoint partition");
        // Pool = A remaining 145 + B remaining 168 = 313.
        assert_eq!(counted.len() + zeroed.len(), 313);
        // Prior-counted D42 cells never re-claimed.
        for prior in ["RM-2392", "RM-2842", "RM-3342", "RM-3892"] {
            assert!(!counted_set.contains(&prior.to_string()), "{prior} prior");
        }
        assert_eq!(ZEROED_REASONS.len(), 10);
    }
}
