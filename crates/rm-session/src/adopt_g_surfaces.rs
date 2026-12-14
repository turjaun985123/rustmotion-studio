//! Adoption Wave 2, Domain G (Production/Cloud
//! RM-8001..9000): the 136 invented-surface cells zeroed in
//! `docs/mega/fix-g-audit.md` (D04 x19, D05 x20, D06 x20,
//! D07 x19, D28 x19, D29 x19, D41 x20; G19's D04/D07/D29
//! and G17's D28 were prior-counted and are not in the
//! 136), adopted only where a real shipped surface executes
//! on a subject genuinely tied to the workstream. Counting:
//! `docs/mega/adopt-g-wave2.md`. Nothing counts until the
//! coordinator wires the modules and CI is green.
//!
//! This file owns D04 (real registry commands through
//! [`crate::SessionManager::dispatch`]), D05 (real RMScript
//! builtins through the `script_run` host), D28 (shipped
//! templates/delivery profiles/production templates loaded
//! through dispatch) and D41 (the one shipped runnable
//! plugin, `plugins/subtitle-lint`, executed through the
//! subprocess plugin runtime). [`SURFACE_CASES`] is shared
//! with the D07 file in `rm-mcp` so the same per-workstream
//! subject executes through the MCP transport. D06 lives in
//! `editor/src/adoptGWave2.test.tsx`, D29 in
//! `crates/rm-cli/src/adopt_g_surfaces.rs`.
//!
//! Honest limits, stated once here and in the audit doc:
//! pack inspect/apply commands validate and plan; they do
//! not enqueue to a hosted queue, provision tenants, or
//! spend money. G07/G13 execute a real session preview job
//! on its worker thread and observe it (`job_status` /
//! `job_events`); there is no fleet registry or metrics
//! exporter behind them. G10's budget is a plan cost-unit
//! budget, G11's tenant is a validated isolation field on a
//! job submission, not hosted multi-tenancy.

use serde_json::{json, Value};

/// One adopted cell: workstream, RM id, real surface name.
pub struct AdoptRow {
    pub ws: u8,
    #[allow(dead_code)]
    pub workstream: &'static str,
    pub rm: &'static str,
    pub surface: &'static str,
}

const fn row(
    ws: u8,
    workstream: &'static str,
    rm: &'static str,
    surface: &'static str,
) -> AdoptRow {
    AdoptRow {
        ws,
        workstream,
        rm,
        surface,
    }
}

/// D04 command/session API (19; G19 prior-counted). Distinct
/// real registry command per workstream, executed in
/// [`SURFACE_CASES`] below.
pub const D04_ROWS: &[AdoptRow] = &[
    row(1, "Asset ingestion", "RM-8004", "asset_import_plan"),
    row(2, "DCC interchange", "RM-8054", "asset_matrix"),
    row(3, "Project format", "RM-8104", "project_validate"),
    row(4, "Versioning, diff, merge", "RM-8154", "project_diff"),
    row(5, "Review and approval", "RM-8204", "review_report"),
    row(6, "Job queue", "RM-8254", "pipeline_queue_inspect"),
    row(7, "Worker fleet", "RM-8304", "job_status"),
    row(
        8,
        "Distributed render",
        "RM-8354",
        "production_schedule_inspect",
    ),
    row(9, "Artifact storage", "RM-8404", "asset_pack"),
    row(10, "Cost and budget", "RM-8454", "agent_plan_inspect"),
    row(11, "Multi-tenant", "RM-8504", "pipeline_job_inspect"),
    row(
        12,
        "Secrets and sandbox",
        "RM-8554",
        "security_redact_inspect",
    ),
    row(13, "Observability and SRE", "RM-8604", "job_events"),
    row(14, "Backup and recovery", "RM-8654", "asset_unpack"),
    row(15, "Encoding and finishing", "RM-8704", "finish_preflight"),
    row(16, "Audio and subtitles", "RM-8754", "finish_caption_qa"),
    row(
        17,
        "Delivery and publishing",
        "RM-8804",
        "production_delivery_inspect",
    ),
    row(18, "Compliance and licensing", "RM-8854", "asset_credits"),
    row(
        20,
        "Production acceptance",
        "RM-8954",
        "proof_claim_inspect",
    ),
];

/// D05 RMScript API (13 counted; 7 zero in [`ZEROED`]).
/// Distinct shipped builtin per workstream, executed
/// through the session `script_run` host.
pub const D05_ROWS: &[AdoptRow] = &[
    row(1, "Asset ingestion", "RM-8005", "asset_kind_for"),
    row(2, "DCC interchange", "RM-8055", "asset_matrix"),
    row(3, "Project format", "RM-8105", "validate"),
    row(4, "Versioning, diff, merge", "RM-8155", "compare_golden"),
    row(9, "Artifact storage", "RM-8405", "asset_report"),
    row(12, "Secrets and sandbox", "RM-8555", "capability_check"),
    row(13, "Observability and SRE", "RM-8605", "log"),
    row(15, "Encoding and finishing", "RM-8705", "delivery_presets"),
    row(16, "Audio and subtitles", "RM-8755", "caption_cps"),
    row(17, "Delivery and publishing", "RM-8805", "loudness_targets"),
    row(18, "Compliance and licensing", "RM-8855", "asset_preflight"),
    row(19, "Pipeline automation", "RM-8905", "state_machine_tick"),
    row(20, "Production acceptance", "RM-8955", "assert_approx"),
];

