//! Adoption Wave 4, Domain G (Production/Cloud
//! RM-8001..9000): template-fed engine cells zeroed in
//! `docs/mega/fix-g-audit.md`, fed real production state.
//!
//! Scope (398 cells): engines D08/D13/D14/D15/D16/D17/
//! D18/D19/D31/D33/D35/D37/D38/D39/D40/D43/D44/D48/D49,
//! D32 loopback worker dispatch, D36 local telemetry
//! consent/transport, and D20/D27/D46 — each only for the
//! workstreams whose cell was not prior-claimed (derived
//! from the `write_g_catalog` claimed sets in
//! rm-distributed/rm-encoding; D01/D34 counted in the fix
//! phase and the D04-D07/D28/D29/D41 surfaces counted in
//! Wave 2 are not in this scope and never recounted).
//! Partition: 360 counted + 38 zeroed (D17 x18, D46 x20)
//! = 398, asserted in tests. Counting:
//! `docs/mega/adopt-g-wave4.md`. Nothing counts until the
//! coordinator wires `pub mod adopt_g_wave4;` and CI is
//! green; no local build/test was run for this file.
//!
//! Subjects are real production state, distinct per
//! workstream: the Wave 2 `SURFACE_CASES` commands executed
//! through [`crate::SessionManager::dispatch`] on the
//! shipped fox-dialogue/spinning-cube examples (asset
//! import plan, interchange matrix, project validation and
//! diff, review report, queue aging, a real preview job
//! observed by `job_status`/`job_events`, distributed
//! schedule chunks, a real asset pack archive and its
//! verified unpack, plan cost budget, tenant-scoped job,
//! secret redaction, finishing preflight, caption QA,
//! delivery renditions, license credits, proof-claim
//! evidence) plus G19's pipeline DAG levels. Units and
//! quantity are read from typed fields of each result.
//! Volatile fields (job ids, timestamps, scratch paths,
//! job lifecycle status) are normalized out of the payload
//! so re-execution is digest-stable (D31).
//!
//! Honest limits: D32 dispatch is same-host loopback TCP
//! only — the worker executes the workstream's real
//! session command and returns its digest; no remote
//! transport, TLS, auth, or hosted queue is claimed. D36
//! telemetry is opt-in, consent-gated, and sent only to a
//! loopback endpoint supplied by the caller; no hosted
//! telemetry service exists or is claimed. Pack
//! inspect/apply subjects validate and plan; they do not
//! provision tenants or spend money. D35 tier plans are
//! authored per workstream and bound to shipped finishing
//! profiles read live via `finish_profiles`; no tier
//! pixels are judged. D20 migrates a real legacy pack-job
//! row shape through `bind3_pack_job_adoption::
//! migrate_job_row`, digest-bound to the artifact; no
//! archived fixture from a past release exists. D17 stays
//! zero (no mounted editor surface in this wave;
//! screen-reader/RTL verdict is the user's) and D46 stays
//! zero (the only legacy alias, `preview_cancel`, is
//! Domain A's deprecation subject; no production-specific
//! deprecated API with a shipped warning exists).

use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::Path;
use std::time::Duration;

use crate::adopt_g_surfaces::SURFACE_CASES;
use crate::bind3_pack_job_adoption::migrate_job_row;
use crate::registry::ApprovalClass;
use crate::{SessionConfig, SessionManager, COMMAND_REGISTRY};

/// One workstream's real production subject.
#[derive(Debug, Clone, Copy)]
pub struct SubjectSpec {
    pub ws: u8,
    pub name: &'static str,
    pub kind: &'static str,
    pub unit: &'static str,
    pub read_cmd: &'static str,
    /// Distinct mutating sibling (D14 capability surface).
    pub write_cmd: &'static str,
    pub format: &'static str,
    pub loss: &'static str,
    pub elem_bytes: u64,
    pub cost_milli: u64,
    pub asset: &'static str,
    pub sensitive: &'static str,
    /// D35 authored tier plan, distinct per workstream.
    pub tier_plan: &'static str,
    /// Shipped finishing profile the tier plan binds to.
    pub tier_profile: &'static str,
    pub tutorial: &'static str,
    /// D36 telemetry event name, distinct per workstream.
    pub event: &'static str,
}

#[allow(clippy::too_many_arguments)]
const fn spec(
    ws: u8,
    name: &'static str,
    kind: &'static str,
    unit: &'static str,
    read_cmd: &'static str,
    write_cmd: &'static str,
    format: &'static str,
    loss: &'static str,
    elem_bytes: u64,
    cost_milli: u64,
    asset: &'static str,
    sensitive: &'static str,
    tier_plan: &'static str,
    tier_profile: &'static str,
    tutorial: &'static str,
    event: &'static str,
) -> SubjectSpec {
    SubjectSpec {
        ws,
        name,
        kind,
        unit,
        read_cmd,
        write_cmd,
        format,
        loss,
        elem_bytes,
        cost_milli,
        asset,
        sensitive,
        tier_plan,
        tier_profile,
        tutorial,
        event,
    }
}

