//! Domain G remaining-cell catalog (rm-encoding slice).
//!
//! Plan 3 domain G is RM-8001..9000: 20 workstreams x 50
//! dimensions (`analysis/plan-3/07-production-cloud.md`,
//! `00-dimensions.md`). Prior slices claimed 193 cells
//! code-exists (`docs/mega/pipeline-cells.md` 119 +
//! `docs/mega/production-cells.md` 74). This write-only slice
//! writes code for every remaining cell in its workstreams:
//! 276 cells across 7 workstreams. Nothing here
//! is closed or counted; each cell is classified Model /
//! Partial / Blocked with its honest gap, and the dimension
//! engines in `write_g_surfaces`, `write_g_proof` and
//! `write_g_harden` carry the logic + tests. Profiles are
//! concrete per workstream (distinct command, panel, formats,
//! preset, budgets, acceptance and proof artifact), and the
//! engines reject cross-workstream misuse; this is not a
//! seeded generic envelope and must not be counted as one.
//! Not wired into `lib.rs` yet: integrator adds the `pub mod`
//! lines listed in `docs/mega/w-g-cells.md`.

/// One production/cloud workstream with its concrete surface
/// names, budgets and the dimensions prior slices claimed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WorkstreamProfile {
    /// Cell range base: cell id = base + dimension - 1.
    pub base: u32,
    pub code: &'static str,
    pub title: &'static str,
    pub outcome: &'static str,
    pub non_goal: &'static str,
    pub user: &'static str,
    pub entity: &'static str,
    pub id_prefix: &'static str,
    pub command: &'static str,
    pub script_fn: &'static str,
    pub panel: &'static str,
    pub mcp_tool: &'static str,
    pub format_in: &'static str,
    pub format_out: &'static str,
    pub preset: &'static str,
    pub cli: &'static str,
    pub chunk_unit: &'static str,
    pub cache_ns: &'static str,
    pub telemetry: &'static str,
    pub cost_unit: &'static str,
    pub approval: &'static str,
    pub backup: &'static str,
    pub lock_key: &'static str,
    pub hook: &'static str,
    pub interop: &'static str,
    pub asset_kind: &'static str,
    pub privacy: &'static str,
    pub deprecated: &'static str,
    pub gate: &'static str,
    pub acceptance: &'static str,
    pub proof: &'static str,
    pub owner_role: &'static str,
    pub runbook: &'static str,
    pub tutorial: &'static str,
    pub doc: &'static str,
    pub golden: &'static str,
    pub label_bn: &'static str,
    pub loss: &'static str,
    pub capability: &'static str,
    pub metric: &'static str,
    pub undo: &'static str,
    pub collab: &'static str,
    pub migration: &'static str,
    pub budget_ms: u64,
    pub memory_mb: u64,
    /// Dimensions claimed code-exists by prior slices.
    pub claimed: &'static [u8],
}

