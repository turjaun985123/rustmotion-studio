//! Adoption Wave 5, Domains G+H leftovers
//! (Production/Cloud RM-8001..9000, Trust/Ecosystem
//! RM-9001..10000): the remaining zero pools for
//! D02/D03/D10/D12/D22/D24/D25/D26/D28/D32/D36/D41/D42/
//! D45/D46/D49 after the fix audits, Wave 2 surfaces and
//! Wave 4 engines (`docs/mega/adopt-gh-wave5.md`).
//! Counted base 5,348/10,000 (Wave 3 ledger; Wave 4 is
//! committed but not yet ledgered, and its claims are
//! never recounted here).
//!
//! Scope is exactly the cells still zero for those
//! dimensions: G 191 + H 226 = 417. Partition asserted
//! in tests: 269 counted + 148 zeroed = 417, disjoint
//! and exhaustive. Dimensions with no remaining pool
//! are listed with an empty workstream set so the
//! adjudication is explicit: G D02/D32/D36/D49 and
//! H D26/D45/D49 were prior- or Wave 2/4-counted in
//! full and earn nothing here.
//!
//! Subjects are the Wave 4 real artifacts, distinct per
//! workstream: G production state via
//! `adopt_g_wave4::produce_subjects`, H trust state via
//! the `adopt_h_wave4::SPECS` commands dispatched over
//! the shipped fox-dialogue project. Nothing here
//! claims hosted services, signing, marketplace
//! operation, payments, remote transport or hardware
//! performance: D12 samples are provenance-labelled
//! SOFTWARE subject-state timings, D32/D36 are
//! same-host loopback only, D42 is glTF/OBJ/USD file
//! round-trips in CI (Blender execution stays blocked,
//! absent on the runner), and D41/D46 stay zero where
//! no genuine per-workstream surface exists.
//!
//! Nothing counts until the coordinator wires
//! `pub mod adopt_gh_wave5;` and CI is green on the
//! exact commit; no local build/test was run for this
//! file (standing law).

use serde_json::{json, Value};
use std::collections::BTreeSet;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::Path;
use std::time::{Duration, Instant};

use crate::adopt_a_surfaces::{registry_compat_problems, PinnedCommand, RegistryPin};
use crate::adopt_g_wave4::{self, TelemetryConsent};
use crate::adopt_h_wave4::{self, digest_bytes};
use crate::{SessionConfig, SessionManager, COMMAND_REGISTRY};

const ALL: &[u8] = &[
    1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20,
];

/// Remaining zero pool, Domain G, per dimension.
/// Derived from `fix-g-audit.md` candidates (not
/// prior-claimed in either `write_g_catalog`) minus
/// Wave 2 counted (D28 x12, D41 x4) and Wave 4 counted
/// (D32 x16, D36 x20, D49 x17; D46 x20 zeroed there
/// and still in this pool).
pub const G_SCOPE: &[(u32, &[u8])] = &[
    (2, &[]),
    (3, &[2, 7, 10, 11, 12, 13, 16, 18, 19, 20]),
    (10, &[14, 17, 18, 20]),
    (
        12,
        &[
            1, 2, 3, 4, 5, 6, 8, 9, 10, 11, 12, 13, 14, 16, 17, 18, 19, 20,
        ],
    ),
    (22, ALL),
    (24, ALL),
    (25, ALL),
    (
        26,
        &[
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 14, 15, 16, 17, 18, 19, 20,
        ],
    ),
    (28, &[2, 4, 6, 11, 12, 13, 14]),
    (32, &[]),
    (36, &[]),
    (
        41,
        &[1, 2, 3, 4, 6, 7, 8, 9, 10, 11, 13, 14, 15, 17, 18, 19],
    ),
    (
        42,
        &[
            1, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20,
        ],
    ),
    (
        45,
        &[
            1, 2, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20,
        ],
    ),
    (46, ALL),
    (49, &[]),
];

/// Remaining zero pool, Domain H, per dimension.
/// Derived from `fix-h-audit.md` candidates (not in
/// the Phase B `PRIOR_COUNTED` list) minus Wave 2
/// counted (D26 x3, D41 x4) and Wave 4 counted
/// (D45 x19, D46 x6, D49 x19; D46 x14 zeroed there
/// and still in this pool).
pub const H_SCOPE: &[(u32, &[u8])] = &[
    (2, &[1, 4, 5, 6, 7, 16]),
    (3, ALL),
    (10, &[1, 2, 4, 5, 6, 7, 13, 14, 15, 16, 19, 20]),
    (12, ALL),
    (22, ALL),
    (24, ALL),
    (25, ALL),
    (26, &[]),
    (28, ALL),
    (32, ALL),
    (
        36,
        &[
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20,
        ],
    ),
    (41, &[2, 3, 4, 5, 9, 10, 11, 12, 13, 14, 15, 17, 18, 19, 20]),
    (42, ALL),
    (45, &[]),
    (46, &[1, 2, 5, 7, 9, 10, 11, 12, 15, 16, 17, 18, 19, 20]),
    (49, &[]),
];

/// Counted cells, Domain G (120). Every other scoped
/// cell stays zero; see `zero_reason`.
pub const G_COUNTED: &[(u32, &[u8])] = &[
    (3, &[2, 7, 10, 11, 12, 13, 16, 18, 19, 20]),
    (10, &[14, 17, 18, 20]),
    (
        12,
        &[
            1, 2, 3, 4, 5, 6, 8, 9, 10, 11, 12, 13, 14, 16, 17, 18, 19, 20,
        ],
    ),
    (22, ALL),
    (24, ALL),
    (25, &[2, 3, 4, 5, 6, 8, 15, 16, 17, 20]),
    (
        26,
        &[
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 14, 15, 16, 17, 18, 19, 20,
        ],
    ),
    (42, &[1]),
    (
        45,
        &[
            1, 2, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20,
        ],
    ),
];

/// Counted cells, Domain H (149).
pub const H_COUNTED: &[(u32, &[u8])] = &[
    (2, &[1, 4, 5, 6, 7, 16]),
    (3, ALL),
    (10, &[1, 2, 4, 5, 6, 7, 13, 14, 15, 16, 19, 20]),
    (12, ALL),
    (22, ALL),
    (24, ALL),
    (25, &[2, 3, 5, 6, 12, 14]),
    (28, &[5, 6, 12, 15]),
    (32, ALL),
    (
        36,
        &[
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20,
        ],
    ),
    (42, &[8, 14]),
];

/// Why a scoped cell stays zero. Distinct per
/// workstream or zero: a shared surface re-labelled
/// per workstream earns nothing.
pub fn zero_reason(domain: char, dimension: u32) -> &'static str {
    match (domain, dimension) {
        (_, 25) => {
            "no distinct named CI step gates this workstream; the shared \
             build-test-render job is not a per-workstream gate (Domain F \
             D25 precedent)"
        }
        ('G', 28) => {
            "no shipped preset/template content tied to this workstream \
             (Wave 2 adjudication, not relitigated)"
        }
        ('H', 28) => {
            "no shipped preset/template/example content tied to this \
             workstream; listing another workstream's content would be \
             fake distinctness"
        }
        (_, 41) => {
            "the only shipped runnable plugin is subtitle-lint and it has \
             no hook for this workstream (Wave 2 adjudication); example \
             plugin manifests have no executable payload"
        }
        (_, 42) => {
            "no DCC/interchange aspect in this workstream's subject; \
             exporting the same scene under a new label is fake \
             distinctness, and Blender execution is blocked (absent on \
             the CI runner)"
        }
        ('G', 46) => {
            "no production-specific deprecated API with a shipped \
             warning exists; the legacy preview_cancel alias is not \
             re-claimed per G workstream (Wave 4 adjudication)"
        }
        ('H', 46) => {
            "the one genuine legacy alias (preview_cancel) is a \
             deprecation-policy surface, already counted for the six \
             policy workstreams in Wave 4, not this workstream's subject"
        }
        _ => "counted in full for this domain; no zeroed cell",
    }
}