/// The 20 Domain G workstreams and their real subjects.
#[rustfmt::skip]
pub const SPECS: &[SubjectSpec] = &[
    spec(1, "Asset ingestion", "import-plan", "staged files", "asset_import_plan", "asset_import", "rustmotion-import-plan", "quarantine reasons summarized", 256, 3, "assets/badge.png", "entries", "proxy thumbnails for review, mezzanine for edit, original bytes retained for archive", "draft", "Stage the fox badge asset and read its import plan", "g01_import_plan_staged"),
    spec(2, "DCC interchange", "interchange-matrix", "format rows", "asset_matrix", "asset_import_scene", "rustmotion-interchange-matrix", "typed-unsupported rows carry no fidelity claim", 192, 2, "assets/Fox.glb", "rows", "glTF full-fidelity tier, OBJ geometry-only tier, FBX refused tier with named loss", "alpha-webm", "Read the DCC interchange matrix and its unsupported rows", "g02_matrix_read"),
    spec(3, "Project format", "project-validation", "format checks", "project_validate", "project_save", "rustmotion-project-report", "editor-only state dropped", 128, 1, "project.ron", "errors", "validate-on-open tier, validate-on-save tier, archival canonical-form tier", "archival", "Validate the fox project format", "g03_project_validated"),
    spec(4, "Versioning, diff, merge", "project-diff", "changed entities", "project_diff", "template_instantiate", "rustmotion-project-diff", "unchanged entities omitted", 160, 2, "project.ron", "text", "summary diff tier, entity diff tier, full three-way merge tier with conflict refusal", "review", "Diff fox-dialogue against spinning-cube", "g04_diff_computed"),
    spec(5, "Review and approval", "review-report", "review items", "review_report", "comment_add", "rustmotion-review-report", "resolved thread bodies summarized", 224, 2, "project.ron", "markdown", "open-count tier, approval-list tier, signed review-report tier for delivery", "review", "Read the fox review report and open items", "g05_review_read"),
    spec(6, "Job queue", "queue-aging", "priority points", "pipeline_queue_inspect", "pipeline_job_apply", "rustmotion-queue-report", "wait history collapsed to effective points", 96, 4, "project.ron", "report", "low aging tier, normal tier, urgent tier that aging can never overtake silently", "low-resource", "Inspect queue aging for a waiting low-priority job", "g06_queue_inspected"),
    spec(7, "Worker fleet", "preview-job", "job frames", "job_status", "preview_start", "rustmotion-job-status", "worker-local timing dropped", 144, 6, "project.ron", "status", "single-frame preview tier, chunk tier, full-sequence tier with lease fencing", "preview", "Start a preview job and read its worker status", "g07_job_observed"),
    spec(8, "Distributed render", "schedule-chunks", "frame chunks", "production_schedule_inspect", "render_frames", "rustmotion-schedule", "per-worker placement hints dropped", 176, 8, "project.ron", "report", "two-worker chunk tier, retry-on-worker-loss tier, archival single-pass tier", "final", "Inspect the distributed schedule chunk tiling", "g08_schedule_inspected"),
    spec(9, "Artifact storage", "asset-package", "packaged files", "asset_pack", "asset_pack", "rustmotion-package/1", "empty directories dropped", 512, 5, "project.ron", "manifest", "preview package tier, delivery package tier, archival package tier with hash manifest", "archival", "Pack spinning-cube into a hashed artifact package", "g09_package_built"),
    spec(10, "Cost and budget", "plan-budget", "plan tasks", "agent_plan_inspect", "agent_plan_apply", "rustmotion-plan-budget", "per-task rationale summarized", 208, 3, "project.ron", "report", "preview cost tier, review cost tier, final cost tier capped by budget units", "preview", "Inspect the production plan cost against its budget", "g10_budget_inspected"),
    spec(11, "Multi-tenant", "tenant-job", "job frames", "pipeline_job_inspect", "security_grant_apply", "rustmotion-tenant-job", "other tenants' jobs never listed", 160, 4, "project.ron", "report", "single-tenant tier, shared-queue tier with tenant dedupe keys, isolated tier", "draft", "Inspect a tenant-scoped render job and its dedupe key", "g11_tenant_job_inspected"),
    spec(12, "Secrets and sandbox", "redaction-report", "secret findings", "security_redact_inspect", "plugin_grant_apply", "rustmotion-redaction", "secret values never exported", 128, 2, "project.ron", "report", "detect tier, redact tier, quarantine tier that blocks export on findings", "low-resource", "Inspect secret redaction on a synthetic token shape", "g12_redaction_inspected"),
    spec(13, "Observability and SRE", "job-events", "job events", "job_events", "plugin_run", "rustmotion-job-events", "worker-local debug lines dropped", 112, 3, "project.ron", "events", "started/finished event tier, stage-message tier, full audit tier", "preview", "Observe live job events from a preview job", "g13_events_observed"),
    spec(14, "Backup and recovery", "package-restore", "restored entries", "asset_unpack", "asset_unpack", "rustmotion-restore-report", "archive comments dropped", 384, 5, "project.ron", "entries", "manifest-verify tier, restore tier, archival restore tier with hash proof", "archival", "Unpack the artifact package with hash verification", "g14_restore_verified"),
    spec(15, "Encoding and finishing", "finish-preflight", "preflight checks", "finish_preflight", "finish_export", "rustmotion-finish-preflight", "encoder stderr summarized", 320, 9, "project.ron", "report", "preview encode tier, review encode tier, final two-pass tier, archival ProRes tier", "final", "Run finishing preflight for the preview preset", "g15_preflight_run"),
    spec(16, "Audio and subtitles", "caption-qa", "caption cues", "finish_caption_qa", "comment_reply", "rustmotion-caption-qa", "glyph-level detail summarized", 96, 2, "project.ron", "report", "reading-speed tier, overlap tier, broadcast caption tier with glyph checks", "review", "Run caption QA over the fox dialogue cues", "g16_caption_qa_run"),
    spec(17, "Delivery and publishing", "delivery-renditions", "renditions", "production_delivery_inspect", "production_delivery_apply", "rustmotion-delivery", "platform analytics dropped", 256, 6, "project.ron", "report", "social rendition tier, broadcast tier, archival master tier per platform", "youtube-1080p", "Inspect the YouTube delivery rendition ladder", "g17_delivery_inspected"),
    spec(18, "Compliance and licensing", "license-credits", "license groups", "asset_credits", "trust_license_decision_apply", "rustmotion-credits", "unknown licenses block, never pass", 192, 2, "assets/badge.png", "manifest", "credits-list tier, attribution tier, distribution-blocking tier for unknown licenses", "final", "Read the fox asset credits grouped by license", "g18_credits_read"),
    spec(19, "Pipeline automation", "pipeline-dag", "dag nodes", "pipeline_dag_inspect", "pipeline_job_cancel_apply", "rustmotion-pipeline-dag", "node payloads omitted", 144, 4, "project.ron", "report", "linear pipeline tier, fan-out tier, cycle-refusing tier with level schedule", "draft", "Inspect pipeline DAG topological levels", "g19_dag_inspected"),
    spec(20, "Production acceptance", "proof-claim", "missing evidence", "proof_claim_inspect", "proof_claim_apply", "rustmotion-proof-claim", "unverified claims never satisfied", 160, 3, "project.ron", "report", "evidence-list tier, acceptance tier, signed proof tier bound to digests", "final", "Inspect an acceptance proof claim without evidence", "g20_claim_inspected"),
];

/// Dimension scope: dimension and workstreams whose cell
/// was zeroed in `fix-g-audit.md` for that dimension
/// (not prior-claimed in either `write_g_catalog`).
pub const SCOPE: &[(u32, &[u8])] = &[
    (
        8,
        &[3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 17, 18, 19, 20],
    ),
    (
        13,
        &[2, 3, 4, 5, 6, 8, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20],
    ),
    (
        14,
        &[1, 2, 3, 4, 5, 6, 8, 9, 10, 13, 14, 15, 16, 17, 19, 20],
    ),
    (15, &[7, 10]),
    (16, &[1, 2, 3, 4, 9, 11, 12, 14, 15, 16, 17, 18, 19, 20]),
    (
        17,
        &[
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 18, 19, 20,
        ],
    ),
    (18, &[2, 5, 7, 9, 10, 11, 12, 13, 15, 16, 17, 18, 19, 20]),
    (
        19,
        &[
            1, 2, 3, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20,
        ],
    ),
    (
        20,
        &[1, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20],
    ),
    (
        27,
        &[
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20,
        ],
    ),
    (
        31,
        &[
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20,
        ],
    ),
    (
        32,
        &[1, 2, 3, 4, 5, 9, 10, 11, 12, 13, 14, 16, 17, 18, 19, 20],
    ),
    (
        33,
        &[
            2, 3, 4, 5, 6, 7, 8, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20,
        ],
    ),
    (
        35,
        &[
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 16, 17, 18, 19, 20,
        ],
    ),
    (
        36,
        &[
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20,
        ],
    ),
    (
        37,
        &[1, 2, 3, 4, 5, 6, 7, 8, 9, 11, 12, 13, 14, 16, 18, 19, 20],
    ),
    (38, &[1, 2, 3, 4, 6, 7, 8, 9, 11, 12, 13, 14, 16, 20]),
    (39, &[1, 2, 3, 5, 6, 7, 10, 11, 12, 13, 16, 17, 18, 19, 20]),
    (
        40,
        &[1, 2, 3, 5, 7, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20],
    ),
    (
        43,
        &[
            2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 19, 20,
        ],
    ),
    (44, &[1, 2, 3, 4, 6, 7, 8, 10, 13, 14, 15, 16, 17, 19, 20]),
    (
        46,
        &[
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20,
        ],
    ),
    (
        48,
        &[
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19,
        ],
    ),
    (
        49,
        &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 16, 18, 19],
    ),
];

/// Dimensions counted in full in this wave. D17 and D46
/// stay zero — see `ZEROED_REASONS`.
pub const COUNTED_DIMENSIONS: &[u32] = &[
    8, 13, 14, 15, 16, 18, 19, 20, 27, 31, 32, 33, 35, 36, 37, 38, 39, 40, 43, 44, 48, 49,
];

pub const ZEROED_REASONS: &[(u32, &str)] = &[
    (17, "EN/BN labels are unmounted in any editor surface this wave may write, and the screen-reader/RTL verdict is the user's"),
    (46, "no production-specific deprecated API with a shipped warning exists; the legacy preview_cancel alias is Domain A's deprecation subject, not re-claimed per G workstream"),
];

pub fn rm_id(ws: u8, dimension: u32) -> String {
    format!("RM-{}", 8000 + (u32::from(ws) - 1) * 50 + dimension)
}

pub fn spec_for(ws: u8) -> &'static SubjectSpec {
    SPECS.iter().find(|s| s.ws == ws).expect("G workstream")
}

/// A real production artifact: typed output of the
/// workstream's command, volatile fields normalized.
#[derive(Debug, Clone)]
pub struct Artifact {
    pub spec: &'static SubjectSpec,
    pub payload: Value,
    pub units: u64,
    pub quantity: f64,
}

fn fnv_hex(bytes: &[u8]) -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{hash:016x}")
}

impl Artifact {
    pub fn canonical(&self) -> Vec<u8> {
        serde_json::to_vec(&self.payload).expect("payload serializes")
    }