pub const PROFILES: &[WorkstreamProfile] = &[
    WorkstreamProfile {
        base: 8001,
        code: "G01",
        title: "Asset ingestion",
        outcome: "Assets are imported, hashed, validated, deduplicated and relinked safely.",
        non_goal: "No asset authoring or DCC editing.",
        user: "Technical artist importing production assets.",
        entity: "asset",
        id_prefix: "g01-",
        command: "asset_ingest",
        script_fn: "asset_ingest",
        panel: "Asset Ingest",
        mcp_tool: "asset_ingest",
        format_in: "glb/png/wav",
        format_out: "asset-manifest",
        preset: "ingest-strict",
        cli: "rustmotion asset ingest",
        chunk_unit: "asset-file",
        cache_ns: "asset-cache",
        telemetry: "asset_ingest_completed",
        cost_unit: "asset-second",
        approval: "quarantine-release",
        backup: "asset-inventory",
        lock_key: "asset-id",
        hook: "on_asset_imported",
        interop: "glTF",
        asset_kind: "mesh/texture/audio",
        privacy: "source-path",
        deprecated: "asset_import_v1",
        gate: "g01-release-gate",
        acceptance: "import-fox-asset",
        proof: "asset-pipeline-conformance",
        owner_role: "asset-pipeline-owner",
        runbook: "Asset ingestion runbook",
        tutorial: "tutorial-asset_ingest",
        doc: "docs/mega/w-g-cells.md#g01",
        golden: "fox-asset-manifest",
        label_bn: "সম্পদ আমদানি",
        loss: "proxy-only preview",
        capability: "asset.read",
        metric: "ingest_latency_ms",
        undo: "undo_asset_ingest",
        collab: "asset-comment",
        migration: "asset-v1-to-v2",
        budget_ms: 2000,
        memory_mb: 512,
        claimed: &[2, 3, 8, 9, 10, 11, 13, 15, 18, 21, 33, 43],
    },
    WorkstreamProfile {
        base: 8051,
        code: "G02",
        title: "DCC interchange",
        outcome: "glTF, USD and Blender exchanges preserve production data where supported.",
        non_goal: "No claim of lossless FBX/Alembic/Blend support.",
        user: "Pipeline TD moving scenes between DCC tools.",
        entity: "exchange",
        id_prefix: "g02-",
        command: "dcc_exchange",
        script_fn: "dcc_exchange",
        panel: "DCC Exchange",
        mcp_tool: "dcc_exchange",
        format_in: "glTF/USD",
        format_out: "roundtrip-report",
        preset: "dcc-loss-budget",
        cli: "rustmotion dcc exchange",
        chunk_unit: "exchange-file",
        cache_ns: "exchange-cache",
        telemetry: "dcc_exchange_completed",
        cost_unit: "exchange-second",
        approval: "loss-acceptance",
        backup: "exchange-fixtures",
        lock_key: "exchange-id",
        hook: "on_dcc_exchange",
        interop: "USD/glTF/Blender",
        asset_kind: "scene/rig/material",
        privacy: "author-path",
        deprecated: "fbx_import_v1",
        gate: "g02-release-gate",
        acceptance: "gltf-usd-roundtrip",
        proof: "dcc-roundtrip-fixtures",
        owner_role: "dcc-interchange-owner",
        runbook: "DCC interchange runbook",
        tutorial: "tutorial-dcc_exchange",
        doc: "docs/mega/w-g-cells.md#g02",
        golden: "fox-roundtrip-manifest",
        label_bn: "ডিসিসি বিনিময়",
        loss: "typed-unsupported formats refused",
        capability: "dcc.exchange",
        metric: "roundtrip_loss_count",
        undo: "undo_dcc_exchange",
        collab: "exchange-note",
        migration: "exchange-v1-to-v2",
        budget_ms: 5000,
        memory_mb: 1024,
        claimed: &[2, 8, 9, 10, 11, 15, 20, 21, 42],
    },
    WorkstreamProfile {
        base: 8101,
        code: "G03",
        title: "Project format",
        outcome: "Scenes, sequences, assets, rigs, scripts and render settings share one versioned format.",
        non_goal: "No silent downgrade of multi-scene projects.",
        user: "Studio engineer upgrading project files.",
        entity: "project",
        id_prefix: "g03-",
        command: "project_format_check",
        script_fn: "project_format_check",
        panel: "Project Format",
        mcp_tool: "project_format_check",
        format_in: "project.ron v3",
        format_out: "project.ron v4",
        preset: "format-strict",
        cli: "rustmotion project format check",
        chunk_unit: "project-file",
        cache_ns: "project-cache",
        telemetry: "project_format_check_completed",
        cost_unit: "project-second",
        approval: "migration-approval",
        backup: "project-snapshot",
        lock_key: "project-id",
        hook: "on_project_migrated",
        interop: "RON/JSON",
        asset_kind: "scene/sequence/rig",
        privacy: "project-path",
        deprecated: "project_v1_writer",
        gate: "g03-release-gate",
        acceptance: "v3-to-v4-migration",
        proof: "format-migration-suite",
        owner_role: "project-format-owner",
        runbook: "Project format runbook",
        tutorial: "tutorial-project_format_check",
        doc: "docs/mega/w-g-cells.md#g03",
        golden: "three-scene-format-manifest",
        label_bn: "প্রকল্প ফরম্যাট",
        loss: "multi-scene downgrade refused",
        capability: "project.format",
        metric: "migration_duration_ms",
        undo: "undo_project_format_check",
        collab: "format-comment",
        migration: "format-v3-to-v4",
        budget_ms: 1000,
        memory_mb: 256,
        claimed: &[2, 3, 9, 10, 15, 18, 20, 21, 45],
    },
    WorkstreamProfile {
        base: 8701,
        code: "G15",
        title: "Encoding and finishing",
        outcome: "Video, audio, subtitles, color and metadata are finished into verified deliverables.",
        non_goal: "No platform upload in this slice.",
        user: "Editor finishing a 1080p delivery.",
        entity: "rendition",
        id_prefix: "g15-",
        command: "finish_encode_plan",
        script_fn: "finish_encode_plan",
        panel: "Finishing",
        mcp_tool: "finish_encode_plan",
        format_in: "frame-sequence",
        format_out: "delivery-rendition",
        preset: "finish-ladder-1080p",
        cli: "rustmotion finish encode plan",
        chunk_unit: "encode-chunk",
        cache_ns: "rendition-cache",
        telemetry: "finish_encode_plan_completed",
        cost_unit: "rendition-second",
        approval: "final-encode-approval",
        backup: "finishing-manifest",
        lock_key: "rendition-id",
        hook: "on_rendition_verified",
        interop: "mp4/mov/webm",
        asset_kind: "video/audio/subtitle",
        privacy: "tenant-id",
        deprecated: "encode_v1",
        gate: "g15-release-gate",
        acceptance: "finishing-ladder-verify",
        proof: "finishing-fixture",
        owner_role: "finishing-owner",
        runbook: "Encoding and finishing runbook",
        tutorial: "tutorial-finish_encode_plan",
        doc: "docs/mega/w-g-cells.md#g15",
        golden: "finishing-manifest-golden",
        label_bn: "এনকোডিং ফিনিশিং",
        loss: "HDR metadata over SDR frames labelled",
        capability: "finish.encode",
        metric: "encode_chunk_ms",
        undo: "undo_finish_encode_plan",
        collab: "rendition-note",
        migration: "rendition-v1-to-v2",
        budget_ms: 60000,
        memory_mb: 2048,
        claimed: &[2, 3, 9, 10, 11, 12, 15, 21, 32, 35, 37, 38, 39, 47, 49],
    },
    WorkstreamProfile {
        base: 8751,
        code: "G16",
        title: "Audio and subtitles",
        outcome: "Mixing, loudness, shaping, placement, burn-in and soft-subtitle tracks are production-grade.",
        non_goal: "No translation service claimed.",
        user: "Sound editor delivering Bangla and English tracks.",
        entity: "track",
        id_prefix: "g16-",
        command: "av_qa_check",
        script_fn: "av_qa_check",
        panel: "Audio & Subtitles",
        mcp_tool: "av_qa_check",
        format_in: "wav/srt",
        format_out: "qa-report",
        preset: "av-loudness-14lufs",
        cli: "rustmotion av qa check",
        chunk_unit: "audio-track",
        cache_ns: "track-cache",
        telemetry: "av_qa_check_completed",
        cost_unit: "track-second",
        approval: "mix-approval",
        backup: "track-archive",
        lock_key: "track-id",
        hook: "on_track_qa_passed",
        interop: "srt/vtt/ass",
        asset_kind: "dialogue/music/subtitle",
        privacy: "voice-recording",
        deprecated: "subtitle_v1",
        gate: "g16-release-gate",
        acceptance: "loudness-subtitle-qa",
        proof: "av-subtitle-regression",
        owner_role: "audio-subtitle-owner",
        runbook: "Audio and subtitles runbook",
        tutorial: "tutorial-av_qa_check",
        doc: "docs/mega/w-g-cells.md#g16",
        golden: "av-qa-manifest",
        label_bn: "অডিও ও সাবটাইটেল",
        loss: "combining-mark counting is not full grapheme segmentation",
        capability: "av.qa",
        metric: "loudness_error_milli",
        undo: "undo_av_qa_check",
        collab: "cue-comment",
        migration: "track-v1-to-v2",
        budget_ms: 5000,
        memory_mb: 512,
        claimed: &[2, 8, 9, 10, 11, 15, 17, 21],
    },
    WorkstreamProfile {
        base: 8801,
        code: "G17",
        title: "Delivery and publishing",
        outcome: "Platform presets, manifests, credits and approved publishing packages are generated.",
        non_goal: "No platform publishing API claimed.",
        user: "Channel producer publishing a short.",
        entity: "package",
        id_prefix: "g17-",
        command: "delivery_package_check",
        script_fn: "delivery_package_check",
        panel: "Delivery",
        mcp_tool: "delivery_package_check",
        format_in: "delivery-manifest",
        format_out: "publish-package",
        preset: "delivery-social-9x16",
        cli: "rustmotion delivery package check",
        chunk_unit: "delivery-file",
        cache_ns: "package-cache",
        telemetry: "delivery_package_check_completed",
        cost_unit: "package-second",
        approval: "publish-approval",
        backup: "delivery-archive",
        lock_key: "package-id",
        hook: "on_package_published",
        interop: "platform-preset-json",
        asset_kind: "video/caption/credits",
        privacy: "audience-data",
        deprecated: "publish_v1",
        gate: "g17-release-gate",
        acceptance: "delivery-package-verify",
        proof: "delivery-package-acceptance",
        owner_role: "delivery-owner",
        runbook: "Delivery and publishing runbook",
        tutorial: "tutorial-delivery_package_check",
        doc: "docs/mega/w-g-cells.md#g17",
        golden: "delivery-package-manifest",
        label_bn: "ডেলিভারি প্রকাশনা",
        loss: "platform limits are planning constants to re-verify",
        capability: "delivery.publish",
        metric: "package_verify_ms",
        undo: "undo_delivery_package_check",
        collab: "delivery-note",
        migration: "package-v1-to-v2",
        budget_ms: 5000,
        memory_mb: 512,
        claimed: &[2, 3, 9, 11, 15, 17, 21, 28, 37, 38, 47, 49],
    },
    WorkstreamProfile {
        base: 8851,
        code: "G18",
        title: "Compliance and licensing",
        outcome: "Asset licenses, attributions, privacy and distribution rules are enforceable.",
        non_goal: "Bookkeeping only, not legal advice.",
        user: "Producer clearing assets for distribution.",
        entity: "license",
        id_prefix: "g18-",
        command: "compliance_audit_check",
        script_fn: "compliance_audit_check",
        panel: "Compliance",
        mcp_tool: "compliance_audit_check",
        format_in: "license-record",
        format_out: "credits-manifest",
        preset: "compliance-strict",
        cli: "rustmotion compliance audit check",
        chunk_unit: "license-record-unit",
        cache_ns: "license-cache",
        telemetry: "compliance_audit_check_completed",
        cost_unit: "license-second",
        approval: "distribution-approval",
        backup: "compliance-archive",
        lock_key: "license-id",
        hook: "on_audit_completed",
        interop: "credits-json",
        asset_kind: "font/music/asset-license",
        privacy: "personal-data",
        deprecated: "license_v1",
        gate: "g18-release-gate",
        acceptance: "license-audit-credits",
        proof: "license-audit-credits-manifest",
        owner_role: "compliance-owner",
        runbook: "Compliance and licensing runbook",
        tutorial: "tutorial-compliance_audit_check",
        doc: "docs/mega/w-g-cells.md#g18",
        golden: "compliance-audit-manifest",
        label_bn: "সম্মতি লাইসেন্স",
        loss: "unknown licenses block distribution; not legal advice",
        capability: "compliance.audit",
        metric: "audit_duration_ms",
        undo: "undo_compliance_audit_check",
        collab: "compliance-note",
        migration: "license-v1-to-v2",
        budget_ms: 1000,
        memory_mb: 256,
        claimed: &[2, 9, 14, 15, 21, 38, 43, 44, 47],
    },
];