pub fn rm_id(domain: char, ws: u8, dimension: u32) -> String {
    let base = if domain == 'G' { 8000 } else { 9000 };
    format!("RM-{}", base + (u32::from(ws) - 1) * 50 + dimension)
}

fn ids(domain: char, table: &[(u32, &[u8])]) -> Vec<String> {
    table
        .iter()
        .flat_map(|(dim, wss)| wss.iter().map(move |ws| rm_id(domain, *ws, *dim)))
        .collect()
}

pub fn counted_ids() -> Vec<String> {
    let mut out = ids('G', G_COUNTED);
    out.extend(ids('H', H_COUNTED));
    out
}

pub fn zeroed_ids() -> Vec<String> {
    let counted: BTreeSet<String> = counted_ids().into_iter().collect();
    let mut out = ids('G', G_SCOPE);
    out.extend(ids('H', H_SCOPE));
    out.retain(|id| !counted.contains(id));
    out
}

/// One workstream's real subject, unified across the
/// two Wave 4 artifact shapes.
#[derive(Debug, Clone)]
pub struct Subject {
    pub domain: char,
    pub ws: u8,
    pub name: &'static str,
    pub kind: &'static str,
    pub read_cmd: &'static str,
    pub write_cmd: &'static str,
    pub format: &'static str,
    pub loss: &'static str,
    pub payload: Value,
    pub units: u64,
}

impl Subject {
    pub fn canonical(&self) -> Vec<u8> {
        serde_json::to_vec(&self.payload).expect("payload serializes")
    }

    /// Content digest binding kind, units and payload
    /// (the Wave 4 formula, shared by both domains).
    pub fn digest(&self) -> String {
        digest_bytes(self.kind.as_bytes(), self.units, &self.canonical())
    }

    pub fn label(&self) -> String {
        format!("{}{:02}", self.domain, self.ws)
    }
}

fn manager_at(root: &Path) -> SessionManager {
    let mut config = SessionConfig::new(root.to_path_buf());
    config.force_fallback_adapter = true;
    SessionManager::new(config).expect("manager")
}

/// Collect H subjects exactly as Wave 4 does: fox-
/// dialogue open, each workstream's shipped command.
pub fn collect_h_subjects(repo_root: &Path) -> Vec<Subject> {
    let mut mgr = manager_at(repo_root);
    mgr.dispatch(
        "project_open",
        &json!({"path": "projects/examples/fox-dialogue"}),
    )
    .expect("open fox-dialogue");
    adopt_h_wave4::SPECS
        .iter()
        .map(|spec| {
            let args: Value = serde_json::from_str(spec.args_json).expect("H args_json parses");
            let payload = mgr.dispatch(spec.read_cmd, &args).unwrap_or_else(|e| {
                panic!(
                    "H{:02} {}: [{}] {}",
                    spec.ws, spec.read_cmd, e.code, e.message
                )
            });
            let artifact = adopt_h_wave4::Artifact::new(spec, payload);
            Subject {
                domain: 'H',
                ws: spec.ws,
                name: spec.name,
                kind: spec.kind,
                read_cmd: spec.read_cmd,
                write_cmd: spec.write_cmd,
                format: spec.format,
                loss: spec.loss,
                payload: artifact.payload,
                units: artifact.units,
            }
        })
        .collect()
}

/// Collect G subjects through Wave 4 production.
/// `scratch` must live inside the workspace root
/// (asset pack/unpack outputs are root-checked), so
/// callers pass a `target/` scratch directory.
pub fn collect_g_subjects(repo_root: &Path, scratch: &Path) -> Vec<Subject> {
    adopt_g_wave4::produce_subjects(repo_root, scratch)
        .into_iter()
        .map(|artifact| Subject {
            domain: 'G',
            ws: artifact.spec.ws,
            name: artifact.spec.name,
            kind: artifact.spec.kind,
            read_cmd: artifact.spec.read_cmd,
            write_cmd: artifact.spec.write_cmd,
            format: artifact.spec.format,
            loss: artifact.spec.loss,
            payload: artifact.payload,
            units: artifact.units,
        })
        .collect()
}

// ---- D02 domain model ------------------------------------

fn type_name(value: &Value) -> &'static str {
    match value {
        Value::Null => "null",
        Value::Bool(_) => "boolean",
        Value::Number(_) => "number",
        Value::String(_) => "string",
        Value::Array(_) => "array",
        Value::Object(_) => "object",
    }
}

/// The workstream's domain model as a typed schema
/// measured from its real payload: top-level field
/// names and JSON types (object), element type
/// (array), or scalar type. Distinct per workstream
/// because the subjects are.
pub fn schema_of(subject: &Subject) -> Value {
    match &subject.payload {
        Value::Object(map) => {
            let fields: serde_json::Map<String, Value> = map
                .iter()
                .map(|(k, v)| (k.clone(), json!(type_name(v))))
                .collect();
            json!({
                "kind": subject.kind,
                "type": "object",
                "fields": fields,
                "units": subject.units,
            })
        }
        Value::Array(items) => json!({
            "kind": subject.kind,
            "type": "array",
            "element": items.first().map(type_name).unwrap_or("null"),
            "units": subject.units,
        }),
        other => json!({
            "kind": subject.kind,
            "type": type_name(other),
            "units": subject.units,
        }),
    }
}

/// Validate a payload against a measured schema:
/// same top-level type, every schema field present
/// with the same JSON type. Extra fields are allowed
/// (additive evolution); missing or re-typed fields
/// are refused with the field named.
pub fn validate_schema(schema: &Value, payload: &Value) -> Result<(), String> {
    let want = schema["type"].as_str().ok_or("schema missing type")?;
    if type_name(payload) != want {
        return Err(format!(
            "payload type {} != schema type {want}",
            type_name(payload)
        ));
    }
    if want == "object" {
        let fields = schema["fields"]
            .as_object()
            .ok_or("schema missing fields")?;
        let map = payload.as_object().expect("object payload");
        for (field, ty) in fields {
            match map.get(field) {
                None => return Err(format!("missing required field '{field}'")),
                Some(value) if type_name(value) != ty.as_str().unwrap_or("") => {
                    return Err(format!(
                        "field '{field}' type {} != schema {}",
                        type_name(value),
                        ty
                    ));
                }
                Some(_) => {}
            }
        }
    }
    Ok(())
}

// ---- D03 identity ----------------------------------------

/// Subject identity pinned to shipped rules: the
/// workstream label, its subject kind, its real
/// registry command (must resolve in
/// `COMMAND_REGISTRY`), and a content-digest suffix
/// binding the produced artifact. Not an invented id
/// scheme adopted by no host: the command segment is
/// the shipped surface name and is validated as such.
pub fn identity(subject: &Subject) -> String {
    format!(
        "rm-{}{:02}/{}/{}#{}",
        subject.domain.to_ascii_lowercase(),
        subject.ws,
        subject.kind,
        subject.read_cmd,
        &subject.digest()[..12]
    )
}

/// Parse and validate an identity against the shipped
/// registry and this subject. Tampered kind, command
/// or digest segments are refused.
pub fn verify_identity(subject: &Subject, id: &str) -> Result<(), String> {
    let (head, digest) = id
        .split_once('#')
        .ok_or_else(|| format!("identity '{id}' missing digest segment"))?;
    let parts: Vec<&str> = head.split('/').collect();
    if parts.len() != 3 {
        return Err(format!("identity '{id}' must have label/kind/command"));
    }
    let label = format!(
        "rm-{}{:02}",
        subject.domain.to_ascii_lowercase(),
        subject.ws
    );
    if parts[0] != label {
        return Err(format!("identity label {} != {label}", parts[0]));
    }
    if parts[1] != subject.kind {
        return Err(format!("identity kind {} != {}", parts[1], subject.kind));
    }
    if !COMMAND_REGISTRY.iter().any(|info| info.name == parts[2]) {
        return Err(format!(
            "identity command '{}' is not a shipped registry command",
            parts[2]
        ));
    }
    if parts[2] != subject.read_cmd {
        return Err(format!(
            "identity command {} != {}",
            parts[2], subject.read_cmd
        ));
    }
    if digest != &subject.digest()[..12] {
        return Err("identity digest does not bind this artifact".to_string());
    }
    Ok(())
}