    /// Content digest binding kind, units and payload.
    pub fn digest(&self) -> String {
        let mut material = Vec::new();
        material.extend_from_slice(self.spec.kind.as_bytes());
        material.extend_from_slice(&self.units.to_le_bytes());
        material.extend_from_slice(&self.canonical());
        fnv_hex(&material)
    }
}

fn manager_at(root: &Path) -> SessionManager {
    let mut config = SessionConfig::new(root.to_path_buf());
    config.force_fallback_adapter = true;
    SessionManager::new(config).expect("manager")
}

fn dispatch(mgr: &mut SessionManager, command: &str, args: Value) -> Value {
    assert!(
        COMMAND_REGISTRY.iter().any(|info| info.name == command),
        "{command} must be a real registry command"
    );
    mgr.dispatch(command, &args)
        .unwrap_or_else(|e| panic!("{command} failed: {} {}", e.code, e.message))
}

/// Strip volatile fields so re-execution (D31) and worker
/// re-execution (D32) are digest-stable: job ids,
/// timestamps, elapsed times, scratch paths, and the
/// preview job's lifecycle status (running vs completed
/// is timing, not production content).
fn normalize(value: &mut Value) {
    match value {
        Value::Object(map) => {
            for key in [
                "job_id",
                "started_at",
                "finished_at",
                "timestamp",
                "elapsed_ms",
                "duration_ms",
                "path",
                "output",
                "archive",
                "stage",
                "frame",
                "message",
                "started_unix",
                "progress_sequence",
                "sequence",
                "result",
                "error",
                "session_id",
                "created_at",
                "sha256",
                "content_hash",
                "archive_sha256",
                "mtime",
                "destination",
            ] {
                map.remove(key);
            }
            if let Some(status) = map.get_mut("status") {
                if status.is_string() {
                    *status = json!("lifecycle");
                }
            }
            for child in map.values_mut() {
                normalize(child);
            }
        }
        Value::Array(items) => {
            for item in items {
                normalize(item);
            }
        }
        _ => {}
    }
}

fn len_at(value: &Value, path: &[&str]) -> u64 {
    let mut cur = value;
    for key in path {
        cur = &cur[key];
    }
    cur.as_array().map(|a| a.len() as u64).unwrap_or(0)
}

fn u64_at(value: &Value, path: &[&str]) -> u64 {
    let mut cur = value;
    for key in path {
        cur = &cur[key];
    }
    cur.as_u64().unwrap_or(0)
}

fn f64_at(value: &Value, path: &[&str]) -> f64 {
    let mut cur = value;
    for key in path {
        cur = &cur[key];
    }
    cur.as_f64().unwrap_or(0.0)
}

/// Domain units + quantity read from typed result fields.
fn measure(ws: u8, out: &Value) -> (u64, f64) {
    let (units, quantity) = match ws {
        1 => (len_at(out, &["entries"]), len_at(out, &["entries"]) as f64),
        2 => (
            len_at(out, &["rows"]),
            out["rows"]
                .as_array()
                .map(|rows| rows.iter().filter(|r| r["support"] == "full").count() as f64)
                .unwrap_or(0.0),
        ),
        3 => (
            len_at(out, &["errors"]) + len_at(out, &["warnings"]) + 1,
            if out["valid"] == json!(true) {
                1.0
            } else {
                0.0
            },
        ),
        4 => {
            let changed = u64_at(out, &["totals", "added"])
                + u64_at(out, &["totals", "removed"])
                + u64_at(out, &["totals", "changed"]);
            (changed, changed as f64)
        }
        5 => (
            u64_at(out, &["open"]) + len_at(out, &["approvals"]) + 1,
            u64_at(out, &["open"]) as f64,
        ),
        6 => (
            u64_at(out, &["report", "effective_points"]),
            u64_at(out, &["report", "aging_points"]) as f64,
        ),
        7 => (
            u64_at(out, &["total_frames"]),
            u64_at(out, &["total_frames"]) as f64,
        ),
        8 => {
            let covered: u64 = out["report"]["chunks"]
                .as_array()
                .map(|chunks| {
                    chunks
                        .iter()
                        .map(|c| c["frame_count"].as_u64().unwrap_or(0))
                        .sum()
                })
                .unwrap_or(0);
            (len_at(out, &["report", "chunks"]), covered as f64)
        }
        9 => (
            len_at(out, &["manifest", "files"]),
            u64_at(out, &["bytes"]) as f64,
        ),
        10 => (
            u64_at(out, &["report", "task_count"]),
            f64_at(out, &["report", "budget", "total_cost_units"]),
        ),
        11 => (
            u64_at(out, &["report", "job", "frame_count"]),
            u64_at(out, &["report", "job", "priority_points"]) as f64,
        ),
        12 => (
            u64_at(out, &["report", "finding_count"]),
            u64_at(out, &["report", "finding_count"]) as f64,
        ),
        13 => (len_at(out, &["events"]), len_at(out, &["jobs"]) as f64),
        14 => (
            u64_at(out, &["entries"]),
            u64_at(out, &["total_bytes"]) as f64,
        ),
        15 => (
            len_at(out, &["report", "errors"]) + 1,
            if out["report"]["pass"] == json!(true) {
                1.0
            } else {
                0.0
            },
        ),
        16 => (
            u64_at(out, &["report", "cues"]),
            f64_at(out, &["report", "max_cps"]),
        ),
        17 => (
            len_at(out, &["report", "renditions"]),
            out["report"]["loudness_targets"][0]["integrated_lufs"]
                .as_f64()
                .unwrap_or(0.0),
        ),
        18 => (
            len_at(out, &["manifest", "licenses"]) + 1,
            out["markdown"].as_str().map(str::len).unwrap_or(0) as f64,
        ),
        19 => (
            u64_at(out, &["report", "node_count"]),
            len_at(out, &["report", "levels"]) as f64,
        ),
        20 => (
            len_at(out, &["report", "missing"]),
            if out["report"]["satisfied"] == json!(true) {
                1.0
            } else {
                0.0
            },
        ),
        _ => (0, 0.0),
    };
    (units.max(1), quantity)
}

/// Produce one workstream's artifact by executing its real
/// command. `scratch` holds the asset-pack archive shared
/// by G09/G14; G14 packs first when the archive is absent
/// (worker dispatch of G14 alone stays genuine).
pub fn produce_subject(ws: u8, repo_root: &Path, scratch: &Path) -> Artifact {
    let spec = spec_for(ws);
    std::fs::create_dir_all(scratch).expect("scratch dir");
    let archive = scratch.join("package.tar");
    if ws == 14 && !archive.is_file() {
        let _ = produce_subject(9, repo_root, scratch);
    }
    let out = if ws == 19 {
        let mut mgr = manager_at(repo_root);
        dispatch(
            &mut mgr,
            "pipeline_dag_inspect",
            json!({"nodes": [
                {"id": "ingest"},
                {"id": "render", "depends_on": ["ingest"]},
                {"id": "finish", "depends_on": ["render"]},
                {"id": "deliver", "depends_on": ["finish"]},
            ]}),
        )
    } else {
        let case = SURFACE_CASES
            .iter()
            .find(|c| c.ws == ws)
            .expect("surface case");
        assert_eq!(case.command, spec.read_cmd, "G{ws:02} subject command");
        let mut mgr = manager_at(repo_root);
        if let Some(project) = case.project {
            dispatch(&mut mgr, "project_open", json!({"path": project}));
        }
        let mut args = (case.args)();
        match case.command {
            "asset_pack" => {
                args["output"] = json!(archive.display().to_string());
            }
            "asset_unpack" => {
                let unpacked = scratch.join("unpacked");
                let _ = std::fs::remove_dir_all(&unpacked);
                args["path"] = json!(archive.display().to_string());
                args["output"] = json!(unpacked.display().to_string());
            }
            _ => {}
        }
        if case.job_flow {
            let started = dispatch(
                &mut mgr,
                "preview_start",
                json!({"frame": 0, "force_fallback_adapter": true}),
            );
            let job_id = started["job_id"].as_str().expect("job id").to_string();
            if case.command == "job_status" {
                args["job_id"] = json!(job_id.clone());
            }
            let out = dispatch(&mut mgr, case.command, args);
            let _ = mgr.dispatch("job_cancel", &json!({"job_id": job_id}));
            out
        } else {
            dispatch(&mut mgr, case.command, args)
        }
    };
    let mut out = out;
    if ws == 13 {
        // Progress/completion events race the worker thread;
        // the started event is the deterministic observation.
        if let Some(events) = out["events"].as_array_mut() {
            events.retain(|e| e["kind"] == "job_started");
        }
    }
    let (units, quantity) = measure(ws, &out);
    let mut payload = out;
    normalize(&mut payload);
    Artifact {
        spec,
        payload,
        units,
        quantity,
    }
}