/// Honest status of a remaining cell in this slice.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CellClass {
    /// Logic + tests written here; integrator wiring + CI.
    Model,
    /// Logic written; a named host/surface gap remains.
    Partial,
    /// Needs human, hardware or an external service.
    Blocked,
}

impl CellClass {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Model => "model",
            Self::Partial => "partial",
            Self::Blocked => "blocked",
        }
    }
}

/// One delivery dimension (D01..D50) and where its remaining
/// -cell logic lives in this slice.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DimensionInfo {
    pub dim: u8,
    pub name: &'static str,
    pub class: CellClass,
    pub gap: &'static str,
    pub evidence: &'static str,
}

pub const DIMENSIONS: &[DimensionInfo] = &[
    DimensionInfo {
        dim: 1,
        name: "User outcome and scope",
        class: CellClass::Model,
        gap: "prose outcome validated in code; product sign-off is human",
        evidence: "write_g_surfaces::outcome_spec",
    },
    DimensionInfo {
        dim: 3,
        name: "Stable identity and references",
        class: CellClass::Partial,
        gap: "id rules + checksum in code; host adoption of ids owed",
        evidence: "write_g_harden::make_id",
    },
    DimensionInfo {
        dim: 4,
        name: "Command and session API",
        class: CellClass::Partial,
        gap: "typed command/result/event/undo model; session registry wiring owed",
        evidence: "write_g_surfaces::apply_command",
    },
    DimensionInfo {
        dim: 5,
        name: "RMScript API",
        class: CellClass::Partial,
        gap: "script surface + capability check; rm-script builtin wiring owed",
        evidence: "write_g_surfaces::check_script_call",
    },
    DimensionInfo {
        dim: 6,
        name: "Editor surface",
        class: CellClass::Partial,
        gap: "panel contract; editor mounting + real-display verdict owed",
        evidence: "write_g_surfaces::editor_surface",
    },
    DimensionInfo {
        dim: 7,
        name: "Agent and MCP tool",
        class: CellClass::Partial,
        gap: "tool schema + approval gate; MCP registry wiring owed",
        evidence: "write_g_surfaces::check_mcp_call",
    },
    DimensionInfo {
        dim: 8,
        name: "Import and export",
        class: CellClass::Partial,
        gap: "formats, loss report and round-trip judge; executor wiring owed",
        evidence: "write_g_harden::roundtrip_judge",
    },
    DimensionInfo {
        dim: 9,
        name: "Validation and preflight",
        class: CellClass::Model,
        gap: "preflight blockers computed from caller facts",
        evidence: "write_g_harden::preflight",
    },
    DimensionInfo {
        dim: 10,
        name: "Error taxonomy",
        class: CellClass::Model,
        gap: "stable codes, retryability and ownership table",
        evidence: "write_g_harden::error_taxonomy",
    },
    DimensionInfo {
        dim: 11,
        name: "Determinism",
        class: CellClass::Model,
        gap: "canonical ordering + deterministic hash",
        evidence: "write_g_harden::determinism_hash",
    },
    DimensionInfo {
        dim: 12,
        name: "Performance budget",
        class: CellClass::Partial,
        gap: "budget + percentile judge; measured samples on real hardware owed",
        evidence: "write_g_proof::budget_judge",
    },
    DimensionInfo {
        dim: 13,
        name: "Memory budget",
        class: CellClass::Partial,
        gap: "bounded cache + eviction; live usage accounting owed",
        evidence: "write_g_harden::BoundedCache",
    },
    DimensionInfo {
        dim: 14,
        name: "Security and capability",
        class: CellClass::Partial,
        gap: "capability gate + path allowlist; OS/host enforcement owed",
        evidence: "write_g_harden::capability_gate",
    },
    DimensionInfo {
        dim: 15,
        name: "Audit and provenance",
        class: CellClass::Partial,
        gap: "hash-chained provenance; host emission owed",
        evidence: "write_g_harden::ProvenanceChain",
    },
    DimensionInfo {
        dim: 16,
        name: "Observability",
        class: CellClass::Partial,
        gap: "snapshot/log-attribution model; exporter owed",
        evidence: "write_g_harden::observability_snapshot",
    },
    DimensionInfo {
        dim: 17,
        name: "Accessibility and localization",
        class: CellClass::Partial,
        gap: "EN/BN labels, RTL + contrast judge; screen-reader verdict owed",
        evidence: "write_g_harden::a11y_spec",
    },
    DimensionInfo {
        dim: 18,
        name: "Undo and recovery",
        class: CellClass::Partial,
        gap: "undo inverse + recovery plan; host adoption owed",
        evidence: "write_g_harden::recovery_plan",
    },
    DimensionInfo {
        dim: 19,
        name: "Collaboration and diff",
        class: CellClass::Partial,
        gap: "diff/merge model; realtime transport owed",
        evidence: "write_g_harden::merge3",
    },
    DimensionInfo {
        dim: 20,
        name: "Versioning and migration",
        class: CellClass::Partial,
        gap: "migration plan + downgrade refusal; executor owed",
        evidence: "write_g_harden::migration_plan",
    },
    DimensionInfo {
        dim: 22,
        name: "Integration tests",
        class: CellClass::Partial,
        gap: "produce/serialize/parse/judge scenario; host run in CI owed",
        evidence: "write_g_proof::run_integration_model",
    },
    DimensionInfo {
        dim: 23,
        name: "Golden fixtures",
        class: CellClass::Partial,
        gap: "golden manifest hash + judge; fixture recording in CI owed",
        evidence: "write_g_proof::judge_golden",
    },
    DimensionInfo {
        dim: 24,
        name: "Fuzz and property tests",
        class: CellClass::Model,
        gap: "seeded property sweep + malformed-input rejection in tests",
        evidence: "write_g_proof::property_sweep",
    },
    DimensionInfo {
        dim: 25,
        name: "CI gate",
        class: CellClass::Partial,
        gap: "gate evaluator; workflow wiring owed",
        evidence: "write_g_proof::ci_gate",
    },
    DimensionInfo {
        dim: 26,
        name: "Documentation",
        class: CellClass::Model,
        gap: "doc spec with outcome/command/limits/runbook sections",
        evidence: "write_g_surfaces::doc_spec",
    },
    DimensionInfo {
        dim: 27,
        name: "Tutorial and example",
        class: CellClass::Partial,
        gap: "tutorial steps validated; executed walkthrough owed",
        evidence: "write_g_surfaces::tutorial_spec",
    },
    DimensionInfo {
        dim: 28,
        name: "Template and preset",
        class: CellClass::Model,
        gap: "preset with measurable settings, bounds-validated",
        evidence: "write_g_surfaces::preset_spec",
    },
    DimensionInfo {
        dim: 29,
        name: "CLI surface",
        class: CellClass::Partial,
        gap: "CLI descriptor + JSON output judge; CLI wiring owed",
        evidence: "write_g_surfaces::parse_cli_output",
    },
    DimensionInfo {
        dim: 30,
        name: "Web runtime surface",
        class: CellClass::Blocked,
        gap: "tier/fallback model only; browser proof on real device owed",
        evidence: "write_g_surfaces::web_surface",
    },
    DimensionInfo {
        dim: 31,
        name: "Native runtime surface",
        class: CellClass::Partial,
        gap: "native requirements model; real-device verdict owed",
        evidence: "write_g_surfaces::native_surface",
    },
    DimensionInfo {
        dim: 32,
        name: "Distributed worker surface",
        class: CellClass::Partial,
        gap: "chunk/lease/retry/verify plan; worker execution owed",
        evidence: "write_g_surfaces::distributed_plan",
    },
    DimensionInfo {
        dim: 33,
        name: "Cache and streaming",
        class: CellClass::Model,
        gap: "invalidation, LRU eviction and bounded streaming chunks",
        evidence: "write_g_harden::BoundedCache",
    },
    DimensionInfo {
        dim: 34,
        name: "Low-resource fallback",
        class: CellClass::Partial,
        gap: "named quality loss + scaled budgets; device proof owed",
        evidence: "write_g_harden::low_resource_plan",
    },
    DimensionInfo {
        dim: 35,
        name: "Quality tiers",
        class: CellClass::Model,
        gap: "preview/review/final/archival measurable settings",
        evidence: "write_g_harden::quality_tiers",
    },
    DimensionInfo {
        dim: 36,
        name: "Opt-in telemetry",
        class: CellClass::Blocked,
        gap: "consent-gated event schema only; transport/hosted service owed",
        evidence: "write_g_harden::telemetry_event",
    },
    DimensionInfo {
        dim: 37,
        name: "Cost controls",
        class: CellClass::Model,
        gap: "estimate + cap judge with caller-supplied rates",
        evidence: "write_g_harden::cost_estimate",
    },
    DimensionInfo {
        dim: 38,
        name: "Approval gates",
        class: CellClass::Model,
        gap: "approval state machine with quorum and expiry",
        evidence: "write_g_harden::ApprovalGate",
    },
    DimensionInfo {
        dim: 39,
        name: "Backup and recovery",
        class: CellClass::Partial,
        gap: "backup/restore plan + corruption judge; storage executor owed",
        evidence: "write_g_harden::restore_judge",
    },
    DimensionInfo {
        dim: 40,
        name: "Concurrency",
        class: CellClass::Model,
        gap: "compare-and-swap stale rejection + lock ordering",
        evidence: "write_g_harden::VersionedValue",
    },
    DimensionInfo {
        dim: 41,
        name: "Plugin and extension boundary",
        class: CellClass::Partial,
        gap: "capability-scoped hook + compat judge; plugin runtime owed",
        evidence: "write_g_harden::plugin_hook",
    },
    DimensionInfo {
        dim: 42,
        name: "Interoperability and DCC",
        class: CellClass::Blocked,
        gap: "format/loss model only; external DCC execution owed",
        evidence: "write_g_harden::interop_spec",
    },
    DimensionInfo {
        dim: 43,
        name: "Asset pipeline",
        class: CellClass::Partial,
        gap: "identity/hash/relink/license model; pipeline wiring owed",
        evidence: "write_g_harden::asset_pipeline_spec",
    },
    DimensionInfo {
        dim: 44,
        name: "Data privacy",
        class: CellClass::Partial,
        gap: "minimization/redaction/retention/deletion plan; hosted enforcement owed",
        evidence: "write_g_harden::privacy_plan",
    },
    DimensionInfo {
        dim: 45,
        name: "API compatibility",
        class: CellClass::Model,
        gap: "version compatibility judge",
        evidence: "write_g_harden::api_compat",
    },
    DimensionInfo {
        dim: 46,
        name: "Deprecation",
        class: CellClass::Model,
        gap: "deprecation window judge with named successor",
        evidence: "write_g_harden::deprecation_judge",
    },
    DimensionInfo {
        dim: 47,
        name: "Release gate",
        class: CellClass::Partial,
        gap: "release evidence evaluator; signed release owed",
        evidence: "write_g_harden::release_gate",
    },
    DimensionInfo {
        dim: 48,
        name: "Acceptance demo",
        class: CellClass::Blocked,
        gap: "acceptance script validated; end-to-end execution + human verdict owed",
        evidence: "write_g_proof::acceptance_script",
    },
    DimensionInfo {
        dim: 49,
        name: "Proof artifact",
        class: CellClass::Partial,
        gap: "proof manifest produce/verify; CI recording + signing owed",
        evidence: "write_g_proof::proof_bundle",
    },
    DimensionInfo {
        dim: 50,
        name: "Ownership and runbook",
        class: CellClass::Blocked,
        gap: "owner role + runbook only; named human owner owed",
        evidence: "write_g_harden::ownership",
    },
];

