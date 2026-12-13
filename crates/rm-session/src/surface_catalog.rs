//! Dimension-surfaces pack (Plan 3, cross-cutting): the
//! workstream x surface-dimension catalog.
//!
//! Phase A write-all: not yet wired into `lib.rs`; Phase B adds
//! the `mod` line and runs CI. Self-contained (std + serde), no
//! I/O, deterministic.
//!
//! Scope: dimensions D04-D08 (command/session API, RMScript API,
//! editor surface, agent/MCP tool, import/export) and D26-D30
//! (documentation, tutorial/example, template/preset, CLI
//! surface, web runtime surface) from
//! `analysis/plan-3/00-dimensions.md`, applied to all 160
//! workstreams (domains A-H, 20 each, RM-2001..RM-10000).
//! That is 160 x 10 = 1600 cells. This module is the single
//! catalog those cells are computed from; the sibling
//! `surface_*` modules define the descriptor model each cell
//! must satisfy. A catalog entry is a *contract*, not proof a
//! surface exists: every cell starts `ModelOnly` and only
//! Phase B wiring + CI + a registry/editor/CLI cross-check may
//! promote it (see `surface_matrix`).
#![allow(dead_code)]

use serde::{Deserialize, Serialize};

pub const SURFACE_SCHEMA_VERSION: u32 = 1;
pub const WORKSTREAM_COUNT: usize = 160;
pub const SURFACE_DIMENSION_COUNT: usize = 10;
pub const SURFACE_CELL_COUNT: usize = WORKSTREAM_COUNT * SURFACE_DIMENSION_COUNT;

/// The ten surface dimensions this pack models.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SurfaceDimension {
    /// D04 command and session API.
    Command,
    /// D05 RMScript API.
    Script,
    /// D06 editor surface.
    Editor,
    /// D07 agent and MCP tool.
    Mcp,
    /// D08 import and export.
    ImportExport,
    /// D26 documentation.
    Docs,
    /// D27 tutorial and example.
    Tutorial,
    /// D28 template and preset.
    Template,
    /// D29 CLI surface.
    Cli,
    /// D30 web runtime surface.
    Web,
}

impl SurfaceDimension {
    pub const ALL: [SurfaceDimension; SURFACE_DIMENSION_COUNT] = [
        SurfaceDimension::Command,
        SurfaceDimension::Script,
        SurfaceDimension::Editor,
        SurfaceDimension::Mcp,
        SurfaceDimension::ImportExport,
        SurfaceDimension::Docs,
        SurfaceDimension::Tutorial,
        SurfaceDimension::Template,
        SurfaceDimension::Cli,
        SurfaceDimension::Web,
    ];

    /// Plan 3 dimension number (4..=8, 26..=30).
    pub const fn number(&self) -> u32 {
        match self {
            SurfaceDimension::Command => 4,
            SurfaceDimension::Script => 5,
            SurfaceDimension::Editor => 6,
            SurfaceDimension::Mcp => 7,
            SurfaceDimension::ImportExport => 8,
            SurfaceDimension::Docs => 26,
            SurfaceDimension::Tutorial => 27,
            SurfaceDimension::Template => 28,
            SurfaceDimension::Cli => 29,
            SurfaceDimension::Web => 30,
        }
    }