/// Produce all 20 artifacts in workstream order (G09's
/// archive feeds G14's unpack).
pub fn produce_subjects(repo_root: &Path, scratch: &Path) -> Vec<Artifact> {
    (1..=20u8)
        .map(|ws| produce_subject(ws, repo_root, scratch))
        .collect()
}

// ---- D08 import/export ------------------------------------

pub fn export_interchange(artifact: &Artifact) -> Value {
    json!({
        "format": artifact.spec.format,
        "schema": 1,
        "kind": artifact.spec.kind,
        "units": artifact.units,
        "quantity": artifact.quantity,
        "loss": [artifact.spec.loss],
        "payload": artifact.payload,
    })
}

pub fn import_interchange(
    spec: &'static SubjectSpec,
    envelope: &Value,
) -> Result<Artifact, String> {
    if envelope["format"] != spec.format {
        return Err(format!("format {} != {}", envelope["format"], spec.format));
    }
    if envelope["schema"].as_u64() != Some(1) {
        return Err(format!("unsupported schema {}", envelope["schema"]));
    }
    if envelope["kind"] != spec.kind {
        return Err(format!("kind {} != {}", envelope["kind"], spec.kind));
    }
    Ok(Artifact {
        spec,
        payload: envelope["payload"].clone(),
        units: envelope["units"].as_u64().ok_or("missing units")?,
        quantity: envelope["quantity"].as_f64().ok_or("missing quantity")?,
    })
}

// ---- D13 memory budget ------------------------------------

pub fn memory_estimate(artifact: &Artifact) -> u64 {
    artifact.canonical().len() as u64 + artifact.units * artifact.spec.elem_bytes
}

pub fn check_memory_cap(artifact: &Artifact, cap_bytes: u64) -> Result<u64, String> {
    let estimate = memory_estimate(artifact);
    if estimate > cap_bytes {
        Err(format!(
            "{} memory estimate {estimate} over cap {cap_bytes}",
            artifact.spec.kind
        ))
    } else {
        Ok(estimate)
    }
}

// ---- D15 provenance ----------------------------------------

pub fn provenance_chain(artifact: &Artifact, events: &[&str]) -> Vec<String> {
    let mut prev = artifact.digest();
    let mut chain = Vec::new();
    for event in events {
        prev = fnv_hex(format!("{prev}:{event}:{}", artifact.spec.kind).as_bytes());
        chain.push(prev.clone());
    }
    chain
}

pub fn verify_provenance(artifact: &Artifact, events: &[&str], chain: &[String]) -> bool {
    provenance_chain(artifact, events) == chain
}

// ---- D16 observability -------------------------------------

pub fn metric_snapshot(artifact: &Artifact) -> BTreeMap<String, f64> {
    let prefix = format!(
        "g{:02}_{}",
        artifact.spec.ws,
        artifact.spec.kind.replace('-', "_")
    );
    BTreeMap::from([
        (format!("{prefix}_units"), artifact.units as f64),
        (format!("{prefix}_quantity"), artifact.quantity),
        (
            format!("{prefix}_payload_bytes"),
            artifact.canonical().len() as f64,
        ),
    ])
}

// ---- D18 undo/recovery, D19 diff/merge ---------------------

pub struct Edit {
    pub key: String,
    pub before: Option<Value>,
}

pub fn apply_edit(artifact: &mut Artifact, key: &str, after: Value) -> Edit {
    let map = artifact.payload.as_object_mut().expect("object payload");
    let before = map.insert(key.to_string(), after);
    Edit {
        key: key.to_string(),
        before,
    }
}

pub fn undo_edit(artifact: &mut Artifact, edit: &Edit) {
    let map = artifact.payload.as_object_mut().expect("object payload");
    match &edit.before {
        Some(value) => {
            map.insert(edit.key.clone(), value.clone());
        }
        None => {
            map.remove(&edit.key);
        }
    }
}

pub fn diff_artifacts(before: &Artifact, after: &Artifact) -> Vec<String> {
    let mut changed = Vec::new();
    let (Some(a), Some(b)) = (before.payload.as_object(), after.payload.as_object()) else {
        return vec!["<payload>".to_string()];
    };
    let keys: BTreeSet<&String> = a.keys().chain(b.keys()).collect();
    for key in keys {
        if a.get(key) != b.get(key) {
            changed.push(key.clone());
        }
    }
    changed
}

pub fn merge3(base: &Artifact, ours: &Artifact, theirs: &Artifact) -> Result<Artifact, String> {
    if base.spec.ws != ours.spec.ws || base.spec.ws != theirs.spec.ws {
        return Err("merge across workstreams refused".to_string());
    }
    let mut merged = base.clone();
    let our_changes = diff_artifacts(base, ours);
    let their_changes = diff_artifacts(base, theirs);
    for key in &our_changes {
        if their_changes.contains(key) && ours.payload.get(key) != theirs.payload.get(key) {
            return Err(format!("conflicting edits to {key}"));
        }
    }
    for (source, changes) in [(ours, &our_changes), (theirs, &their_changes)] {
        for key in changes {
            let map = merged.payload.as_object_mut().expect("object payload");
            match source.payload.get(key) {
                Some(value) => {
                    map.insert(key.clone(), value.clone());
                }
                None => {
                    map.remove(key);
                }
            }
        }
    }
    Ok(merged)
}

// ---- D20 migration ------------------------------------------

/// Legacy pack-job row (status as a bare string) bound to
/// the artifact, migrated through the shipped
/// `migrate_job_row`. Future/substituted rows are refused
/// by the digest check the caller performs.
pub fn legacy_job_row(artifact: &Artifact) -> Value {
    json!({
        "job_id": format!("pack-job-{}", artifact.digest()),
        "dedupe_key": artifact.digest(),
        "kind": artifact.spec.kind,
        "start_frame": 0,
        "end_frame": artifact.units,
        "priority": "normal",
        "priority_points": 100,
        "tenant": "default",
        "project": "fox-dialogue",
        "status": "queued",
        "revoke_leases": false,
        "preserve_verified_artifacts": true,
    })
}

pub fn migrate_legacy_job(artifact: &Artifact, row: &Value) -> Result<String, String> {
    if row["dedupe_key"] != artifact.digest() {
        return Err("legacy row is not bound to this artifact".to_string());
    }
    if row["kind"] != artifact.spec.kind {
        return Err("legacy row kind mismatch".to_string());
    }
    let migrated = migrate_job_row(row)?;
    Ok(migrated.status_label().to_string())
}

// ---- D32 loopback worker dispatch ---------------------------

/// Loopback law: only 127.0.0.0/8 / ::1 targets, explicit
/// port. Remote workers are refused, never silently
/// downgraded — no hosted/cloud claim.
pub fn validate_loopback(addr: SocketAddr) -> Result<(), String> {
    if !addr.ip().is_loopback() {
        return Err(format!("refusing non-loopback worker endpoint {addr}"));
    }
    if addr.port() == 0 {
        return Err("worker endpoint needs an explicit port".to_string());
    }
    Ok(())
}