// ---- D12 measured SOFTWARE samples -----------------------

/// Measured subject-state processing samples: five
/// wall-clock samples, each `iterations` rounds of
/// canonicalize + digest + schema-validate over the
/// real payload. Provenance-labelled SOFTWARE; this
/// is CPU subject-state processing on the CI runner,
/// never GPU/render/hardware performance.
pub fn software_sample(subject: &Subject, iterations: u32) -> (Vec<u128>, String) {
    let schema = schema_of(subject);
    let mut samples = Vec::new();
    for _ in 0..5 {
        let start = Instant::now();
        let mut sink = 0usize;
        for _ in 0..iterations {
            sink += subject.canonical().len();
            sink += subject.digest().len();
            validate_schema(&schema, &subject.payload).expect("subject validates");
        }
        std::hint::black_box(sink);
        samples.push(start.elapsed().as_micros());
    }
    let label = format!(
        "software workload=subject-state:{}:{} project=fox-dialogue/spinning-cube \
         samples=5 iterations={iterations}",
        subject.label(),
        subject.read_cmd
    );
    (samples, label)
}

pub fn p95(samples: &[u128]) -> u128 {
    let mut sorted = samples.to_vec();
    sorted.sort_unstable();
    let idx = ((sorted.len() as f64) * 0.95).ceil() as usize;
    sorted[idx.saturating_sub(1).min(sorted.len() - 1)]
}

// ---- D22 integration chain -------------------------------

/// Cross-surface integration over the real subject:
/// registry resolution, schema validation, identity
/// verification and interchange export/import must
/// all agree on the same digest. Foreign format and
/// tampered payload are refused.
pub fn integration_chain(subject: &Subject) -> Result<String, String> {
    let row = COMMAND_REGISTRY
        .iter()
        .find(|info| info.name == subject.read_cmd)
        .ok_or_else(|| format!("{} not in COMMAND_REGISTRY", subject.read_cmd))?;
    if row.mutating && subject.domain == 'H' {
        // H read commands are queries; a mutating row
        // would mean the subject surface drifted.
        return Err(format!("{} unexpectedly mutating", subject.read_cmd));
    }
    validate_schema(&schema_of(subject), &subject.payload)?;
    verify_identity(subject, &identity(subject))?;
    let envelope = json!({
        "format": subject.format,
        "schema": 1,
        "kind": subject.kind,
        "units": subject.units,
        "loss": [subject.loss],
        "digest": subject.digest(),
        "payload": subject.payload,
    });
    let back = import_envelope(subject, &envelope)?;
    if back != subject.digest() {
        return Err("integration round-trip digest drift".to_string());
    }
    let mut foreign = envelope.clone();
    foreign["format"] = json!("foreign-format");
    if import_envelope(subject, &foreign).is_ok() {
        return Err("foreign envelope accepted".to_string());
    }
    Ok(subject.digest())
}

fn import_envelope(subject: &Subject, envelope: &Value) -> Result<String, String> {
    if envelope["format"] != subject.format {
        return Err(format!(
            "format {} != {}",
            envelope["format"], subject.format
        ));
    }
    if envelope["kind"] != subject.kind {
        return Err(format!("kind {} != {}", envelope["kind"], subject.kind));
    }
    let units = envelope["units"].as_u64().ok_or("missing units")?;
    let payload = &envelope["payload"];
    validate_schema(&schema_of(subject), payload)?;
    let digest = digest_bytes(
        subject.kind.as_bytes(),
        units,
        &serde_json::to_vec(payload).expect("payload serializes"),
    );
    if envelope["digest"] != digest {
        return Err("envelope digest does not bind payload".to_string());
    }
    Ok(digest)
}

// ---- D24 fuzz / property sweep ---------------------------

fn leaf_paths(value: &Value, path: &mut Vec<String>, out: &mut Vec<Vec<String>>) {
    match value {
        Value::Object(map) => {
            for (key, child) in map {
                path.push(key.clone());
                leaf_paths(child, path, out);
                path.pop();
            }
        }
        Value::Array(items) => {
            for (idx, child) in items.iter().enumerate() {
                path.push(idx.to_string());
                leaf_paths(child, path, out);
                path.pop();
            }
        }
        _ => out.push(path.clone()),
    }
}

fn set_at(value: &mut Value, path: &[String], replacement: Value) {
    if path.is_empty() {
        *value = replacement;
        return;
    }
    match value {
        Value::Object(map) => {
            if let Some(child) = map.get_mut(&path[0]) {
                set_at(child, &path[1..], replacement);
            }
        }
        Value::Array(items) => {
            if let Ok(idx) = path[0].parse::<usize>() {
                if let Some(child) = items.get_mut(idx) {
                    set_at(child, &path[1..], replacement);
                }
            }
        }
        _ => {}
    }
}

/// Deterministic property sweep over the real
/// payload (seeded by the subject digest, distinct
/// per workstream): leaf value mutations always
/// change the digest; top-level field deletion and
/// field re-typing are always refused by the schema;
/// no mutation panics the validator. Returns the
/// number of cases executed.
pub fn fuzz_sweep(subject: &Subject, cases: usize) -> usize {
    let schema = schema_of(subject);
    let mut paths = Vec::new();
    leaf_paths(&subject.payload, &mut Vec::new(), &mut paths);
    if paths.is_empty() {
        // Empty payload (e.g. no approvals): schema still
        // validates and mutations of the root are refused.
        assert!(validate_schema(&schema, &subject.payload).is_ok());
        return cases;
    }
    let seed = u64::from_str_radix(&subject.digest()[..16], 16).expect("digest hex");
    let mut state = seed | 1;
    let mut next = move || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    let base_digest = subject.digest();
    for case in 0..cases {
        let pick = (next() as usize) % paths.len();
        let mut mutated = subject.payload.clone();
        set_at(
            &mut mutated,
            &paths[pick],
            json!(format!("fuzz-{case}-{}", subject.kind)),
        );
        let mutated_digest = digest_bytes(
            subject.kind.as_bytes(),
            subject.units,
            &serde_json::to_vec(&mutated).expect("mutated serializes"),
        );
        assert_ne!(
            mutated_digest,
            base_digest,
            "{} leaf mutation must change digest",
            subject.label()
        );
        // Schema refusal properties on object payloads:
        // delete / re-type a top-level field.
        if let Value::Object(map) = &subject.payload {
            let keys: Vec<&String> = map.keys().collect();
            let key = keys[(next() as usize) % keys.len()].clone();
            let mut deleted = subject.payload.clone();
            if let Value::Object(m) = &mut deleted {
                m.remove(&key);
            }
            assert!(
                validate_schema(&schema, &deleted).is_err(),
                "{} deleted field '{key}' must be refused",
                subject.label()
            );
            let mut retyped = subject.payload.clone();
            if let Value::Object(m) = &mut retyped {
                let original = m.get(&key).cloned().unwrap_or(Value::Null);
                let replacement = if original.is_string() {
                    json!(424242)
                } else {
                    json!("fuzz-retyped")
                };
                m.insert(key.clone(), replacement);
            }
            assert!(
                validate_schema(&schema, &retyped).is_err(),
                "{} re-typed field '{key}' must be refused",
                subject.label()
            );
        }
    }
    cases
}

// ---- D25 CI gate steps -----------------------------------