    pub const fn code(&self) -> &'static str {
        match self {
            SurfaceDimension::Command => "D04",
            SurfaceDimension::Script => "D05",
            SurfaceDimension::Editor => "D06",
            SurfaceDimension::Mcp => "D07",
            SurfaceDimension::ImportExport => "D08",
            SurfaceDimension::Docs => "D26",
            SurfaceDimension::Tutorial => "D27",
            SurfaceDimension::Template => "D28",
            SurfaceDimension::Cli => "D29",
            SurfaceDimension::Web => "D30",
        }
    }

    pub const fn title(&self) -> &'static str {
        match self {
            SurfaceDimension::Command => "Command and session API",
            SurfaceDimension::Script => "RMScript API",
            SurfaceDimension::Editor => "Editor surface",
            SurfaceDimension::Mcp => "Agent and MCP tool",
            SurfaceDimension::ImportExport => "Import and export",
            SurfaceDimension::Docs => "Documentation",
            SurfaceDimension::Tutorial => "Tutorial and example",
            SurfaceDimension::Template => "Template and preset",
            SurfaceDimension::Cli => "CLI surface",
            SurfaceDimension::Web => "Web runtime surface",
        }
    }

    /// Required proof, verbatim intent of 00-dimensions.md.
    pub const fn required_proof(&self) -> &'static str {
        match self {
            SurfaceDimension::Command => "Typed commands, results, events, and undo behavior.",
            SurfaceDimension::Script => "Typed script surface with examples and capability checks.",
            SurfaceDimension::Editor => "Panel, inspector, overlay, or interaction contract.",
            SurfaceDimension::Mcp => {
                "Tool schema, preconditions, result shape, and approval gates."
            }
            SurfaceDimension::ImportExport => {
                "Supported formats, loss reporting, and round-trip behavior."
            }
            SurfaceDimension::Docs => "Reference, task guide, limitations, and examples.",
            SurfaceDimension::Tutorial => "Small end-to-end use case a new user can run.",
            SurfaceDimension::Template => {
                "Reusable project, scene, rig, material, or workflow starting point."
            }
            SurfaceDimension::Cli => "Scriptable command with machine-readable output.",
            SurfaceDimension::Web => "Browser behavior, feature tier, and fallbacks.",
        }
    }

    pub fn from_number(number: u32) -> Option<SurfaceDimension> {
        SurfaceDimension::ALL
            .iter()
            .copied()
            .find(|d| d.number() == number)
    }
}

/// One Plan 3 workstream (e.g. C04 materials and PBR).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Workstream {
    /// Domain letter 'A'..='H'.
    pub domain: char,
    /// 1..=20 within the domain.
    pub index: u32,
    /// snake_case slug, unique across the catalog; the stem
    /// every generated surface name derives from.
    pub slug: &'static str,
    pub title: &'static str,
}

impl Workstream {
    /// First RM number of the workstream's 50-cell range.
    pub const fn base_rm(&self) -> u32 {
        let domain_offset = (self.domain as u32) - ('A' as u32);
        2001 + domain_offset * 1000 + (self.index - 1) * 50
    }

    /// "C04"-style code.
    pub fn code(&self) -> String {
        format!("{}{:02}", self.domain, self.index)
    }

    /// RM number of this workstream x dimension cell.
    pub const fn cell_rm(&self, dimension: SurfaceDimension) -> u32 {
        self.base_rm() + dimension.number() - 1
    }
}

const fn ws(domain: char, index: u32, slug: &'static str, title: &'static str) -> Workstream {
    Workstream {
        domain,
        index,
        slug,
        title,
    }
}