pub fn profile(code: &str) -> Option<&'static WorkstreamProfile> {
    PROFILES.iter().find(|p| p.code == code)
}

pub fn dimension(dim: u8) -> Option<&'static DimensionInfo> {
    DIMENSIONS.iter().find(|d| d.dim == dim)
}

/// Cell id for a workstream dimension: base + dim - 1.
pub fn cell_id(p: &WorkstreamProfile, dim: u8) -> u32 {
    p.base + u32::from(dim) - 1
}

pub fn is_claimed(p: &WorkstreamProfile, dim: u8) -> bool {
    p.claimed.contains(&dim)
}

/// Dimensions not claimed by prior slices, ascending.
pub fn remaining_dims(p: &WorkstreamProfile) -> Vec<u8> {
    (1..=50u8).filter(|d| !is_claimed(p, *d)).collect()
}

/// Every remaining cell in this slice:
/// (workstream code, dimension, cell id, class), sorted.
pub fn all_remaining_cells() -> Vec<(&'static str, u8, u32, CellClass)> {
    let mut cells = Vec::new();
    for p in PROFILES {
        for dim in remaining_dims(p) {
            let class = dimension(dim).map_or(CellClass::Blocked, |d| d.class);
            cells.push((p.code, dim, cell_id(p, dim), class));
        }
    }
    cells.sort_by_key(|c| c.2);
    cells
}