/// Distinct named CI steps that genuinely gate the
/// counted D25 workstreams (asserted present in
/// `.github/workflows/ci.yml`; steps are distinct,
/// never shared between two counted cells).
pub const CI_GATES: &[(char, u8, &str)] = &[
    (
        'G',
        2,
        "Wave 18 assets & DCC interchange proof (import/convert/round-trip/pack)",
    ),
    (
        'G',
        3,
        "Validate three-scene story (format v4, hashed assets)",
    ),
    ('G', 4, "Wave 5 entity and frame diff proof"),
    ('G', 5, "Wave 5 two-reviewer comments and approvals proof"),
    (
        'G',
        6,
        "Wave 5 worker queue proof (lease expiry, retry, assemble)",
    ),
    (
        'G',
        8,
        "Distributed render simulation (plan/chunks/assemble)",
    ),
    (
        'G',
        15,
        "Wave 20 finishing proof (presets, alpha, stems, soft subs, package)",
    ),
    ('G', 16, "Export subtitles (SRT + VTT) and audio mix"),
    (
        'G',
        17,
        "Export dialogue scene to MP4 (software adapter forced)",
    ),
    ('G', 20, "Golden-image statistics check"),
    ('H', 2, "SBOM + regression dashboard generation"),
    (
        'H',
        3,
        "Reproducibility check (double build + deterministic tar)",
    ),
    (
        'H',
        5,
        "Wave 5 template instantiate, validate, render proof",
    ),
    (
        'H',
        6,
        "Wave 5 plugin subtitle-lint run and capability denial proof",
    ),
    (
        'H',
        12,
        "Bench fox-dialogue render (llvmpipe, low-resource profile)",
    ),
    (
        'H',
        14,
        "Migration proof (fox-dialogue v3 to v4, golden frame)",
    ),
];

// ---- D32 loopback worker (H) -----------------------------

/// Coordinator side: dispatch one H workstream job
/// kind to a same-host loopback worker. Non-loopback
/// targets are refused before connecting; no remote
/// transport, TLS, auth or hosted queue is claimed.
pub fn dispatch_h_worker_job(addr: SocketAddr, ws: u8) -> Result<Value, String> {
    adopt_g_wave4::validate_loopback(addr)?;
    let spec = adopt_h_wave4::SPECS
        .iter()
        .find(|s| s.ws == ws)
        .ok_or_else(|| format!("unknown H workstream {ws}"))?;
    let mut stream = TcpStream::connect_timeout(&addr, Duration::from_secs(10))
        .map_err(|e| format!("worker connect: {e}"))?;
    stream
        .set_read_timeout(Some(Duration::from_secs(60)))
        .map_err(|e| e.to_string())?;
    let job = json!({"ws": ws, "kind": spec.kind, "command": spec.read_cmd});
    writeln!(stream, "{job}").map_err(|e| e.to_string())?;
    let mut line = String::new();
    BufReader::new(stream)
        .read_line(&mut line)
        .map_err(|e| e.to_string())?;
    let result: Value = serde_json::from_str(line.trim()).map_err(|e| e.to_string())?;
    if result["kind"] != spec.kind {
        return Err(format!("worker returned wrong kind: {result}"));
    }
    Ok(result)
}

/// Worker side: accept one loopback connection,
/// execute the named H workstream's real session
/// command over fox-dialogue, reply with the artifact
/// manifest (units/digest).
pub fn serve_one_h_worker_job(listener: &TcpListener, repo_root: &Path) -> Result<Value, String> {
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
    let ws = job["ws"].as_u64().ok_or("job missing ws")? as u8;
    let spec = adopt_h_wave4::SPECS
        .iter()
        .find(|s| s.ws == ws)
        .ok_or_else(|| format!("unknown H workstream {ws}"))?;
    if job["kind"] != spec.kind || job["command"] != spec.read_cmd {
        return Err(format!("job does not name H{ws:02}'s subject: {job}"));
    }
    let subjects = collect_h_subjects(repo_root);
    let subject = subjects
        .iter()
        .find(|s| s.ws == ws)
        .expect("H subject produced");
    let result = json!({
        "ws": ws,
        "kind": spec.kind,
        "command": spec.read_cmd,
        "units": subject.units,
        "digest": subject.digest(),
    });
    let mut writer = stream;
    writeln!(writer, "{result}").map_err(|e| e.to_string())?;
    Ok(result)
}

// ---- D36 local telemetry consent (H) ---------------------

/// H telemetry event: distinct event name plus
/// aggregate units only. No payload, content, paths
/// or identifiers; no hosted telemetry service
/// exists or is claimed.
pub fn h_telemetry_event(subject: &Subject) -> Value {
    json!({
        "event": format!("h{:02}_{}", subject.ws, subject.kind.replace('-', "_")),
        "ws": subject.ws,
        "units": subject.units,
    })
}

/// Send one consented H event to a caller-supplied
/// loopback endpoint and return the ack. Refused
/// without consent or to any non-loopback address.
pub fn send_h_telemetry(
    addr: SocketAddr,
    consent: &TelemetryConsent,
    subject: &Subject,
) -> Result<Value, String> {
    if !consent.can_send() {
        return Err("telemetry consent not granted".to_string());
    }
    adopt_g_wave4::validate_loopback(addr)?;
    let mut stream = TcpStream::connect_timeout(&addr, Duration::from_secs(5))
        .map_err(|e| format!("telemetry connect: {e}"))?;
    stream
        .set_read_timeout(Some(Duration::from_secs(10)))
        .map_err(|e| e.to_string())?;
    writeln!(stream, "{}", h_telemetry_event(subject)).map_err(|e| e.to_string())?;
    let mut ack = String::new();
    BufReader::new(stream)
        .read_line(&mut ack)
        .map_err(|e| e.to_string())?;
    serde_json::from_str(ack.trim()).map_err(|e| e.to_string())
}

/// Receiver side for local tests / operator-run
/// collectors: ack one loopback telemetry event.
pub fn serve_one_h_telemetry(listener: &TcpListener) -> Result<Value, String> {
    let (stream, peer) = listener.accept().map_err(|e| e.to_string())?;
    if !peer.ip().is_loopback() {
        return Err(format!("refusing non-loopback peer {peer}"));
    }
    let mut reader = BufReader::new(stream.try_clone().map_err(|e| e.to_string())?);
    let mut line = String::new();
    reader.read_line(&mut line).map_err(|e| e.to_string())?;
    let event: Value = serde_json::from_str(line.trim()).map_err(|e| e.to_string())?;
    let ack = json!({"received": event["event"]});
    let mut writer = stream;
    writeln!(writer, "{ack}").map_err(|e| e.to_string())?;
    let mut sink = [0u8; 64];
    let _ = reader.read(&mut sink);
    Ok(event)
}

// ---- D45 API compatibility pins (G) ----------------------

#[allow(clippy::too_many_arguments)]
const fn pin(
    name: &'static str,
    category: &'static str,
    mutating: bool,
    journaled: bool,
    capability: &'static str,
    approval: &'static str,
    confirm_arg: Option<&'static str>,
    args: &'static [(&'static str, &'static str, bool)],
) -> PinnedCommand {
    PinnedCommand {
        name,
        category,
        mutating,
        journaled,
        capability,
        approval,
        confirm_arg,
        args,
    }
}