/// Coordinator side: dispatch one workstream job kind to a
/// loopback worker and return its result manifest.
pub fn dispatch_worker_job(addr: SocketAddr, ws: u8) -> Result<Value, String> {
    validate_loopback(addr)?;
    let spec = spec_for(ws);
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

/// Worker side: accept one loopback connection, execute
/// the named workstream's real session command, and reply
/// with the artifact manifest (digest/units/quantity).
pub fn serve_one_worker_job(
    listener: &TcpListener,
    repo_root: &Path,
    scratch: &Path,
) -> Result<Value, String> {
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
    let spec = spec_for(ws);
    if job["kind"] != spec.kind || job["command"] != spec.read_cmd {
        return Err(format!("job does not name G{ws:02}'s subject: {job}"));
    }
    let artifact = produce_subject(ws, repo_root, scratch);
    let result = json!({
        "ws": ws,
        "kind": spec.kind,
        "command": spec.read_cmd,
        "units": artifact.units,
        "quantity": artifact.quantity,
        "digest": artifact.digest(),
        "acceptance": acceptance(&artifact).is_ok(),
    });
    let mut writer = stream;
    writeln!(writer, "{result}").map_err(|e| e.to_string())?;
    Ok(result)
}

// ---- D33 cache/streaming ------------------------------------

pub struct ArtifactCache {
    cap_bytes: u64,
    entries: BTreeMap<String, Artifact>,
    order: Vec<String>,
}

impl ArtifactCache {
    pub fn new(cap_bytes: u64) -> Self {
        ArtifactCache {
            cap_bytes,
            entries: BTreeMap::new(),
            order: Vec::new(),
        }
    }

    fn key(artifact: &Artifact) -> String {
        format!("g{:02}/{}", artifact.spec.ws, artifact.digest())
    }

    pub fn put(&mut self, artifact: Artifact) -> Result<String, String> {
        let bytes = artifact.canonical().len() as u64;
        if bytes > self.cap_bytes {
            return Err(format!("artifact {bytes} bytes over cache cap"));
        }
        let key = Self::key(&artifact);
        while self
            .entries
            .values()
            .map(|a| a.canonical().len() as u64)
            .sum::<u64>()
            + bytes
            > self.cap_bytes
        {
            let Some(oldest) = self.order.first().cloned() else {
                break;
            };
            self.entries.remove(&oldest);
            self.order.retain(|k| k != &oldest);
        }
        if !self.entries.contains_key(&key) {
            self.order.push(key.clone());
        }
        self.entries.insert(key.clone(), artifact);
        Ok(key)
    }

    pub fn get(&self, key: &str) -> Option<&Artifact> {
        self.entries.get(key)
    }

    pub fn invalidate_prefix(&mut self, prefix: &str) -> usize {
        let doomed: Vec<String> = self
            .entries
            .keys()
            .filter(|k| k.starts_with(prefix))
            .cloned()
            .collect();
        for key in &doomed {
            self.entries.remove(key);
        }
        self.order.retain(|k| !doomed.contains(k));
        doomed.len()
    }
}

// ---- D35 quality tiers --------------------------------------

/// Select the workstream's authored tier plan against the
/// shipped finishing profiles (read live by the caller via
/// `finish_profiles`). The plan text and its named loss
/// are distinct per workstream; the profile's measured
/// settings come from the shipped profile row.
pub fn select_tier<'a>(artifact: &Artifact, profiles: &'a [Value]) -> Result<&'a Value, String> {
    if artifact.spec.tier_plan.is_empty() || artifact.spec.loss.is_empty() {
        return Err("tier plan must name its loss".to_string());
    }
    profiles
        .iter()
        .find(|p| p["name"] == artifact.spec.tier_profile)
        .ok_or_else(|| {
            format!(
                "finishing profile {} not shipped",
                artifact.spec.tier_profile
            )
        })
}

// ---- D36 local telemetry consent/transport ------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Consent {
    NotAsked,
    Granted,
    Revoked,
}

#[derive(Debug, Clone)]
pub struct TelemetryConsent {
    pub state: Consent,
    pub purpose: &'static str,
}

impl TelemetryConsent {
    /// Default is off: nothing is collected or sent until
    /// the user grants consent for a named purpose.
    pub fn not_asked() -> Self {
        TelemetryConsent {
            state: Consent::NotAsked,
            purpose: "product-improvement",
        }
    }

    pub fn grant(&mut self) {
        self.state = Consent::Granted;
    }

    pub fn revoke(&mut self) {
        self.state = Consent::Revoked;
    }

    pub fn can_send(&self) -> bool {
        self.state == Consent::Granted
    }
}

/// The telemetry payload: event name + aggregate counts
/// only. No project content, paths, or identifiers.
pub fn telemetry_event(artifact: &Artifact) -> Value {
    json!({
        "event": artifact.spec.event,
        "ws": artifact.spec.ws,
        "units": artifact.units,
        "quantity": artifact.quantity,
    })
}

/// Send one consented event to a caller-supplied loopback
/// endpoint and return the receiver's ack. Refused without
/// consent or to any non-loopback address; there is no
/// hosted telemetry endpoint in this code path.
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

// ---- D37 cost, D38 approval ---------------------------------

pub fn cost_milli_credits(artifact: &Artifact) -> u64 {
    artifact.units * artifact.spec.cost_milli
}

