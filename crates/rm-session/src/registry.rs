//! Shared command registry (Wave 17; RM-1552 shared command
//! registry, RM-1597 command history/activity, RM-1600 no
//! UI-only mutations bypassing the session command layer).
//!
//! [`COMMAND_REGISTRY`] is the single source of truth for every
//! command `dispatch_command` accepts: category, whether it can
//! mutate state, whether successful calls are recorded in the
//! crash-recovery journal (or why they are excluded), the
//! strongest capability it may require, its approval class for
//! UI confirmation dialogs (RM-1582), and a description. The
//! editor UI, the MCP tool catalog, and the journal allowlist
//! all derive from — or are test-checked against — this table,
//! so a new dispatch arm without a registry entry fails tests
//! instead of silently becoming an unjournaled mutation.
//!
//! Classification rules, audited against the handlers:
//! - `mutating`: the command can change project, session,
//!   sidecar, job, debug-session, or filesystem state.
//!   Conditional commands (`viewport_state` set/reset,
//!   `rig_auto` apply=true, `script_debug_stop` apply=true)
//!   count as mutating.
//! - `capability`: the strongest scope the handler may
//!   `require` — conditional commands report their write path
//!   even though their read path needs only read. `none` means
//!   the handler is deliberately ungated today (session-local
//!   selection/playhead, job cancel, project close); that is
//!   recorded honestly rather than inventing a gate.
//! - `approval`: `destructive` (deletes, discards, overwrites,
//!   or arbitrary code execution), `expensive` (long render
//!   jobs), `final_delivery` (writes a deliverable artifact).
//!   `confirm_arg` names the existing confirmation argument
//!   where the handler already enforces one; destructive
//!   commands without one are undoable edits, and the registry
//!   lets the UI ask before dispatch instead.

use serde::Serialize;
use serde_json::{json, Value};

use crate::{arg_bool, arg_str_opt, invalid, SessionManager, SessionResult};

/// Strongest capability scope a command may require.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CapabilityClass {
    /// Deliberately ungated in dispatch today.
    None,
    Read,
    Write,
    Export,
}

impl CapabilityClass {
    pub const fn as_str(&self) -> &'static str {
        match self {
            CapabilityClass::None => "none",
            CapabilityClass::Read => "read",
            CapabilityClass::Write => "write",
            CapabilityClass::Export => "export",
        }
    }
}

/// Approval-dialog class for a command (RM-1582).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ApprovalClass {
    None,
    Destructive,
    Expensive,
    FinalDelivery,
}

impl ApprovalClass {
    pub const fn as_str(&self) -> &'static str {
        match self {
            ApprovalClass::None => "none",
            ApprovalClass::Destructive => "destructive",
            ApprovalClass::Expensive => "expensive",
            ApprovalClass::FinalDelivery => "final_delivery",
        }
    }
}

/// Why a command is excluded from the crash-recovery journal.
/// Every non-journaled command carries exactly one reason;
/// journaled commands carry none.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum JournalExclusion {
    /// Pure query: replaying it would change nothing.
    ReadOnly,
    /// Async job control/status: jobs do not survive a crash
    /// and must not restart silently during recovery.
    JobControl,
    /// Produces a file artifact (render, export, thumbnail,
    /// snapshot record): recovery must not regenerate or
    /// duplicate artifacts.
    Artifact,
    /// Executes caller code (`plugin_run`); mutating session
    /// commands it makes are journaled individually instead.
    CodeExec,
    /// Stateful debugger session; not replayable. Edits a
    /// debug stop applies are journaled as `edit_apply_batch`.
    DebugSession,
}

impl JournalExclusion {
    pub const fn as_str(&self) -> &'static str {
        match self {
            JournalExclusion::ReadOnly => "read_only",
            JournalExclusion::JobControl => "job_control",
            JournalExclusion::Artifact => "artifact",
            JournalExclusion::CodeExec => "code_exec",
            JournalExclusion::DebugSession => "debug_session",
        }
    }
}

/// One registry row: everything the UI, MCP layer, and journal
/// need to know about a session command.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct CommandInfo {
    pub name: &'static str,
    pub category: &'static str,
    pub mutating: bool,
    pub journaled: bool,
    pub capability: CapabilityClass,
    pub approval: ApprovalClass,
    /// Existing confirmation argument the handler enforces
    /// (e.g. `confirm_overwrite`), when there is one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub confirm_arg: Option<&'static str>,
    /// Journal exclusion reason; `None` iff `journaled`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub journal_exclusion: Option<JournalExclusion>,
    pub description: &'static str,
}

#[allow(clippy::too_many_arguments)]
const fn cmd(
    name: &'static str,
    category: &'static str,
    mutating: bool,
    journaled: bool,
    capability: CapabilityClass,
    approval: ApprovalClass,
    confirm_arg: Option<&'static str>,
    journal_exclusion: Option<JournalExclusion>,
    description: &'static str,
) -> CommandInfo {
    CommandInfo {
        name,
        category,
        mutating,
        journaled,
        capability,
        approval,
        confirm_arg,
        journal_exclusion,
        description,
    }
}