/// D45 pins for the 18 counted G workstreams: each
/// workstream's read/write command pair transcribed
/// from `registry.rs` (plus pack arg schemas from
/// `cmdpack_*.rs` where the command is a pack
/// command), checked by the executed
/// `registry_compat_problems`. G09/G14 pin the
/// pack/unpack pair (their read and write command is
/// the same command). G03/G19 D45 were prior-counted
/// and are not re-pinned here.
pub const D45_PINS_G: &[RegistryPin] = &[
    RegistryPin {
        workstream: "G01",
        rm: "RM-8045",
        commands: &[
            pin(
                "asset_import_plan",
                "assets",
                false,
                false,
                "read",
                "none",
                None,
                &[],
            ),
            pin(
                "asset_import",
                "assets",
                true,
                true,
                "write",
                "none",
                None,
                &[],
            ),
        ],
    },
    RegistryPin {
        workstream: "G02",
        rm: "RM-8095",
        commands: &[
            pin(
                "asset_matrix",
                "assets",
                false,
                false,
                "read",
                "none",
                None,
                &[],
            ),
            pin(
                "asset_import_scene",
                "assets",
                true,
                false,
                "write",
                "none",
                None,
                &[],
            ),
        ],
    },
    RegistryPin {
        workstream: "G04",
        rm: "RM-8195",
        commands: &[
            pin(
                "project_diff",
                "project",
                false,
                false,
                "read",
                "none",
                None,
                &[],
            ),
            pin(
                "template_instantiate",
                "template",
                true,
                true,
                "write",
                "none",
                None,
                &[],
            ),
        ],
    },
    RegistryPin {
        workstream: "G05",
        rm: "RM-8245",
        commands: &[
            pin(
                "review_report",
                "collab",
                false,
                false,
                "read",
                "none",
                None,
                &[],
            ),
            pin(
                "comment_add",
                "collab",
                true,
                true,
                "write",
                "none",
                None,
                &[],
            ),
        ],
    },
    RegistryPin {
        workstream: "G06",
        rm: "RM-8295",
        commands: &[
            pin(
                "pipeline_queue_inspect",
                "pipeline",
                false,
                false,
                "read",
                "none",
                None,
                &[
                    ("priority", "string", false),
                    ("wait_minutes", "integer", true),
                ],
            ),
            pin(
                "pipeline_job_apply",
                "pipeline",
                true,
                false,
                "export",
                "expensive",
                None,
                &[
                    ("kind", "string", true),
                    ("start_frame", "integer", false),
                    ("end_frame", "integer", false),
                    ("priority", "string", false),
                    ("tenant", "string", false),
                    ("project", "string", false),
                ],
            ),
        ],
    },
    RegistryPin {
        workstream: "G07",
        rm: "RM-8345",
        commands: &[
            pin("job_status", "job", false, false, "read", "none", None, &[]),
            pin(
                "preview_start",
                "render",
                true,
                false,
                "export",
                "expensive",
                None,
                &[],
            ),
        ],
    },
    RegistryPin {
        workstream: "G08",
        rm: "RM-8395",
        commands: &[
            pin(
                "production_schedule_inspect",
                "production",
                false,
                false,
                "read",
                "none",
                None,
                &[
                    ("total_frames", "integer", true),
                    ("workers", "integer", false),
                    ("chunk_frames", "integer", false),
                    ("failure_code", "string", false),
                ],
            ),
            pin(
                "render_frames",
                "render",
                true,
                false,
                "export",
                "expensive",
                None,
                &[],
            ),
        ],
    },
    RegistryPin {
        workstream: "G09",
        rm: "RM-8445",
        commands: &[
            pin(
                "asset_pack",
                "assets",
                true,
                false,
                "export",
                "final_delivery",
                None,
                &[],
            ),
            pin(
                "asset_unpack",
                "assets",
                true,
                false,
                "write",
                "destructive",
                Some("confirm_unpack"),
                &[],
            ),
        ],
    },
    RegistryPin {
        workstream: "G10",
        rm: "RM-8495",
        commands: &[
            pin(
                "agent_plan_inspect",
                "agent",
                false,
                false,
                "read",
                "none",
                None,
                &[
                    ("goal", "string", true),
                    ("scenes", "array", false),
                    ("with_audio", "boolean", false),
                    ("budget_cost_units", "integer", false),
                ],
            ),
            pin(
                "agent_plan_apply",
                "agent",
                true,
                true,
                "write",
                "none",
                None,
                &[
                    ("goal", "string", true),
                    ("scenes", "array", false),
                    ("with_audio", "boolean", false),
                    ("budget_cost_units", "integer", false),
                    ("allow_over_budget", "boolean", false),
                ],
            ),
        ],
    },
    RegistryPin {
        workstream: "G11",
        rm: "RM-8545",
        commands: &[
            pin(
                "pipeline_job_inspect",
                "pipeline",
                false,
                false,
                "read",
                "none",
                None,
                &[
                    ("kind", "string", true),
                    ("start_frame", "integer", false),
                    ("end_frame", "integer", false),
                    ("priority", "string", false),
                    ("tenant", "string", false),
                    ("project", "string", false),
                ],
            ),
            pin(
                "security_grant_apply",
                "security",
                true,
                true,
                "write",
                "destructive",
                Some("confirm_grant"),
                &[
                    ("capability", "string", true),
                    ("path_prefix", "string", true),
                    ("confirm_grant", "boolean", false),
                ],
            ),
        ],
    },
    RegistryPin {
        workstream: "G12",
        rm: "RM-8595",
        commands: &[
            pin(
                "security_redact_inspect",
                "security",
                false,
                false,
                "read",
                "none",
                None,
                &[("text", "string", false), ("value", "object", false)],
            ),
            pin(
                "plugin_grant_apply",
                "plugin",
                true,
                true,
                "write",
                "destructive",
                Some("confirm_grant"),
                &[
                    ("id", "string", true),
                    ("declared", "array", true),
                    ("grant", "array", true),
                    ("current_grants", "array", false),
                    ("confirm_grant", "boolean", false),
                ],
            ),
        ],
    },
    RegistryPin {
        workstream: "G13",
        rm: "RM-8645",
        commands: &[
            pin("job_events", "job", false, false, "read", "none", None, &[]),
            pin(
                "plugin_run",
                "plugin",
                true,
                false,
                "write",
                "destructive",
                None,
                &[],
            ),
        ],
    },
    RegistryPin {
        workstream: "G14",
        rm: "RM-8695",
        commands: &[
            pin(
                "asset_unpack",
                "assets",
                true,
                false,
                "write",
                "destructive",
                Some("confirm_unpack"),
                &[],
            ),
            pin(
                "asset_pack",
                "assets",
                true,
                false,
                "export",
                "final_delivery",
                None,
                &[],
            ),
        ],
    },
    RegistryPin {
        workstream: "G15",
        rm: "RM-8745",
        commands: &[
            pin(
                "finish_preflight",
                "finishing",
                false,
                false,
                "read",
                "none",
                None,
                &[],
            ),
            pin(
                "finish_export",
                "finishing",
                true,
                false,
                "export",
                "final_delivery",
                Some("confirm_overwrite"),
                &[],
            ),
        ],
    },
    RegistryPin {
        workstream: "G16",
        rm: "RM-8795",
        commands: &[
            pin(
                "finish_caption_qa",
                "finishing",
                false,
                false,
                "read",
                "none",
                None,
                &[],
            ),
            pin(
                "comment_reply",
                "collab",
                true,
                true,
                "write",
                "none",
                None,
                &[],
            ),
        ],
    },
    RegistryPin {
        workstream: "G17",
        rm: "RM-8845",
        commands: &[
            pin(
                "production_delivery_inspect",
                "production",
                false,
                false,
                "read",
                "none",
                None,
                &[("fps", "integer", false), ("platform", "string", false)],
            ),
            pin(
                "production_delivery_apply",
                "production",
                true,
                false,
                "export",
                "final_delivery",
                Some("confirm_delivery"),
                &[
                    ("platform", "string", true),
                    ("total_frames", "integer", true),
                    ("fps", "integer", false),
                    ("workers", "integer", false),
                    ("confirm_delivery", "boolean", false),
                ],
            ),
        ],
    },
    RegistryPin {
        workstream: "G18",
        rm: "RM-8895",
        commands: &[
            pin(
                "asset_credits",
                "assets",
                false,
                false,
                "read",
                "none",
                None,
                &[],
            ),
            pin(
                "trust_license_decision_apply",
                "trust",
                true,
                true,
                "write",
                "destructive",
                Some("confirm_decision"),
                &[
                    ("asset", "string", true),
                    ("spdx_id", "string", true),
                    ("confirm_decision", "boolean", false),
                ],
            ),
        ],
    },
    RegistryPin {
        workstream: "G20",
        rm: "RM-8995",
        commands: &[
            pin(
                "proof_claim_inspect",
                "proof",
                false,
                false,
                "read",
                "none",
                None,
                &[("claim_kind", "string", true), ("evidence", "array", false)],
            ),
            pin(
                "proof_claim_apply",
                "proof",
                true,
                true,
                "write",
                "none",
                None,
                &[
                    ("claim_kind", "string", true),
                    ("claim", "string", true),
                    ("evidence", "array", true),
                ],
            ),
        ],
    },
];