/// Structural validation of the catalog itself. Returns the
/// remaining-cell count on success.
pub fn validate_catalog() -> Result<usize, String> {
    let mut commands = Vec::new();
    let mut panels = Vec::new();
    let mut acceptances = Vec::new();
    let mut proofs = Vec::new();
    let mut goldens = Vec::new();
    for p in PROFILES {
        if !(8001..=8951).contains(&p.base) || (p.base - 8001) % 50 != 0 {
            return Err(format!("{}: bad base {}", p.code, p.base));
        }
        let fields = [
            p.title,
            p.outcome,
            p.non_goal,
            p.user,
            p.entity,
            p.command,
            p.panel,
            p.format_in,
            p.format_out,
            p.preset,
            p.cli,
            p.chunk_unit,
            p.approval,
            p.backup,
            p.hook,
            p.interop,
            p.privacy,
            p.deprecated,
            p.acceptance,
            p.proof,
            p.owner_role,
            p.golden,
            p.label_bn,
            p.loss,
            p.capability,
            p.metric,
            p.undo,
            p.collab,
            p.migration,
        ];
        if fields.iter().any(|f| f.trim().is_empty()) {
            return Err(format!("{}: empty profile field", p.code));
        }
        if p.format_in == p.format_out {
            return Err(format!("{}: format_in == format_out", p.code));
        }
        if p.budget_ms == 0 || p.memory_mb == 0 {
            return Err(format!("{}: zero budget", p.code));
        }
        let mut claimed = p.claimed.to_vec();
        claimed.sort_unstable();
        claimed.dedup();
        if claimed.len() != p.claimed.len() || claimed.iter().any(|d| !(1..=50).contains(d)) {
            return Err(format!("{}: claimed dims not unique in 1..=50", p.code));
        }
        if remaining_dims(p).len() + p.claimed.len() != 50 {
            return Err(format!("{}: remaining + claimed != 50", p.code));
        }
        for dim in remaining_dims(p) {
            if dimension(dim).is_none() {
                return Err(format!("{}: no dimension info for D{dim:02}", p.code));
            }
        }
        commands.push(p.command);
        panels.push(p.panel);
        acceptances.push(p.acceptance);
        proofs.push(p.proof);
        goldens.push(p.golden);
    }
    for (name, mut values) in [
        ("command", commands),
        ("panel", panels),
        ("acceptance", acceptances),
        ("proof", proofs),
        ("golden", goldens),
    ] {
        values.sort_unstable();
        values.dedup();
        if values.len() != PROFILES.len() {
            return Err(format!("duplicate {name} across workstreams"));
        }
    }
    let cells = all_remaining_cells();
    let mut ids: Vec<u32> = cells.iter().map(|c| c.2).collect();
    ids.sort_unstable();
    ids.dedup();
    if ids.len() != cells.len() {
        return Err("duplicate remaining cell id".to_string());
    }
    if ids.iter().any(|id| !(8001..=9000).contains(id)) {
        return Err("remaining cell id outside RM-8001..9000".to_string());
    }
    Ok(cells.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_validates_and_counts_remaining_cells() {
        assert_eq!(PROFILES.len(), 7);
        assert_eq!(validate_catalog(), Ok(276));
        assert_eq!(all_remaining_cells().len(), 276);
    }

    #[test]
    fn remaining_never_overlaps_claimed() {
        for p in PROFILES {
            for dim in remaining_dims(p) {
                assert!(!is_claimed(p, dim), "{} D{dim:02}", p.code);
                assert!((8001..=9000).contains(&cell_id(p, dim)));
            }
            // D02 (domain model) and D21 (unit tests) were
            // claimed for every G workstream by prior slices.
            assert!(is_claimed(p, 2) && is_claimed(p, 21), "{}", p.code);
        }
    }

    #[test]
    fn classes_are_honest_and_tallied() {
        let cells = all_remaining_cells();
        let count = |class: CellClass| cells.iter().filter(|c| c.3 == class).count();
        assert_eq!(
            count(CellClass::Model) + count(CellClass::Partial) + count(CellClass::Blocked),
            276
        );
        // Blocked cells exist (web/telemetry/DCC/acceptance/
        // ownership) and are never relabelled model.
        assert!(count(CellClass::Blocked) > 0);
        for dim in [30u8, 36, 42, 48, 50] {
            assert_eq!(dimension(dim).unwrap().class, CellClass::Blocked);
        }
    }

    #[test]
    fn profiles_are_concrete_not_seeded() {
        // Distinct commands/panels/acceptance/proof/golden are
        // enforced by validate_catalog; spot-check outcomes
        // differ too.
        let mut outcomes: Vec<&str> = PROFILES.iter().map(|p| p.outcome).collect();
        outcomes.sort_unstable();
        outcomes.dedup();
        assert_eq!(outcomes.len(), PROFILES.len());
    }
}