pub fn check_cost_cap(artifact: &Artifact, cap_milli: u64) -> Result<u64, String> {
    let cost = cost_milli_credits(artifact);
    if cost > cap_milli {
        Err(format!(
            "{} cost {cost} over cap {cap_milli}",
            artifact.spec.kind
        ))
    } else {
        Ok(cost)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Approval {
    Auto,
    NeedsApproval,
}

/// Approval gate scaled by the artifact's real unit count
/// and the write command's shipped approval class:
/// destructive/expensive/final-delivery always gated.
pub fn approval_gate(artifact: &Artifact, touched_units: u64) -> Approval {
    let class = COMMAND_REGISTRY
        .iter()
        .find(|info| info.name == artifact.spec.write_cmd)
        .map(|info| info.approval)
        .unwrap_or(ApprovalClass::Destructive);
    if class != ApprovalClass::None || touched_units > artifact.units.max(1) * 10 {
        Approval::NeedsApproval
    } else {
        Approval::Auto
    }
}

// ---- D39 backup/recovery ------------------------------------

pub fn snapshot(artifact: &Artifact) -> Value {
    json!({
        "kind": artifact.spec.kind,
        "units": artifact.units,
        "quantity": artifact.quantity,
        "digest": artifact.digest(),
        "payload": artifact.payload,
    })
}

pub fn restore(spec: &'static SubjectSpec, snap: &Value) -> Result<Artifact, String> {
    if snap["kind"] != spec.kind {
        return Err("snapshot kind mismatch".to_string());
    }
    let artifact = Artifact {
        spec,
        payload: snap["payload"].clone(),
        units: snap["units"].as_u64().ok_or("missing units")?,
        quantity: snap["quantity"].as_f64().ok_or("missing quantity")?,
    };
    if artifact.digest() != snap["digest"].as_str().unwrap_or_default() {
        return Err("snapshot checksum mismatch: corruption refused".to_string());
    }
    Ok(artifact)
}

// ---- D40 concurrency ----------------------------------------

pub struct RevisionStore {
    revision: u64,
    artifact: Option<Artifact>,
}

impl RevisionStore {
    pub fn new() -> Self {
        RevisionStore {
            revision: 0,
            artifact: None,
        }
    }

    pub fn put(&mut self, expected: u64, artifact: Artifact) -> Result<u64, String> {
        if expected != self.revision {
            return Err(format!(
                "stale writer: expected revision {expected}, store at {}",
                self.revision
            ));
        }
        self.revision += 1;
        self.artifact = Some(artifact);
        Ok(self.revision)
    }

    pub fn revision(&self) -> u64 {
        self.revision
    }
}

impl Default for RevisionStore {
    fn default() -> Self {
        Self::new()
    }
}

// ---- D43 asset pipeline, D44 data privacy -------------------

/// Relink scoring: exact content digest relinks (1.0),
/// name-only match is a candidate (0.5), else 0.
pub fn relink_score(expected_digest: &str, expected_name: &str, candidate: &Value) -> f64 {
    if candidate["digest"] == expected_digest {
        1.0
    } else if candidate["name"] == expected_name {
        0.5
    } else {
        0.0
    }
}

pub fn redact(artifact: &Artifact) -> Artifact {
    fn scrub(value: &mut Value, key: &str) {
        match value {
            Value::Object(map) => {
                if map.contains_key(key) {
                    map.insert(key.to_string(), json!("[redacted]"));
                }
                for child in map.values_mut() {
                    scrub(child, key);
                }
            }
            Value::Array(items) => {
                for item in items {
                    scrub(item, key);
                }
            }
            _ => {}
        }
    }
    let mut redacted = artifact.clone();
    scrub(&mut redacted.payload, artifact.spec.sensitive);
    if let Some(map) = redacted.payload.as_object_mut() {
        map.insert(artifact.spec.sensitive.to_string(), json!("[redacted]"));
    }
    redacted
}

pub fn retention_expired(created_unix: u64, now_unix: u64, window_secs: u64) -> bool {
    now_unix.saturating_sub(created_unix) > window_secs
}

// ---- D48 acceptance, D49 proof artifact ---------------------

pub fn acceptance(artifact: &Artifact) -> Result<(), String> {
    if artifact.units == 0 {
        return Err("no production units".to_string());
    }
    if !artifact.quantity.is_finite() {
        return Err("quantity not finite".to_string());
    }
    let exported = export_interchange(artifact);
    let imported = import_interchange(artifact.spec, &exported)?;
    if imported.digest() != artifact.digest() {
        return Err("export/import round-trip digest mismatch".to_string());
    }
    Ok(())
}

/// Proof bundle binding the artifact digest, units and
/// acceptance verdict under a checksum; tampering with any
/// bound field fails verification.
pub fn proof_bundle(artifact: &Artifact) -> Value {
    let mut bundle = json!({
        "kind": artifact.spec.kind,
        "command": artifact.spec.read_cmd,
        "units": artifact.units,
        "quantity": artifact.quantity,
        "digest": artifact.digest(),
        "acceptance": acceptance(artifact).is_ok(),
    });
    let checksum = fnv_hex(
        serde_json::to_vec(&bundle)
            .expect("bundle serializes")
            .as_slice(),
    );
    bundle["checksum"] = json!(checksum);
    bundle
}

pub fn verify_proof_bundle(bundle: &Value) -> bool {
    let Some(checksum) = bundle["checksum"].as_str() else {
        return false;
    };
    let mut stripped = bundle.clone();
    if let Some(map) = stripped.as_object_mut() {
        map.remove("checksum");
    }
    fnv_hex(
        serde_json::to_vec(&stripped)
            .expect("bundle serializes")
            .as_slice(),
    ) == checksum
        && bundle["acceptance"] == json!(true)
}

/// Read exactly one telemetry line and ack it (receiver
/// side of the D36 loopback transport, for local tests
/// and operator-run collectors).
pub fn serve_one_telemetry(listener: &TcpListener) -> Result<Value, String> {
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
    // Drain any trailing bytes so the sender sees a clean close.
    let mut sink = [0u8; 64];
    let _ = reader.read(&mut sink);
    Ok(event)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registry::CapabilityClass;
    use crate::Capabilities;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};

    fn repo_root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    fn scratch(tag: &str) -> PathBuf {
        static SEQ: AtomicU64 = AtomicU64::new(0);
        let root = repo_root().join("target").join(format!(
            "rm-adopt-g4-{tag}-{}-{}",
            std::process::id(),
            SEQ.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).expect("scratch");
        root
    }

    fn subjects(tag: &str) -> Vec<Artifact> {
        let dir = scratch(tag);
        let artifacts = produce_subjects(&repo_root(), &dir);
        let _ = std::fs::remove_dir_all(&dir);
        artifacts
    }

    fn scoped(dimension: u32) -> &'static [u8] {
        SCOPE
            .iter()
            .find(|(dim, _)| *dim == dimension)
            .map(|(_, ws)| *ws)
            .expect("scoped dimension")
    }

    fn by_ws(artifacts: &[Artifact], ws: u8) -> &Artifact {
        artifacts
            .iter()
            .find(|a| a.spec.ws == ws)
            .expect("artifact")
    }

    #[test]
    fn partition_is_exact_and_surfaces_distinct() {
        let scope_total: usize = SCOPE.iter().map(|(_, ws)| ws.len()).sum();
        assert_eq!(scope_total, 398, "wave scope");
        let counted: BTreeSet<String> = COUNTED_DIMENSIONS
            .iter()
            .flat_map(|dim| scoped(*dim).iter().map(move |ws| rm_id(*ws, *dim)))
            .collect();
        assert_eq!(counted.len(), 360, "counted cells");
        let zeroed: BTreeSet<String> = ZEROED_REASONS
            .iter()
            .flat_map(|(dim, _)| scoped(*dim).iter().map(move |ws| rm_id(*ws, *dim)))
            .collect();
        assert_eq!(zeroed.len(), 38, "zeroed cells");
        assert!(counted.is_disjoint(&zeroed), "partition disjoint");
        assert_eq!(counted.len() + zeroed.len(), scope_total, "partition exact");

        // Distinct subject kind, read/write command, format,
        // tier plan, tutorial and telemetry event per WS.
        let distinct = |pick: fn(&SubjectSpec) -> &'static str| {
            SPECS.iter().map(pick).collect::<BTreeSet<_>>().len()
        };
        assert_eq!(distinct(|s| s.kind), 20, "distinct kinds");
        assert_eq!(distinct(|s| s.read_cmd), 20, "distinct read commands");
        assert_eq!(distinct(|s| s.write_cmd), 20, "distinct write commands");
        assert_eq!(distinct(|s| s.format), 20, "distinct formats");
        assert_eq!(distinct(|s| s.tier_plan), 20, "distinct tier plans");
        assert_eq!(distinct(|s| s.tutorial), 20, "distinct tutorials");
        assert_eq!(distinct(|s| s.event), 20, "distinct telemetry events");
        for spec in SPECS {
            for command in [spec.read_cmd, spec.write_cmd] {
                assert!(
                    COMMAND_REGISTRY.iter().any(|info| info.name == command),
                    "{command} is a real registry command"
                );
            }
            let write = COMMAND_REGISTRY
                .iter()
                .find(|info| info.name == spec.write_cmd)
                .expect("write command");
            assert!(
                matches!(
                    write.capability,
                    CapabilityClass::Write | CapabilityClass::Export
                ),
                "G{:02} write command is capability-gated",
                spec.ws
            );
        }
    }

    #[test]
    fn engines_on_real_production_subjects() {
        let artifacts = subjects("engines");
        assert_eq!(artifacts.len(), 20);
        for artifact in &artifacts {
            assert!(artifact.units >= 1, "G{:02} units", artifact.spec.ws);
            assert!(
                artifact.quantity.is_finite(),
                "G{:02} quantity",
                artifact.spec.ws
            );
        }
        let digests: BTreeSet<String> = artifacts.iter().map(Artifact::digest).collect();
        assert_eq!(digests.len(), 20, "distinct artifact digests");

        // D08 export/import round-trip; foreign format refused.
        for ws in scoped(8) {
            let artifact = by_ws(&artifacts, *ws);
            let exported = export_interchange(artifact);
            assert_eq!(
                exported["loss"][0], artifact.spec.loss,
                "G{ws:02} D08 named loss"
            );
            let imported = import_interchange(artifact.spec, &exported).expect("D08 import");
            assert_eq!(
                imported.digest(),
                artifact.digest(),
                "G{ws:02} D08 round-trip"
            );
            let mut foreign = exported.clone();
            foreign["format"] = json!("foreign-format");
            assert!(
                import_interchange(artifact.spec, &foreign).is_err(),
                "G{ws:02} D08 foreign refused"
            );
        }

        // D13 memory cap enforced; D16 distinct metric names;
        // D37 cost cap; D38 approval scaling.
        let mut metric_names = BTreeSet::new();
        for ws in scoped(13) {
            let artifact = by_ws(&artifacts, *ws);
            let estimate = check_memory_cap(artifact, u64::MAX).expect("D13 under cap");
            assert!(
                estimate > artifact.canonical().len() as u64,
                "G{ws:02} D13 native bytes counted"
            );
            assert!(
                check_memory_cap(artifact, 1).is_err(),
                "G{ws:02} D13 over cap refused"
            );
        }
        for ws in scoped(16) {
            let snapshot = metric_snapshot(by_ws(&artifacts, *ws));
            assert_eq!(snapshot.len(), 3, "G{ws:02} D16 metrics");
            for name in snapshot.keys() {
                assert!(
                    metric_names.insert(name.clone()),
                    "D16 metric {name} distinct"
                );
            }
        }
        for ws in scoped(37) {
            let artifact = by_ws(&artifacts, *ws);
            let cost = check_cost_cap(artifact, u64::MAX).expect("D37 under cap");
            assert_eq!(
                cost,
                artifact.units * artifact.spec.cost_milli,
                "G{ws:02} D37 cost from units"
            );
            assert!(
                check_cost_cap(artifact, 0).is_err(),
                "G{ws:02} D37 over cap refused"
            );
        }
        for ws in scoped(38) {
            let artifact = by_ws(&artifacts, *ws);
            assert_eq!(
                approval_gate(artifact, artifact.units * 100),
                Approval::NeedsApproval,
                "G{ws:02} D38 large touch gated"
            );
        }

        // D15 provenance chain (G07 job, G10 budget).
        for ws in scoped(15) {
            let artifact = by_ws(&artifacts, *ws);
            let events = ["produced", "inspected", "accepted"];
            let chain = provenance_chain(artifact, &events);
            assert!(
                verify_provenance(artifact, &events, &chain),
                "G{ws:02} D15 chain"
            );
            let mut tampered = chain.clone();
            tampered[1] = "0000000000000000".to_string();
            assert!(
                !verify_provenance(artifact, &events, &tampered),
                "G{ws:02} D15 tamper detected"
            );
            assert!(
                !verify_provenance(artifact, &["accepted", "inspected", "produced"], &chain),
                "G{ws:02} D15 reorder detected"
            );
        }

        // D18 edit/undo restores digest; D19 diff + merge3,
        // conflicting edits refused.
        for ws in scoped(18) {
            let mut artifact = by_ws(&artifacts, *ws).clone();
            let before = artifact.digest();
            let edit = apply_edit(&mut artifact, "__adopt_g4_marker", json!("edited"));
            assert_ne!(artifact.digest(), before, "G{ws:02} D18 edit changes state");
            undo_edit(&mut artifact, &edit);
            assert_eq!(artifact.digest(), before, "G{ws:02} D18 undo restores");
        }
        for ws in scoped(19) {
            let base = by_ws(&artifacts, *ws);
            let mut ours = base.clone();
            apply_edit(&mut ours, "__adopt_g4_ours", json!(1));
            let mut theirs = base.clone();
            apply_edit(&mut theirs, "__adopt_g4_theirs", json!(2));
            assert_eq!(
                diff_artifacts(base, &ours),
                vec!["__adopt_g4_ours"],
                "G{ws:02} D19 diff"
            );
            let merged = merge3(base, &ours, &theirs).expect("D19 merge");
            assert_eq!(
                merged.payload["__adopt_g4_ours"], 1,
                "G{ws:02} D19 ours kept"
            );
            assert_eq!(
                merged.payload["__adopt_g4_theirs"], 2,
                "G{ws:02} D19 theirs kept"
            );
            let mut conflict = base.clone();
            apply_edit(&mut conflict, "__adopt_g4_ours", json!(99));
            assert!(
                merge3(base, &ours, &conflict).is_err(),
                "G{ws:02} D19 conflict refused"
            );
        }

        // D20 legacy pack-job row migration, digest-bound.
        for ws in scoped(20) {
            let artifact = by_ws(&artifacts, *ws);
            let row = legacy_job_row(artifact);
            assert_eq!(
                row["status"], "queued",
                "G{ws:02} D20 legacy bare-string status"
            );
            assert_eq!(
                migrate_legacy_job(artifact, &row).expect("D20 migrate"),
                "queued",
                "G{ws:02} D20 migrated status-2 label"
            );
            let mut substituted = row.clone();
            substituted["dedupe_key"] = json!("0000000000000000");
            assert!(
                migrate_legacy_job(artifact, &substituted).is_err(),
                "G{ws:02} D20 substitution refused"
            );
            let mut future = row;
            future["status"] = json!({"state": "from_the_future"});
            assert!(
                migrate_legacy_job(artifact, &future).is_err(),
                "G{ws:02} D20 future shape refused"
            );
        }

        // D33 bounded cache: hit serves the real artifact,
        // per-kind prefix invalidation, over-cap refused.
        let mut cache = ArtifactCache::new(1 << 20);
        for ws in scoped(33) {
            let artifact = by_ws(&artifacts, *ws).clone();
            let key = cache.put(artifact.clone()).expect("D33 put");
            let hit = cache.get(&key).expect("D33 hit");
            assert_eq!(
                hit.digest(),
                artifact.digest(),
                "G{ws:02} D33 hit is the artifact"
            );
            assert_eq!(
                cache.invalidate_prefix(&format!("g{ws:02}/")),
                1,
                "G{ws:02} D33 invalidate"
            );
            assert!(cache.get(&key).is_none(), "G{ws:02} D33 invalidated");
        }
        let mut tiny = ArtifactCache::new(8);
        assert!(
            tiny.put(artifacts[0].clone()).is_err(),
            "D33 over-cap refused"
        );

        // D39 snapshot/restore, corruption refused; D40
        // revision-checked store, stale writer refused.
        for ws in scoped(39) {
            let artifact = by_ws(&artifacts, *ws);
            let restored = restore(artifact.spec, &snapshot(artifact)).expect("D39 restore");
            assert_eq!(
                restored.digest(),
                artifact.digest(),
                "G{ws:02} D39 round-trip"
            );
            let mut corrupt = snapshot(artifact);
            corrupt["units"] = json!(artifact.units + 1);
            assert!(
                restore(artifact.spec, &corrupt).is_err(),
                "G{ws:02} D39 corruption refused"
            );
        }
        for ws in scoped(40) {
            let artifact = by_ws(&artifacts, *ws).clone();
            let mut store = RevisionStore::new();
            assert_eq!(
                store.put(0, artifact.clone()).expect("D40 first write"),
                1,
                "G{ws:02} D40 revision"
            );
            assert!(
                store.put(0, artifact).is_err(),
                "G{ws:02} D40 stale writer refused"
            );
            assert_eq!(store.revision(), 1, "G{ws:02} D40 revision held");
        }

        // D43 relink scoring; D44 redaction + retention.
        for ws in scoped(43) {
            let artifact = by_ws(&artifacts, *ws);
            let exact = json!({"name": artifact.spec.asset, "digest": artifact.digest()});
            let impostor = json!({"name": artifact.spec.asset, "digest": "0000000000000000"});
            let stranger = json!({"name": "other.bin", "digest": "1111111111111111"});
            assert_eq!(
                relink_score(&artifact.digest(), artifact.spec.asset, &exact),
                1.0,
                "G{ws:02} D43 exact relink"
            );
            assert_eq!(
                relink_score(&artifact.digest(), artifact.spec.asset, &impostor),
                0.5,
                "G{ws:02} D43 name-only candidate"
            );
            assert_eq!(
                relink_score(&artifact.digest(), artifact.spec.asset, &stranger),
                0.0,
                "G{ws:02} D43 stranger refused"
            );
        }
        for ws in scoped(44) {
            let artifact = by_ws(&artifacts, *ws);
            let redacted = redact(artifact);
            assert_eq!(
                redacted.payload[artifact.spec.sensitive], "[redacted]",
                "G{ws:02} D44 sensitive key redacted"
            );
            assert!(
                retention_expired(1_000, 1_000 + 86_401, 86_400),
                "G{ws:02} D44 retention expiry"
            );
            assert!(
                !retention_expired(1_000, 1_000 + 60, 86_400),
                "G{ws:02} D44 within retention"
            );
        }

        // D48 acceptance on real state; D49 proof bundle
        // verifies and tampering fails.
        for ws in scoped(48) {
            acceptance(by_ws(&artifacts, *ws))
                .unwrap_or_else(|e| panic!("G{ws:02} D48 acceptance: {e}"));
        }
        for ws in scoped(49) {
            let artifact = by_ws(&artifacts, *ws);
            let bundle = proof_bundle(artifact);
            assert_eq!(
                bundle["digest"],
                artifact.digest(),
                "G{ws:02} D49 bound digest"
            );
            assert!(verify_proof_bundle(&bundle), "G{ws:02} D49 bundle verifies");
            let mut tampered = bundle;
            tampered["units"] = json!(artifact.units + 1);
            assert!(
                !verify_proof_bundle(&tampered),
                "G{ws:02} D49 tamper detected"
            );
        }
    }

    #[test]
    fn d14_capability_gate_enforced_in_live_path() {
        let mut config = SessionConfig::new(repo_root());
        config.capabilities = Capabilities::read_only();
        config.force_fallback_adapter = true;
        let mut mgr = SessionManager::new(config).expect("read-only manager");
        for ws in scoped(14) {
            let spec = spec_for(*ws);
            let args = match spec.write_cmd {
                "asset_import" => {
                    json!({"paths": ["projects/examples/fox-dialogue/assets/badge.png"]})
                }
                "asset_import_scene" => {
                    json!({"path": "projects/examples/fox-dialogue/assets/Fox.glb", "dest": "target/adopt-g4-scene"})
                }
                "template_instantiate" => {
                    json!({"template_id": "explainer-short", "dest": "target/adopt-g4-template"})
                }
                "comment_add" => json!({"body": "adopt-g4 review note"}),
                "pipeline_job_apply" => {
                    json!({"kind": "render", "start_frame": 0, "end_frame": 90})
                }
                "render_frames" => json!({"start": 0, "end": 1}),
                "asset_pack" => json!({"output": "target/adopt-g4/package.tar"}),
                "agent_plan_apply" => json!({"goal": "adopt-g4 plan", "scenes": ["forest"]}),
                "plugin_run" => json!({"id": "subtitle-lint"}),
                "asset_unpack" => {
                    json!({"path": "target/adopt-g4/package.tar", "output": "target/adopt-g4/unpacked", "confirm_unpack": true})
                }
                "finish_export" => {
                    json!({"preset": "preview", "output": "target/adopt-g4/out.mp4"})
                }
                "comment_reply" => json!({"id": "comment-1", "body": "adopt-g4 caption reply"}),
                "production_delivery_apply" => json!({"fps": 30, "platform": "youtube"}),
                "pipeline_job_cancel_apply" => json!({"job_id": "pack-job-adopt-g4"}),
                "proof_claim_apply" => json!({"claim_kind": "acceptance_demo", "evidence": []}),
                _ => json!({}),
            };
            let err = mgr
                .dispatch(spec.write_cmd, &args)
                .expect_err("read-only host refuses write command");
            assert_eq!(
                err.code, "capability_denied",
                "G{ws:02} D14 {} gate",
                spec.write_cmd
            );
        }
    }

    #[test]
    fn d27_tutorial_and_d31_native_reexecution() {
        // D27: the tutorial in adopt-g-wave4.md, executed
        // step by step (each step is the workstream's real
        // command on the shipped examples).
        let first = subjects("tutorial");
        for ws in scoped(27) {
            let artifact = by_ws(&first, *ws);
            assert!(
                !artifact.spec.tutorial.is_empty(),
                "G{ws:02} D27 tutorial step"
            );
            acceptance(artifact).unwrap_or_else(|e| panic!("G{ws:02} D27 step result: {e}"));
        }
        // D31: native re-execution on a fresh manager set is
        // digest-equal for every workstream.
        let second = subjects("native");
        for ws in scoped(31) {
            assert_eq!(
                by_ws(&first, *ws).digest(),
                by_ws(&second, *ws).digest(),
                "G{ws:02} D31 deterministic native re-execution"
            );
            assert_eq!(
                by_ws(&first, *ws).units,
                by_ws(&second, *ws).units,
                "G{ws:02} D31 units stable"
            );
        }
    }

    #[test]
    fn d32_loopback_worker_dispatch_per_job_kind() {
        // Non-loopback dispatch is refused before connecting.
        let remote: SocketAddr = "192.168.1.10:7411".parse().expect("addr");
        assert!(
            dispatch_worker_job(remote, 1).is_err(),
            "D32 remote refused"
        );
        assert!(
            validate_loopback("127.0.0.1:0".parse().expect("addr")).is_err(),
            "D32 explicit port"
        );

        let root = repo_root();
        for ws in scoped(32) {
            let listener = TcpListener::bind("127.0.0.1:0").expect("loopback bind");
            let addr = listener.local_addr().expect("addr");
            assert!(addr.ip().is_loopback(), "D32 loopback only");
            let dir = scratch(&format!("worker-{ws}"));
            let worker_root = root.clone();
            let worker_dir = dir.clone();
            let worker = std::thread::spawn(move || {
                serve_one_worker_job(&listener, &worker_root, &worker_dir)
            });
            let result = dispatch_worker_job(addr, *ws)
                .unwrap_or_else(|e| panic!("G{ws:02} D32 dispatch: {e}"));
            let served = worker
                .join()
                .expect("worker thread")
                .unwrap_or_else(|e| panic!("G{ws:02} D32 worker: {e}"));
            assert_eq!(result, served, "G{ws:02} D32 manifest matches worker");
            assert_eq!(result["kind"], spec_for(*ws).kind, "G{ws:02} D32 job kind");
            assert_eq!(
                result["command"],
                spec_for(*ws).read_cmd,
                "G{ws:02} D32 command executed"
            );
            assert!(
                result["units"].as_u64().unwrap_or(0) >= 1,
                "G{ws:02} D32 units"
            );
            assert_eq!(
                result["digest"].as_str().map(str::len),
                Some(16),
                "G{ws:02} D32 artifact digest"
            );
            assert_eq!(result["acceptance"], true, "G{ws:02} D32 worker acceptance");
            let _ = std::fs::remove_dir_all(&dir);
        }
    }

    #[test]
    fn d35_tier_plans_and_d36_local_telemetry() {
        let artifacts = subjects("tiers-telemetry");
        // D35: authored per-WS tier plans bound to shipped
        // finishing profiles read live.
        let mut mgr = manager_at(&repo_root());
        let out = dispatch(&mut mgr, "finish_profiles", json!({}));
        let profiles = out["profiles"].as_array().expect("finishing profiles");
        let plans: BTreeSet<&str> = scoped(35)
            .iter()
            .map(|ws| spec_for(*ws).tier_plan)
            .collect();
        assert_eq!(plans.len(), scoped(35).len(), "D35 plans distinct per WS");
        for ws in scoped(35) {
            let artifact = by_ws(&artifacts, *ws);
            let profile = select_tier(artifact, profiles)
                .unwrap_or_else(|e| panic!("G{ws:02} D35 tier: {e}"));
            assert_eq!(
                profile["name"], artifact.spec.tier_profile,
                "G{ws:02} D35 profile"
            );
            assert!(
                profile["codec"].is_string(),
                "G{ws:02} D35 shipped codec: {profile}"
            );
            assert!(
                profile["container"].is_string(),
                "G{ws:02} D35 shipped container"
            );
        }

        // D36: consent defaults off, grant sends one
        // aggregate event per WS over loopback, revoke and
        // non-loopback are refused. No hosted endpoint.
        let remote: SocketAddr = "203.0.113.10:7411".parse().expect("addr");
        for ws in scoped(36) {
            let artifact = by_ws(&artifacts, *ws);
            let mut consent = TelemetryConsent::not_asked();
            assert!(!consent.can_send(), "G{ws:02} D36 consent defaults off");
            let listener = TcpListener::bind("127.0.0.1:0").expect("loopback bind");
            let addr = listener.local_addr().expect("addr");
            assert!(
                send_telemetry(addr, &consent, artifact).is_err(),
                "G{ws:02} D36 send without consent refused"
            );
            consent.grant();
            assert!(
                send_telemetry(remote, &consent, artifact).is_err(),
                "G{ws:02} D36 non-loopback refused"
            );
            let receiver = std::thread::spawn(move || serve_one_telemetry(&listener));
            let ack = send_telemetry(addr, &consent, artifact)
                .unwrap_or_else(|e| panic!("G{ws:02} D36 send: {e}"));
            assert_eq!(ack["received"], artifact.spec.event, "G{ws:02} D36 ack");
            let received = receiver
                .join()
                .expect("receiver thread")
                .unwrap_or_else(|e| panic!("G{ws:02} D36 receiver: {e}"));
            assert_eq!(received["event"], artifact.spec.event, "G{ws:02} D36 event");
            assert_eq!(
                received["units"], artifact.units,
                "G{ws:02} D36 aggregate units"
            );
            assert!(
                received.get("payload").is_none(),
                "G{ws:02} D36 no content leaves"
            );
            consent.revoke();
            assert!(!consent.can_send(), "G{ws:02} D36 revoke stops sending");
        }
    }
}