/// D28 template/preset (12 counted; 7 zero in [`ZEROED`];
/// G17 prior-counted). Distinct shipped template, delivery
/// profile, or production template per workstream, loaded
/// through dispatch (`templates_list` / `template_validate`
/// / `template_instantiate` / `finish_profiles`).
pub const D28_ROWS: &[AdoptRow] = &[
    row(1, "Asset ingestion", "RM-8028", "template product-scene"),
    row(3, "Project format", "RM-8128", "template dialogue-scene"),
    row(
        5,
        "Review and approval",
        "RM-8228",
        "delivery profile review",
    ),
    row(
        7,
        "Worker fleet",
        "RM-8328",
        "delivery profile low-resource",
    ),
    row(
        8,
        "Distributed render",
        "RM-8378",
        "production template social-explainer",
    ),
    row(
        9,
        "Artifact storage",
        "RM-8428",
        "delivery profile archival",
    ),
    row(10, "Cost and budget", "RM-8478", "delivery profile preview"),
    row(
        15,
        "Encoding and finishing",
        "RM-8728",
        "delivery profile final",
    ),
    row(
        16,
        "Audio and subtitles",
        "RM-8778",
        "production template character-dialogue",
    ),
    row(
        18,
        "Compliance and licensing",
        "RM-8878",
        "template bangla-lesson (MIT)",
    ),
    row(
        19,
        "Pipeline automation",
        "RM-8928",
        "production template product-demo",
    ),
    row(
        20,
        "Production acceptance",
        "RM-8978",
        "template explainer-short",
    ),
];

/// D41 plugin boundary (4 counted; 16 zero in [`ZEROED`]).
/// The only shipped runnable plugin is `subtitle-lint`; it
/// genuinely hooks subtitle QA (G16), review writes (G05),
/// the capability sandbox (G12), and the acceptance verdict
/// (G20). No other G workstream gets a hook from it.
pub const D41_ROWS: &[AdoptRow] = &[
    row(
        5,
        "Review and approval",
        "RM-8241",
        "subtitle-lint comment_add denied",
    ),
    row(
        12,
        "Secrets and sandbox",
        "RM-8591",
        "subtitle-lint read-only host refusal",
    ),
    row(
        16,
        "Audio and subtitles",
        "RM-8791",
        "subtitle-lint cues_checked",
    ),
    row(
        20,
        "Production acceptance",
        "RM-8991",
        "subtitle-lint ok verdict flips",
    ),
];

/// Cells in this file's scope that stay zero, with reasons.
/// D06/D07/D29 zeroed cells are listed in their own files.
pub const ZEROED: &[(&str, &str)] = &[
    ("RM-8205", "D05 G05 review: no shipped RMScript builtin reads or writes review comments/approvals"),
    ("RM-8255", "D05 G06 job queue: no shipped builtin submits or inspects queue jobs (at/over are timeline helpers, not a job queue)"),
    ("RM-8305", "D05 G07 worker fleet: no shipped builtin addresses workers"),
    ("RM-8355", "D05 G08 distributed render: chunk_list is generic stdlib list chunking, not a distributed-render builtin; forcing it would be template evidence"),
    ("RM-8455", "D05 G10 cost: no shipped builtin estimates or caps cost (sum_list is generic arithmetic)"),
    ("RM-8505", "D05 G11 multi-tenant: no shipped builtin addresses tenants"),
    ("RM-8655", "D05 G14 backup: no shipped builtin packs, snapshots, or restores (to_json/parse_json are generic serialization)"),
    ("RM-8078", "D28 G02 DCC: no shipped DCC preset/template content (the interchange matrix is a fidelity table, not a preset)"),
    ("RM-8178", "D28 G04 versioning: no shipped branch/merge preset content"),
    ("RM-8278", "D28 G06 job queue: no shipped queue/priority preset content"),
    ("RM-8528", "D28 G11 multi-tenant: no shipped tenant preset content"),
    ("RM-8578", "D28 G12 secrets: no shipped sandbox/secret preset content"),
    ("RM-8628", "D28 G13 observability: no shipped dashboard/alert preset content"),
    ("RM-8678", "D28 G14 backup: no shipped backup/restore preset content (archival profile is counted for G09 artifact storage, not reused)"),
    ("RM-8041", "D41 G01: subtitle-lint has no asset-ingestion hook; examples/plugins/asset-importer is a manifest with no runnable module"),
    ("RM-8091", "D41 G02: no runnable DCC plugin ships"),
    ("RM-8141", "D41 G03: no runnable project-format plugin ships (template-pack example is manifest-only)"),
    ("RM-8191", "D41 G04: subtitle-lint has no versioning/merge hook"),
    ("RM-8291", "D41 G06: subtitle-lint has no queue hook"),
    ("RM-8341", "D41 G07: subtitle-lint has no worker hook"),
    ("RM-8391", "D41 G08: render-pass example is a manifest with no runnable WASM module; no render hook executes"),
    ("RM-8441", "D41 G09: subtitle-lint has no artifact-storage hook"),
    ("RM-8491", "D41 G10: subtitle-lint has no cost hook"),
    ("RM-8541", "D41 G11: subtitle-lint has no tenant hook"),
    ("RM-8641", "D41 G13: subtitle-lint has no observability hook (audit emission is host bookkeeping, not a plugin hook point)"),
    ("RM-8691", "D41 G14: subtitle-lint has no backup hook"),
    ("RM-8741", "D41 G15: subtitle-lint has no encoding hook"),
    ("RM-8841", "D41 G17: subtitle-lint has no delivery/publishing hook"),
    ("RM-8891", "D41 G18: subtitle-lint has no compliance/licensing hook"),
    ("RM-8941", "D41 G19: subtitle-lint has no pipeline-automation hook (agent-tool example is manifest-only)"),
];