/// All 160 workstreams, transcribed from
/// `analysis/plan-3/01..08-*.md` in domain/index order.
pub const WORKSTREAMS: [Workstream; WORKSTREAM_COUNT] = [
    // A — Agentic Studio & Autonomy (RM-2001..3000)
    ws(
        'A',
        1,
        "agent_skill_routing",
        "Agent skill routing and discovery",
    ),
    ws('A', 2, "agent_intent", "Natural-language production intent"),
    ws('A', 3, "agent_planning", "Agent planning and decomposition"),
    ws('A', 4, "agent_commands", "Typed command synthesis"),
    ws(
        'A',
        5,
        "agent_script_repair",
        "RMScript generation and repair",
    ),
    ws(
        'A',
        6,
        "agent_grounding",
        "Visual grounding and reference analysis",
    ),
    ws(
        'A',
        7,
        "agent_scene_reasoning",
        "Scene inspection and reasoning",
    ),
    ws('A', 8, "agent_rig_reasoning", "Rig and animation reasoning"),
    ws('A', 9, "agent_critique", "Preview critique and iteration"),
    ws('A', 10, "agent_coordination", "Multi-agent coordination"),
    ws(
        'A',
        11,
        "agent_memory",
        "Agent memory and session continuity",
    ),
    ws('A', 12, "agent_approval", "Human approval and intervention"),
    ws(
        'A',
        13,
        "agent_safety",
        "Agent safety and prompt-injection defense",
    ),
    ws('A', 14, "agent_eval", "Agent evaluation and benchmarks"),
    ws('A', 15, "agent_observability", "Agent tool observability"),
    ws('A', 16, "agent_qa", "Autonomous QA and regression triage"),
    ws(
        'A',
        17,
        "agent_asset_research",
        "Agent-driven asset research and licensing",
    ),
    ws(
        'A',
        18,
        "agent_scheduling",
        "Agent-driven production scheduling",
    ),
    ws('A', 19, "agent_handoff", "Agent handoff and documentation"),
    ws(
        'A',
        20,
        "agent_marketplace",
        "Agent marketplace and skill packaging",
    ),
    // B — RMScript & Runtime (RM-3001..4000)
    ws('B', 1, "script_grammar", "Language grammar"),
    ws('B', 2, "script_types", "Type system"),
    ws('B', 3, "script_stdlib", "Standard library"),
    ws('B', 4, "script_scene_api", "Scene API"),
    ws('B', 5, "script_animation_api", "Animation API"),
    ws('B', 6, "script_rigging_api", "Rigging API"),
    ws('B', 7, "script_asset_api", "Asset API"),
    ws('B', 8, "script_editor_api", "UI and editor API"),
    ws('B', 9, "script_reactive", "Reactive state"),
    ws('B', 10, "script_events", "Event system"),
    ws('B', 11, "script_scheduler", "Deterministic scheduler"),
    ws('B', 12, "script_sandbox", "Sandbox and capabilities"),
    ws('B', 13, "script_packages", "Package manager"),
    ws('B', 14, "script_compiler", "Compiler optimization"),
    ws('B', 15, "script_vm_perf", "VM performance"),
    ws('B', 16, "script_debugger", "Debugger"),
    ws('B', 17, "script_profiler", "Profiler"),
    ws('B', 18, "script_language_server", "Language server"),
    ws('B', 19, "script_testing", "Testing framework"),
    ws(
        'B',
        20,
        "script_compat",
        "Language evolution and compatibility",
    ),
    // C — 3D Engine & Rendering (RM-4001..5000)
    ws('C', 1, "scene_graph", "Scene graph"),
    ws('C', 2, "transform_hierarchy", "Transform hierarchy"),
    ws('C', 3, "geometry_mesh", "Geometry and mesh"),
    ws('C', 4, "materials_pbr", "Materials and PBR"),
    ws('C', 5, "textures_samplers", "Textures and samplers"),
    ws('C', 6, "lighting", "Lighting"),
    ws('C', 7, "shadows", "Shadows"),
    ws('C', 8, "cameras", "Cameras"),
    ws('C', 9, "culling_lod", "Culling and LOD"),
    ws('C', 10, "instancing_batching", "Instancing and batching"),
    ws('C', 11, "render_graph", "Render graph"),
    ws('C', 12, "webgpu_backend", "WebGPU backend"),
    ws('C', 13, "webgl2_fallback", "WebGL2 fallback"),
    ws('C', 14, "post_processing", "Post-processing"),
    ws('C', 15, "color_management", "Color management"),
    ws('C', 16, "particles_effects", "Particles and effects"),
    ws('C', 17, "terrain_environment", "Terrain and environment"),
    ws('C', 18, "text_overlays", "Text and 2D overlays"),
    ws('C', 19, "render_perf_memory", "Performance and GPU memory"),
    ws('C', 20, "renderer_verification", "Renderer verification"),
    // D — Rigging, Animation & Simulation (RM-5001..6000)
    ws('D', 1, "skeleton_model", "Skeleton model"),
    ws('D', 2, "skinning", "Skinning"),
    ws('D', 3, "control_rigs", "Rig builder and control rigs"),
    ws('D', 4, "auto_rigging", "Auto-rigging"),
    ws('D', 5, "ik_constraints", "IK and constraints"),
    ws('D', 6, "retargeting", "Retargeting"),
    ws('D', 7, "facial_rig", "Facial rig"),
    ws('D', 8, "lip_sync", "Lip-sync and visemes"),
    ws('D', 9, "locomotion", "Locomotion"),
    ws('D', 10, "anim_state_machines", "State machines"),
    ws('D', 11, "timeline_clips", "Timeline and clips"),
    ws('D', 12, "curve_editor", "Curve editor"),
    ws('D', 13, "procedural_animation", "Procedural animation"),
    ws('D', 14, "crowds", "Crowds"),
    ws('D', 15, "physics_rigid_bodies", "Physics rigid bodies"),
    ws('D', 16, "cloth_hair", "Cloth and hair"),
    ws(
        'D',
        17,
        "sim_particles_destruction",
        "Particles and destruction",
    ),
    ws('D', 18, "sim_caching", "Simulation caching"),
    ws(
        'D',
        19,
        "anim_compression_export",
        "Animation compression and export",
    ),
    ws('D', 20, "character_validation", "Character validation"),
    // E — Editor & HCI (RM-6001..7000)
    ws('E', 1, "editor_viewport", "Viewport"),
    ws('E', 2, "editor_outliner", "Scene outliner"),
    ws('E', 3, "editor_inspector", "Inspector"),
    ws('E', 4, "editor_timeline", "Timeline"),
    ws('E', 5, "editor_curve_editor", "Curve editor"),
    ws('E', 6, "editor_material_graph", "Material graph"),
    ws('E', 7, "editor_rig_editor", "Rig editor"),
    ws('E', 8, "editor_asset_browser", "Asset browser"),
    ws('E', 9, "editor_script_ide", "Script IDE"),
    ws('E', 10, "editor_console_debugger", "Console and debugger"),
    ws('E', 11, "editor_command_palette", "Command palette"),
    ws('E', 12, "editor_undo_history", "Undo and history"),
    ws('E', 13, "editor_autosave_recovery", "Autosave and recovery"),
    ws('E', 14, "editor_workspace_layout", "Workspace and layout"),
    ws('E', 15, "editor_accessibility", "Accessibility"),
    ws('E', 16, "editor_localization", "Localization"),
    ws('E', 17, "editor_collab_review", "Collaboration and review"),
    ws('E', 18, "editor_perf_ux", "Performance and UX"),
    ws('E', 19, "editor_plugin_ui", "Plugin UI"),
    ws(
        'E',
        20,
        "editor_testing_telemetry",
        "Editor testing and telemetry",
    ),
    // F — Web, XR & Real-time Runtime (RM-7001..8000)
    ws('F', 1, "web_wasm_core", "WASM core"),
    ws('F', 2, "web_webgpu_runtime", "WebGPU runtime"),
    ws('F', 3, "web_webgl2_fallback", "WebGL2 fallback"),
    ws('F', 4, "web_js_ts_api", "JS/TS API"),
    ws('F', 5, "web_embed_player", "Embed/player"),
    ws('F', 6, "web_browser_editor", "Browser editor"),
    ws('F', 7, "web_asset_delivery", "Asset delivery"),
    ws('F', 8, "web_storage_caching", "Storage and caching"),
    ws('F', 9, "web_workers", "Web workers"),
    ws('F', 10, "web_mobile_perf", "Mobile performance"),
    ws('F', 11, "web_accessibility", "Web accessibility"),
    ws('F', 12, "web_security_csp", "Security and CSP"),
    ws('F', 13, "web_threejs_migration", "Three.js migration"),
    ws(
        'F',
        14,
        "web_framework_adapters",
        "React/Vue/Svelte adapters",
    ),
    ws('F', 15, "web_realtime_interaction", "Real-time interaction"),
    ws('F', 16, "web_xr", "XR and WebXR"),
    ws('F', 17, "web_audio_video", "Web audio/video"),
    ws('F', 18, "web_live_streaming", "Live streaming"),
    ws('F', 19, "web_testing_matrix", "Web testing and matrix"),
    ws(
        'F',
        20,
        "web_deployment_observability",
        "Web deployment and observability",
    ),
    // G — Production Pipeline & Cloud (RM-8001..9000)
    ws('G', 1, "pipeline_asset_ingestion", "Asset ingestion"),
    ws('G', 2, "pipeline_dcc_interchange", "DCC interchange"),
    ws('G', 3, "pipeline_project_format", "Project format"),
    ws(
        'G',
        4,
        "pipeline_versioning_merge",
        "Versioning, diff, merge",
    ),
    ws('G', 5, "pipeline_review_approval", "Review and approval"),
    ws('G', 6, "pipeline_job_queue", "Job queue"),
    ws('G', 7, "pipeline_worker_fleet", "Worker fleet"),
    ws('G', 8, "pipeline_distributed_render", "Distributed render"),
    ws('G', 9, "pipeline_artifact_storage", "Artifact storage"),
    ws('G', 10, "pipeline_cost_budget", "Cost and budget"),
    ws('G', 11, "pipeline_multi_tenant", "Multi-tenant"),
    ws('G', 12, "pipeline_secrets_sandbox", "Secrets and sandbox"),
    ws(
        'G',
        13,
        "pipeline_observability_sre",
        "Observability and SRE",
    ),
    ws('G', 14, "pipeline_backup_recovery", "Backup and recovery"),
    ws(
        'G',
        15,
        "pipeline_encoding_finishing",
        "Encoding and finishing",
    ),
    ws('G', 16, "pipeline_audio_subtitles", "Audio and subtitles"),
    ws(
        'G',
        17,
        "pipeline_delivery_publishing",
        "Delivery and publishing",
    ),
    ws(
        'G',
        18,
        "pipeline_compliance_licensing",
        "Compliance and licensing",
    ),
    ws('G', 19, "pipeline_automation", "Pipeline automation"),
    ws(
        'G',
        20,
        "pipeline_production_acceptance",
        "Production acceptance",
    ),
    // H — Trust, Ecosystem & Business (RM-9001..10000)
    ws(
        'H',
        1,
        "trust_security_architecture",
        "Security architecture",
    ),
    ws('H', 2, "trust_supply_chain", "Supply chain"),
    ws('H', 3, "trust_release_engineering", "Release engineering"),
    ws('H', 4, "trust_documentation", "Documentation"),
    ws('H', 5, "trust_templates_examples", "Templates and examples"),
    ws('H', 6, "trust_plugin_sdk", "Plugin SDK"),
    ws('H', 7, "trust_marketplace", "Marketplace"),
    ws('H', 8, "trust_partner_integrations", "Partner integrations"),
    ws(
        'H',
        9,
        "trust_community_governance",
        "Community and governance",
    ),
    ws(
        'H',
        10,
        "trust_support_operations",
        "Support and operations",
    ),
    ws(
        'H',
        11,
        "trust_licensing_business",
        "Licensing and business model",
    ),
    ws(
        'H',
        12,
        "trust_benchmarking_showcases",
        "Benchmarking and showcases",
    ),
    ws(
        'H',
        13,
        "trust_compatibility_matrix",
        "Compatibility matrix",
    ),
    ws('H', 14, "trust_migration_services", "Migration services"),
    ws(
        'H',
        15,
        "trust_training_certification",
        "Training and certification",
    ),
    ws(
        'H',
        16,
        "trust_accessibility_localization",
        "Accessibility and localization",
    ),
    ws('H', 17, "trust_data_privacy", "Data privacy"),
    ws('H', 18, "trust_incident_response", "Incident response"),
    ws('H', 19, "trust_adoption_metrics", "Adoption metrics"),
    ws(
        'H',
        20,
        "trust_long_horizon_research",
        "Long-horizon research",
    ),
];