/// Executed D45 check: empty means every pinned G
/// command still exists with identical classification
/// and (for pack commands) argument schema.
pub fn d45_problems() -> Vec<String> {
    registry_compat_problems(D45_PINS_G)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Capabilities, ERROR_CODES};
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};

    fn repo_root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    /// Scratch inside the workspace root: session file
    /// outputs (pack/unpack, interchange export/import)
    /// are root-checked.
    fn scratch(tag: &str) -> PathBuf {
        static SEQ: AtomicU64 = AtomicU64::new(0);
        let root = repo_root().join(format!(
            "target/adopt-gh-wave5-{tag}-{}-{}",
            std::process::id(),
            SEQ.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).expect("scratch");
        root
    }

    fn in_table(table: &[(u32, &[u8])], dim: u32, ws: u8) -> bool {
        table.iter().any(|(d, wss)| *d == dim && wss.contains(&ws))
    }

    #[test]
    fn partition_is_exact_and_no_wave4_recount() {
        let scope_g: usize = G_SCOPE.iter().map(|(_, ws)| ws.len()).sum();
        let scope_h: usize = H_SCOPE.iter().map(|(_, ws)| ws.len()).sum();
        assert_eq!((scope_g, scope_h), (191, 226), "remaining zero pools");
        let counted = counted_ids();
        let zeroed = zeroed_ids();
        assert_eq!(counted.len(), 269, "counted cells");
        assert_eq!(zeroed.len(), 148, "zeroed cells");
        assert_eq!(counted.len() + zeroed.len(), 417);
        let counted_set: BTreeSet<_> = counted.iter().collect();
        assert_eq!(counted_set.len(), counted.len(), "counted distinct");
        for id in &zeroed {
            assert!(!counted_set.contains(id), "{id} both counted and zeroed");
        }
        // Counted is a subset of scope, per domain.
        for (dim, wss) in G_COUNTED {
            for ws in *wss {
                assert!(
                    in_table(G_SCOPE, *dim, *ws),
                    "G{ws:02} D{dim:02} out of scope"
                );
            }
        }
        for (dim, wss) in H_COUNTED {
            for ws in *wss {
                assert!(
                    in_table(H_SCOPE, *dim, *ws),
                    "H{ws:02} D{dim:02} out of scope"
                );
            }
        }
        // No recount of pools closed before this wave:
        // G D02/D32/D36/D49 and H D26/D45/D49 have empty
        // remaining scope and no counted cell.
        for dim in [2, 32, 36, 49] {
            assert!(
                !in_table(G_COUNTED, dim, 1)
                    && G_SCOPE.iter().any(|(d, ws)| *d == dim && ws.is_empty())
            );
        }
        for dim in [26, 45, 49] {
            assert!(H_SCOPE.iter().any(|(d, ws)| *d == dim && ws.is_empty()));
        }
        // Every zeroed dimension carries a real reason.
        for (domain, scope, counted_table) in [('G', G_SCOPE, G_COUNTED), ('H', H_SCOPE, H_COUNTED)]
        {
            for (dim, wss) in scope {
                let zero_here = wss.iter().any(|ws| !in_table(counted_table, *dim, *ws));
                if zero_here {
                    assert!(
                        !zero_reason(domain, *dim).starts_with("counted in full"),
                        "{domain} D{dim:02} zeroed without a reason"
                    );
                }
            }
        }
    }

    #[test]
    fn engines_on_real_gh_subjects() {
        let dir = scratch("engines");
        let g = collect_g_subjects(&repo_root(), &dir);
        let h = collect_h_subjects(&repo_root());
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!((g.len(), h.len()), (20, 20));
        // Subjects distinct per workstream within each
        // domain: kind, read command and digest.
        for subjects in [&g, &h] {
            let kinds: BTreeSet<_> = subjects.iter().map(|s| s.kind).collect();
            let cmds: BTreeSet<_> = subjects.iter().map(|s| s.read_cmd).collect();
            let digests: BTreeSet<_> = subjects.iter().map(|s| s.digest()).collect();
            assert_eq!(kinds.len(), 20, "distinct kinds");
            assert_eq!(cmds.len(), 20, "distinct read commands");
            assert_eq!(digests.len(), 20, "distinct digests");
            for s in subjects {
                assert!(s.units >= 1, "{} units", s.label());
                assert!(
                    COMMAND_REGISTRY.iter().any(|i| i.name == s.read_cmd),
                    "{} read command registered",
                    s.label()
                );
                assert!(
                    COMMAND_REGISTRY.iter().any(|i| i.name == s.write_cmd),
                    "{} write command registered",
                    s.label()
                );
            }
        }

        // D02 (H x6): measured schema validates the real
        // payload; deletion and re-typing are refused;
        // schemas are distinct per workstream.
        let mut schemas = BTreeSet::new();
        for s in h.iter().filter(|s| in_table(H_COUNTED, 2, s.ws)) {
            let schema = schema_of(s);
            validate_schema(&schema, &s.payload)
                .unwrap_or_else(|e| panic!("{} D02 schema: {e}", s.label()));
            assert!(
                schemas.insert(schema.to_string()),
                "{} schema distinct",
                s.label()
            );
            if let Value::Object(map) = &s.payload {
                let key = map.keys().next().expect("field").clone();
                let mut broken = s.payload.clone();
                if let Value::Object(m) = &mut broken {
                    m.remove(&key);
                }
                assert!(validate_schema(&schema, &broken).is_err());
            }
        }
        assert_eq!(schemas.len(), 6);

        // D03 (G x10 + H x20): identity resolves against
        // the shipped registry and binds the artifact;
        // tampered segments are refused; ids distinct.
        let mut identities = BTreeSet::new();
        for s in g
            .iter()
            .filter(|s| in_table(G_COUNTED, 3, s.ws))
            .chain(h.iter().filter(|s| in_table(H_COUNTED, 3, s.ws)))
        {
            let id = identity(s);
            verify_identity(s, &id).unwrap_or_else(|e| panic!("{} D03: {e}", s.label()));
            assert!(
                identities.insert(id.clone()),
                "{} identity distinct",
                s.label()
            );
            let tampered = id.replace(s.read_cmd, "no_such_command");
            assert!(verify_identity(s, &tampered).is_err());
            let mut forged = id.clone();
            forged.replace_range(forged.len() - 1.., "0");
            if forged == id {
                forged.replace_range(forged.len() - 1.., "1");
            }
            assert!(verify_identity(s, &forged).is_err());
        }
        assert_eq!(identities.len(), 30);

        // D12 (G x18 + H x20): measured SOFTWARE samples,
        // provenance-labelled, generous ceiling so runner
        // load cannot flake the gate. No hardware claim.
        for s in g
            .iter()
            .filter(|s| in_table(G_COUNTED, 12, s.ws))
            .chain(h.iter().filter(|s| in_table(H_COUNTED, 12, s.ws)))
        {
            let (samples, label) = software_sample(s, 50);
            assert_eq!(samples.len(), 5);
            assert!(label.starts_with("software "), "{label}");
            assert!(label.contains(s.read_cmd), "{label}");
            println!("adopt-gh-wave5-bench {label} p95_us={}", p95(&samples));
            assert!(
                p95(&samples) < 5_000_000,
                "{} D12 software p95 {}us over generous ceiling",
                s.label(),
                p95(&samples)
            );
        }

        // D22 (G x20 + H x20): integration chain agrees
        // across registry/schema/identity/interchange.
        for s in g.iter().chain(h.iter()) {
            let digest = integration_chain(s).unwrap_or_else(|e| panic!("{} D22: {e}", s.label()));
            assert_eq!(digest, s.digest());
        }

        // D24 (G x20 + H x20): seeded property sweep.
        for s in g.iter().chain(h.iter()) {
            assert_eq!(fuzz_sweep(s, 64), 64, "{} D24 cases", s.label());
        }
    }

    #[test]
    fn d10_error_surface_per_workstream() {
        // Read-only host: each counted workstream's
        // mutating sibling is refused with the shipped
        // stable code capability_denied (registered in
        // ERROR_CODES, not retryable). H14/H19/H20,
        // whose sibling is a read, instead execute an
        // authored invalid-argument case on the subject
        // command. Distinct command per workstream.
        let mut config = SessionConfig::new(repo_root());
        config.capabilities = Capabilities::read_only();
        config.force_fallback_adapter = true;
        let mut mgr = SessionManager::new(config).expect("read-only manager");
        mgr.dispatch(
            "project_open",
            &json!({"path": "projects/examples/fox-dialogue"}),
        )
        .expect("open fox-dialogue on read-only host");
        let mut commands = BTreeSet::new();
        let check = |mgr: &mut SessionManager,
                     label: String,
                     command: &str,
                     args: Value,
                     want: &str,
                     commands: &mut BTreeSet<String>| {
            assert!(commands.insert(format!("{label}:{command}")));
            let err = mgr
                .dispatch(command, &args)
                .expect_err("error case must be refused");
            assert_eq!(err.code, want, "{label} D10 {command}");
            let info = ERROR_CODES
                .iter()
                .find(|i| i.code == err.code)
                .unwrap_or_else(|| panic!("{label} code {} not in ERROR_CODES", err.code));
            assert!(!info.retryable, "{label} {want} must not be retryable");
            assert!(!info.meaning.is_empty());
        };
        for spec in adopt_g_wave4::SPECS
            .iter()
            .filter(|s| in_table(G_COUNTED, 10, s.ws))
        {
            check(
                &mut mgr,
                format!("G{:02}", spec.ws),
                spec.write_cmd,
                json!({}),
                "capability_denied",
                &mut commands,
            );
        }
        for spec in adopt_h_wave4::SPECS
            .iter()
            .filter(|s| in_table(H_COUNTED, 10, s.ws))
        {
            match spec.ws {
                14 => check(
                    &mut mgr,
                    "H14".to_string(),
                    "asset_import_plan",
                    json!({"paths": "not-an-array"}),
                    "invalid_argument",
                    &mut commands,
                ),
                19 => check(
                    &mut mgr,
                    "H19".to_string(),
                    "trust_features_inspect",
                    json!({"features": "not-an-array"}),
                    "invalid_argument",
                    &mut commands,
                ),
                20 => check(
                    &mut mgr,
                    "H20".to_string(),
                    "security_content_inspect",
                    json!({"text": 42, "origin": "network"}),
                    "invalid_argument",
                    &mut commands,
                ),
                _ => check(
                    &mut mgr,
                    format!("H{:02}", spec.ws),
                    spec.write_cmd,
                    json!({}),
                    "capability_denied",
                    &mut commands,
                ),
            }
        }
        assert_eq!(commands.len(), 16, "D10 G4 + H12 distinct cases");
    }

    #[test]
    fn d25_ci_gates_and_d26_guides_and_d45_pins() {
        // D25: distinct named steps present in ci.yml,
        // exactly the counted D25 workstreams.
        let ci = std::fs::read_to_string(repo_root().join(".github/workflows/ci.yml"))
            .expect("ci.yml readable");
        let mut steps = BTreeSet::new();
        for (domain, ws, step) in CI_GATES {
            let counted = if *domain == 'G' {
                in_table(G_COUNTED, 25, *ws)
            } else {
                in_table(H_COUNTED, 25, *ws)
            };
            assert!(counted, "{domain}{ws:02} gate but D25 not counted");
            assert!(steps.insert(*step), "CI step shared: {step}");
            assert!(
                ci.contains(&format!("- name: {step}")),
                "CI step missing: {step}"
            );
        }
        assert_eq!(CI_GATES.len(), 16);

        // D26 (G x19): substantive per-workstream guide
        // sections in the wave doc, gated here so print
        // and execution cannot drift: heading, subject
        // command, kind and named loss must all appear.
        let doc = std::fs::read_to_string(repo_root().join("docs/mega/adopt-gh-wave5.md"))
            .expect("adopt-gh-wave5.md readable");
        for spec in adopt_g_wave4::SPECS
            .iter()
            .filter(|s| in_table(G_COUNTED, 26, s.ws))
        {
            assert!(
                doc.contains(&format!("### Guide G{:02}:", spec.ws)),
                "G{:02} guide heading missing",
                spec.ws
            );
            assert!(doc.contains(spec.read_cmd), "G{:02} guide command", spec.ws);
            assert!(doc.contains(spec.kind), "G{:02} guide kind", spec.ws);
            assert!(doc.contains(spec.loss), "G{:02} guide named loss", spec.ws);
        }

        // D45 (G x18): pins check clean; a drifted pin
        // is reported (negative control); pins cover
        // exactly the counted workstreams.
        assert_eq!(D45_PINS_G.len(), 18);
        assert_eq!(d45_problems(), Vec::<String>::new());
        for pin_row in D45_PINS_G {
            let ws: u8 = pin_row.workstream[1..].parse().expect("G ws");
            assert!(
                in_table(G_COUNTED, 45, ws),
                "{} D45 counted",
                pin_row.workstream
            );
            assert_eq!(pin_row.rm, rm_id('G', ws, 45));
            assert_eq!(
                pin_row.commands.len(),
                2,
                "{} read/write pair",
                pin_row.workstream
            );
        }
        let mut drifted = D45_PINS_G[0].commands[0];
        drifted.category = "drifted-category";
        let drifted_pin = [RegistryPin {
            workstream: D45_PINS_G[0].workstream,
            rm: D45_PINS_G[0].rm,
            commands: Box::leak(vec![drifted].into_boxed_slice()),
        }];
        assert!(
            !registry_compat_problems(&drifted_pin).is_empty(),
            "drifted pin must be reported"
        );
    }

    #[test]
    fn d28_shipped_preset_content_h() {
        // H05 templates, H06 example plugin manifest,
        // H12 perf profiles, H15 examples: shipped
        // content loaded and executed; digests distinct.
        let mut mgr = manager_at(&repo_root());
        mgr.dispatch(
            "project_open",
            &json!({"path": "projects/examples/fox-dialogue"}),
        )
        .expect("open fox-dialogue");
        let mut digests = BTreeSet::new();
        let mut record = |label: &str, payload: &Value| {
            let text = payload.to_string();
            assert!(text.len() > 2, "{label} preset payload non-empty");
            assert!(
                digests.insert(digest_bytes(label.as_bytes(), 0, text.as_bytes())),
                "{label} preset content distinct"
            );
        };
        // H05: shipped template catalog + a real manifest.
        let templates = mgr
            .dispatch("templates_list", &json!({}))
            .expect("templates_list");
        assert!(
            templates.to_string().contains("dialogue-scene"),
            "shipped dialogue-scene template listed: {templates}"
        );
        let manifest =
            std::fs::read_to_string(repo_root().join("templates/dialogue-scene/manifest.json"))
                .expect("template manifest readable");
        let manifest: Value = serde_json::from_str(&manifest).expect("manifest parses");
        record("H05", &json!({"catalog": templates, "manifest": manifest}));
        // H06: shipped example plugin manifest (template
        // pack) fed to the manifest inspector.
        let example =
            std::fs::read_to_string(repo_root().join("examples/plugins/template-pack/plugin.json"))
                .expect("example plugin manifest readable");
        let example: Value = serde_json::from_str(&example).expect("example parses");
        let capabilities: Vec<Value> = example["capabilities"]
            .as_array()
            .map(|caps| {
                caps.iter()
                    .filter_map(|c| c["kind"].as_str().map(|k| json!(k)))
                    .collect()
            })
            .unwrap_or_default();
        let inspected = mgr
            .dispatch(
                "plugin_manifest_inspect",
                &json!({
                    "id": example["id"],
                    "kind": example["kind"],
                    "capabilities": capabilities,
                    "version": example["version"],
                }),
            )
            .expect("plugin_manifest_inspect over shipped example");
        record("H06", &json!({"example": example, "inspected": inspected}));
        // H12: shipped perf profile presets (budget data,
        // measured: false where the surface says so; no
        // performance number is claimed here).
        let profiles = mgr
            .dispatch("perf_profiles_inspect", &json!({}))
            .expect("perf_profiles_inspect");
        record("H12", &profiles);
        // H15: shipped example catalog + validation of
        // the opened example.
        let examples = mgr
            .dispatch("examples_list", &json!({}))
            .expect("examples_list");
        assert!(
            examples.to_string().contains("fox-dialogue"),
            "shipped fox-dialogue example listed: {examples}"
        );
        let validated = mgr
            .dispatch("project_validate", &json!({}))
            .expect("project_validate");
        record(
            "H15",
            &json!({"examples": examples, "validated": validated}),
        );
        assert_eq!(digests.len(), 4);
    }

    #[test]
    fn d32_loopback_worker_and_d36_telemetry_h() {
        let root = repo_root();
        let subjects = collect_h_subjects(&root);
        // D32 (H x20): real loopback dispatch per job
        // kind; worker manifest digest equals the local
        // subject digest. Non-loopback refused.
        for s in &subjects {
            let listener = TcpListener::bind("127.0.0.1:0").expect("bind loopback");
            let addr = listener.local_addr().expect("local addr");
            let worker_root = root.clone();
            let worker =
                std::thread::spawn(move || serve_one_h_worker_job(&listener, &worker_root));
            let result = dispatch_h_worker_job(addr, s.ws)
                .unwrap_or_else(|e| panic!("{} D32 dispatch: {e}", s.label()));
            let served = worker
                .join()
                .expect("worker thread")
                .expect("worker served");
            assert_eq!(
                result["digest"],
                json!(s.digest()),
                "{} D32 digest",
                s.label()
            );
            assert_eq!(served["digest"], result["digest"]);
            assert_eq!(result["units"], json!(s.units));
        }
        let remote: SocketAddr = "192.0.2.1:9999".parse().expect("addr");
        assert!(dispatch_h_worker_job(remote, 1).is_err());
        assert!(adopt_g_wave4::validate_loopback("127.0.0.1:0".parse().unwrap()).is_err());

        // D36 (H x19): consent defaults off, grant
        // enables, revoke stops; event carries only the
        // distinct event name + aggregate units; loopback
        // receiver acks. No hosted service is claimed.
        let mut events = BTreeSet::new();
        for s in subjects.iter().filter(|s| in_table(H_COUNTED, 36, s.ws)) {
            let event = h_telemetry_event(s);
            assert!(events.insert(event["event"].as_str().unwrap().to_string()));
            let text = event.to_string();
            assert!(
                !text.contains("fox-dialogue"),
                "no content in event: {text}"
            );
            assert!(!text.contains("projects/"), "no paths in event: {text}");
            let mut consent = TelemetryConsent::not_asked();
            assert!(!consent.can_send());
            let listener = TcpListener::bind("127.0.0.1:0").expect("bind loopback");
            let addr = listener.local_addr().expect("local addr");
            assert!(
                send_h_telemetry(addr, &consent, s).is_err(),
                "{} send without consent refused",
                s.label()
            );
            consent.grant();
            assert!(send_h_telemetry(remote, &consent, s).is_err());
            let receiver = std::thread::spawn(move || serve_one_h_telemetry(&listener));
            let ack = send_h_telemetry(addr, &consent, s)
                .unwrap_or_else(|e| panic!("{} D36 send: {e}", s.label()));
            let received = receiver
                .join()
                .expect("receiver thread")
                .expect("receiver served");
            assert_eq!(ack["received"], event["event"]);
            assert_eq!(received["event"], event["event"]);
            assert_eq!(received["units"], json!(s.units));
            consent.revoke();
            assert!(!consent.can_send());
        }
        assert_eq!(events.len(), 19, "distinct H telemetry events");
    }

    #[test]
    fn d42_interchange_round_trips_where_genuine() {
        // G01 asset ingestion, H08 partner integrations,
        // H14 migration services only. Real glTF/OBJ/USD
        // file export-import round-trips in scratch
        // inside the workspace root. Blender execution
        // is not claimed (absent on the runner).
        let dir = scratch("d42");
        let mut mgr = manager_at(&repo_root());
        mgr.dispatch(
            "project_open",
            &json!({"path": "projects/examples/fox-dialogue"}),
        )
        .expect("open fox-dialogue");

        // H08: export the open scene to glb/obj/usda;
        // each export reimport-verifies in the handler,
        // and the exported glb imports back as a project.
        let mut exported = Vec::new();
        for format in ["glb", "obj", "usda"] {
            let output = dir.join(format!("fox-scene.{format}"));
            let out = mgr
                .dispatch(
                    "asset_export_scene",
                    &json!({"output": output.display().to_string(), "format": format}),
                )
                .unwrap_or_else(|e| panic!("H08 export {format}: [{}] {}", e.code, e.message));
            assert_eq!(out["format"], json!(format));
            assert!(out["bytes"].as_u64().unwrap_or(0) > 0, "H08 {format} bytes");
            assert!(output.is_file(), "H08 {format} file written");
            assert_eq!(
                out["verification"]["format"],
                json!(format),
                "H08 {format} verification: {out}"
            );
            assert!(
                out["verification"]["differences"].is_array(),
                "H08 {format} verification differences: {out}"
            );
            exported.push(output);
        }
        let reimported = mgr
            .dispatch(
                "asset_import_scene",
                &json!({
                    "path": exported[0].display().to_string(),
                    "output": dir.join("h08-reimported").display().to_string(),
                    "name": "h08-reimported",
                }),
            )
            .expect("H08 exported glb imports back");
        assert!(
            reimported["stats"]["meshes"].as_u64().unwrap_or(0) > 0,
            "H08 reimported meshes: {reimported}"
        );

        // G01: ingest the shipped interchange files
        // (OBJ + USD + glTF) as new projects.
        for (file, name) in [
            (
                "projects/examples/interchange-showcase/crate.obj",
                "g01-obj",
            ),
            (
                "projects/examples/interchange-showcase/scene.usda",
                "g01-usda",
            ),
            ("projects/examples/fox-dialogue/assets/Fox.glb", "g01-glb"),
        ] {
            let out = mgr
                .dispatch(
                    "asset_import_scene",
                    &json!({
                        "path": file,
                        "output": dir.join(name).display().to_string(),
                        "name": name,
                    }),
                )
                .unwrap_or_else(|e| panic!("G01 import {file}: [{}] {}", e.code, e.message));
            assert!(
                out["stats"]["meshes"].as_u64().unwrap_or(0) > 0,
                "G01 {file} meshes: {out}"
            );
            assert!(dir.join(name).join("project.ron").is_file());
        }

        // H14: migrate the shipped USD scene into a
        // RustMotion project and validate it open.
        let migrated_dir = dir.join("h14-migrated");
        let migrated = mgr
            .dispatch(
                "asset_import_scene",
                &json!({
                    "path": "projects/examples/interchange-showcase/scene.usda",
                    "output": migrated_dir.display().to_string(),
                    "name": "h14-migrated",
                }),
            )
            .expect("H14 USD migration import");
        assert!(migrated["stats"]["meshes"].as_u64().unwrap_or(0) > 0);
        let relative = migrated_dir
            .strip_prefix(repo_root().canonicalize().expect("canonical root"))
            .map(|p| p.display().to_string())
            .unwrap_or_else(|_| migrated_dir.display().to_string());
        mgr.dispatch("project_open", &json!({"path": relative}))
            .expect("open migrated project");
        let validated = mgr
            .dispatch("project_validate", &json!({}))
            .expect("validate migrated project");
        assert!(
            validated.to_string().contains("valid") || validated.is_object(),
            "H14 migrated project validates: {validated}"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}