const FOX: &str = "projects/examples/fox-dialogue";
const CUBE: &str = "projects/examples/spinning-cube";

/// One D04/D07 adoption case: a distinct registry command
/// executed on a shipped example project (or authored pack
/// subject where the command is a pack inspect).
pub struct SurfaceCase {
    pub ws: u8,
    pub command: &'static str,
    /// Example project to open first, relative to repo root.
    pub project: Option<&'static str>,
    pub args: fn() -> Value,
    pub check: fn(&Value),
    /// G07/G13: start a real preview job first, then observe
    /// it with `command` (`job_status` needs the job id,
    /// substituted by the harness).
    pub job_flow: bool,
}

const fn case(
    ws: u8,
    command: &'static str,
    project: Option<&'static str>,
    args: fn() -> Value,
    check: fn(&Value),
) -> SurfaceCase {
    SurfaceCase {
        ws,
        command,
        project,
        args,
        check,
        job_flow: false,
    }
}

pub const SURFACE_CASES: &[SurfaceCase] = &[
    case(
        1,
        "asset_import_plan",
        Some(FOX),
        || json!({"paths": ["projects/examples/fox-dialogue/assets/badge.png"]}),
        |out| {
            let entries = out["entries"].as_array().expect("G01 plan entries");
            assert_eq!(entries.len(), 1, "G01 one staged file: {out}");
            assert_eq!(entries[0]["name"], "badge.png", "G01 staged name");
            assert_eq!(entries[0]["kind"], "image", "G01 staged kind");
            assert_eq!(
                entries[0]["sha256"].as_str().map(str::len),
                Some(64),
                "G01 content hash staged"
            );
            assert!(
                ["import", "dedupe", "conflict"]
                    .contains(&entries[0]["action"].as_str().unwrap_or_default()),
                "G01 staged action: {out}"
            );
        },
    ),
    case(
        2,
        "asset_matrix",
        None,
        || json!({}),
        |out| {
            let rows = out["rows"].as_array().expect("G02 matrix rows");
            let glb = rows
                .iter()
                .find(|r| r["format"] == "glb/gltf")
                .expect("G02 glb row");
            assert_eq!(glb["support"], "full", "G02 glTF full support");
            let fbx = rows
                .iter()
                .find(|r| r["format"] == "fbx")
                .expect("G02 fbx row");
            assert_eq!(
                fbx["support"], "typed_unsupported",
                "G02 FBX honestly unsupported, never faked"
            );
        },
    ),
    case(
        3,
        "project_validate",
        Some(FOX),
        || json!({}),
        |out| {
            assert_eq!(out["valid"], true, "G03 fox project format valid: {out}");
            assert_eq!(out["errors"], json!([]), "G03 no format errors");
        },
    ),
    case(
        4,
        "project_diff",
        None,
        || json!({"path_a": FOX, "path_b": CUBE}),
        |out| {
            assert_eq!(out["empty"], false, "G04 diff is non-empty");
            assert_eq!(out["before_name"], "fox-dialogue", "G04 before project");
            let totals = &out["totals"];
            let changed = totals["added"].as_u64().unwrap_or(0)
                + totals["removed"].as_u64().unwrap_or(0)
                + totals["changed"].as_u64().unwrap_or(0);
            assert!(changed > 0, "G04 entity changes counted: {out}");
            assert!(
                out["text"].as_str().unwrap_or_default().len() > 10,
                "G04 human diff text"
            );
        },
    ),
    case(
        5,
        "review_report",
        Some(FOX),
        || json!({}),
        |out| {
            assert!(
                out["markdown"]
                    .as_str()
                    .unwrap_or_default()
                    .contains("fox-dialogue"),
                "G05 review report names the project: {out}"
            );
            assert!(out["open"].is_number(), "G05 open count");
            assert!(out["approvals"].is_array(), "G05 approvals listed");
        },
    ),
    case(
        6,
        "pipeline_queue_inspect",
        None,
        || json!({"priority": "low", "wait_minutes": 30}),
        |out| {
            assert_eq!(out["command"], "pipeline_queue_inspect", "G06 envelope");
            // Aging: 2 pts/min x 30 min on a low (0) base.
            assert_eq!(out["report"]["aging_points"], 60, "G06 queue aging");
            assert_eq!(
                out["report"]["effective_points"], 60,
                "G06 effective priority"
            );
            assert_eq!(
                out["report"]["visibility_timeout_secs"], 300,
                "G06 visibility timeout"
            );
        },
    ),
    SurfaceCase {
        ws: 7,
        command: "job_status",
        project: Some(CUBE),
        args: || json!({"job_id": "substituted-by-harness"}),
        check: |out| {
            assert_eq!(out["kind"], "preview", "G07 worker job kind: {out}");
            assert_eq!(out["total_frames"], 1, "G07 job frame total");
            assert!(
                ["running", "completed", "failed", "cancelled"]
                    .contains(&out["status"].as_str().unwrap_or_default()),
                "G07 job status is a real lifecycle state: {out}"
            );
        },
        job_flow: true,
    },
    case(
        8,
        "production_schedule_inspect",
        None,
        || json!({"total_frames": 300, "workers": 2, "failure_code": "worker_lost"}),
        |out| {
            let chunks = out["report"]["chunks"].as_array().expect("G08 chunks");
            let covered: u64 = chunks
                .iter()
                .map(|c| c["frame_count"].as_u64().unwrap_or(0))
                .sum();
            assert_eq!(covered, 300, "G08 chunks tile the frame range");
            assert!(chunks.len() > 1, "G08 work is actually split");
            assert!(
                out["report"]["failure_retryable"].is_boolean(),
                "G08 retry classification present"
            );
        },
    ),
    case(
        9,
        "asset_pack",
        Some(CUBE),
        // Harness rewrites output into its temp dir.
        || json!({"output": "target/adopt-g-wave2/package.tar"}),
        |out| {
            assert!(
                out["bytes"].as_u64().unwrap_or(0) > 512,
                "G09 archive bytes"
            );
            assert_eq!(
                out["manifest"]["format"], "rustmotion-package/1",
                "G09 package manifest format"
            );
            let files = out["manifest"]["files"]
                .as_array()
                .expect("G09 manifest files");
            assert!(
                files.iter().any(|f| f["path"] == "project.ron"),
                "G09 project file in artifact: {out}"
            );
            assert!(
                files
                    .iter()
                    .all(|f| f["sha256"].as_str().map(str::len) == Some(64)),
                "G09 every artifact file hashed"
            );
        },
    ),
    case(
        10,
        "agent_plan_inspect",
        None,
        || {
            json!({
                "goal": "60 second fox dialogue short",
                "scenes": ["forest", "river"],
                "with_audio": true,
                "budget_cost_units": 100000,
            })
        },
        |out| {
            assert!(
                out["report"]["task_count"].as_u64().unwrap_or(0) > 0,
                "G10 plan tasks"
            );
            let budget = &out["report"]["budget"];
            assert!(
                budget["total_cost_units"].is_number(),
                "G10 cost estimate: {out}"
            );
            assert_eq!(budget["within_budget"], true, "G10 budget fit verdict");
            assert_eq!(budget["budget_cost_units"], 100000, "G10 budget echoed");
        },
    ),
    case(
        11,
        "pipeline_job_inspect",
        None,
        || {
            json!({
                "kind": "render", "start_frame": 0, "end_frame": 90,
                "priority": "high", "tenant": "studio-a",
                "project": "fox-dialogue",
            })
        },
        |out| {
            assert_eq!(
                out["report"]["job"]["tenant"], "studio-a",
                "G11 tenant bound to job"
            );
            assert_eq!(out["report"]["job"]["frame_count"], 90, "G11 job frames");
            assert!(
                out["report"]["dedupe_key"]
                    .as_str()
                    .unwrap_or_default()
                    .len()
                    >= 8,
                "G11 dedupe key computed over the tenant-scoped job"
            );
        },
    ),
    case(
        12,
        "security_redact_inspect",
        None,
        // Synthetic secret shape, not a real credential.
        || json!({"text": "deploy token=sk-test-0123456789abcdef0123456789abcdef done"}),
        |out| {
            assert_eq!(
                out["report"]["contains_secret"], true,
                "G12 secret shape detected"
            );
            let redacted = out["report"]["redacted_text"].as_str().unwrap_or_default();
            assert!(
                !redacted.contains("sk-test-0123456789abcdef"),
                "G12 secret value never echoed: {redacted}"
            );
            assert!(
                out["report"]["finding_count"].as_u64().unwrap_or(0) >= 1,
                "G12 findings counted"
            );
        },
    ),
    SurfaceCase {
        ws: 13,
        command: "job_events",
        project: Some(CUBE),
        args: || json!({}),
        check: |out| {
            let events = out["events"].as_array().expect("G13 events");
            assert!(
                events.iter().any(|e| e["kind"] == "job_started"),
                "G13 job_started event observed: {out}"
            );
            let jobs = out["jobs"].as_array().expect("G13 jobs");
            assert!(
                jobs.iter().any(|j| j["kind"] == "preview"),
                "G13 live job listed with stage/message: {out}"
            );
        },
        job_flow: true,
    },
    case(
        14,
        "asset_unpack",
        None,
        // Harness rewrites path/output into its temp dir; the
        // archive is the one G09 packed earlier in the loop.
        || {
            json!({
                "path": "target/adopt-g-wave2/package.tar",
                "output": "target/adopt-g-wave2/unpacked",
                "confirm_unpack": true,
            })
        },
        |out| {
            assert!(
                out["entries"].as_u64().unwrap_or(0) >= 1,
                "G14 restored entries"
            );
            assert!(
                out["verified_files"].as_u64().unwrap_or(0) >= 1,
                "G14 manifest hashes verified before restore: {out}"
            );
            assert!(
                out["total_bytes"].as_u64().unwrap_or(0) > 0,
                "G14 restored bytes"
            );
        },
    ),
    case(
        15,
        "finish_preflight",
        Some(CUBE),
        || json!({"preset": "preview"}),
        |out| {
            assert_eq!(out["preset"], "preview", "G15 preflight preset");
            assert!(
                out["report"]["pass"].is_boolean(),
                "G15 preflight verdict: {out}"
            );
            assert!(
                out["report"]["errors"].is_array(),
                "G15 preflight errors listed"
            );
        },
    ),
    case(
        16,
        "finish_caption_qa",
        Some(FOX),
        || json!({"max_cps": 20.0}),
        |out| {
            assert!(
                out["report"]["cues"].as_u64().unwrap_or(0) >= 4,
                "G16 real dialogue cues QA'd: {out}"
            );
            assert!(
                out["report"]["max_cps"].is_number(),
                "G16 reading speed measured"
            );
            assert!(out["glyph_issues"].is_array(), "G16 glyph check reported");
        },
    ),
    case(
        17,
        "production_delivery_inspect",
        None,
        || json!({"fps": 30, "platform": "youtube"}),
        |out| {
            let renditions = out["report"]["renditions"]
                .as_array()
                .expect("G17 renditions");
            assert!(!renditions.is_empty(), "G17 platform rendition ladder");
            assert!(
                renditions.iter().all(|r| r["platform"].is_string()),
                "G17 renditions named per platform"
            );
            let targets = out["report"]["loudness_targets"]
                .as_array()
                .expect("G17 loudness targets");
            assert_eq!(targets.len(), 1, "G17 platform filter applied");
            assert_eq!(targets[0]["integrated_lufs"], -14.0, "G17 YouTube loudness");
        },
    ),
    case(
        18,
        "asset_credits",
        Some(FOX),
        || json!({}),
        |out| {
            assert!(
                out["manifest"]["licenses"].is_array(),
                "G18 credits by license: {out}"
            );
            assert!(
                out["markdown"].as_str().unwrap_or_default().len() > 10,
                "G18 credits markdown rendered"
            );
        },
    ),
    case(
        20,
        "proof_claim_inspect",
        None,
        || json!({"claim_kind": "acceptance_demo", "evidence": []}),
        |out| {
            assert_eq!(
                out["report"]["satisfied"], false,
                "G20 acceptance claim without evidence is not satisfied"
            );
            assert!(
                !out["report"]["missing"]
                    .as_array()
                    .expect("G20 missing evidence")
                    .is_empty(),
                "G20 required acceptance evidence named"
            );
        },
    ),
];

