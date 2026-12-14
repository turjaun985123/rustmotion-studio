//! Adoption Wave 2, Domain E (Editor/HCI RM-6001..7000):
//! invented-surface cells D04/D05/D07/D29 x20 each and
//! D28/D41/D45/D46 x20 each, zeroed in
//! `docs/mega/fix-e-audit.md`, adopted onto real surfaces.
//! Counting: `docs/mega/adopt-e-wave2.md` (112 counted,
//! 48 zeroed with reasons, of the 160 in scope).
//!
//! - D04: each workstream maps to a distinct real registry
//!   command (viewport/outliner/inspector/timeline/curve/
//!   material/rig/assets/script/debug/palette/undo/save/
//!   layout/a11y/subtitles/comments/stats/plugins/validate),
//!   dispatched via `SessionManager::dispatch` on shipped
//!   example projects, typed result asserted per workstream.
//! - D07: the same 20 cases executed as real MCP tools in
//!   `rm-mcp::adopt_e_surfaces` (the MCP leg lives there;
//!   a dev-cycle here would duplicate the `rm_session` type).
//! - D05: real RMScript builtins via the shipped `script_run`
//!   host. E11/E12/E13 stay zero: no shipped builtin lists
//!   palette commands, undoes history, or autosaves/recovers.
//! - D29: real shipped CLI verb handlers in
//!   `rm-cli::adopt_e_surfaces` (cfg(test) module there).
//! - D28: shipped presets/templates loaded and used where a
//!   genuine per-workstream subject exists (11 of 20).
//! - D41: the one shipped runnable plugin (subtitle-lint)
//!   executed through the real plugin host where it genuinely
//!   serves the workstream (E15/E16/E17/E19; 4 of 20).
//! - D45: per-workstream pins of real `COMMAND_REGISTRY`
//!   rows (+ pack arg schemas), checked by the executed
//!   `adopt_a_surfaces::registry_compat_problems`.
//! - D46: zero. No shipped API is deprecated and no shipped
//!   deprecation warning exists to execute (no
//!   `#[deprecated]` in the workspace, no legacy-alias
//!   warning in dispatch/script/CLI); manufacturing a
//!   deprecated alias in this new file would be invented
//!   surface, so all 20 stay zero until a real API is
//!   deprecated in shipped code.
//!
//! No surface is invented: every D04/D07 name is asserted
//! against `COMMAND_REGISTRY`, every D05 name against
//! `rm_script::all_builtin_names`.

use serde_json::{json, Value};

use crate::adopt_a_surfaces::{PinnedCommand, RegistryPin};