/// Every dispatchable session command, in dispatch order.
pub const COMMAND_REGISTRY: &[CommandInfo] = &[
    cmd("project_open", "project", true, true, CapabilityClass::Read, ApprovalClass::None, None, None, "Open a project directory or .ron file in the session"),
    cmd("project_create", "project", true, true, CapabilityClass::Write, ApprovalClass::None, None, None, "Create a new scaffold project (refuses a non-empty directory) and open it"),
    cmd("project_close", "project", true, true, CapabilityClass::None, ApprovalClass::Destructive, Some("confirm_discard"), None, "Close the open project; dirty sessions need confirm_discard"),
    cmd("project_state", "project", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Session state: summary (default) or full project model"),
    cmd("project_validate", "project", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Structural + asset validation report for the open project"),
    cmd("command_registry", "registry", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Shared command registry: every session command with category, mutating/journaled flags, capability, approval class and description (RM-1552/1597/1600)"),
    cmd("project_save", "project", true, true, CapabilityClass::Write, ApprovalClass::None, None, None, "Atomically save the project back to its RON file"),
    cmd("project_save_as", "project", true, true, CapabilityClass::Write, ApprovalClass::Destructive, None, None, "Save into another directory; copy_assets copies referenced asset files"),
    cmd("scene_summary", "project", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Objects, characters, camera, layers and counts"),
    cmd("timeline_summary", "project", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Action/audio/dialogue/layer tracks with overlap warnings"),
    cmd("asset_list", "project", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Referenced assets with existence, size and SHA-256"),
    cmd("asset_inspect", "project", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Inspect a GLB/glTF asset: joints, clips, meshes, materials"),
    cmd("asset_probe", "assets", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Probe any asset: format/kind/support/hash + image/audio/font/video/scene metadata (Wave 18)"),
    cmd("asset_matrix", "assets", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Interchange matrix: format x feature x fidelity, honest subsets and typed-unsupported rows"),
    cmd("asset_import_plan", "assets", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Staged import plan for paths[]: import/dedupe/conflict/quarantine with warnings, no writes"),
    cmd("asset_import", "assets", true, true, CapabilityClass::Write, ApprovalClass::None, None, None, "Execute import: atomic copy into assets/, content-hash dedupe, quarantine malformed, inventory+license metadata (author/license/attribution/resolve_conflicts)"),
    cmd("asset_relink", "assets", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Ranked relink candidates for a missing asset under search dir (hash > name > stem)"),
    cmd("asset_replace", "assets", true, true, CapabilityClass::Write, ApprovalClass::Destructive, Some("confirm_replace"), None, "Replace an asset file in place (confirm_replace): validates format, bumps revision, provenance recorded"),
    cmd("asset_deps", "assets", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Asset dependency graph: referenced-by map, missing/modified/uninventoried"),
    cmd("asset_credits", "assets", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Credits manifest + markdown grouped by license with attribution warnings"),
    cmd("asset_preflight", "assets", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Missing/broken-reference preflight: pass only when nothing missing or modified"),
    cmd("asset_usage", "assets", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Usage report incl. unreferenced assets (reported, never auto-deleted)"),
    cmd("asset_export_scene", "assets", true, false, CapabilityClass::Export, ApprovalClass::FinalDelivery, None, Some(JournalExclusion::Artifact), "Export project scene to glb/obj/usda with reimport verification counts"),
    cmd("asset_import_scene", "assets", true, false, CapabilityClass::Write, ApprovalClass::None, None, Some(JournalExclusion::Artifact), "Import a scene file (glTF/OBJ/USD/STL/PLY) as a new renderable project directory"),
    cmd("asset_pack", "assets", true, false, CapabilityClass::Export, ApprovalClass::FinalDelivery, None, Some(JournalExclusion::Artifact), "Pack project into deterministic ustar package with hash manifest"),
    cmd("asset_unpack", "assets", true, false, CapabilityClass::Write, ApprovalClass::Destructive, Some("confirm_unpack"), Some(JournalExclusion::Artifact), "Unpack a project package (confirm_unpack): traversal/link/bomb rejected, hashes verified"),
    cmd("web_capabilities", "web", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Web runtime capability report for browser flags (webgpu/webgl2/workers/storage): tier, features, limits (Wave 19)"),
    cmd("web_bundle_plan", "web", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Dry-run web bundle plan for the open project: files, assets, sizes, tier order; writing stays in CLI export-web"),
    cmd("web_embed_code", "web", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Iframe embed code + postMessage protocol summary for a deployed bundle URL"),
    cmd("web_three_convert", "web", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Convert a Three.js scene JSON subset to RustMotion RON with migration report (F13, Adoption Wave 8)"),
    cmd("adoption_metrics", "trust", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Adoption metrics measured from the core-feature inventory; no telemetry collected (H19, Adoption Wave 8)"),
    cmd("research_scan", "trust", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Scan untrusted research text for instruction-injection signals; signals are reported, never acted on (H20, Adoption Wave 8)"),
    cmd("finish_profiles", "finishing", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Delivery profiles/presets, loudness targets, production templates and output invariants (Wave 20)"),
    cmd("finish_caption_qa", "finishing", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Caption QA: reading speed, overlap, line length, safe area, missing glyphs in bundled font stack"),
    cmd("finish_audio_qa", "finishing", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Finished-mix audio QA: BS.1770 loudness, true peak, clipping, silence, DC offset, stems, ducking"),
    cmd("finish_preflight", "finishing", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Delivery preflight for a preset: camera/font/audio/caption/output checks"),
    cmd("finish_plan", "finishing", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Batch export plan: presets x languages x range with output paths (no writes)"),
    cmd("finish_verify", "finishing", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Verify a finished output file: probe expectations, full decode, loudness readback"),
    cmd("finish_export", "finishing", true, false, CapabilityClass::Export, ApprovalClass::FinalDelivery, Some("confirm_overwrite"), Some(JournalExclusion::Artifact), "Start a finishing export job: preset + range/scene/shot + camera, finished audio, soft subtitles, chapters, encode, verification; poll job_status"),
    cmd("examples_list", "project", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "List example projects under a root directory"),
    cmd("edit_apply", "edit", true, true, CapabilityClass::Write, ApprovalClass::None, None, None, "Apply one typed edit (see docs/MCP.md for the Edit JSON shapes); validated before commit"),
    cmd("edit_apply_batch", "edit", true, true, CapabilityClass::Write, ApprovalClass::None, None, None, "Apply typed edits atomically as one undo step; any failure leaves state untouched"),
    cmd("undo", "edit", true, true, CapabilityClass::Write, ApprovalClass::None, None, None, "Undo the last edit or batch"),
    cmd("redo", "edit", true, true, CapabilityClass::Write, ApprovalClass::None, None, None, "Redo the last undone edit"),
    cmd("selection_set", "session", true, true, CapabilityClass::None, ApprovalClass::None, None, None, "Set the session selection (kind: object|character|layer|action|audio|dialogue|cue)"),
    cmd("playhead_set", "session", true, true, CapabilityClass::None, ApprovalClass::None, None, None, "Move the session playhead to an exact frame"),
    cmd("preview_frame", "render", true, false, CapabilityClass::Export, ApprovalClass::None, None, Some(JournalExclusion::Artifact), "Render one exact frame; returns an MCP image block plus metadata"),
    cmd("preview_start", "render", true, false, CapabilityClass::Export, ApprovalClass::Expensive, None, Some(JournalExclusion::JobControl), "Start a cancellable asynchronous preview job"),
    cmd("render_frames", "render", true, false, CapabilityClass::Export, ApprovalClass::Expensive, None, Some(JournalExclusion::JobControl), "Start a job rendering a frame range to PNGs plus render-manifest.json"),
    cmd("export_mp4", "render", true, false, CapabilityClass::Export, ApprovalClass::FinalDelivery, Some("confirm_overwrite"), Some(JournalExclusion::Artifact), "Start an MP4 export job (audio mix + frames + FFmpeg + probe validation); poll job_status"),
    cmd("job_status", "job", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::JobControl), "Job status, progress, result or structured error"),
    cmd("job_cancel", "job", true, false, CapabilityClass::None, ApprovalClass::None, None, Some(JournalExclusion::JobControl), "Request cooperative cancellation of a running job"),
    cmd("preview_cancel", "render", true, false, CapabilityClass::None, ApprovalClass::None, None, Some(JournalExclusion::JobControl), "Alias of job_cancel for preview jobs"),
    cmd("job_events", "job", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::JobControl), "Session event log plus current job progress snapshots"),
    cmd("subtitles_export", "audio", true, false, CapabilityClass::Export, ApprovalClass::FinalDelivery, Some("confirm_overwrite"), Some(JournalExclusion::Artifact), "Export subtitles as SRT, VTT or JSON"),
    cmd("audio_mix", "audio", true, false, CapabilityClass::Export, ApprovalClass::FinalDelivery, Some("confirm_overwrite"), Some(JournalExclusion::Artifact), "Mix the project audio timeline to a deterministic WAV"),
    cmd("audio_analyze", "audio", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Peak/RMS/clipping analysis of the project audio mix"),
    cmd("comments_list", "collab", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "List review comments from the open project's comments.json sidecar (filter status open|resolved, author, assignee) plus approvals"),
    cmd("comment_add", "collab", true, true, CapabilityClass::Write, ApprovalClass::None, None, None, "Add a review comment anchored to a frame, entity UID, and/or frame range; @mentions are parsed"),
    cmd("comment_reply", "collab", true, true, CapabilityClass::Write, ApprovalClass::None, None, None, "Reply to a review comment"),
    cmd("comment_resolve", "collab", true, true, CapabilityClass::Write, ApprovalClass::None, None, None, "Resolve a review comment (idempotent)"),
    cmd("comment_reopen", "collab", true, true, CapabilityClass::Write, ApprovalClass::None, None, None, "Reopen a resolved review comment"),
    cmd("comment_assign", "collab", true, true, CapabilityClass::Write, ApprovalClass::None, None, None, "Assign or unassign (assignee null) a review comment"),
    cmd("review_report", "collab", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Markdown review report: approvals, open and resolved comments with frame timecodes"),
    cmd("approval_set", "collab", true, true, CapabilityClass::Write, ApprovalClass::None, None, None, "Record an approval verdict (approved|changes_requested) for the project or a scene scope"),
    cmd("approvals_list", "collab", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "List approval verdicts for the open project"),
    cmd("project_diff", "project", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Entity-level diff: open project vs other_path, or path_a vs path_b; structured JSON plus human text"),
    cmd("subtitles_list", "audio", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Subtitle cues with frame and second timings (dialogue + explicit cues)"),
    cmd("templates_list", "template", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "List project templates under a root (default templates/)"),
    cmd("template_validate", "template", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Validate one template (template_id) or all templates under the root"),
    cmd("template_instantiate", "template", true, true, CapabilityClass::Write, ApprovalClass::None, None, None, "Instantiate a template into a new empty destination with variable overrides; result is validated"),
    cmd("plugins_list", "plugin", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Discover plugins (project plugins/ shadows workspace plugins/) with enable state and manifest warnings"),
    cmd("plugin_enable", "plugin", true, true, CapabilityClass::Write, ApprovalClass::None, None, None, "Enable a plugin in the registry"),
    cmd("plugin_disable", "plugin", true, true, CapabilityClass::Write, ApprovalClass::None, None, None, "Disable a plugin in the registry (refused at run time)"),
    cmd("plugin_run", "plugin", true, false, CapabilityClass::Write, ApprovalClass::Destructive, None, Some(JournalExclusion::CodeExec), "Run a capability-gated subprocess plugin against the open project; undeclared session commands are denied and audit-logged"),
    cmd("node_create", "scene-graph", true, true, CapabilityClass::Write, ApprovalClass::None, None, None, "Create a scene-graph node: name + kind (group|mesh|camera|light|rig|character|particle|audio|overlay|text|sprite|curve|environment|terrain|physics|scene_ref|prefab_instance) with parent, position/rotation/scale [x,y,z], tags, layers, flags and kind fields (geometry/color/asset/prefab/target_scene/light/intensity/active...); or pass a full node object. Optional scene index for multi-scene projects"),
    cmd("node_delete", "scene-graph", true, true, CapabilityClass::Write, ApprovalClass::Destructive, None, None, "Delete a node by UID/name; cascade=true deletes the subtree, otherwise children move to the node's parent"),
    cmd("node_duplicate", "scene-graph", true, true, CapabilityClass::Write, ApprovalClass::None, None, None, "Duplicate a node subtree with fresh UIDs and a unique copy name"),
    cmd("node_move", "scene-graph", true, true, CapabilityClass::Write, ApprovalClass::None, None, None, "Set a node's local transform (partial position/rotation/scale [x,y,z] merge over current; pivot optional)"),
    cmd("node_reparent", "scene-graph", true, true, CapabilityClass::Write, ApprovalClass::None, None, None, "Reparent a node (parent UID/name, or omit for root) with optional sibling order; cycles rejected with world_cycle"),
    cmd("node_group", "scene-graph", true, true, CapabilityClass::Write, ApprovalClass::None, None, None, "Group nodes under a new group node (common parent kept; local transforms unchanged)"),
    cmd("node_ungroup", "scene-graph", true, true, CapabilityClass::Write, ApprovalClass::None, None, None, "Ungroup a group node: children move to the group's parent"),
    cmd("node_tag", "scene-graph", true, true, CapabilityClass::Write, ApprovalClass::None, None, None, "Add (present=true) or remove a tag on a node"),
    cmd("node_set_flags", "scene-graph", true, true, CapabilityClass::Write, ApprovalClass::None, None, None, "Set independent node flags: visible, selectable, locked, render_enabled (only provided flags change)"),
    cmd("node_set_layers", "scene-graph", true, true, CapabilityClass::Write, ApprovalClass::None, None, None, "Replace a node's scene layers (render:/select:/interact:/editor: conventions)"),
    cmd("node_set_metadata", "scene-graph", true, true, CapabilityClass::Write, ApprovalClass::None, None, None, "Set or remove (omit value) a node metadata entry"),
    cmd("node_rename", "scene-graph", true, true, CapabilityClass::Write, ApprovalClass::None, None, None, "Rename a node; tracks and parent-by-name references follow"),
    cmd("node_component_set", "scene-graph", true, true, CapabilityClass::Write, ApprovalClass::None, None, None, "Set/replace a typed component (renderable|animatable|physics|audio|script) on a node"),
    cmd("node_component_remove", "scene-graph", true, true, CapabilityClass::Write, ApprovalClass::Destructive, None, None, "Remove a component kind from a node"),
    cmd("prefab_create", "scene-graph", true, true, CapabilityClass::Write, ApprovalClass::None, None, None, "Create a project-global prefab definition from id + template nodes (full SceneNode JSON) + dependencies, or a full prefab object"),
    cmd("prefab_delete", "scene-graph", true, true, CapabilityClass::Write, ApprovalClass::Destructive, None, None, "Delete a prefab definition (refused while instances remain)"),
    cmd("prefab_instantiate", "scene-graph", true, true, CapabilityClass::Write, ApprovalClass::None, None, None, "Instantiate a prefab as a node with transform and per-template-node overrides"),
    cmd("scene_ref_create", "scene-graph", true, true, CapabilityClass::Write, ApprovalClass::None, None, None, "Create a scene-reference node targeting another scene with transform and time offset"),
    cmd("active_layers_set", "scene-graph", true, true, CapabilityClass::Write, ApprovalClass::None, None, None, "Set the scene's active render layers (empty = all layers render)"),
    cmd("scene_nodes", "scene-graph", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Evaluated scene graph at a frame: nodes with world transforms/bounds/flags, authored nodes, stats"),
    cmd("node_query", "scene-graph", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Query evaluated nodes by tag, kind, name substring, layer, parent, subtree, or proximity (near_position + near_radius)"),
    cmd("node_get", "scene-graph", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "One evaluated node plus its authored form"),
    cmd("node_world_transform", "scene-graph", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Local/world transform and matrices for a node"),
    cmd("node_bounds", "scene-graph", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Local/world AABB and world bounding sphere for a node"),
    cmd("node_pick", "scene-graph", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Ray picking against world bounds: nearest hit plus all hits with stable UID, distance, point, normal"),
    cmd("scene_stats", "scene-graph", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Scene-graph statistics: authored/expanded counts, depth, draw-call and triangle estimates, by-kind counts"),
    cmd("scene_snapshot", "scene-graph", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Deterministic evaluated-scene snapshot with SHA-256 hash for regression comparison"),
    cmd("node_debug", "scene-graph", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Debug-visualization data: node bounds/origins, light gizmos, camera frustum corners"),
    cmd("prefab_list", "scene-graph", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "List prefab definitions with template nodes and dependencies"),
    cmd("prefab_diagnostics", "scene-graph", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Prefab diagnostics: unused prefabs, undeclared nested/asset dependencies, instance summary"),
    cmd("script_run", "script", true, true, CapabilityClass::Write, ApprovalClass::Destructive, None, None, "Run RMScript source against the open project on the bytecode VM (engine: vm|interpreter): deterministic, capability-scoped (capabilities array narrows read/write/export/query grants; max_steps/deadline_ms/max_heap_bytes/max_stack bound the run; modules map provides importable packages; profile returns instruction counts); scene builtins collect typed edits applied atomically as one undo step; dry_run collects without applying; read-only servers may run query-only scripts"),
    cmd("script_reload", "script", true, true, CapabilityClass::Write, ApprovalClass::Destructive, None, None, "Hot-reload a script replacing the previous script-applied batch atomically, preserving session state; reset=true forgets the tracked batch (RM-1564)"),
    cmd("script_diagnostics", "script", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "RMScript diagnostics with stable codes and spans, plus document symbols, without running the script"),
    cmd("script_compile", "script", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Compile RMScript to bytecode and return the disassembly with source spans"),
    cmd("script_debug_start", "script", true, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::DebugSession), "Start an RMScript debug session paused before the first instruction; breakpoints is an array of line numbers; returns debug_id and state (line, call stack, locals)"),
    cmd("script_debug_step", "script", true, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::DebugSession), "Advance a debug session: mode into|over|out|continue; pauses at breakpoints; returns state"),
    cmd("script_debug_state", "script", true, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::DebugSession), "Read debug session state; optionally replace breakpoints first"),
    cmd("script_debug_watch", "script", true, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::DebugSession), "Evaluate a read-only watch expression in the innermost debug frame (write capability revoked during evaluation)"),
    cmd("script_debug_stop", "script", true, false, CapabilityClass::Write, ApprovalClass::Destructive, None, Some(JournalExclusion::DebugSession), "Stop a debug session; with apply=true and a finished run, collected edits land as one atomic batch (write capability required)"),
    cmd("renderer_capabilities", "renderer", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Adapter enumeration + scoring, selected adapter, limits, features, native/WebGPU/WebGL2 feature matrix"),
    cmd("render_graph", "renderer", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Declared render graph for the open project: passes, transient resources, lifetimes, aliasing plan (JSON + text)"),
    cmd("renderer_contract", "renderer", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Validate a renderer configuration (backend native|webgpu|webgl2, msaa_samples, hdr, shadow_cascades, post effects, storage_buffers, tone_mapping); unsupported combinations return typed errors"),
    cmd("material_presets", "material", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Built-in material presets (metal/brushed-metal/glass/skin/fabric/plastic/emissive/car-paint/ceramic) with full schema-v2 definitions, plus lighting/environment preset, debug view and pass output names"),
    cmd("material_inspect", "material", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Resolved material for an object (instance resolution included), a preset, or a library instance; includes alpha sort class, depth-write rule and library ids"),
    cmd("material_set", "material", true, true, CapabilityClass::Write, ApprovalClass::None, None, None, "Set an object's material from preset, full material JSON, instance reference, and/or parameter overrides merged onto the resolved material; typed validation errors"),
    cmd("material_library_set", "material", true, true, CapabilityClass::Write, ApprovalClass::None, None, None, "Upsert (merge=true) or replace the project texture registry, named materials and material instances"),
    cmd("visual_validate", "material", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Validate materials, textures, instances, look and lights with typed error codes; reports resolved post-stack order"),
    cmd("light_mixer", "material", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Light mixer state: every light with id/kind/label/group/solo/mute/shadow/intensity plus light units"),
    cmd("light_mixer_set", "material", true, true, CapabilityClass::Write, ApprovalClass::None, None, None, "Set solo/muted/cast_shadow on one light id or a whole group"),
    cmd("lighting_preset_apply", "material", true, true, CapabilityClass::Write, ApprovalClass::None, None, None, "Apply a lighting preset (three-point-studio|golden-hour|overcast|night-neon|product-softbox) and/or environment preset (studio|daylight|night|product|stylized) with intensity/rotation/show_background"),
    cmd("post_stack_set", "material", true, true, CapabilityClass::Write, ApprovalClass::None, None, None, "Set compositor stack (entries {effect: Ssao|Ssr|MotionBlur|DepthOfField|Bloom|Grading|Lut|Lens, enabled, bypass}), debug_view, and/or a partial look_patch merged over the current look"),
    cmd("material_thumbnail", "material", true, false, CapabilityClass::Export, ApprovalClass::None, None, Some(JournalExclusion::Artifact), "Render a material thumbnail PNG through the real engine (preset, material JSON, or object) to output inside the workspace"),
    cmd("pass_outputs", "material", true, false, CapabilityClass::Export, ApprovalClass::None, None, Some(JournalExclusion::Artifact), "Render beauty/depth/normals/alpha/shadow_mask/object_id/velocity pass PNGs for one frame into output_dir"),
    cmd("frame_compare", "material", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "A/B comparison of two PNG frames: mean/max diff, changed pixels/percent, PSNR, identical flag"),
    cmd("shader_inspect", "material", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Compile a material graph to IR + WGSL, validate WGSL source with line/column diagnostics, convert Kelvin to RGB, or validate .cube LUT text"),
    cmd("animation_state", "animation", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Unified animation system: counts, diagnostics, invariants, easing presets, full system JSON"),
    cmd("animation_set", "animation", true, true, CapabilityClass::Write, ApprovalClass::None, None, None, "Replace the unified animation system (layers/clips/strips/state machines/parameters/events/constraints/drivers/procedural/sequences/shots)"),
    cmd("animation_evaluate", "animation", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Evaluated animation values, pose plans with hashes, events, active shot, parameters and ducking gain at a frame (deterministic, frame-exact)"),
    cmd("animation_track_set", "animation", true, true, CapabilityClass::Write, ApprovalClass::None, None, None, "Upsert a typed animation track (scalar/vec3/quat/color/bool/discrete keys with tangents/infinity) into a layer by target property path"),
    cmd("animation_clip_set", "animation", true, true, CapabilityClass::Write, ApprovalClass::None, None, None, "Upsert a reusable animation clip and/or an NLA strip (offset/speed/reverse/blend envelope/time remap)"),
    cmd("animation_state_machine_set", "animation", true, true, CapabilityClass::Write, ApprovalClass::None, None, None, "Upsert a state machine (states with clips/blend trees, transitions with bool/float/trigger conditions, any-state, exit time, crossfade) and optional parameters"),
    cmd("animation_parameter_set", "animation", true, true, CapabilityClass::Write, ApprovalClass::None, None, None, "Set a state-machine parameter value at a frame (creates the parameter with kind Float|Bool|Trigger if missing)"),
    cmd("animation_event_add", "animation", true, true, CapabilityClass::Write, ApprovalClass::None, None, None, "Add an animation event/cue at a frame"),
    cmd("animation_timeline_op", "animation", true, true, CapabilityClass::Write, ApprovalClass::None, None, None, "Ripple/roll/slip timeline edit operation (typed Edit, undoable)"),
    cmd("animation_bake", "animation", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Bake/sample a track to dense keys with tolerance reduction; includes loop continuity report"),
    cmd("animation_export", "animation", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Export the animation system as portable JSON (rustmotion-animation format)"),
    cmd("animation_import", "animation", true, true, CapabilityClass::Write, ApprovalClass::None, None, None, "Import animation JSON (replace, or merge=true to append with diff report)"),
    cmd("animation_diff", "animation", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Diff the current animation system against provided animation JSON"),
    cmd("animation_pose_hash", "animation", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Deterministic value/pose hashes over a frame range for regression comparison"),
    cmd("rig_state", "rig", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Rig summary: bones/skins/IK chains/poses/sockets/facial channels per rig, diagnostics, invariants"),
    cmd("rig_inspect", "rig", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Inspect a rig (or derive one from a character asset with from_asset): bones with roles/bind/world positions/limits, profile report, health, debug overlay"),
    cmd("rig_validate", "rig", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Rig health reports incl. skin-weight validation from bound character assets; valid flag + problems"),
    cmd("rig_set", "rig", true, true, CapabilityClass::Write, ApprovalClass::None, None, None, "Upsert a full rig (versioned model: bones/limits/sockets/constraints/IK/poses/facial/correctives/springs)"),
    cmd("rig_delete", "rig", true, true, CapabilityClass::Write, ApprovalClass::Destructive, None, None, "Delete a rig by id"),
    cmd("rig_template", "rig", true, true, CapabilityClass::Write, ApprovalClass::None, None, None, "Instantiate a rig template (humanoid|quadruped|prop) with IK chains/sockets/facial channels/pose library, optionally bound to a character"),
    cmd("rig_pose_set", "rig", true, true, CapabilityClass::Write, ApprovalClass::None, None, None, "Upsert a library pose and/or timed pose blend (thumbnail SVG generated)"),
    cmd("rig_ik_set", "rig", true, true, CapabilityClass::Write, ApprovalClass::None, None, None, "Upsert an IK chain (TwoBone|Fabrik|Ccd|FootPlant|HandTarget, target keys, pole, weight keys, stretch, ground)"),
    cmd("rig_evaluate", "rig", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Evaluate rig at a frame: bone world positions, IK end-effector errors, facial values, morph overrides, socket positions, pose hash (frame-exact)"),
    cmd("rig_retarget", "rig", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Retarget a character clip to another rig/template via role mapping with proportion scaling and root-motion options; mapping report"),
    cmd("rig_build", "rig", true, true, CapabilityClass::Write, ApprovalClass::None, None, None, "Build a rig from a builder graph (biped/quadruped/chain/bone/socket/ik/spring nodes); apply=false returns the rig without committing"),
    cmd("rig_auto", "rig", true, true, CapabilityClass::Write, ApprovalClass::None, None, None, "Guided auto-rigging from mesh bounds + optional role landmarks with confidence report (heuristic, labeled); apply=true commits"),
    cmd("rig_export", "rig", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Export a rig as normalized rustmotion-rig JSON with documented conventions"),
    cmd("rig_import", "rig", true, true, CapabilityClass::Write, ApprovalClass::None, None, None, "Import rustmotion-rig JSON (migrates older schema versions)"),
    cmd("rig_diff", "rig", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Diff current rig against provided rig export (bones/reparent/bind/role changes)"),
    cmd("rig_weights", "rig", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Skin-weight validation + prune report from the bound character asset, plus weight-set exchange summary for one bone"),
    cmd("character_state", "character", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Acting summary: profiles (locomotion/blend/gestures/props/facial/LOD), crowd, clip library, beats, invariants"),
    cmd("character_inspect", "character", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Evaluate acting at a frame: movement/gesture/dialogue/interaction state, clip weights, additive joints, root offset, facial/viseme/jaw, blink/gaze/eye-contact, props, crowd instances, pose plan + hash"),
    cmd("character_validate", "character", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Acting validation problems with stable codes (unknown character/rig/object/socket, facial ranges, blend/locomotion ranges)"),
    cmd("character_evaluate", "character", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Alias of character_inspect"),
    cmd("character_set", "character", true, true, CapabilityClass::Write, ApprovalClass::None, None, None, "Replace the character acting system (profiles/crowd/clip library/retarget profiles/beats/notes)"),
    cmd("character_profile_set", "character", true, true, CapabilityClass::Write, ApprovalClass::None, None, None, "Upsert a character profile, or create one for character (preset=social for explainer preset)"),
    cmd("character_profile_delete", "character", true, true, CapabilityClass::Write, ApprovalClass::Destructive, None, None, "Delete a character profile by id"),
    cmd("character_gesture_set", "character", true, true, CapabilityClass::Write, ApprovalClass::None, None, None, "Assign/upsert a gesture (point|explain|wave|think|pickup|custom) on a character profile"),
    cmd("character_dialogue_block", "character", true, true, CapabilityClass::Write, ApprovalClass::None, None, None, "Dialogue blocking: enable auto visemes/gestures and create emphasis beats from the character dialogue lines"),
    cmd("character_lipsync", "character", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Lip-sync diagnostics over a frame range: viseme sequence, jaw/blink/eye-contact per speaking frame (Bangla + English deterministic)"),
    cmd("character_crowd_set", "character", true, true, CapabilityClass::Write, ApprovalClass::None, None, None, "Replace crowd groups (per-instance phase/speed/color variation, LOD, deterministic seed)"),
    cmd("character_clip_library", "character", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Search the clip library by query/tag (tags, duration, source/license, preview frame, category)"),
    cmd("character_compress", "character", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Compress a scalar animation track: key reduction with error bound + quantization, measured size/quality report"),
    cmd("character_export", "character", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Export the acting system as portable rustmotion-acting JSON"),
    cmd("character_import", "character", true, true, CapabilityClass::Write, ApprovalClass::None, None, None, "Import rustmotion-acting JSON"),
    cmd("character_health", "character", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Acting preflight health: validation, viseme coverage, eye-contact ratio, jaw max, crowd/library counts"),
    cmd("character_template", "character", true, true, CapabilityClass::Write, ApprovalClass::None, None, None, "Install the two-character dialogue template (alternating beats, mutual look-at, auto viseme/gesture)"),
    cmd("sim_state", "sim", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Simulation summary: settings/quality/seed, bodies/joints/fields/triggers/cloths/hairs/soft/emitters/destruction/terrains/ragdolls, estimates, cache key, invariants"),
    cmd("sim_inspect", "sim", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Evaluate simulation at a frame: body transforms/velocities, dynamic primitives (particles/cloth/hair/debug), events, metrics, state hash (frame-exact, deterministic)"),
    cmd("sim_validate", "sim", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Simulation validation problems (ids, masses, colliders, joints, pins, emitters, ragdolls) with invariants"),
    cmd("sim_evaluate", "sim", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Deterministic simulation evaluation with worker count (parallel islands = sequential result, byte-identical hash)"),
    cmd("sim_set", "sim", true, true, CapabilityClass::Write, ApprovalClass::None, None, None, "Replace the simulation system (settings/bodies/joints/fields/triggers/cloth/hair/soft/particles/destruction/terrain/ragdolls)"),
    cmd("sim_body_set", "sim", true, true, CapabilityClass::Write, ApprovalClass::None, None, None, "Upsert one rigid body (dynamic/kinematic/static, sphere/box/capsule/plane/convex/mesh collider, layers/masks, CCD, sleeping)"),
    cmd("sim_body_delete", "sim", true, true, CapabilityClass::Write, ApprovalClass::Destructive, None, None, "Delete a rigid body by id (referencing joints removed)"),
    cmd("sim_joint_set", "sim", true, true, CapabilityClass::Write, ApprovalClass::None, None, None, "Upsert one joint (fixed/hinge/ball/spring/distance/angular, limits, breakable)"),
    cmd("sim_emitter_set", "sim", true, true, CapabilityClass::Write, ApprovalClass::None, None, None, "Upsert one seeded particle emitter (rate/burst, lifetime, size/color over life, collision, bounce)"),
    cmd("sim_bake", "sim", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Bake simulation cache + keyframe tracks (hash-keyed; replay byte-identical, stale cache rejected)"),
    cmd("sim_replay", "sim", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Replay a baked cache at a frame (cache-key mismatch is a typed error)"),
    cmd("sim_metrics", "sim", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Preflight budgets: bodies/particles/steps/memory estimates vs hard limits (profile standard|low-resource)"),
    cmd("sim_explain", "sim", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Explain forces acting on a body at a frame (gravity, fields, damping, joints)"),
    cmd("sim_ground", "sim", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Ground height/normal query over terrains and static planes at x,z"),
    cmd("sim_export", "sim", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Export the simulation system as portable JSON with cache key"),
    cmd("sim_import", "sim", true, true, CapabilityClass::Write, ApprovalClass::None, None, None, "Import simulation JSON (migrates older schema versions, cache cleared)"),
    cmd("sim_health", "sim", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Simulation preflight health: validation, standard/low-resource budgets, native/web compatibility, collider approximation reports"),
    cmd("viewport_state", "viewport", true, true, CapabilityClass::Write, ApprovalClass::None, None, None, "Viewport view state persisted to the .rustmotion-viewport.json sidecar (never project.ron): action get (read) | set | reset (write). Set merges a partial state object: camera {target,yaw_deg,pitch_deg,distance,fov_deg,ortho_half_height}, projection perspective|orthographic, pivot_mode median|active|origin|cursor, cursor, gizmo_mode translate|rotate|scale|select, gizmo_space world|local|parent, snap {enabled,grid,angle_deg,ground,vertex,surface}, overlays [], quality blocking|animation_review|lighting_review|low|medium|high, background #rrggbb, grid_spacing"),
    cmd("viewport_bookmark", "viewport", true, true, CapabilityClass::Write, ApprovalClass::Destructive, None, None, "Camera bookmarks with shot names: action list (read) | add | apply | delete (write). Add upserts by name (camera/projection/frame/selection default from current state/session); apply restores camera plus frame/selection unless restore_frame/restore_selection=false"),
    cmd("viewport_frame", "viewport", true, true, CapabilityClass::Write, ApprovalClass::None, None, None, "Frame nodes deterministically: uids, or all=true, or the session selection; returns fitted camera target/distance/fov (bounding-sphere fit) plus bounds. preset character|product|closeup|wide adjusts default margin/fov; apply=true persists the camera (write)"),
    cmd("viewport_pick", "viewport", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Pick by NDC point: camera (or persisted state) + ndc [x,y] -> ray -> nearest/all world-bounds hits with stable UID, source_uid, distance, point, normal. kind/tag/layer filters; select=true sets session selection to the hit"),
    cmd("viewport_marquee", "viewport", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Marquee/region selection: NDC rect [x1,y1,x2,y2] or {min,max} -> nodes whose projected bounds match mode intersect|contain|center, with kind/tag/layer filters; returns uids + node summaries"),
    cmd("viewport_transform", "viewport", true, true, CapabilityClass::Write, ApprovalClass::None, None, None, "Validated undoable multi-node transform as ONE undo step: mode translate|rotate|scale with delta [x,y,z] (scale = positive factors), or mode set with a transform object (numeric paste). space world|local|parent, pivot_mode median|active|origin|cursor (+cursor/active_uid), snap {grid,angle_deg,ground} + ground_y. Locked nodes, ancestor+descendant mixes, zero scale and shear are rejected pre-commit. dry_run=true computes without applying (read)"),
    cmd("viewport_measure", "viewport", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Measurement: distance/delta/midpoint/bounds-gap between a and b endpoints (a_uid/b_uid, a_point/b_point, or a/b {uid|point}), optional angle_deg at b with c endpoint, and/or union bounds + diagonal for uids. point_mode bounds_center (default) | position"),
    cmd("viewport_stats", "viewport", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Scene statistics: nodes by kind/visible/renderable/depth, triangle + draw-call estimates (labelled), bones/rigs, textures/assets count+real bytes+missing, estimated particles/emitters, lights, objects/characters/materials"),
    cmd("viewport_placement", "viewport", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Asset-drop placement query: ray from camera+ndc (or origin+direction) onto ground plane y=ground_y or a surface node (mode auto|ground|surface, surface_uid), with snap_grid grid snapping and offset_y; returns point/normal/distance/surface or hit=false. Places nothing itself"),
    cmd("viewport_snapshot", "viewport", true, false, CapabilityClass::Write, ApprovalClass::Destructive, None, Some(JournalExclusion::Artifact), "Viewport metadata snapshots in the sidecar (not images): action add (default, write; name/camera/frame/selection/stats) | list | get (read) | delete (write). Each record carries a SHA-256 state hash"),
    cmd("viewport_compare", "viewport", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "A/B compare two snapshots by id/name: metadata identity, frame/camera/selection deltas, plus numeric frame-stats deltas and phash hamming distance when stats are stored or supplied as a_stats/b_stats"),
    cmd("viewport_agent_presence", "viewport", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Agent presence from the session event stream: recent events, event counts, last actor/reason, playhead, selection, and every live session's presence"),
    cmd("viewport_invariants", "viewport", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Viewport invariants + performance budgets (overlay/bookmark/snapshot/transform caps, node/triangle budgets, pick/marquee/frame time targets) with current state and scene size validated against them"),
    // Phase C pack commands (cmdpack_*; rows transcribed from
    // PackSpec tables, parity-checked by cmdpack_index tests).
    cmd("agent_intent_inspect", "agent", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Parse a natural-language production request into a typed intent (deliverable, duration, aspect, language, constraints, open questions); no state change"),
    cmd("agent_plan_inspect", "agent", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Decompose a film goal into a task plan and report budget fit; no state change"),
    cmd("agent_plan_apply", "agent", true, true, CapabilityClass::Write, ApprovalClass::None, None, None, "Adopt a decomposed film task plan into the session (effect plan: create_task_plan); refuses an over-budget plan unless allow_over_budget"),
    cmd("agent_safety_inspect", "agent", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Scan untrusted text for injection/hostile findings and secret shapes before it enters agent context; returns findings, safe_as_data verdict and token estimate"),
    cmd("agent_script_lint_inspect", "agent", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Lint agent-authored RMScript against the known-builtin surface (repair-loop diagnostics); never executes code"),
    cmd("agent_skill_apply", "agent", true, true, CapabilityClass::Write, ApprovalClass::None, None, None, "Assign a builtin-catalog skill to a plan task (effect plan: assign_skill); unknown skill ids are refused"),
    cmd("pipeline_job_inspect", "pipeline", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Validate a pipeline job submission (kind, frame range, priority class, tenant) and compute its dedupe key; no submission"),
    cmd("pipeline_job_apply", "pipeline", true, false, CapabilityClass::Export, ApprovalClass::Expensive, None, Some(JournalExclusion::JobControl), "Submit a validated pipeline job (effect plan: enqueue_job); job control is journal-excluded so recovery never restarts work silently"),
    cmd("pipeline_queue_inspect", "pipeline", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Queue aging math for a waiting job: effective priority points after wait_minutes, visibility timeout"),
    cmd("pipeline_dag_inspect", "pipeline", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Topological levels of a job DAG from {id, depends_on} nodes; cycles and unknown dependencies are reported, not scheduled"),
    cmd("pipeline_job_cancel_apply", "pipeline", true, false, CapabilityClass::Write, ApprovalClass::None, None, Some(JournalExclusion::JobControl), "Cancel a pipeline job (effect plan: cancel_job, leases revoked, verified artifacts preserved)"),
    cmd("perf_profiles_inspect", "perf", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "List named device performance profiles with tier and thermal note (budget data, not measured performance)"),
    cmd("perf_frame_budget_inspect", "perf", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Editor frame budget in ms for a mode (playback|scrubbing|selection|idle) and whether a supplied frame time fits it"),
    cmd("perf_skinning_inspect", "perf", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Prune skinning influences below an epsilon and pack the used-bone palette (kernel model math on supplied influences)"),
    cmd("perf_profile_apply", "perf", true, true, CapabilityClass::Write, ApprovalClass::None, None, None, "Select a named device performance profile for the session (effect plan: set_perf_profile); unknown profiles refused"),
    cmd("security_action_inspect", "security", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Classify command/action names by audit sensitivity (routine|sensitive|critical); unknown destructive-looking actions fail safe to sensitive"),
    cmd("security_path_inspect", "security", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Normalize a workspace-relative path and check it against an allowlist of prefixes; reports the exact path problem when rejected"),
    cmd("security_content_inspect", "security", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Scan untrusted content by origin (human|project_file|asset|script|network) for injection signals and return its disposition"),
    cmd("security_redact_inspect", "security", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Redact secret shapes from text or a JSON value and report finding kinds (never the secret values)"),
    cmd("security_grant_apply", "security", true, true, CapabilityClass::Write, ApprovalClass::Destructive, Some("confirm_grant"), None, "Plan a scoped capability grant (capability + path prefix) for integrator/server application; confirm_grant required, prefix must normalize inside the workspace"),
    cmd("plugin_manifest_inspect", "plugin", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Validate a plugin manifest v2 shape (publisher-namespaced id, kind, declared capabilities with risk) without installing anything"),
    cmd("plugin_lifecycle_apply", "plugin", true, true, CapabilityClass::Write, ApprovalClass::Destructive, Some("confirm_lifecycle"), None, "Plan a plugin lifecycle transition (enable|disable|quarantine|revoke|uninstall); revoke/uninstall require confirm_lifecycle, revoked is terminal except uninstall"),
    cmd("plugin_grant_apply", "plugin", true, true, CapabilityClass::Write, ApprovalClass::Destructive, Some("confirm_grant"), None, "Plan a capability grant for a plugin; only declared capabilities may be granted, high/critical risk or escalation beyond current grants requires confirm_grant"),
    cmd("trust_license_inspect", "trust", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Classify SPDX license ids and parse a license expression into obligations; unrecognised ids classify unknown, never safe"),
    cmd("trust_features_inspect", "trust", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "List core (never paywalled) features and check whether named features are core"),
    cmd("trust_license_decision_apply", "trust", true, true, CapabilityClass::Write, ApprovalClass::Destructive, Some("confirm_decision"), None, "Record a redistribution license decision for an asset (effect plan: record_license_decision); strong-copyleft/unknown classes require confirm_decision"),
    cmd("proof_claim_inspect", "proof", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Required evidence kinds for a claim kind (render_output|wave_close|release|performance|compatibility|acceptance_demo) and which supplied evidence is missing"),
    cmd("proof_evidence_inspect", "proof", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Judge evidence freshness (ages vs max age) and sha256 shape of supplied digests"),
    cmd("proof_golden_inspect", "proof", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Hamming distance between two golden block hashes (perceptual drift measure, not a pass/fail verdict)"),
    cmd("proof_claim_apply", "proof", true, true, CapabilityClass::Write, ApprovalClass::None, None, None, "Record a proof claim with its evidence kinds (effect plan: record_proof_claim); refused while required evidence is missing"),
    cmd("production_delivery_inspect", "production", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Social/platform rendition ladder at an fps plus loudness targets (planning constants, re-verify per platform)"),
    cmd("production_bundle_inspect", "production", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Archival bundle completeness: which required roles are missing from the supplied set, plus metadata fields that must be redacted before publishing"),
    cmd("production_schedule_inspect", "production", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Encode chunk plan for a frame count and worker count, and whether a failure code is retryable"),
    cmd("production_delivery_apply", "production", true, false, CapabilityClass::Export, ApprovalClass::FinalDelivery, Some("confirm_delivery"), Some(JournalExclusion::Artifact), "Schedule a delivery batch (effect plan: schedule_delivery with rendition + chunk plan); confirm_delivery required"),
    cmd("script_pack_builtins_inspect", "script", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "RMScript builtin inventory with capability class and purity per builtin (pack compiler model)"),
    cmd("script_pack_compile_inspect", "script", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Compile RMScript to bytecode without running it; report bytecode version and disassembly size, or the parse error"),
    cmd("script_pack_names_inspect", "script", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Check candidate identifiers against RMScript keyword/identifier rules (pack types model)"),
    cmd("script_pack_sandbox_apply", "script", true, true, CapabilityClass::Write, ApprovalClass::Destructive, Some("confirm_sandbox"), None, "Plan a sandbox capability grant for a script package (effect plan: grant_script_capabilities); write capabilities require confirm_sandbox"),
    cmd("render_pack_color_inspect", "render", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Color pipeline math for an sRGB triple: linear conversion, luminance, gamut check, soft clamp, tone mapping at an exposure"),
    cmd("render_pack_camera_inspect", "render", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Camera math: focal length to vertical/horizontal FOV, fit distance for a subject radius, exposure value/multiplier, shot scale"),
    cmd("render_pack_shadow_inspect", "render", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Shadow cascade splits and shadow-map memory for near/far, cascade count, map size"),
    cmd("render_pack_settings_apply", "render", true, true, CapabilityClass::Write, ApprovalClass::None, None, None, "Set pack render settings on the session (effect plan: set_render_pack_settings: tone mapper + exposure), validated before planning"),
    cmd("rig_pack_facial_inspect", "rig", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Standard facial channels (bipolar/default) and, when named, an expression preset's channel values plus seeded blink weight"),
    cmd("rig_pack_retarget_inspect", "rig", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Normalize bone names and detect retarget roles with confidence for a source skeleton's bone list"),
    cmd("rig_pack_control_inspect", "rig", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Control-rig template summary (biped|quadruped|chain): control count, IK chains, attribute defaults"),
    cmd("rig_pack_facial_apply", "rig", true, true, CapabilityClass::Write, ApprovalClass::None, None, None, "Set facial channel values on a character (effect plan: set_facial_pose with per-channel clamped values); unknown channels refused"),
    cmd("web_pack_tier_inspect", "web", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Select web backend tier + fallback chain from caller-supplied probe flags (wasm/webgpu/webgl2/canvas2d/workers); selection is not WebGPU proof"),
    cmd("web_pack_abi_inspect", "web", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Negotiate WASM ABI version between host and core version lists; no common version is an explicit failure"),
    cmd("web_pack_embed_inspect", "web", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Embed policy for a bundle URL: iframe allow attribute, cache-control for a path, redacted URL, caption contrast check"),
    cmd("web_pack_quality_apply", "web", true, true, CapabilityClass::Write, ApprovalClass::None, None, None, "Set web player quality tier for a bundle (effect plan: set_web_quality); bundle id validated, tier from low|medium|high|auto"),
    cmd("editor_pack_palette_inspect", "editor", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Rank session commands for the editor command palette by fuzzy subsequence match over name/category/description, with classification echo"),
    cmd("editor_pack_layout_apply", "editor", true, true, CapabilityClass::Write, ApprovalClass::None, None, None, "Set workspace layout panel visibility (effect plan: set_editor_layout); unknown panels refused, viewport cannot be hidden"),
    cmd("editor_pack_a11y_inspect", "editor", false, false, CapabilityClass::Read, ApprovalClass::None, None, Some(JournalExclusion::ReadOnly), "Accessibility contract check for an editor surface descriptor: aria label present, keyboard path declared, mutating affordances name their session command (RM-1600)"),
];

/// Look up one command's registry row.
pub fn command_info(name: &str) -> Option<&'static CommandInfo> {
    COMMAND_REGISTRY.iter().find(|info| info.name == name)
}

impl SessionManager {
    /// `command_registry` (read): the shared registry as JSON,
    /// optionally filtered by `category` and/or
    /// `mutating_only`. This is what editor UI actions are
    /// generated from (RM-1552): every button is a dispatchable
    /// command with known capability and approval class, so no
    /// UI-only mutation can bypass the session layer (RM-1600).
    pub(crate) fn cmd_command_registry(&mut self, args: &Value) -> SessionResult<Value> {
        self.require("read")?;
        let category = arg_str_opt(args, "category");
        let mutating_only = arg_bool(args, "mutating_only", false);
        if let Some(category) = category {
            if !COMMAND_REGISTRY
                .iter()
                .any(|info| info.category == category)
            {
                return Err(invalid(format!("unknown command category '{category}'")));
            }
        }
        let commands: Vec<&CommandInfo> = COMMAND_REGISTRY
            .iter()
            .filter(|info| category.is_none_or(|c| info.category == c))
            .filter(|info| !mutating_only || info.mutating)
            .collect();
        let mut categories: Vec<&str> = Vec::new();
        for info in COMMAND_REGISTRY {
            if !categories.contains(&info.category) {
                categories.push(info.category);
            }
        }
        Ok(json!({
            "commands": commands,
            "count": commands.len(),
            "total": COMMAND_REGISTRY.len(),
            "categories": categories,
            "journaled": COMMAND_REGISTRY.iter().filter(|i| i.journaled).count(),
            "mutating": COMMAND_REGISTRY.iter().filter(|i| i.mutating).count(),
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::journal::{EXCLUDED_COMMANDS, JOURNAL_COMMANDS};
    use std::collections::BTreeSet;

    /// Dispatch command names parsed from `lib.rs` source: the
    /// match arms of `dispatch_command`. Source parsing is the
    /// honest completeness check — a new arm without a registry
    /// row (or vice versa) fails here.
    fn dispatch_command_names() -> Vec<String> {
        let source = include_str!("lib.rs");
        let start = source
            .find("fn dispatch_command")
            .expect("dispatch_command exists");
        let end = source[start..]
            .find("fn state_json")
            .expect("state_json follows dispatch")
            + start;
        let mut names = Vec::new();
        for line in source[start..end].lines() {
            let line = line.trim();
            if !line.starts_with('"') || !line.contains("=>") {
                continue;
            }
            // One arm may carry aliases: "job_cancel" | "preview_cancel" =>
            let arms = line.split("=>").next().expect("arm pattern");
            for part in arms.split('|') {
                let name = part.trim().trim_matches('"');
                assert!(
                    !name.is_empty()
                        && name
                            .chars()
                            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_'),
                    "unparsable dispatch arm line: {line}"
                );
                names.push(name.to_string());
            }
        }
        names
    }

    #[test]
    fn registry_covers_every_dispatch_command_exactly_once() {
        let dispatch = dispatch_command_names();
        let registry: Vec<&str> = COMMAND_REGISTRY.iter().map(|i| i.name).collect();
        assert_eq!(
            dispatch.len(),
            registry.len(),
            "dispatch has {} commands, registry {}",
            dispatch.len(),
            registry.len()
        );
        let dispatch_set: BTreeSet<&str> = dispatch.iter().map(String::as_str).collect();
        let registry_set: BTreeSet<&str> = registry.iter().copied().collect();
        assert_eq!(dispatch_set.len(), dispatch.len(), "duplicate dispatch arm");
        assert_eq!(registry_set.len(), registry.len(), "duplicate registry row");
        assert_eq!(
            dispatch_set,
            registry_set,
            "registry/dispatch drift: only in dispatch {:?}, only in registry {:?}",
            dispatch_set.difference(&registry_set).collect::<Vec<_>>(),
            registry_set.difference(&dispatch_set).collect::<Vec<_>>()
        );
    }

    #[test]
    fn every_command_is_journaled_or_excluded_with_reason() {
        for info in COMMAND_REGISTRY {
            assert_eq!(
                info.journaled,
                info.journal_exclusion.is_none(),
                "{}: journaled={} but exclusion={:?}",
                info.name,
                info.journaled,
                info.journal_exclusion
            );
            if info.journaled {
                assert!(info.mutating, "{} journaled but not mutating", info.name);
            }
            assert!(
                !info.description.is_empty(),
                "{} has no description",
                info.name
            );
            assert!(!info.category.is_empty(), "{} has no category", info.name);
        }
        // The journal allowlist/exclusion lists derive from the
        // registry and partition it.
        let journaled: BTreeSet<&str> = COMMAND_REGISTRY
            .iter()
            .filter(|i| i.journaled)
            .map(|i| i.name)
            .collect();
        assert_eq!(
            journaled,
            JOURNAL_COMMANDS.iter().copied().collect::<BTreeSet<_>>()
        );
        let excluded: BTreeSet<&str> = COMMAND_REGISTRY
            .iter()
            .filter(|i| !i.journaled)
            .map(|i| i.name)
            .collect();
        assert_eq!(
            excluded,
            EXCLUDED_COMMANDS.iter().map(|(name, _)| *name).collect()
        );
        for (name, reason) in EXCLUDED_COMMANDS {
            let info = command_info(name).expect("excluded command registered");
            assert_eq!(
                info.journal_exclusion.map(|e| e.as_str()),
                Some(*reason),
                "{name} exclusion reason drift"
            );
        }
        // Wave 17 journal completeness: sim mutations and the
        // viewport sidecar/transform mutations are journaled.
        for name in [
            "sim_set",
            "sim_body_set",
            "sim_body_delete",
            "sim_joint_set",
            "sim_emitter_set",
            "sim_import",
            "viewport_transform",
            "viewport_state",
            "viewport_bookmark",
            "viewport_frame",
            "script_reload",
        ] {
            let info = command_info(name).expect("registered");
            assert!(info.journaled && info.mutating, "{name} must be journaled");
        }
        // Snapshot records and presence are not project
        // mutations worth replaying.
        assert_eq!(
            command_info("viewport_snapshot")
                .expect("registered")
                .journal_exclusion,
            Some(JournalExclusion::Artifact)
        );
        assert_eq!(
            command_info("viewport_agent_presence")
                .expect("registered")
                .journal_exclusion,
            Some(JournalExclusion::ReadOnly)
        );
    }

    #[test]
    fn capability_and_approval_classification_is_consistent() {
        // Ungated today, recorded honestly.
        for name in [
            "project_close",
            "selection_set",
            "playhead_set",
            "job_cancel",
            "preview_cancel",
        ] {
            assert_eq!(
                command_info(name).expect("registered").capability,
                CapabilityClass::None,
                "{name}"
            );
        }
        // Export-gated artifact/job commands.
        for name in [
            "preview_frame",
            "preview_start",
            "render_frames",
            "export_mp4",
            "subtitles_export",
            "audio_mix",
            "material_thumbnail",
            "pass_outputs",
        ] {
            assert_eq!(
                command_info(name).expect("registered").capability,
                CapabilityClass::Export,
                "{name}"
            );
        }
        // Journaled project mutations are write-gated, except
        // project_open (read) and the ungated session-local set.
        for info in COMMAND_REGISTRY.iter().filter(|i| i.journaled) {
            if matches!(
                info.name,
                "project_open" | "project_close" | "selection_set" | "playhead_set"
            ) {
                continue;
            }
            assert_eq!(
                info.capability,
                CapabilityClass::Write,
                "{} journaled mutation must be write-gated",
                info.name
            );
        }
        // Read-only commands never need write/export and are
        // never approval-gated.
        for info in COMMAND_REGISTRY
            .iter()
            .filter(|i| i.journal_exclusion == Some(JournalExclusion::ReadOnly))
        {
            assert!(!info.mutating, "{} read-only but mutating", info.name);
            assert_eq!(info.capability, CapabilityClass::Read, "{}", info.name);
            assert_eq!(info.approval, ApprovalClass::None, "{}", info.name);
        }
        // Existing confirm flags are recorded exactly where the
        // handlers enforce them (RM-1582 audit).
        let confirms: Vec<(&str, &str)> = COMMAND_REGISTRY
            .iter()
            .filter_map(|i| i.confirm_arg.map(|arg| (i.name, arg)))
            .collect();
        assert_eq!(
            confirms,
            vec![
                ("project_close", "confirm_discard"),
                ("asset_replace", "confirm_replace"),
                ("asset_unpack", "confirm_unpack"),
                ("finish_export", "confirm_overwrite"),
                ("export_mp4", "confirm_overwrite"),
                ("subtitles_export", "confirm_overwrite"),
                ("audio_mix", "confirm_overwrite"),
                ("security_grant_apply", "confirm_grant"),
                ("plugin_lifecycle_apply", "confirm_lifecycle"),
                ("plugin_grant_apply", "confirm_grant"),
                ("trust_license_decision_apply", "confirm_decision"),
                ("production_delivery_apply", "confirm_delivery"),
                ("script_pack_sandbox_apply", "confirm_sandbox"),
            ]
        );
        for (name, _) in &confirms {
            assert_ne!(
                command_info(name).expect("registered").approval,
                ApprovalClass::None,
                "{name} confirms but has no approval class"
            );
        }
        // Destructive deletes are classified for UI dialogs.
        for name in [
            "node_delete",
            "prefab_delete",
            "rig_delete",
            "character_profile_delete",
            "sim_body_delete",
            "node_component_remove",
        ] {
            assert_eq!(
                command_info(name).expect("registered").approval,
                ApprovalClass::Destructive,
                "{name}"
            );
        }
        assert_eq!(
            command_info("export_mp4").expect("registered").approval,
            ApprovalClass::FinalDelivery
        );
        assert_eq!(
            command_info("render_frames").expect("registered").approval,
            ApprovalClass::Expensive
        );
    }

    #[test]
    fn command_registry_dispatch_filters_and_counts() {
        use crate::{SessionConfig, SessionManager};
        use serde_json::json;
        let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let mut mgr = SessionManager::new(SessionConfig::new(root)).expect("manager");
        // No project needed: the registry is server metadata.
        let all = mgr
            .dispatch("command_registry", &json!({}))
            .expect("registry");
        assert_eq!(all["count"], COMMAND_REGISTRY.len());
        assert_eq!(all["total"], COMMAND_REGISTRY.len());
        assert_eq!(all["journaled"], 95);
        let first = &all["commands"][0];
        assert_eq!(first["name"], "project_open");
        assert_eq!(first["capability"], "read");
        assert_eq!(first["journaled"], true);
        assert!(first.get("journal_exclusion").is_none());

        let viewport = mgr
            .dispatch("command_registry", &json!({"category": "viewport"}))
            .expect("viewport filter");
        assert_eq!(viewport["count"], 13);
        assert!(viewport["commands"]
            .as_array()
            .expect("commands")
            .iter()
            .all(|c| c["category"] == "viewport"));
        let transform = viewport["commands"]
            .as_array()
            .expect("commands")
            .iter()
            .find(|c| c["name"] == "viewport_transform")
            .expect("transform row")
            .clone();
        assert_eq!(transform["journaled"], true);
        assert_eq!(transform["capability"], "write");

        let mutating = mgr
            .dispatch("command_registry", &json!({"mutating_only": true}))
            .expect("mutating filter");
        assert_eq!(mutating["count"], all["mutating"]);
        assert!(mutating["commands"]
            .as_array()
            .expect("commands")
            .iter()
            .all(|c| c["mutating"] == true));

        let err = mgr
            .dispatch("command_registry", &json!({"category": "nope"}))
            .expect_err("unknown category");
        assert_eq!(err.code, "invalid_argument");
    }
}