/// One D05 adoption case: a distinct shipped builtin
/// executed through the `script_run` host.
pub struct ScriptCase {
    pub ws: u8,
    pub builtin: &'static str,
    pub project: &'static str,
    pub source: &'static str,
    pub check: fn(&Value),
}

pub const SCRIPT_CASES: &[ScriptCase] = &[
    ScriptCase {
        ws: 1,
        builtin: "asset_kind_for",
        project: FOX,
        source: "[asset_kind_for(\"assets/Fox.glb\"), asset_kind_for(\"audio/line1.wav\"), asset_kind_for(\"hero.xyz\") ?? \"unknown\"];",
        check: |out| {
            assert_eq!(
                out["output"],
                json!(["model", "audio", "unknown"]),
                "G01 D05 ingestion kinds: {out}"
            );
        },
    },
    ScriptCase {
        ws: 2,
        builtin: "asset_matrix",
        project: FOX,
        source: "let m = asset_matrix(); [len(m.rows), m.rows[0].format, m.rows[0].support];",
        check: |out| {
            assert!(out["output"][0].as_f64().unwrap_or(0.0) >= 5.0, "G02 D05 matrix rows: {out}");
            assert_eq!(out["output"][1], "glb/gltf", "G02 D05 first format");
            assert_eq!(out["output"][2], "full", "G02 D05 glTF support");
        },
    },
    ScriptCase {
        ws: 3,
        builtin: "validate",
        project: FOX,
        source: "validate().valid;",
        check: |out| {
            assert_eq!(out["output"], true, "G03 D05 project format validates: {out}");
        },
    },
    ScriptCase {
        ws: 4,
        builtin: "compare_golden",
        project: FOX,
        source: "[compare_golden(\"a\\nb\\n\", \"a\\nb\\n\").ok, compare_golden(\"a\\nx\\n\", \"a\\nb\\n\").ok];",
        check: |out| {
            assert_eq!(
                out["output"],
                json!([true, false]),
                "G04 D05 diff verdict both ways: {out}"
            );
        },
    },
    ScriptCase {
        ws: 9,
        builtin: "asset_report",
        project: FOX,
        source: "let r = asset_report(); [r.reports.preflight_pass, len(r.reports.dependencies), r.matrix_rows];",
        check: |out| {
            assert!(out["output"][0].is_boolean(), "G09 D05 preflight verdict: {out}");
            assert!(out["output"][1].is_number(), "G09 D05 dependency count");
            assert!(
                out["output"][2].as_f64().unwrap_or(0.0) > 0.0,
                "G09 D05 artifact inventory rows"
            );
        },
    },
    ScriptCase {
        ws: 12,
        builtin: "capability_check",
        project: FOX,
        source: "[capability_check([\"query.scene\"]).ok, capability_check([\"network\"]).ok, capability_check([\"bogus\"]).ok];",
        check: |out| {
            assert_eq!(
                out["output"],
                json!([true, false, false]),
                "G12 D05 sandbox capability gate: {out}"
            );
        },
    },
    ScriptCase {
        ws: 13,
        builtin: "log",
        project: FOX,
        source: "log(\"adopt-g13 job observed\"); 1;",
        check: |out| {
            assert_eq!(out["output"], 1.0, "G13 D05 script completes: {out}");
            assert!(
                out["logs"]
                    .as_array()
                    .is_some_and(|logs| logs.iter().any(|l| {
                        l.as_str().unwrap_or_default().contains("adopt-g13")
                    })),
                "G13 D05 log line captured by the host: {out}"
            );
        },
    },
    ScriptCase {
        ws: 15,
        builtin: "delivery_presets",
        project: FOX,
        source: "let p = delivery_presets(); [len(p), p[3].name, p[3].codec];",
        check: |out| {
            assert!(out["output"][0].as_f64().unwrap_or(0.0) >= 10.0, "G15 D05 presets: {out}");
            assert_eq!(out["output"][1], "final", "G15 D05 final preset");
            assert_eq!(out["output"][2], "h264", "G15 D05 final codec");
        },
    },
    ScriptCase {
        ws: 16,
        builtin: "caption_cps",
        project: FOX,
        source: "caption_cps(\"আমি স্কুলে যাচ্ছি\", 2.0);",
        check: |out| {
            let cps = out["output"].as_f64().unwrap_or(0.0);
            assert!(cps > 0.0 && cps < 20.0, "G16 D05 Bangla caption speed {cps}: {out}");
        },
    },
    ScriptCase {
        ws: 17,
        builtin: "loudness_targets",
        project: FOX,
        source: "let t = loudness_targets(); [t[0].name, t[0].integrated_lufs, len(t)];",
        check: |out| {
            assert_eq!(out["output"][0], "youtube", "G17 D05 delivery target: {out}");
            assert_eq!(out["output"][1], -14.0, "G17 D05 loudness target");
            assert_eq!(out["output"][2], 4.0, "G17 D05 target count");
        },
    },
    ScriptCase {
        ws: 18,
        builtin: "asset_preflight",
        project: FOX,
        source: "asset_preflight([{id: \"fox\", kind: \"model\", content_hash: \"aabbccdd11223344\", license: \"CC-BY-4.0\"}], [\"model\", \"audio\"]).problems;",
        check: |out| {
            assert_eq!(
                out["output"],
                json!(["missing required audio asset"]),
                "G18 D05 licensed asset passes, missing kind flagged: {out}"
            );
        },
    },
    ScriptCase {
        ws: 19,
        builtin: "state_machine_tick",
        project: FOX,
        source: "state_machine_tick(\"queued\", [\"queued\", \"running\", \"done\"], [[\"queued\", \"claim\", \"running\"], [\"running\", \"finish\", \"done\"]], {current: \"queued\", guards: {claim: true}});",
        check: |out| {
            assert_eq!(out["output"], "running", "G19 D05 automation transition: {out}");
        },
    },
    ScriptCase {
        ws: 20,
        builtin: "assert_approx",
        project: FOX,
        // Out-of-tolerance raises, so only the passing
        // acceptance check is scripted here.
        source: "assert_approx(14.0, 14.2, 0.5);",
        check: |out| {
            assert_eq!(out["output"], true, "G20 D05 acceptance tolerance: {out}");
        },
    },
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Capabilities, SessionConfig, SessionManager, COMMAND_REGISTRY};
    use std::collections::BTreeSet;
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicU64, Ordering};

    fn repo_root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    fn manager_at(root: PathBuf) -> SessionManager {
        let mut config = SessionConfig::new(root);
        config.force_fallback_adapter = true;
        SessionManager::new(config).expect("manager")
    }

    fn temp_root(tag: &str) -> PathBuf {
        static SEQ: AtomicU64 = AtomicU64::new(0);
        let root = std::env::temp_dir().join(format!(
            "rm-adopt-g-{tag}-{}-{}",
            std::process::id(),
            SEQ.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).expect("temp root");
        root
    }

    fn dispatch(mgr: &mut SessionManager, command: &str, args: Value) -> Value {
        assert!(
            COMMAND_REGISTRY.iter().any(|info| info.name == command),
            "{command} must be a real registry command"
        );
        mgr.dispatch(command, &args)
            .unwrap_or_else(|e| panic!("{command} failed: {} {}", e.code, e.message))
    }

    #[test]
    fn adoption_tables_are_distinct_and_registered() {
        for (rows, cases) in [
            (D04_ROWS.len(), SURFACE_CASES.len()),
            (D05_ROWS.len(), SCRIPT_CASES.len()),
        ] {
            assert_eq!(rows, cases, "row/case parity");
        }
        let mut commands = BTreeSet::new();
        for case in SURFACE_CASES {
            assert!(
                commands.insert(case.command),
                "D04 command {} reused across workstreams",
                case.command
            );
            assert!(
                COMMAND_REGISTRY.iter().any(|c| c.name == case.command),
                "{} is a real registry command",
                case.command
            );
            assert!(
                D04_ROWS
                    .iter()
                    .any(|r| r.ws == case.ws && r.surface == case.command),
                "G{:02} D04 row matches its case",
                case.ws
            );
        }
        let mut builtins = BTreeSet::new();
        for case in SCRIPT_CASES {
            assert!(
                builtins.insert(case.builtin),
                "D05 builtin {} reused across workstreams",
                case.builtin
            );
            assert!(
                rm_script::all_builtin_names().contains(&case.builtin),
                "{} is a shipped builtin",
                case.builtin
            );
            assert!(
                D05_ROWS
                    .iter()
                    .any(|r| r.ws == case.ws && r.surface == case.builtin),
                "G{:02} D05 row matches its case",
                case.ws
            );
        }
        // Counted + zeroed partition this file's scope:
        // D04 19 + D05 20 + D28 19 + D41 20 = 78 cells.
        let counted: BTreeSet<&str> = D04_ROWS
            .iter()
            .chain(D05_ROWS)
            .chain(D28_ROWS)
            .chain(D41_ROWS)
            .map(|r| r.rm)
            .collect();
        assert_eq!(
            counted.len(),
            D04_ROWS.len() + D05_ROWS.len() + D28_ROWS.len() + D41_ROWS.len(),
            "counted RM ids unique"
        );
        assert_eq!(counted.len() + ZEROED.len(), 78, "78-cell partition");
        for (rm, _reason) in ZEROED {
            assert!(!counted.contains(rm), "{rm} not both counted and zeroed");
        }
    }

    #[test]
    fn d04_adopted_cells_execute_real_session_commands() {
        let scratch = repo_root().join("target/adopt-g-wave2-session");
        let _ = std::fs::remove_dir_all(&scratch);
        std::fs::create_dir_all(&scratch).expect("scratch dir");
        for case in SURFACE_CASES {
            let mut mgr = manager_at(repo_root());
            if let Some(project) = case.project {
                dispatch(&mut mgr, "project_open", json!({"path": project}));
            }
            let mut args = (case.args)();
            // Artifact paths land in this harness's scratch dir
            // (G09 packs, G14 unpacks the same archive).
            match case.command {
                "asset_pack" => {
                    args["output"] = json!(scratch.join("package.tar").display().to_string());
                }
                "asset_unpack" => {
                    args["path"] = json!(scratch.join("package.tar").display().to_string());
                    args["output"] = json!(scratch.join("unpacked").display().to_string());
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
                (case.check)(&out);
                // Cooperative cancel; already-finished is fine.
                let _ = mgr.dispatch("job_cancel", &json!({"job_id": job_id}));
            } else {
                let out = dispatch(&mut mgr, case.command, args);
                (case.check)(&out);
            }
        }
        let _ = std::fs::remove_dir_all(&scratch);
    }

    #[test]
    fn d05_adopted_cells_execute_shipped_builtins() {
        for case in SCRIPT_CASES {
            let mut mgr = manager_at(repo_root());
            dispatch(&mut mgr, "project_open", json!({"path": case.project}));
            let out = dispatch(
                &mut mgr,
                "script_run",
                json!({"source": case.source, "dry_run": true}),
            );
            (case.check)(&out);
        }
    }

    #[test]
    fn d28_shipped_presets_and_templates_load() {
        let mut mgr = manager_at(repo_root());

        // Shipped project templates (G01/G03/G18/G20 subjects
        // plus the catalog itself).
        let out = dispatch(&mut mgr, "templates_list", json!({}));
        let templates = out["templates"].as_array().expect("templates");
        assert_eq!(templates.len(), 6, "six shipped templates");
        let find = |id: &str| {
            templates
                .iter()
                .find(|t| t["id"] == id)
                .unwrap_or_else(|| panic!("template {id} shipped"))
        };
        // G01: product-scene template instructs swapping in a
        // product asset; it validates as shipped.
        assert!(
            find("product-scene")["description"]
                .as_str()
                .unwrap_or_default()
                .contains("product asset"),
            "G01 D28 product asset template"
        );
        let validated = dispatch(
            &mut mgr,
            "template_validate",
            json!({"template_id": "product-scene"}),
        );
        assert_eq!(
            validated["id"], "product-scene",
            "G01 D28 template validates"
        );
        // G03: dialogue-scene project-format template with
        // Bangla variables.
        assert!(
            find("dialogue-scene")["description"]
                .as_str()
                .unwrap_or_default()
                .contains("Bangla"),
            "G03 D28 dialogue template is Bangla-ready"
        );
        let validated = dispatch(
            &mut mgr,
            "template_validate",
            json!({"template_id": "dialogue-scene"}),
        );
        assert_eq!(
            validated["id"], "dialogue-scene",
            "G03 D28 template validates"
        );
        // G18: bangla-lesson template licence classifies
        // permissive through the trust surface.
        assert_eq!(
            find("bangla-lesson")["license"],
            "MIT",
            "G18 D28 licence declared"
        );
        let out = dispatch(
            &mut mgr,
            "trust_license_inspect",
            json!({"spdx_ids": ["MIT"]}),
        );
        assert_eq!(
            out["report"]["licenses"][0]["class"], "permissive",
            "G18 D28 MIT permissive"
        );

        // Shipped delivery profiles + production templates.
        let out = dispatch(&mut mgr, "finish_profiles", json!({}));
        let profiles = out["profiles"].as_array().expect("delivery profiles");
        let profile = |name: &str| {
            profiles
                .iter()
                .find(|p| p["name"] == name)
                .unwrap_or_else(|| panic!("delivery profile {name} shipped"))
        };
        // G05 review proxy, G07 low-resource worker profile,
        // G09 archival master, G10 cheap preview tier, G15
        // final encode profile: distinct measurable settings.
        assert_eq!(
            profile("review")["width"],
            1280,
            "G05 D28 review proxy size"
        );
        assert_eq!(profile("review")["kind"], "review", "G05 D28 review kind");
        assert_eq!(
            profile("low-resource")["width"],
            640,
            "G07 D28 low-resource size"
        );
        assert_eq!(
            profile("archival")["container"],
            "mov",
            "G09 D28 archival container"
        );
        assert_eq!(
            profile("preview")["width"],
            640,
            "G10 D28 preview tier size"
        );
        assert_eq!(profile("final")["two_pass"], true, "G15 D28 final two-pass");
        assert_eq!(
            profile("final")["loudness"],
            "youtube",
            "G15 D28 final loudness"
        );

        let prod = out["templates"].as_array().expect("production templates");
        let template = |name: &str| {
            prod.iter()
                .find(|t| t["name"] == name)
                .unwrap_or_else(|| panic!("production template {name} shipped"))
        };
        // G08 social-explainer batch of social cuts, G16
        // character-dialogue bn/en captions, G19 product-demo
        // automated preset bundle.
        assert!(
            template("social-explainer")["presets"]
                .as_array()
                .is_some_and(|p| p.len() >= 3),
            "G08 D28 social cut batch presets"
        );
        assert!(
            template("character-dialogue")["subtitles"]
                .as_str()
                .unwrap_or_default()
                .contains("bn"),
            "G16 D28 Bangla caption template"
        );
        assert!(
            template("product-demo")["checklist"]
                .as_array()
                .is_some_and(|c| !c.is_empty()),
            "G19 D28 product-demo checklist"
        );

        // G20: instantiate the explainer-short preset in a
        // temp workspace and pass the acceptance validation
        // gate on the resulting project.
        let root = temp_root("d28-g20");
        let dest_template = root.join("templates/explainer-short");
        std::fs::create_dir_all(&dest_template).expect("template dir");
        for file in ["manifest.json", "project.ron"] {
            std::fs::copy(
                repo_root().join("templates/explainer-short").join(file),
                dest_template.join(file),
            )
            .expect("copy template file");
        }
        let mut mgr = manager_at(root.clone());
        let outcome = dispatch(
            &mut mgr,
            "template_instantiate",
            json!({"template_id": "explainer-short", "dest": "scene-out",
                   "variables": {"title": "Acceptance"}}),
        );
        assert_eq!(
            outcome["template_id"], "explainer-short",
            "G20 D28 instantiated"
        );
        dispatch(&mut mgr, "project_open", json!({"path": "scene-out"}));
        let report = dispatch(&mut mgr, "project_validate", json!({}));
        assert_eq!(
            report["valid"], true,
            "G20 D28 preset passes acceptance gate: {report}"
        );
        assert_eq!(report["errors"], json!([]), "G20 D28 no acceptance errors");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn d41_subtitle_lint_hook_executes_through_plugin_runtime() {
        // Temp workspace: fox project + shipped plugin copied
        // verbatim (the plugin writes nothing; comments land
        // in the temp project sidecar only if allowed).
        let root = temp_root("d41");
        let project_dir = root.join("fox");
        std::fs::create_dir_all(&project_dir).expect("project dir");
        std::fs::copy(
            repo_root().join("projects/examples/fox-dialogue/project.ron"),
            project_dir.join("project.ron"),
        )
        .expect("copy project");
        let plugin_dir = root.join("plugins/subtitle-lint");
        std::fs::create_dir_all(&plugin_dir).expect("plugin dir");
        for file in ["plugin.json", "subtitle_lint.py"] {
            std::fs::copy(
                repo_root().join("plugins/subtitle-lint").join(file),
                plugin_dir.join(file),
            )
            .expect("copy plugin file");
        }
        let mut mgr = manager_at(root.clone());
        dispatch(&mut mgr, "project_open", json!({"path": "fox"}));

        // G16 (RM-8791): the hook lints the real cues via its
        // `subtitles_list` session callback.
        let out = dispatch(
            &mut mgr,
            "plugin_run",
            json!({"id": "subtitle-lint", "args": {"max_chars": 10}}),
        );
        assert_eq!(out["plugin_id"], "subtitle-lint", "G16 D41 plugin identity");
        assert!(
            out["result"]["cues_checked"].as_u64().unwrap_or(0) >= 4,
            "G16 D41 real cues checked: {out}"
        );
        assert!(
            out["result"]["findings"]
                .as_array()
                .is_some_and(|f| !f.is_empty()),
            "G16 D41 strict lint finds long cues"
        );

        // G20 (RM-8991): acceptance verdict flips with the
        // threshold — lenient passes, strict fails.
        let lenient = dispatch(
            &mut mgr,
            "plugin_run",
            json!({"id": "subtitle-lint",
                   "args": {"max_chars": 10000, "max_chars_per_second": 10000.0}}),
        );
        assert_eq!(
            lenient["result"]["ok"], true,
            "G20 D41 lenient acceptance passes"
        );
        let strict = dispatch(
            &mut mgr,
            "plugin_run",
            json!({"id": "subtitle-lint", "args": {"max_chars": 5}}),
        );
        assert_eq!(
            strict["result"]["ok"], false,
            "G20 D41 strict acceptance fails"
        );

        // G05 (RM-8241): the read-only plugin's review write
        // (`comment_add`) is denied and nothing is written.
        let out = dispatch(
            &mut mgr,
            "plugin_run",
            json!({"id": "subtitle-lint", "args": {"try_write": true}}),
        );
        assert_eq!(
            out["result"]["write_attempt"], "denied",
            "G05 D41 write denied"
        );
        assert_eq!(
            out["denied_calls"].as_array().map(Vec::len),
            Some(1),
            "G05 D41 one denied callback"
        );
        let comments = dispatch(&mut mgr, "comments_list", json!({}));
        assert_eq!(
            comments["comments"].as_array().map(Vec::len),
            Some(0),
            "G05 D41 denied write left no comment"
        );

        // G12 (RM-8591): without a write grant at the host
        // level the hook does not run at all.
        let mut config = SessionConfig::new(root.clone());
        config.capabilities = Capabilities::read_only();
        config.force_fallback_adapter = true;
        let mut read_only = SessionManager::new(config).expect("read-only manager");
        let err = read_only
            .dispatch("plugin_run", &json!({"id": "subtitle-lint"}))
            .expect_err("G12 D41 read-only host refuses plugin_run");
        assert_eq!(err.code, "capability_denied", "G12 D41 sandbox gate");

        let _ = std::fs::remove_dir_all(&root);
    }
}