/// One D04/D07 adoption case: a distinct registry command
/// executed on a real shipped example project.
pub struct SurfaceCase {
    pub workstream: &'static str,
    pub name: &'static str,
    /// Example project to open first, relative to repo root.
    pub project: Option<&'static str>,
    /// Optional setup dispatch (command, args) run through the
    /// same transport before the counted command; setup is
    /// not itself counted evidence.
    #[allow(clippy::type_complexity)]
    pub setup: Option<(&'static str, fn() -> Value)>,
    pub command: &'static str,
    pub args: fn() -> Value,
    pub check: fn(&Value),
}

const SCENE_GRAPH: &str = "projects/examples/scene-graph-showcase";
const FOX: &str = "projects/examples/fox-dialogue";

pub const SURFACE_CASES: &[SurfaceCase] = &[
    SurfaceCase {
        workstream: "E01",
        name: "Viewport",
        project: Some(SCENE_GRAPH),
        setup: None,
        command: "viewport_state",
        args: || json!({"action": "get"}),
        check: |out| {
            assert!(out["state"]["camera"].is_object(), "E01 camera: {out}");
            assert!(out["state"]["gizmo_mode"].is_string(), "E01 gizmo mode");
            assert!(out["state"]["projection"].is_string(), "E01 projection");
            assert!(out["persisted"].is_boolean(), "E01 persisted flag");
        },
    },
    SurfaceCase {
        workstream: "E02",
        name: "Scene outliner",
        project: Some(SCENE_GRAPH),
        setup: None,
        command: "scene_nodes",
        args: || json!({"frame": 0}),
        check: |out| {
            let nodes = out["nodes"].as_array().expect("E02 nodes array");
            assert!(nodes.len() > 10, "E02 outliner rows: {}", nodes.len());
            assert!(
                nodes.iter().any(|n| n["name"] == "orb"),
                "E02 orb row present"
            );
            assert!(
                nodes.iter().any(|n| n["parent_uid"].is_string()),
                "E02 hierarchy parent links present"
            );
        },
    },
    SurfaceCase {
        workstream: "E03",
        name: "Inspector",
        project: Some(SCENE_GRAPH),
        setup: None,
        command: "node_get",
        args: || json!({"uid": "orb", "frame": 0}),
        check: |out| {
            assert_eq!(out["node"]["name"], "orb", "E03 inspected node");
            assert!(out["authored"].is_object(), "E03 authored fields: {out}");
        },
    },
    SurfaceCase {
        workstream: "E04",
        name: "Timeline",
        project: Some(FOX),
        setup: None,
        command: "timeline_summary",
        args: || json!({}),
        check: |out| {
            assert_eq!(
                out["dialogue"].as_array().expect("E04 dialogue").len(),
                4,
                "E04 dialogue clips"
            );
            assert!(
                out["duration_frames"].as_u64().unwrap_or(0) > 0,
                "E04 duration"
            );
            assert!(out["warnings"].is_array(), "E04 overlap warnings");
        },
    },
    SurfaceCase {
        workstream: "E05",
        name: "Curve editor",
        project: Some(FOX),
        setup: None,
        command: "animation_track_set",
        args: || {
            json!({"layer": "base", "track": {
                "id": "track-fov", "name": "FOV", "target": "camera.fov_degrees",
                "keys": [
                    {"time": 0.0, "value": {"Scalar": 45.0}},
                    {"time": 2.0, "value": {"Scalar": 30.0}}
                ]
            }})
        },
        check: |out| {
            assert_eq!(out["dirty"], true, "E05 curve edit dirties project");
            assert!(
                out["undo_depth"].as_u64().unwrap_or(0) >= 1,
                "E05 curve edit is one undo step"
            );
        },
    },
    SurfaceCase {
        workstream: "E06",
        name: "Material graph",
        project: None,
        setup: None,
        command: "shader_inspect",
        args: || {
            json!({"graph": {"nodes": [
                {"id": "red", "kind": {"ConstantColor": {"color": {"r": 0.8, "g": 0.1, "b": 0.1, "a": 1.0}}}},
                {"id": "half", "kind": {"ConstantScalar": {"value": 0.5}}},
                {"id": "scaled", "kind": "Multiply", "inputs": ["red", "half"]},
                {"id": "out", "kind": "Output", "inputs": ["scaled", "half"]}
            ]}})
        },
        check: |out| {
            assert_eq!(
                out["graph"]["instructions"]
                    .as_array()
                    .expect("E06 IR instructions")
                    .len(),
                4,
                "E06 graph compiles to 4 IR instructions"
            );
            assert_eq!(out["graph"]["cpu_evaluable"], true, "E06 cpu evaluable");
            assert!(
                out["graph"]["wgsl"]
                    .as_str()
                    .expect("E06 wgsl")
                    .contains("material_graph"),
                "E06 generated WGSL"
            );
        },
    },
    SurfaceCase {
        workstream: "E07",
        name: "Rig editor",
        project: Some(FOX),
        setup: None,
        command: "rig_inspect",
        args: || json!({"from_asset": true, "character": "fox"}),
        check: |out| {
            assert_eq!(
                out["bones"].as_array().expect("E07 bones").len(),
                24,
                "E07 fox bone list"
            );
            assert_eq!(out["health"]["healthy"], true, "E07 rig health");
        },
    },
    SurfaceCase {
        workstream: "E08",
        name: "Asset browser",
        project: Some(FOX),
        setup: None,
        command: "asset_list",
        args: || json!({}),
        check: |out| {
            let assets = out["assets"].as_array().expect("E08 assets");
            assert!(!assets.is_empty(), "E08 referenced assets listed");
            assert!(
                assets.iter().any(|a| a["exists"] == true
                    && a["sha256"].is_string()
                    && a["size_bytes"].as_u64().unwrap_or(0) > 0),
                "E08 existing asset with hash+size: {out}"
            );
        },
    },
    SurfaceCase {
        workstream: "E09",
        name: "Script IDE",
        project: None,
        setup: None,
        command: "script_diagnostics",
        args: || json!({"source": "add_scnee({});"}),
        check: |out| {
            assert_eq!(
                out["diagnostics"][0]["code"], "rmscript.unknown-function",
                "E09 diagnostic code"
            );
            assert!(out["symbols"].is_array(), "E09 document symbols");
            assert!(out["language_version"].is_string(), "E09 language version");
        },
    },
    SurfaceCase {
        workstream: "E10",
        name: "Console and debugger",
        project: Some(FOX),
        setup: None,
        command: "script_debug_start",
        args: || {
            json!({
                "source": "let total = 0;\nfn add(n) {\n    let doubled = n * 2;\n    return doubled;\n}\ntotal = add(2);\ntotal;\n",
                "breakpoints": [4]
            })
        },
        check: |out| {
            assert!(out["debug_id"].is_string(), "E10 debug session id");
            assert_eq!(out["state"]["status"], "paused", "E10 paused at start");
        },
    },
    SurfaceCase {
        workstream: "E11",
        name: "Command palette",
        project: None,
        setup: None,
        command: "editor_pack_palette_inspect",
        args: || json!({"query": "project_open", "limit": 5}),
        check: |out| {
            let results = out["report"]["results"].as_array().expect("E11 results");
            assert!(!results.is_empty(), "E11 palette results");
            assert_eq!(results[0]["command"], "project_open", "E11 top hit");
            assert!(results[0]["capability"].is_string(), "E11 classification");
        },
    },
    SurfaceCase {
        workstream: "E12",
        name: "Undo and history",
        project: Some(FOX),
        setup: Some((
            "edit_apply",
            || json!({"edit": {"type": "moveDialogue", "index": 0, "start_frame": 30}}),
        )),
        command: "undo",
        args: || json!({}),
        check: |out| {
            assert_eq!(out["undo_depth"], 0, "E12 undo consumed the edit");
            assert_eq!(out["can_redo"], true, "E12 redo available after undo");
        },
    },
    SurfaceCase {
        workstream: "E13",
        name: "Autosave and recovery",
        project: Some(FOX),
        setup: None,
        // No autosave dispatch command exists (the bridge
        // autosave is frontend-driven); the shipped recovery
        // surface is save-copy + reopen, exercised here and
        // reopened+validated in the D04 test. Stated limit.
        command: "project_save_as",
        args: || json!({"path": "target/adopt-e-wave2-autosave", "copy_assets": true}),
        check: |out| {
            assert_eq!(out["project_name"], "fox-dialogue", "E13 saved copy");
            assert!(
                out["asset_copy"]["missing"]
                    .as_array()
                    .expect("E13 missing assets")
                    .is_empty(),
                "E13 asset copy complete: {}",
                out["asset_copy"]
            );
        },
    },
    SurfaceCase {
        workstream: "E14",
        name: "Workspace and layout",
        project: None,
        setup: None,
        command: "editor_pack_layout_apply",
        args: || {
            json!({"visible_panels": ["viewport", "timeline", "inspector"],
                   "layout_name": "animation-role"})
        },
        check: |out| {
            assert_eq!(out["applied"], true, "E14 layout applied");
            assert_eq!(out["effects"][0]["op"], "set_editor_layout", "E14 effect");
            let hidden = out["effects"][0]["hidden_panels"]
                .as_array()
                .expect("E14 hidden panels");
            assert!(
                hidden.iter().any(|p| p == "console"),
                "E14 console hidden by layout"
            );
        },
    },
    SurfaceCase {
        workstream: "E15",
        name: "Accessibility",
        project: None,
        setup: None,
        command: "editor_pack_a11y_inspect",
        args: || {
            json!({"panel": "timeline", "aria_label": "Timeline",
                   "keyboard_path": "Tab to timeline, arrows move playhead",
                   "mutating": true, "dispatches": "playhead_set"})
        },
        check: |out| {
            assert_eq!(out["report"]["ok"], true, "E15 a11y contract ok");
            assert!(
                out["report"]["problems"]
                    .as_array()
                    .expect("E15 problems")
                    .is_empty(),
                "E15 no a11y problems"
            );
        },
    },
    SurfaceCase {
        workstream: "E16",
        name: "Localization",
        project: Some(FOX),
        setup: None,
        command: "subtitles_list",
        args: || json!({}),
        check: |out| {
            let cues = out["cues"].as_array().expect("E16 cues");
            assert!(cues.len() >= 4, "E16 subtitle cues: {}", cues.len());
            assert!(cues[0]["language"].is_string(), "E16 cue language");
            assert!(cues[0]["text"].is_string(), "E16 cue text");
        },
    },
    SurfaceCase {
        workstream: "E17",
        name: "Collaboration and review",
        project: Some(FOX),
        setup: None,
        command: "comments_list",
        args: || json!({}),
        check: |out| {
            assert!(out["comments"].is_array(), "E17 comment list");
            assert!(out["open"].is_number(), "E17 open count");
            assert!(out["resolved"].is_number(), "E17 resolved count");
            assert!(
                out["sidecar"]
                    .as_str()
                    .expect("E17 sidecar path")
                    .ends_with("comments.json"),
                "E17 review sidecar"
            );
        },
    },
    SurfaceCase {
        workstream: "E18",
        name: "Performance and UX",
        project: Some(SCENE_GRAPH),
        setup: None,
        command: "viewport_stats",
        args: || json!({}),
        check: |out| {
            assert!(
                out["nodes"]["authored"].as_u64().unwrap_or(0) > 10,
                "E18 authored nodes"
            );
            assert!(
                out["triangles_estimate"].as_u64().unwrap_or(0) > 0,
                "E18 triangle estimate (labelled estimate)"
            );
            assert!(out["textures"]["bytes"].is_number(), "E18 texture bytes");
        },
    },
    SurfaceCase {
        workstream: "E19",
        name: "Plugin UI",
        project: Some(FOX),
        setup: None,
        command: "plugins_list",
        args: || json!({}),
        check: |out| {
            assert!(
                out["plugins"]
                    .as_array()
                    .expect("E19 plugins")
                    .iter()
                    .any(|p| p["id"] == "subtitle-lint"),
                "E19 shipped plugin discovered: {out}"
            );
        },
    },
    SurfaceCase {
        workstream: "E20",
        name: "Editor testing and telemetry",
        project: Some(FOX),
        setup: None,
        command: "project_validate",
        args: || json!({}),
        check: |out| {
            assert_eq!(out["valid"], true, "E20 fox validates: {out}");
            assert_eq!(out["dialogue_lines"], 4, "E20 dialogue count");
            assert!(out["errors"].as_array().expect("E20 errors").is_empty());
        },
    },
];

/// One D05 adoption case: a distinct shipped RMScript builtin
/// executed through the session `script_run` host.
pub struct ScriptCase {
    pub workstream: &'static str,
    pub builtin: &'static str,
    pub project: &'static str,
    pub source: &'static str,
    pub check: fn(&Value),
}

fn edits(out: &Value) -> u64 {
    out["edits_applied"].as_u64().unwrap_or(0)
}

pub const SCRIPT_CASES: &[ScriptCase] = &[
    ScriptCase {
        workstream: "E01",
        builtin: "set_camera",
        project: FOX,
        source: "set_camera({position: vec3(0, 1.7, 8.4), look_at: vec3(0, 0.65, -0.6), fov: 35});",
        check: |out| assert_eq!(edits(out), 1, "E01 D05 camera edit: {out}"),
    },
    ScriptCase {
        workstream: "E02",
        builtin: "scene_nodes",
        project: SCENE_GRAPH,
        source: "scene_nodes({frame: 0});",
        check: |out| {
            let nodes = out["output"]["nodes"].as_array().expect("E02 D05 nodes");
            assert!(nodes.len() > 10, "E02 D05 outliner rows");
            assert!(nodes.iter().any(|n| n["name"] == "orb"), "E02 D05 orb");
        },
    },
    ScriptCase {
        workstream: "E03",
        builtin: "node_query",
        project: SCENE_GRAPH,
        source: "node_query({name: \"orb\"});",
        check: |out| {
            assert_eq!(
                out["output"]["count"].as_f64().expect("E03 D05 count"),
                2.0,
                "E03 D05 inspector query matches orb only"
            );
            assert_eq!(out["output"]["nodes"][0]["name"], "orb");
        },
    },
    ScriptCase {
        workstream: "E04",
        builtin: "timeline_summary",
        project: FOX,
        source: "timeline_summary();",
        check: |out| {
            assert_eq!(
                out["output"]["dialogue_lines"].as_f64().expect("E04 D05 lines"),
                4.0,
                "E04 D05 timeline dialogue"
            );
            assert!(
                out["output"]["duration_frames"].as_f64().unwrap_or(0.0) > 0.0,
                "E04 D05 duration"
            );
        },
    },
    ScriptCase {
        workstream: "E05",
        builtin: "curve_sample",
        project: FOX,
        source: "curve_sample([[0, 0], [10, 100]], 5);",
        check: |out| {
            let value = out["output"].as_f64().expect("E05 D05 curve value");
            assert!((value - 50.0).abs() < 1e-6, "E05 D05 midpoint {value}");
        },
    },
    ScriptCase {
        workstream: "E06",
        builtin: "material_presets",
        project: FOX,
        source: "material_presets();",
        check: |out| {
            let presets = out["output"].as_array().expect("E06 D05 presets");
            assert_eq!(presets.len(), 9, "E06 D05 shipped material presets");
            assert!(
                presets.iter().any(|p| p["name"] == "glass"),
                "E06 D05 glass preset"
            );
        },
    },
    ScriptCase {
        workstream: "E07",
        builtin: "rig_template",
        project: FOX,
        source: "rig_template(\"quadruped\", 1.2);",
        check: |out| {
            assert_eq!(out["output"]["format"], "rustmotion-rig", "E07 D05 rig");
            assert!(
                out["output"]["bone_count"].as_f64().unwrap_or(0.0) > 10.0,
                "E07 D05 template bones"
            );
        },
    },
    ScriptCase {
        workstream: "E08",
        builtin: "asset_report",
        project: FOX,
        source: "asset_report();",
        check: |out| {
            assert!(
                out["output"]["reports"]["dependencies"].is_array(),
                "E08 D05 asset dependency reports: {out}"
            );
            assert!(
                out["output"]["reports"]["preflight_pass"].is_boolean(),
                "E08 D05 preflight verdict"
            );
            assert!(
                out["output"]["matrix_rows"].as_f64().unwrap_or(0.0) > 0.0,
                "E08 D05 interchange matrix rows"
            );
        },
    },
    ScriptCase {
        workstream: "E09",
        builtin: "lint_quick_fixes",
        project: FOX,
        source: "len(lint_quick_fixes());",
        check: |out| {
            assert!(
                out["output"].as_f64().unwrap_or(0.0) > 0.0,
                "E09 D05 quick-fix catalog non-empty"
            );
        },
    },
    ScriptCase {
        workstream: "E10",
        builtin: "log",
        project: FOX,
        source: "log(\"adopt-e console line\");",
        check: |out| {
            let logs = out["logs"].as_array().expect("E10 D05 logs");
            assert!(
                logs.iter().any(|l| l == "adopt-e console line"),
                "E10 D05 console log line: {out}"
            );
        },
    },
    ScriptCase {
        workstream: "E14",
        builtin: "add_text_layer",
        project: FOX,
        source: "add_text_layer({id: \"adopt-e-title\", text: \"শিয়াল\", start_frame: 0, duration_frames: 60, font_size_px: 42, bold: true});",
        check: |out| assert_eq!(edits(out), 1, "E14 D05 layout layer edit: {out}"),
    },
    ScriptCase {
        workstream: "E15",
        builtin: "contrast_ratio",
        project: FOX,
        source: "contrast_ratio(color(\"#000000\"), color(\"#ffffff\"));",
        check: |out| {
            let ratio = out["output"].as_f64().expect("E15 D05 contrast");
            assert!((ratio - 21.0).abs() < 0.1, "E15 D05 black/white {ratio}");
        },
    },
    ScriptCase {
        workstream: "E16",
        builtin: "add_subtitle_cue",
        project: FOX,
        source: "add_subtitle_cue({text: \"শিয়াল দৌড়ায়\", language: \"bn\", start_frame: 0, end_frame: 60});",
        check: |out| assert_eq!(edits(out), 1, "E16 D05 Bangla cue edit: {out}"),
    },
    ScriptCase {
        workstream: "E17",
        builtin: "add_marker",
        project: FOX,
        source: "add_marker({name: \"review-adopt-e\", frame: 150});",
        check: |out| assert_eq!(edits(out), 1, "E17 D05 review marker edit: {out}"),
    },
    ScriptCase {
        workstream: "E18",
        builtin: "scene_stats",
        project: SCENE_GRAPH,
        source: "scene_stats({frame: 0});",
        check: |out| {
            assert_eq!(edits(out), 0, "E18 D05 query: {out}");
            assert!(out["output"]["stats"].is_object(), "E18 D05 stats record");
        },
    },
    ScriptCase {
        workstream: "E19",
        builtin: "capability_check",
        project: FOX,
        source: "[capability_check([\"query.scene\"]).ok, capability_check([\"bogus\"]).ok];",
        check: |out| {
            assert_eq!(out["output"][0], true, "E19 D05 known capability ok");
            assert_eq!(out["output"][1], false, "E19 D05 bogus capability denied");
        },
    },
    ScriptCase {
        workstream: "E20",
        builtin: "assert_approx",
        project: FOX,
        source: "assert_approx(3.14159, 3.14, 0.01);",
        check: |out| {
            assert_eq!(out["output"], true, "E20 D05 assertion builtin passes");
        },
    },
];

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

/// D45 adoptions (20 of 20): two real registry commands per
/// workstream, transcribed from `registry.rs` / `cmdpack_*.rs`
/// and compatibility-checked in tests.
pub const D45_PINS_E: &[RegistryPin] = &[
    RegistryPin {
        workstream: "E01",
        rm: "RM-6045",
        commands: &[
            pin(
                "viewport_state",
                "viewport",
                true,
                true,
                "write",
                "none",
                None,
                &[],
            ),
            pin(
                "viewport_pick",
                "viewport",
                false,
                false,
                "read",
                "none",
                None,
                &[],
            ),
        ],
    },
    RegistryPin {
        workstream: "E02",
        rm: "RM-6095",
        commands: &[
            pin(
                "scene_nodes",
                "scene-graph",
                false,
                false,
                "read",
                "none",
                None,
                &[],
            ),
            pin(
                "node_query",
                "scene-graph",
                false,
                false,
                "read",
                "none",
                None,
                &[],
            ),
        ],
    },
    RegistryPin {
        workstream: "E03",
        rm: "RM-6145",
        commands: &[
            pin(
                "node_get",
                "scene-graph",
                false,
                false,
                "read",
                "none",
                None,
                &[],
            ),
            pin(
                "selection_set",
                "session",
                true,
                true,
                "none",
                "none",
                None,
                &[],
            ),
        ],
    },
    RegistryPin {
        workstream: "E04",
        rm: "RM-6195",
        commands: &[
            pin(
                "timeline_summary",
                "project",
                false,
                false,
                "read",
                "none",
                None,
                &[],
            ),
            pin(
                "playhead_set",
                "session",
                true,
                true,
                "none",
                "none",
                None,
                &[],
            ),
        ],
    },
    RegistryPin {
        workstream: "E05",
        rm: "RM-6245",
        commands: &[
            pin(
                "animation_track_set",
                "animation",
                true,
                true,
                "write",
                "none",
                None,
                &[],
            ),
            pin(
                "animation_evaluate",
                "animation",
                false,
                false,
                "read",
                "none",
                None,
                &[],
            ),
        ],
    },
    RegistryPin {
        workstream: "E06",
        rm: "RM-6295",
        commands: &[
            pin(
                "shader_inspect",
                "material",
                false,
                false,
                "read",
                "none",
                None,
                &[],
            ),
            pin(
                "material_inspect",
                "material",
                false,
                false,
                "read",
                "none",
                None,
                &[],
            ),
        ],
    },
    RegistryPin {
        workstream: "E07",
        rm: "RM-6345",
        commands: &[
            pin(
                "rig_inspect",
                "rig",
                false,
                false,
                "read",
                "none",
                None,
                &[],
            ),
            pin(
                "rig_validate",
                "rig",
                false,
                false,
                "read",
                "none",
                None,
                &[],
            ),
        ],
    },
    RegistryPin {
        workstream: "E08",
        rm: "RM-6395",
        commands: &[
            pin(
                "asset_list",
                "project",
                false,
                false,
                "read",
                "none",
                None,
                &[],
            ),
            pin(
                "asset_deps",
                "assets",
                false,
                false,
                "read",
                "none",
                None,
                &[],
            ),
        ],
    },
    RegistryPin {
        workstream: "E09",
        rm: "RM-6445",
        commands: &[
            pin(
                "script_diagnostics",
                "script",
                false,
                false,
                "read",
                "none",
                None,
                &[],
            ),
            pin(
                "script_compile",
                "script",
                false,
                false,
                "read",
                "none",
                None,
                &[],
            ),
        ],
    },
    RegistryPin {
        workstream: "E10",
        rm: "RM-6495",
        commands: &[
            pin(
                "script_debug_start",
                "script",
                true,
                false,
                "read",
                "none",
                None,
                &[],
            ),
            pin(
                "script_debug_step",
                "script",
                true,
                false,
                "read",
                "none",
                None,
                &[],
            ),
        ],
    },
    RegistryPin {
        workstream: "E11",
        rm: "RM-6545",
        commands: &[
            pin(
                "editor_pack_palette_inspect",
                "editor",
                false,
                false,
                "read",
                "none",
                None,
                &[
                    ("query", "string", true),
                    ("limit", "integer", false),
                    ("mutating_only", "boolean", false),
                ],
            ),
            pin(
                "command_registry",
                "registry",
                false,
                false,
                "read",
                "none",
                None,
                &[],
            ),
        ],
    },
    RegistryPin {
        workstream: "E12",
        rm: "RM-6595",
        commands: &[
            pin("undo", "edit", true, true, "write", "none", None, &[]),
            pin("redo", "edit", true, true, "write", "none", None, &[]),
        ],
    },
    RegistryPin {
        workstream: "E13",
        rm: "RM-6645",
        commands: &[
            pin(
                "project_save_as",
                "project",
                true,
                true,
                "write",
                "destructive",
                None,
                &[],
            ),
            pin(
                "project_save",
                "project",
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
        workstream: "E14",
        rm: "RM-6695",
        commands: &[
            pin(
                "editor_pack_layout_apply",
                "editor",
                true,
                true,
                "write",
                "none",
                None,
                &[
                    ("visible_panels", "array", true),
                    ("layout_name", "string", false),
                ],
            ),
            pin(
                "viewport_state",
                "viewport",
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
        workstream: "E15",
        rm: "RM-6745",
        commands: &[
            pin(
                "editor_pack_a11y_inspect",
                "editor",
                false,
                false,
                "read",
                "none",
                None,
                &[
                    ("panel", "string", true),
                    ("aria_label", "string", false),
                    ("keyboard_path", "string", false),
                    ("dispatches", "string", false),
                    ("mutating", "boolean", false),
                ],
            ),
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
        ],
    },
    RegistryPin {
        workstream: "E16",
        rm: "RM-6795",
        commands: &[
            pin(
                "subtitles_list",
                "audio",
                false,
                false,
                "read",
                "none",
                None,
                &[],
            ),
            pin(
                "subtitles_export",
                "audio",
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
        workstream: "E17",
        rm: "RM-6845",
        commands: &[
            pin(
                "comments_list",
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
        workstream: "E18",
        rm: "RM-6895",
        commands: &[
            pin(
                "viewport_stats",
                "viewport",
                false,
                false,
                "read",
                "none",
                None,
                &[],
            ),
            pin(
                "perf_frame_budget_inspect",
                "perf",
                false,
                false,
                "read",
                "none",
                None,
                &[("mode", "string", true), ("frame_ms", "number", false)],
            ),
        ],
    },
    RegistryPin {
        workstream: "E19",
        rm: "RM-6945",
        commands: &[
            pin(
                "plugins_list",
                "plugin",
                false,
                false,
                "read",
                "none",
                None,
                &[],
            ),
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
        workstream: "E20",
        rm: "RM-6995",
        commands: &[
            pin(
                "project_validate",
                "project",
                false,
                false,
                "read",
                "none",
                None,
                &[],
            ),
            pin(
                "visual_validate",
                "material",
                false,
                false,
                "read",
                "none",
                None,
                &[],
            ),
        ],
    },
];

/// RM ids counted by this wave's session/MCP/CLI legs:
/// D04 x20 + D07 x20 + D05 x17 + D29 x20 (CLI leg) +
/// D28 x11 + D41 x4 + D45 x20 = 112. D29 ids are executed
/// in `rm-cli::adopt_e_surfaces`; they are listed here so
/// the partition against the fix-e zeroed pool is asserted
/// in one place.
pub const COUNTED_IDS: &[&str] = &[
    // D04
    "RM-6004", "RM-6054", "RM-6104", "RM-6154", "RM-6204", "RM-6254", "RM-6304", "RM-6354",
    "RM-6404", "RM-6454", "RM-6504", "RM-6554", "RM-6604", "RM-6654", "RM-6704", "RM-6754",
    "RM-6804", "RM-6854", "RM-6904", "RM-6954", // D07
    "RM-6007", "RM-6057", "RM-6107", "RM-6157", "RM-6207", "RM-6257", "RM-6307", "RM-6357",
    "RM-6407", "RM-6457", "RM-6507", "RM-6557", "RM-6607", "RM-6657", "RM-6707", "RM-6757",
    "RM-6807", "RM-6857", "RM-6907", "RM-6957", // D05 (E11/E12/E13 zero)
    "RM-6005", "RM-6055", "RM-6105", "RM-6155", "RM-6205", "RM-6255", "RM-6305", "RM-6355",
    "RM-6405", "RM-6455", "RM-6655", "RM-6705", "RM-6755", "RM-6805", "RM-6855", "RM-6905",
    "RM-6955", // D29 (CLI leg)
    "RM-6029", "RM-6079", "RM-6129", "RM-6179", "RM-6229", "RM-6279", "RM-6329", "RM-6379",
    "RM-6429", "RM-6479", "RM-6529", "RM-6579", "RM-6629", "RM-6679", "RM-6729", "RM-6779",
    "RM-6829", "RM-6879", "RM-6929", "RM-6979",
    // D28 (E01/E04/E05/E06/E07/E08/E09/E16/E18/E19/E20)
    "RM-6028", "RM-6178", "RM-6228", "RM-6278", "RM-6328", "RM-6378", "RM-6428", "RM-6778",
    "RM-6878", "RM-6928", "RM-6978", // D41 (E15/E16/E17/E19)
    "RM-6741", "RM-6791", "RM-6841", "RM-6941", // D45
    "RM-6045", "RM-6095", "RM-6145", "RM-6195", "RM-6245", "RM-6295", "RM-6345", "RM-6395",
    "RM-6445", "RM-6495", "RM-6545", "RM-6595", "RM-6645", "RM-6695", "RM-6745", "RM-6795",
    "RM-6845", "RM-6895", "RM-6945", "RM-6995",
];

/// RM ids still zero after this wave, with reasons (48):
/// D05 x3 + D28 x9 + D41 x16 + D46 x20.
pub const ZEROED: &[(&str, &str)] = &[
    ("RM-6505", "D05 E11 palette: no shipped builtin lists/ranks palette commands"),
    ("RM-6555", "D05 E12 history: no shipped builtin undoes/redoes edits"),
    ("RM-6605", "D05 E13 recovery: no shipped builtin autosaves or recovers"),
    ("RM-6078", "D28 E02 outliner: no shipped outliner preset/template content"),
    ("RM-6128", "D28 E03 inspector: no shipped inspector field preset content"),
    ("RM-6478", "D28 E10 console: no shipped console/debug preset content"),
    ("RM-6528", "D28 E11 palette: no shipped palette/favorites preset content"),
    ("RM-6578", "D28 E12 history: no shipped checkpoint/history preset content"),
    ("RM-6628", "D28 E13 recovery: no shipped autosave preset content"),
    ("RM-6678", "D28 E14 layout: layout names exist but no shipped layout preset content is loaded by any surface"),
    ("RM-6728", "D28 E15 accessibility: no shipped a11y/WCAG preset content"),
    ("RM-6828", "D28 E17 review: no shipped review preset/template content"),
    ("RM-6041", "D41 E01 viewport: subtitle-lint has no viewport hook point"),
    ("RM-6091", "D41 E02 outliner: no outliner hook in the shipped plugin"),
    ("RM-6141", "D41 E03 inspector: no inspector hook in the shipped plugin"),
    ("RM-6191", "D41 E04 timeline: no timeline hook in the shipped plugin"),
    ("RM-6241", "D41 E05 curve: no curve hook in the shipped plugin"),
    ("RM-6291", "D41 E06 material graph: no material hook in the shipped plugin"),
    ("RM-6341", "D41 E07 rig editor: no rig hook in the shipped plugin"),
    ("RM-6391", "D41 E08 asset browser: no asset hook in the shipped plugin"),
    ("RM-6441", "D41 E09 script IDE: no script-IDE hook in the shipped plugin"),
    ("RM-6491", "D41 E10 console: no console/debugger hook in the shipped plugin"),
    ("RM-6541", "D41 E11 palette: no palette hook in the shipped plugin"),
    ("RM-6591", "D41 E12 history: no history hook in the shipped plugin"),
    ("RM-6641", "D41 E13 recovery: no recovery hook in the shipped plugin"),
    ("RM-6691", "D41 E14 layout: no layout/panel hook executes (panel-declarative example is manifest-only)"),
    ("RM-6891", "D41 E18 performance: no perf hook in the shipped plugin"),
    ("RM-6991", "D41 E20 testing/telemetry: no testing/telemetry hook in the shipped plugin"),
    ("RM-6046", "D46 E01: no shipped deprecated API/warning exists to execute"),
    ("RM-6096", "D46 E02: no shipped deprecated API/warning exists to execute"),
    ("RM-6146", "D46 E03: no shipped deprecated API/warning exists to execute"),
    ("RM-6196", "D46 E04: no shipped deprecated API/warning exists to execute"),
    ("RM-6246", "D46 E05: no shipped deprecated API/warning exists to execute"),
    ("RM-6296", "D46 E06: no shipped deprecated API/warning exists to execute"),
    ("RM-6346", "D46 E07: no shipped deprecated API/warning exists to execute"),
    ("RM-6396", "D46 E08: no shipped deprecated API/warning exists to execute"),
    ("RM-6446", "D46 E09: no shipped deprecated API/warning exists to execute"),
    ("RM-6496", "D46 E10: no shipped deprecated API/warning exists to execute"),
    ("RM-6546", "D46 E11: no shipped deprecated API/warning exists to execute"),
    ("RM-6596", "D46 E12: no shipped deprecated API/warning exists to execute"),
    ("RM-6646", "D46 E13: no shipped deprecated API/warning exists to execute"),
    ("RM-6696", "D46 E14: no shipped deprecated API/warning exists to execute"),
    ("RM-6746", "D46 E15: no shipped deprecated API/warning exists to execute"),
    ("RM-6796", "D46 E16: no shipped deprecated API/warning exists to execute"),
    ("RM-6846", "D46 E17: no shipped deprecated API/warning exists to execute"),
    ("RM-6896", "D46 E18: no shipped deprecated API/warning exists to execute"),
    ("RM-6946", "D46 E19: no shipped deprecated API/warning exists to execute"),
    ("RM-6996", "D46 E20: no shipped deprecated API/warning exists to execute"),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::adopt_a_surfaces::registry_compat_problems;
    use crate::registry::COMMAND_REGISTRY;
    use crate::{SessionConfig, SessionManager};
    use serde_json::json;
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
            "rm-adopt-e-{tag}-{}-{}",
            std::process::id(),
            SEQ.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).expect("temp root");
        root
    }

    fn dispatch(mgr: &mut SessionManager, command: &str, args: Value) -> Value {
        mgr.dispatch(command, &args)
            .unwrap_or_else(|e| panic!("{command} dispatch failed: [{}] {}", e.code, e.message))
    }

    #[test]
    fn adoption_tables_are_distinct_and_registered() {
        assert_eq!(SURFACE_CASES.len(), 20, "D04/D07 cover E01..E20");
        let commands: BTreeSet<&str> = SURFACE_CASES.iter().map(|c| c.command).collect();
        assert_eq!(commands.len(), 20, "D04 commands distinct per workstream");
        for case in SURFACE_CASES {
            assert!(
                COMMAND_REGISTRY.iter().any(|c| c.name == case.command),
                "{} {} not in COMMAND_REGISTRY",
                case.workstream,
                case.command
            );
        }
        assert_eq!(SCRIPT_CASES.len(), 17, "D05 covers 17 workstreams");
        let builtins: BTreeSet<&str> = SCRIPT_CASES.iter().map(|c| c.builtin).collect();
        assert_eq!(builtins.len(), 17, "D05 builtins distinct per workstream");
        let shipped = rm_script::all_builtin_names();
        for case in SCRIPT_CASES {
            assert!(
                shipped.contains(&case.builtin),
                "{} {} not a shipped RMScript builtin",
                case.workstream,
                case.builtin
            );
            assert!(
                case.source.contains(case.builtin),
                "{} source must call {}",
                case.workstream,
                case.builtin
            );
        }
        assert_eq!(D45_PINS_E.len(), 20, "D45 pins cover E01..E20");
    }

    #[test]
    fn d04_session_commands_execute_per_workstream() {
        for case in SURFACE_CASES {
            let mut mgr = manager_at(repo_root());
            if let Some(path) = case.project {
                dispatch(&mut mgr, "project_open", json!({"path": path}));
            }
            if let Some((setup_command, setup_args)) = case.setup {
                dispatch(&mut mgr, setup_command, setup_args());
            }
            let out = dispatch(&mut mgr, case.command, (case.args)());
            (case.check)(&out);
            if case.workstream == "E13" {
                // Recovery half: reopen the saved copy and
                // validate it through dispatch.
                dispatch(
                    &mut mgr,
                    "project_open",
                    json!({"path": "target/adopt-e-wave2-autosave"}),
                );
                let report = dispatch(&mut mgr, "project_validate", json!({}));
                assert_eq!(report["valid"], true, "E13 recovered copy validates");
                let _ = std::fs::remove_dir_all(repo_root().join("target/adopt-e-wave2-autosave"));
            }
        }
    }

    #[test]
    fn d05_rmscript_builtins_execute_per_workstream() {
        for case in SCRIPT_CASES {
            let mut mgr = manager_at(repo_root());
            dispatch(&mut mgr, "project_open", json!({"path": case.project}));
            let out = dispatch(&mut mgr, "script_run", json!({"source": case.source}));
            (case.check)(&out);
        }
    }

    #[test]
    fn d45_registry_pins_are_compatible_and_live() {
        assert_eq!(registry_compat_problems(D45_PINS_E), Vec::<String>::new());
        // Negative control: a drifted pin is reported.
        static DRIFTED: &[PinnedCommand] =
            &[pin("undo", "edit", true, true, "read", "none", None, &[])];
        let drifted = [RegistryPin {
            workstream: "E12",
            rm: "RM-6595",
            commands: DRIFTED,
        }];
        assert_eq!(
            registry_compat_problems(&drifted).len(),
            1,
            "drift reported"
        );
        // Live surface: command_registry serves every pin.
        let mut mgr = manager_at(repo_root());
        let out = dispatch(&mut mgr, "command_registry", json!({}));
        let live: BTreeSet<&str> = out["commands"]
            .as_array()
            .expect("commands")
            .iter()
            .filter_map(|c| c["name"].as_str())
            .collect();
        for cell in D45_PINS_E {
            for pinned in cell.commands {
                assert!(
                    live.contains(pinned.name),
                    "{} {} {} served live",
                    cell.workstream,
                    cell.rm,
                    pinned.name
                );
            }
        }
    }

    /// Copy one shipped template into a temp workspace and
    /// instantiate it through session dispatch.
    fn instantiate(tag: &str, template_id: &str) -> (PathBuf, SessionManager, Value) {
        let root = temp_root(tag);
        let dest_template = root.join("templates").join(template_id);
        std::fs::create_dir_all(&dest_template).expect("template dir");
        for file in ["manifest.json", "project.ron"] {
            std::fs::copy(
                repo_root().join("templates").join(template_id).join(file),
                dest_template.join(file),
            )
            .expect("copy template file");
        }
        let mut mgr = manager_at(root.clone());
        let outcome = dispatch(
            &mut mgr,
            "template_instantiate",
            json!({"template_id": template_id, "dest": "scene-out"}),
        );
        (root, mgr, outcome)
    }

    #[test]
    fn d28_shipped_presets_and_templates_load_and_are_used() {
        let mut mgr = manager_at(repo_root());

        // E01 viewport (RM-6028): shipped golden-hour lighting
        // preset applied to the material-studio viewport look.
        dispatch(
            &mut mgr,
            "project_open",
            json!({"path": "projects/examples/material-studio"}),
        );
        let out = dispatch(
            &mut mgr,
            "lighting_preset_apply",
            json!({"lighting": "golden-hour"}),
        );
        assert_eq!(out["dirty"], true, "E01 D28 lighting preset applied");

        // E05 curve (RM-6228): shipped easing preset table,
        // ease-in-out bezier pinned.
        let out = dispatch(&mut mgr, "animation_state", json!({}));
        let easing = out["easing_presets"]
            .as_array()
            .expect("E05 easing presets");
        let ease_in_out = easing
            .iter()
            .find(|p| p["name"] == "ease-in-out")
            .expect("E05 ease-in-out preset shipped");
        let bezier = ease_in_out["bezier"].as_array().expect("E05 bezier");
        for (got, want) in bezier.iter().zip([0.42, 0.0, 0.58, 1.0]) {
            assert!(
                (got.as_f64().unwrap_or(-1.0) - want).abs() < 0.01,
                "E05 D28 ease-in-out bezier: {bezier:?}"
            );
        }

        // E06 material graph (RM-6278): shipped material preset
        // definitions loaded (glass/metal with full material).
        let out = dispatch(&mut mgr, "material_presets", json!({}));
        let presets = out["presets"].as_array().expect("E06 presets");
        assert_eq!(presets.len(), 9, "E06 D28 nine shipped presets");
        let glass = presets
            .iter()
            .find(|p| p["name"] == "glass")
            .expect("E06 glass preset");
        assert!(glass["material"].is_object(), "E06 D28 glass definition");
        assert!(
            out["lighting_presets"]
                .as_array()
                .expect("E06 lighting presets")
                .iter()
                .any(|p| p == "golden-hour"),
            "E06 D28 lighting preset names"
        );

        // E07 rig editor (RM-6328): shipped quadruped rig
        // template instantiated onto the fox character.
        dispatch(&mut mgr, "project_open", json!({"path": FOX}));
        let out = dispatch(
            &mut mgr,
            "rig_template",
            json!({"template": "quadruped", "size": 1.2,
                   "rig": "adopt-e-rig", "character": "fox"}),
        );
        assert!(out["profile"].is_object(), "E07 D28 rig profile report");
        let state = dispatch(&mut mgr, "rig_state", json!({}));
        assert!(
            state["rigs"]
                .as_array()
                .expect("E07 rigs")
                .iter()
                .any(|r| r["id"] == "adopt-e-rig" && r["bones"].as_u64().unwrap_or(0) > 10),
            "E07 D28 template rig installed: {state}"
        );

        // E09 script IDE (RM-6428): shipped example script
        // loaded as the starter subject; diagnostics run on it.
        let source = std::fs::read_to_string(repo_root().join("examples/scripts/fox-story.rms"))
            .expect("shipped example script");
        let out = dispatch(&mut mgr, "script_diagnostics", json!({"source": source}));
        assert!(
            out["diagnostics"]
                .as_array()
                .expect("E09 diagnostics")
                .is_empty(),
            "E09 D28 shipped script is diagnostic-clean: {out}"
        );
        assert!(
            !out["symbols"].as_array().expect("E09 symbols").is_empty(),
            "E09 D28 shipped script symbols"
        );

        // E16 localization (RM-6778): shipped Bangla lesson
        // template manifest variables/defaults load + validate.
        let out = dispatch(
            &mut mgr,
            "template_validate",
            json!({"template_id": "bangla-lesson"}),
        );
        assert_eq!(out["id"], "bangla-lesson", "E16 D28 template validates");
        let templates = dispatch(&mut mgr, "templates_list", json!({}));
        let bangla = templates["templates"]
            .as_array()
            .expect("templates")
            .iter()
            .find(|t| t["id"] == "bangla-lesson")
            .expect("bangla-lesson shipped")
            .clone();
        assert!(
            bangla["variables"]
                .as_array()
                .expect("E16 variables")
                .iter()
                .any(|v| v["name"] == "title"),
            "E16 D28 Bangla title variable"
        );

        // E18 performance (RM-6878): shipped named device
        // performance profiles loaded (budget data, not
        // measured performance).
        let out = dispatch(&mut mgr, "perf_profiles_inspect", json!({}));
        let profiles = out["report"]["profiles"].as_array().expect("E18 profiles");
        assert!(!profiles.is_empty(), "E18 D28 named profiles shipped");
        assert!(profiles[0]["name"].is_string(), "E18 D28 profile name");
        assert!(profiles[0]["tier"].is_string(), "E18 D28 profile tier");

        // E19 plugin UI (RM-6928): shipped declarative panel
        // example manifest loaded; panel contribution pinned,
        // declaration grants nothing.
        let manifest_text = std::fs::read_to_string(
            repo_root().join("examples/plugins/panel-declarative/plugin.json"),
        )
        .expect("panel-declarative manifest");
        let manifest: Value = serde_json::from_str(&manifest_text).expect("manifest json");
        assert_eq!(
            manifest["contributions"]["panels"][0]["zone"], "right",
            "E19 D28 panel zone"
        );
        assert_eq!(
            manifest["contributions"]["panels"][0]["widgets"]
                .as_array()
                .expect("E19 widgets")
                .len(),
            3,
            "E19 D28 panel widgets"
        );
        let out = dispatch(
            &mut mgr,
            "plugin_manifest_inspect",
            json!({"id": manifest["id"], "kind": manifest["kind"],
                   "version": manifest["version"], "capabilities": []}),
        );
        assert_eq!(out["report"]["id"], manifest["id"], "E19 D28 manifest id");
        assert_eq!(
            out["report"]["granted"],
            json!([]),
            "E19 D28 nothing granted"
        );

        // E20 testing (RM-6978): whole shipped template catalog
        // validates in one dispatch (smoke suite).
        let out = dispatch(&mut mgr, "template_validate", json!({}));
        assert_eq!(out["valid"], true, "E20 D28 catalog valid");
        assert_eq!(
            out["templates"].as_array().expect("E20 templates").len(),
            6,
            "E20 D28 six shipped templates"
        );

        // E04 timeline (RM-6178): shipped dialogue-scene
        // template instantiated; resulting timeline loads.
        let (root, mut mgr, outcome) = instantiate("d28-e04", "dialogue-scene");
        assert_eq!(outcome["template_id"], "dialogue-scene", "E04 D28 outcome");
        dispatch(&mut mgr, "project_open", json!({"path": "scene-out"}));
        let timeline = dispatch(&mut mgr, "timeline_summary", json!({}));
        assert!(
            timeline["duration_frames"].as_u64().unwrap_or(0) > 0,
            "E04 D28 instantiated timeline duration"
        );
        let _ = std::fs::remove_dir_all(&root);

        // E08 asset browser (RM-6378): shipped explainer-short
        // template instantiated; its asset inventory loads.
        let (root, mut mgr, outcome) = instantiate("d28-e08", "explainer-short");
        assert_eq!(outcome["template_id"], "explainer-short", "E08 D28 outcome");
        dispatch(&mut mgr, "project_open", json!({"path": "scene-out"}));
        let report = dispatch(&mut mgr, "project_validate", json!({}));
        assert_eq!(report["valid"], true, "E08 D28 instantiated project valid");
        let assets = dispatch(&mut mgr, "asset_list", json!({}));
        assert!(assets["assets"].is_array(), "E08 D28 asset inventory loads");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn d41_subtitle_lint_hook_executes_through_plugin_runtime() {
        // Temp workspace: copied fox project + shipped plugin,
        // so sidecars never land in the repo examples.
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

        // E19 plugin UI (RM-6941): host discovers and runs the
        // shipped plugin; lenient thresholds pass.
        let listed = dispatch(&mut mgr, "plugins_list", json!({}));
        assert!(
            listed["plugins"]
                .as_array()
                .expect("E19 plugins")
                .iter()
                .any(|p| p["id"] == "subtitle-lint"),
            "E19 D41 plugin discovered by host"
        );
        let out = dispatch(
            &mut mgr,
            "plugin_run",
            json!({"id": "subtitle-lint",
                   "args": {"max_chars": 10000, "max_chars_per_second": 10000.0}}),
        );
        assert_eq!(out["plugin_id"], "subtitle-lint", "E19 D41 plugin id");
        assert_eq!(out["result"]["ok"], true, "E19 D41 lenient run passes");

        // E16 localization (RM-6791): hook lints the real cues
        // via its subtitles_list callback; strict length fails.
        let out = dispatch(
            &mut mgr,
            "plugin_run",
            json!({"id": "subtitle-lint", "args": {"max_chars": 5}}),
        );
        assert!(
            out["result"]["cues_checked"].as_u64().expect("E16 cues") >= 4,
            "E16 D41 real cues checked"
        );
        assert_eq!(out["result"]["ok"], false, "E16 D41 strict lint fails");
        assert!(
            !out["result"]["findings"]
                .as_array()
                .expect("E16 findings")
                .is_empty(),
            "E16 D41 findings on long cues"
        );

        // E15 accessibility (RM-6741): reading-speed threshold
        // is the caption-accessibility gate; verdict flips.
        let strict = dispatch(
            &mut mgr,
            "plugin_run",
            json!({"id": "subtitle-lint",
                   "args": {"max_chars": 10000, "max_chars_per_second": 1.0}}),
        );
        assert_eq!(
            strict["result"]["ok"], false,
            "E15 D41 unreadable speed fails"
        );

        // E17 review (RM-6841): read-only plugin's comment_add
        // callback is denied; no review comment is written.
        let out = dispatch(
            &mut mgr,
            "plugin_run",
            json!({"id": "subtitle-lint", "args": {"try_write": true}}),
        );
        assert_eq!(
            out["result"]["write_attempt"], "denied",
            "E17 D41 write denied"
        );
        assert_eq!(
            out["denied_calls"].as_array().expect("E17 denied").len(),
            1,
            "E17 D41 one denied callback"
        );
        let comments = dispatch(&mut mgr, "comments_list", json!({}));
        assert_eq!(
            comments["comments"].as_array().expect("E17 comments").len(),
            0,
            "E17 D41 denied write left no comment"
        );

        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn counted_ids_partition_against_fix_e_zeroed_pool() {
        // In scope: D04/D05/D07/D28/D29/D41/D45/D46 x E01..E20.
        let mut pool: BTreeSet<String> = BTreeSet::new();
        for ws in 1..=20u32 {
            for dim in [4u32, 5, 7, 28, 29, 41, 45, 46] {
                pool.insert(format!("RM-{}", 6000 + (ws - 1) * 50 + dim));
            }
        }
        assert_eq!(pool.len(), 160, "in-scope pool");
        let counted: BTreeSet<&str> = COUNTED_IDS.iter().copied().collect();
        assert_eq!(counted.len(), COUNTED_IDS.len(), "counted ids distinct");
        assert_eq!(counted.len(), 112, "112 counted");
        let zeroed: BTreeSet<&str> = ZEROED.iter().map(|(id, _)| *id).collect();
        assert_eq!(zeroed.len(), ZEROED.len(), "zeroed ids distinct");
        assert_eq!(zeroed.len(), 48, "48 zeroed");
        for id in counted.iter().chain(zeroed.iter()) {
            assert!(pool.contains(*id), "{id} outside fix-e zeroed pool");
        }
        assert!(counted.is_disjoint(&zeroed), "counted/zeroed disjoint");
        assert_eq!(
            counted.len() + zeroed.len(),
            pool.len(),
            "partition exhaustive"
        );
        for (id, reason) in ZEROED {
            assert!(!reason.is_empty(), "{id} zeroed without reason");
        }
    }
}