pub fn workstream(domain: char, index: u32) -> Option<&'static Workstream> {
    WORKSTREAMS
        .iter()
        .find(|w| w.domain == domain && w.index == index)
}

pub fn workstream_by_slug(slug: &str) -> Option<&'static Workstream> {
    WORKSTREAMS.iter().find(|w| w.slug == slug)
}

/// Reverse-map an RM number to its surface cell, if it is one.
/// Non-surface dimensions (e.g. D01) return `None` honestly
/// rather than snapping to the nearest surface.
pub fn cell_for_rm(rm: u32) -> Option<(&'static Workstream, SurfaceDimension)> {
    if !(2001..=10000).contains(&rm) {
        return None;
    }
    let offset = rm - 2001;
    let domain = (b'A' + (offset / 1000) as u8) as char;
    let within = offset % 1000;
    let index = within / 50 + 1;
    let dimension = SurfaceDimension::from_number(within % 50 + 1)?;
    Some((workstream(domain, index)?, dimension))
}

/// Structural validation of the catalog itself. Returns every
/// problem found (empty = valid): ordering, uniqueness of
/// slugs/codes, slug shape, contiguous RM coverage.
pub fn validate_catalog() -> Vec<String> {
    let mut problems = Vec::new();
    let mut slugs: Vec<&str> = Vec::new();
    for (position, w) in WORKSTREAMS.iter().enumerate() {
        let expected_domain = (b'A' + (position / 20) as u8) as char;
        let expected_index = (position % 20) as u32 + 1;
        if w.domain != expected_domain || w.index != expected_index {
            problems.push(format!(
                "position {position}: expected {expected_domain}{expected_index:02}, found {}",
                w.code()
            ));
        }
        if slugs.contains(&w.slug) {
            problems.push(format!("duplicate slug {}", w.slug));
        }
        slugs.push(w.slug);
        if w.slug.is_empty()
            || !w
                .slug
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
            || w.slug.starts_with('_')
            || w.slug.ends_with('_')
            || w.slug.contains("__")
        {
            problems.push(format!("slug {} is not clean snake_case", w.slug));
        }
        if w.title.trim().is_empty() {
            problems.push(format!("{} has an empty title", w.code()));
        }
        // Base ranges tile RM-2001..10000 with no gaps/overlaps.
        if w.base_rm() != 2001 + position as u32 * 50 {
            problems.push(format!("{} base {} breaks tiling", w.code(), w.base_rm()));
        }
    }
    problems
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_is_structurally_valid() {
        assert_eq!(validate_catalog(), Vec::<String>::new());
        assert_eq!(WORKSTREAMS.len(), 160);
        assert_eq!(SURFACE_CELL_COUNT, 1600);
    }

    #[test]
    fn cell_rm_math_matches_plan_examples() {
        // A01 base 2001; D04 is the 4th cell of the range.
        assert_eq!(
            workstream('A', 1)
                .unwrap()
                .cell_rm(SurfaceDimension::Command),
            2004
        );
        // C04 materials: base 4001 + 3*50 = 4151; D08 -> 4158.
        assert_eq!(workstream('C', 4).unwrap().base_rm(), 4151);
        assert_eq!(
            workstream('C', 4)
                .unwrap()
                .cell_rm(SurfaceDimension::ImportExport),
            4158
        );
        // H20 x D30 is the last surface cell: 9951 + 29.
        assert_eq!(
            workstream('H', 20).unwrap().cell_rm(SurfaceDimension::Web),
            9980
        );
    }

    #[test]
    fn rm_reverse_mapping_round_trips_and_rejects_non_surface() {
        for w in WORKSTREAMS.iter() {
            for d in SurfaceDimension::ALL {
                let (found_w, found_d) = cell_for_rm(w.cell_rm(d)).unwrap();
                assert_eq!(found_w.slug, w.slug);
                assert_eq!(found_d, d);
            }
        }
        assert!(cell_for_rm(2001).is_none()); // D01, not a surface
        assert!(cell_for_rm(2025).is_none()); // D25 CI gate
        assert!(cell_for_rm(2000).is_none());
        assert!(cell_for_rm(10001).is_none());
    }

    #[test]
    fn dimension_codes_and_proof_are_complete() {
        let codes: Vec<&str> = SurfaceDimension::ALL.iter().map(|d| d.code()).collect();
        assert_eq!(
            codes,
            ["D04", "D05", "D06", "D07", "D08", "D26", "D27", "D28", "D29", "D30"]
        );
        for d in SurfaceDimension::ALL {
            assert!(!d.required_proof().is_empty());
            assert_eq!(SurfaceDimension::from_number(d.number()), Some(d));
        }
        assert_eq!(SurfaceDimension::from_number(9), None);
    }

    #[test]
    fn slug_lookup_and_codes() {
        assert_eq!(workstream_by_slug("materials_pbr").unwrap().code(), "C04");
        assert_eq!(workstream_by_slug("nope"), None);
        assert_eq!(workstream('Z', 1), None);
        assert_eq!(workstream('A', 21), None);
    }
}
