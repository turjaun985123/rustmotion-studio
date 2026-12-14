//! Adoption Wave 1, Domain C (3D/Render RM-4001..5000):
//! invented-surface cells D04/D05/D07/D29 zeroed in
//! `docs/mega/fix-c-audit.md`, adopted onto real surfaces.
//! Counting: `docs/mega/adopt-c-wave1.md`.
//!
//! Placement: `rm-session`, because session dispatch lives
//! here (`SessionManager::dispatch` over
//! `registry::COMMAND_REGISTRY`); `rm-render` cannot reach
//! the session, MCP, CLI, or RMScript hosts.
//!
//! - D04: each workstream maps to a distinct real registry
//!   command (scene/material/light/camera/render/web/sim/
//!   finishing/perf packs), dispatched on a real shipped
//!   example project, typed result asserted per workstream.
//! - D07: the same 20 commands executed as real MCP tools
//!   through `rm_mcp::McpServer::handle_line` (`tools/call`
//!   JSON-RPC). Wiring: `rm-mcp` must be added as a
//!   dev-dependency of `rm-session` (dev-dependency cycles
//!   are allowed; `rm-mcp` depends on `rm-session` normally).
//! - D05: real RMScript builtins executed via the shipped
//!   `script_run` host on real example projects. C11/C12/C13
//!   stay zero: no shipped builtin addresses the render
//!   graph or backend tier selection (see audit doc).
//! - D29: real shipped `rustmotion` CLI verbs executed as
//!   the built binary (subprocess from the test).
//!   `rm-cli` is binary-only (no lib target), so no
//!   in-process call exists to make; executing the shipped
//!   binary is the genuine surface. The binary is located
//!   via `RUSTMOTION_BIN` or beside the test binary in the
//!   target profile directory (workspace `cargo test`
//!   builds it before running tests).
//!
//! No surface is invented: every command name is asserted
//! against `COMMAND_REGISTRY`, every MCP tool against
//! `rm_mcp::tool_definitions`, every builtin against
//! `rm_script::all_builtin_names`, and CLI verbs are the
//! shipped clap tree (`world`, `inspect`, `material …`,
//! `renderer …`, `web …`, `sim …`, `finish …`, `pack …`).

use serde_json::{json, Value};

#[cfg(test)]
use crate::{SessionConfig, SessionManager};

/// One D04/D07 adoption case: a distinct registry command
/// executed on a real example project (or, for the two
/// pack-inspect cases, on authored scene values: the
/// material-studio key-light colour temperature subject and
/// the playback frame-budget subject).
pub struct SurfaceCase {
    pub workstream: &'static str,
    pub name: &'static str,
    /// Example project to open first, relative to repo root.
    pub project: Option<&'static str>,
    pub command: &'static str,
    pub args: fn() -> Value,
    pub check: fn(&Value),
}

const SCENE_GRAPH: &str = "projects/examples/scene-graph-showcase";
const MATERIAL: &str = "projects/examples/material-studio";
const SIM: &str = "projects/examples/sim-showcase";
const FOX: &str = "projects/examples/fox-dialogue";

fn num(value: &Value) -> f64 {
    value.as_f64().unwrap_or(f64::NAN)
}

pub const SURFACE_CASES: &[SurfaceCase] = &[
    SurfaceCase {
        workstream: "C01",
        name: "Scene graph",
        project: Some(SCENE_GRAPH),
        command: "scene_nodes",
        args: || json!({"frame": 0}),
        check: |out| {
            let nodes = out["nodes"].as_array().expect("C01 nodes array");
            assert!(nodes.len() > 10, "C01 evaluated nodes: {}", nodes.len());
            assert!(
                nodes.iter().any(|n| n["name"] == "orb"),
                "C01 orb node present"
            );
            assert!(out["stats"]["authored_nodes"].as_u64().unwrap_or(0) > 10);
        },
    },
    SurfaceCase {
        workstream: "C02",
        name: "Transform hierarchy",
        project: Some(SCENE_GRAPH),
        command: "node_world_transform",
        args: || json!({"uid": "orb", "frame": 0}),
        check: |out| {
            assert_eq!(out["name"], "orb", "C02 node name");
            assert_eq!(
                out["world_matrix"].as_array().map(|m| m.len()),
                Some(16),
                "C02 world matrix is 4x4"
            );
            assert!(out["world_position"]["y"].is_number(), "C02 world y");
            assert!(out["parent_uid"].is_string() || out["parent_uid"].is_null());
        },
    },
    SurfaceCase {
        workstream: "C03",
        name: "Geometry and mesh",
        project: None,
        command: "asset_inspect",
        args: || json!({"path": "projects/examples/scene-graph-showcase/assets/Fox.glb"}),
        check: |out| {
            assert!(
                out["meshes"].as_u64().unwrap_or(0) >= 1,
                "C03 meshes: {out}"
            );
            assert!(
                out["triangles"].as_u64().unwrap_or(0) > 0,
                "C03 triangles: {out}"
            );
            assert!(out["vertices"].as_u64().unwrap_or(0) > 0, "C03 vertices");
        },
    },
    SurfaceCase {
        workstream: "C04",
        name: "Materials and PBR",
        project: Some(MATERIAL),
        command: "material_inspect",
        args: || json!({"object": "preset-metal"}),
        check: |out| {
            // hero-metal instance overrides roughness to 0.14
            // over the metal preset (material-studio project).
            let roughness = num(&out["material"]["roughness"]);
            assert!((roughness - 0.14).abs() < 1e-6, "C04 roughness {roughness}");
            assert!(num(&out["material"]["metallic"]) > 0.9, "C04 metallic");
        },
    },
    SurfaceCase {
        workstream: "C05",
        name: "Textures and samplers",
        project: Some(MATERIAL),
        command: "visual_validate",
        args: || json!({}),
        check: |out| {
            assert_eq!(out["valid"], true, "C05 visual validate: {out}");
            assert_eq!(out["counts"]["textures"], 5, "C05 texture registry size");
        },
    },
    SurfaceCase {
        workstream: "C06",
        name: "Lighting",
        project: Some(MATERIAL),
        command: "light_mixer",
        args: || json!({}),
        check: |out| {
            let lights = out["lights"].as_array().expect("C06 lights");
            assert!(
                lights.iter().any(|l| l["id"] == "key"),
                "C06 key light: {out}"
            );
            assert!(
                lights.iter().any(|l| l["id"] == "softbox"),
                "C06 area softbox"
            );
        },
    },
    SurfaceCase {
        workstream: "C07",
        name: "Shadows",
        project: Some(MATERIAL),
        command: "light_mixer_set",
        args: || json!({"light": "key", "cast_shadow": false}),
        check: |out| {
            assert_eq!(out["project_name"], "material-studio", "C07 state: {out}");
        },
    },
    SurfaceCase {
        workstream: "C08",
        name: "Cameras",
        project: Some(SCENE_GRAPH),
        command: "viewport_frame",
        args: || json!({"uids": ["orb"], "fov_deg": 40.0, "aspect": 1.777_777_8}),
        check: |out| {
            assert_eq!(out["scope"], "uids", "C08 frame scope: {out}");
            assert!(num(&out["camera"]["distance"]) > 0.0, "C08 fit distance");
            assert!(out["camera"]["target"]["y"].is_number(), "C08 target");
        },
    },
    SurfaceCase {
        workstream: "C09",
        name: "Culling and LOD",
        project: Some(SCENE_GRAPH),
        command: "viewport_marquee",
        args: || {
            json!({
                "camera": {"target": [0.0, 1.0, 0.0], "yaw_deg": 0.0,
                           "pitch_deg": 0.0, "distance": 30.0, "fov_deg": 60.0},
                "aspect": 1.777_777_8,
                "rect": [-1.0, -1.0, 1.0, 1.0],
                "mode": "intersect",
                "kind": "mesh",
            })
        },
        check: |out| {
            let count = out["count"].as_u64().unwrap_or(0);
            assert!(count > 0, "C09 marquee mesh hits: {out}");
            assert_eq!(
                out["nodes"].as_array().map(|n| n.len() as u64),
                Some(count),
                "C09 count matches node list"
            );
        },
    },
    SurfaceCase {
        workstream: "C10",
        name: "Instancing and batching",
        project: Some(SCENE_GRAPH),
        command: "viewport_stats",
        args: || json!({"frame": 0}),
        check: |out| {
            assert!(
                out["draw_calls_estimate"].as_u64().unwrap_or(0) > 0,
                "C10 draw-call estimate: {out}"
            );
            assert!(
                out["triangles_estimate"].as_u64().unwrap_or(0) > 0,
                "C10 triangle estimate"
            );
        },
    },
    SurfaceCase {
        workstream: "C11",
        name: "Render graph",
        project: Some(MATERIAL),
        command: "render_graph",
        args: || json!({"frame": 0}),
        check: |out| {
            assert_eq!(out["project_name"], "material-studio", "C11 project");
            let passes = out["graph"]["passes"].as_array().expect("C11 passes");
            assert!(passes.len() > 3, "C11 declared passes: {}", passes.len());
            assert!(out["text"].as_str().unwrap_or("").contains("pass"));
        },
    },
    SurfaceCase {
        workstream: "C12",
        name: "WebGPU backend",
        project: None,
        command: "web_capabilities",
        args: || json!({"webgpu": true, "webgl2": true, "workers": true, "storage": true}),
        check: |out| {
            assert_eq!(out["tier"], "webgpu", "C12 tier selection: {out}");
        },
    },
    SurfaceCase {
        workstream: "C13",
        name: "WebGL2 fallback",
        project: None,
        command: "renderer_contract",
        args: || {
            json!({"backend": "webgl2", "width": 960, "height": 540,
                   "msaa_samples": 1, "hdr": false, "shadow_cascades": 2,
                   "storage_buffers": false, "tone_mapping": "aces"})
        },
        check: |out| {
            assert_eq!(out["ok"], true, "C13 contract ok: {out}");
            assert_eq!(out["contract"]["backend"], "WebGl2", "C13 backend tier");
        },
    },
    SurfaceCase {
        workstream: "C14",
        name: "Post-processing",
        project: Some(MATERIAL),
        command: "post_stack_set",
        args: || {
            json!({"stack": [
                {"effect": "Ssao", "enabled": true},
                {"effect": "Bloom", "enabled": true},
                {"effect": "Grading", "enabled": true},
            ]})
        },
        check: |out| {
            let order: Vec<&str> = out["resolved_order"]
                .as_array()
                .expect("C14 resolved order")
                .iter()
                .filter_map(Value::as_str)
                .collect();
            assert_eq!(order.len(), 3, "C14 stack size: {out}");
            assert!(
                order.iter().any(|e| e.contains("bloom")),
                "C14 bloom in {order:?}"
            );
        },
    },
    SurfaceCase {
        workstream: "C15",
        name: "Color management",
        project: None,
        command: "render_pack_color_inspect",
        // Warm key-light colour from material-studio (5200 K
        // directional, authored sRGB triple 1.0/0.96/0.9).
        args: || json!({"rgb": [1.0, 0.96, 0.9], "tone_mapper": "aces", "exposure": 1.12}),
        check: |out| {
            assert_eq!(out["command"], "render_pack_color_inspect");
            assert_eq!(out["report"]["tone_mapper"], "aces", "C15 mapper");
            let lum = num(&out["report"]["luminance"]);
            assert!(lum > 0.5 && lum <= 1.0, "C15 luminance {lum}");
            assert_eq!(out["report"]["in_srgb_gamut"], true, "C15 gamut");
        },
    },
    SurfaceCase {
        workstream: "C16",
        name: "Particles and effects",
        project: Some(SIM),
        command: "sim_emitter_set",
        args: || {
            json!({"emitter": {
                "id": "adopt-sparks",
                "position": {"x": 1.05, "y": 0.7, "z": 0.55},
                "direction": {"x": 0.0, "y": 1.0, "z": 0.0},
                "spread_deg": 40.0, "rate": 30.0, "burst": 40,
                "lifetime": 1.4, "speed": 1.2, "seed": 1234,
            }})
        },
        check: |out| {
            assert!(out["project_name"].is_string(), "C16 state: {out}");
        },
    },
    SurfaceCase {
        workstream: "C17",
        name: "Terrain and environment",
        project: Some(SIM),
        command: "sim_ground",
        args: || json!({"x": 0.0, "z": 0.0}),
        check: |out| {
            assert_eq!(out["x"], 0.0, "C17 query x");
            assert!(
                out["ground"].is_object() || out["ground"].is_null(),
                "C17 ground: {out}"
            );
        },
    },
    SurfaceCase {
        workstream: "C18",
        name: "Text and 2D overlays",
        project: Some(FOX),
        command: "finish_caption_qa",
        args: || json!({"max_cps": 20.0}),
        check: |out| {
            assert!(
                out["report"]["cues"].as_u64().unwrap_or(0) > 0,
                "C18 caption cues: {out}"
            );
            assert!(out["report"]["languages"].is_array(), "C18 languages");
        },
    },
    SurfaceCase {
        workstream: "C19",
        name: "Performance and GPU memory",
        project: None,
        command: "perf_frame_budget_inspect",
        args: || json!({"mode": "playback", "frame_ms": 12.5}),
        check: |out| {
            assert_eq!(out["report"]["mode"], "playback", "C19 mode");
            assert!(num(&out["report"]["budget_ms"]) > 0.0, "C19 budget");
            // Budget data only; no measured claim (RM-1850 law).
            assert_eq!(out["report"]["measured"], false, "C19 unmeasured label");
        },
    },
    SurfaceCase {
        workstream: "C20",
        name: "Renderer verification",
        project: Some(SCENE_GRAPH),
        command: "scene_snapshot",
        args: || json!({"frame": 0}),
        check: |out| {
            let hash = out["snapshot"]["hash"].as_str().unwrap_or("");
            assert_eq!(hash.len(), 64, "C20 snapshot sha256: {out}");
            assert!(hash.chars().all(|c| c.is_ascii_hexdigit()), "C20 hash hex");
        },
    },
];

/// One D05 adoption case: a real RMScript builtin executed
/// through the shipped `script_run` host.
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
        workstream: "C01",
        builtin: "add_node",
        project: SCENE_GRAPH,
        source: "add_node({name: \"adopt-set\", kind: \"group\", tags: [\"adopt\"]});",
        check: |out| assert_eq!(edits(out), 1, "C01 D05 edits: {out}"),
    },
    ScriptCase {
        workstream: "C02",
        builtin: "move_node",
        project: SCENE_GRAPH,
        source: "move_node({uid: \"orb\", position: vec3(0.5, 1.25, 0)});",
        check: |out| assert_eq!(edits(out), 1, "C02 D05 edits: {out}"),
    },
    ScriptCase {
        workstream: "C03",
        builtin: "add_object",
        project: MATERIAL,
        source: "add_object({id: \"adopt-sphere\", kind: \"sphere\", position: vec3(0, 1, 0), scale: vec3(0.5, 0.5, 0.5), color: color(\"#d9a441\")});",
        check: |out| assert_eq!(edits(out), 1, "C03 D05 edits: {out}"),
    },
    ScriptCase {
        workstream: "C04",
        builtin: "set_material_preset",
        project: MATERIAL,
        source: "set_material_preset({id: \"preset-plastic\", preset: \"ceramic\"});",
        check: |out| assert_eq!(edits(out), 1, "C04 D05 edits: {out}"),
    },
    ScriptCase {
        workstream: "C05",
        builtin: "set_material_library",
        project: MATERIAL,
        // Re-register material-studio's full texture registry
        // (sampler anisotropy raised on the base map) plus its
        // hero-metal instance, so no reference dangles.
        source: "set_material_library({textures: [{id: \"checker-base\", path: \"assets/checker-base.png\", color_space: \"Srgb\", alpha: \"Opaque\", sampler: {wrap_u: \"Repeat\", wrap_v: \"Repeat\", anisotropy: 16}, uv: {offset: {x: 0, y: 0}, tiling: {x: 6, y: 6}, rotation_degrees: 0, channel: 0}}, {id: \"checker-normal\", path: \"assets/checker-normal.png\", color_space: \"Linear\", alpha: \"Opaque\", sampler: {wrap_u: \"Repeat\", wrap_v: \"Repeat\", anisotropy: 8}, uv: {offset: {x: 0, y: 0}, tiling: {x: 6, y: 6}, rotation_degrees: 0, channel: 0}}, {id: \"checker-mr\", path: \"assets/checker-mr.png\", color_space: \"Data\", alpha: \"Opaque\", sampler: {wrap_u: \"Repeat\", wrap_v: \"Repeat\"}, uv: {offset: {x: 0, y: 0}, tiling: {x: 6, y: 6}, rotation_degrees: 0, channel: 0}}, {id: \"checker-ao\", path: \"assets/checker-ao.png\", color_space: \"Linear\", alpha: \"Opaque\", sampler: {wrap_u: \"Repeat\", wrap_v: \"Repeat\"}, uv: {offset: {x: 0, y: 0}, tiling: {x: 6, y: 6}, rotation_degrees: 0, channel: 0}}, {id: \"grid-emissive\", path: \"assets/grid-emissive.png\", color_space: \"Srgb\", alpha: \"Opaque\", sampler: {wrap_u: \"Repeat\", wrap_v: \"Repeat\"}, uv: {offset: {x: 0, y: 0}, tiling: {x: 3, y: 3}, rotation_degrees: 0, channel: 0}}], materials: [{id: \"studio-floor\", material: {base_color: {r: 1, g: 1, b: 1, a: 1}, metallic: 0, roughness: 1, textures: {base_color: \"checker-base\", metallic_roughness: \"checker-mr\", normal: \"checker-normal\", occlusion: \"checker-ao\"}}}], instances: [{id: \"hero-metal\", base: \"preset:metal\", overrides: {roughness: 0.14}}]});",
        check: |out| assert_eq!(edits(out), 1, "C05 D05 edits: {out}"),
    },
    ScriptCase {
        workstream: "C06",
        builtin: "apply_lighting_preset",
        project: MATERIAL,
        source: "apply_lighting_preset({preset: \"golden-hour\"});",
        check: |out| assert_eq!(edits(out), 1, "C06 D05 edits: {out}"),
    },
    ScriptCase {
        workstream: "C07",
        builtin: "set_lights",
        project: MATERIAL,
        source: "set_lights({directional: true, direction: vec3(-0.55, 1, 0.4), directional_intensity: 2.4, cast_shadow: true, temperature_kelvin: 5200});",
        check: |out| assert_eq!(edits(out), 1, "C07 D05 edits: {out}"),
    },
    ScriptCase {
        workstream: "C08",
        builtin: "set_camera",
        project: MATERIAL,
        source: "set_camera({position: vec3(0, 1.7, 8.4), look_at: vec3(0, 0.65, -0.6), fov: 35});",
        check: |out| assert_eq!(edits(out), 1, "C08 D05 edits: {out}"),
    },
    ScriptCase {
        workstream: "C09",
        builtin: "set_node_flags",
        project: SCENE_GRAPH,
        source: "set_node_flags({uid: \"hidden-crate\", render_enabled: false});",
        check: |out| assert_eq!(edits(out), 1, "C09 D05 edits: {out}"),
    },
    ScriptCase {
        workstream: "C10",
        builtin: "instantiate_prefab",
        project: SCENE_GRAPH,
        source: "instantiate_prefab({prefab: \"lamp\", name: \"lamp-adopt\", position: vec3(2, 0, 0)});",
        check: |out| assert_eq!(edits(out), 1, "C10 D05 edits: {out}"),
    },
    ScriptCase {
        workstream: "C14",
        builtin: "set_post",
        project: MATERIAL,
        source: "set_post({post_stack: [\"Ssao\", \"Bloom\", \"Grading\"], exposure: 1.12});",
        check: |out| assert_eq!(edits(out), 1, "C14 D05 edits: {out}"),
    },
    ScriptCase {
        workstream: "C15",
        builtin: "kelvin_rgb",
        project: MATERIAL,
        source: "kelvin_rgb(5200);",
        check: |out| {
            assert_eq!(edits(out), 0, "C15 D05 pure builtin: {out}");
            assert!(out["output"].is_object() || out["output"].is_array(), "C15 rgb: {out}");
        },
    },
    ScriptCase {
        workstream: "C16",
        builtin: "add_sim_emitter",
        project: SIM,
        source: "add_sim_emitter({emitter: {id: \"adopt-sparks\", position: {x: 1.05, y: 0.7, z: 0.55}, direction: {x: 0, y: 1, z: 0}, spread_deg: 40, rate: 30, burst: 40, lifetime: 1.4, speed: 1.2, seed: 1234}});",
        check: |out| assert_eq!(edits(out), 1, "C16 D05 edits: {out}"),
    },
    ScriptCase {
        workstream: "C17",
        builtin: "set_environment",
        project: MATERIAL,
        source: "set_environment({preset: \"daylight\", intensity: 1.15, rotation_degrees: 24, show_background: true});",
        check: |out| assert_eq!(edits(out), 1, "C17 D05 edits: {out}"),
    },
    ScriptCase {
        workstream: "C18",
        builtin: "add_text_layer",
        project: FOX,
        source: "add_text_layer({id: \"adopt-title\", text: \"শিয়াল\", start_frame: 0, duration_frames: 60, font_size_px: 42, bold: true});",
        check: |out| assert_eq!(edits(out), 1, "C18 D05 edits: {out}"),
    },
    ScriptCase {
        workstream: "C19",
        builtin: "scene_stats",
        project: SCENE_GRAPH,
        source: "scene_stats({frame: 0});",
        check: |out| {
            assert_eq!(edits(out), 0, "C19 D05 query: {out}");
            assert!(out["output"].is_object(), "C19 stats record: {out}");
        },
    },
    ScriptCase {
        workstream: "C20",
        builtin: "visual_validate",
        project: MATERIAL,
        source: "visual_validate();",
        check: |out| {
            assert_eq!(edits(out), 0, "C20 D05 query: {out}");
            assert_eq!(out["output"]["valid"], true, "C20 validate: {out}");
        },
    },
];

/// One D29 adoption case: a shipped CLI verb (argv after the
/// binary name) whose first stdout JSON line is asserted.
pub struct CliCase {
    pub workstream: &'static str,
    pub argv: &'static [&'static str],
    pub check: fn(&Value),
}

pub const CLI_CASES: &[CliCase] = &[
    CliCase {
        workstream: "C01",
        argv: &["world", SCENE_GRAPH],
        check: |out| {
            assert_eq!(out["event"], "project.world", "C01 D29 event");
            assert!(out["node_count"].as_u64().unwrap_or(0) > 10, "C01 nodes");
            assert!(out["nodes"]
                .as_array()
                .is_some_and(|n| n.iter().any(|x| x["name"] == "orb")));
        },
    },
    CliCase {
        workstream: "C02",
        argv: &["world", SCENE_GRAPH, "--name", "orb"],
        check: |out| {
            let nodes = out["nodes"].as_array().expect("C02 D29 nodes");
            assert_eq!(nodes.len(), 1, "C02 D29 orb only: {out}");
            assert!(nodes[0]["world_position"]["y"].is_number(), "C02 world y");
        },
    },
    CliCase {
        workstream: "C03",
        argv: &[
            "inspect",
            "projects/examples/scene-graph-showcase/assets/Fox.glb",
        ],
        check: |out| {
            assert!(
                out["triangles"].as_u64().unwrap_or(0) > 0,
                "C03 D29 triangles: {out}"
            );
            assert!(out["meshes"].as_u64().unwrap_or(0) >= 1, "C03 D29 meshes");
        },
    },
    CliCase {
        workstream: "C04",
        argv: &[
            "material",
            "inspect",
            "--project",
            MATERIAL,
            "--object",
            "preset-metal",
        ],
        check: |out| {
            assert_eq!(out["event"], "material.inspect", "C04 D29 event: {out}");
            let roughness = num(&out["material"]["roughness"]);
            assert!(
                (roughness - 0.14).abs() < 1e-6,
                "C04 D29 roughness {roughness}"
            );
        },
    },
    CliCase {
        workstream: "C05",
        argv: &["material", "validate", MATERIAL],
        check: |out| {
            assert_eq!(out["event"], "material.validate", "C05 D29 event");
            assert_eq!(out["valid"], true, "C05 D29 valid");
            assert_eq!(out["counts"]["textures"], 5, "C05 D29 textures");
        },
    },
    CliCase {
        workstream: "C06",
        argv: &["material", "presets"],
        check: |out| {
            assert_eq!(out["event"], "material.presets", "C06 D29 event");
            let lighting = out["lighting_presets"]
                .as_array()
                .expect("C06 lighting presets");
            assert!(
                lighting.iter().any(|p| p["name"] == "golden-hour"),
                "C06 preset: {out}"
            );
        },
    },
    CliCase {
        workstream: "C07",
        argv: &[
            "renderer",
            "contract",
            "--backend",
            "native",
            "--shadow-cascades",
            "4",
            "--hdr",
        ],
        check: |out| {
            assert_eq!(out["event"], "renderer.contract", "C07 D29 event: {out}");
            assert_eq!(out["contract"]["shadow_cascades"], 4, "C07 cascades");
        },
    },
    CliCase {
        workstream: "C08",
        argv: &[
            "pack",
            "render-pack-camera",
            "inspect",
            "--args",
            "{\"focal_mm\":35,\"subject_radius\":1.5}",
        ],
        check: |out| {
            assert_eq!(out["event"], "pack.result", "C08 D29 event: {out}");
            assert!(num(&out["result"]["report"]["fov_y_deg"]) > 0.0, "C08 fov");
            assert!(
                num(&out["result"]["report"]["fit_distance"]) > 0.0,
                "C08 fit"
            );
        },
    },
    CliCase {
        workstream: "C09",
        argv: &[
            "world",
            SCENE_GRAPH,
            "--kind",
            "mesh",
            "--pick",
            "0,1,10,0,0,-1",
        ],
        check: |out| {
            let nodes = out["nodes"].as_array().expect("C09 D29 nodes");
            assert!(!nodes.is_empty(), "C09 D29 mesh filter");
            assert!(nodes.iter().all(|n| n["kind"] == "mesh"), "C09 mesh only");
            assert!(out["pick"].is_object(), "C09 pick result: {out}");
        },
    },
    CliCase {
        workstream: "C10",
        argv: &["world", SCENE_GRAPH, "--stats"],
        check: |out| {
            assert!(
                out["stats"]["draw_calls_estimate"].as_u64().unwrap_or(0) > 0,
                "C10 D29 draw calls: {out}"
            );
            assert!(
                out["prefabs"].as_array().is_some_and(|p| !p.is_empty()),
                "C10 prefabs"
            );
        },
    },
    CliCase {
        workstream: "C11",
        argv: &["renderer", "graph", MATERIAL],
        check: |out| {
            assert_eq!(out["event"], "renderer.graph", "C11 D29 event: {out}");
            assert!(
                out["graph"]["passes"]
                    .as_array()
                    .is_some_and(|p| p.len() > 3),
                "C11 passes"
            );
        },
    },
    CliCase {
        workstream: "C12",
        argv: &["web", "capabilities", "--webgpu", "--webgl2"],
        check: |out| {
            assert_eq!(out["event"], "web_capabilities", "C12 D29 event: {out}");
            assert_eq!(out["capabilities"]["tier"], "webgpu", "C12 tier");
        },
    },
    CliCase {
        workstream: "C13",
        argv: &[
            "renderer",
            "contract",
            "--backend",
            "webgl2",
            "--shadow-cascades",
            "2",
        ],
        check: |out| {
            assert_eq!(
                out["contract"]["backend"], "WebGl2",
                "C13 D29 backend: {out}"
            );
        },
    },
    CliCase {
        workstream: "C14",
        argv: &[
            "pack",
            "render-pack-settings",
            "apply",
            "--dry-run",
            "--args",
            "{\"tone_mapper\":\"aces\",\"exposure\":1.12}",
        ],
        check: |out| {
            assert_eq!(out["event"], "pack.result", "C14 D29 event: {out}");
            assert_eq!(
                out["result"]["effects"][0]["op"],
                "set_render_pack_settings"
            );
            assert_eq!(out["result"]["applied"], false, "C14 dry run unapplied");
        },
    },
    CliCase {
        workstream: "C15",
        argv: &[
            "material",
            "lut-validate",
            "projects/examples/material-studio/assets/warm.cube",
        ],
        check: |out| {
            assert_eq!(
                out["event"], "material.lut_validate",
                "C15 D29 event: {out}"
            );
            assert_eq!(out["valid"], true, "C15 LUT valid");
            assert!(out["size"].as_u64().unwrap_or(0) > 1, "C15 LUT size");
        },
    },
    CliCase {
        workstream: "C16",
        argv: &["sim", "evaluate", SIM, "--frame", "60"],
        check: |out| {
            assert_eq!(out["event"], "sim.evaluate", "C16 D29 event: {out}");
            assert!(out["metrics"].is_object(), "C16 metrics");
            assert!(out["state_hash"].is_string(), "C16 hash");
        },
    },
    CliCase {
        workstream: "C17",
        argv: &["sim", "ground", SIM, "--x", "0", "--z", "0"],
        check: |out| {
            assert_eq!(out["event"], "sim.ground", "C17 D29 event: {out}");
            assert!(
                out["ground"].is_object() || out["ground"].is_null(),
                "C17 ground"
            );
        },
    },
    CliCase {
        workstream: "C18",
        argv: &["finish", "caption-qa", FOX],
        check: |out| {
            assert!(
                out.to_string().contains("caption"),
                "C18 D29 caption event: {out}"
            );
            assert!(
                out["report"]["cues"].as_u64().unwrap_or(0) > 0
                    || out["cues"].as_u64().unwrap_or(0) > 0,
                "C18 cues: {out}"
            );
        },
    },
    CliCase {
        workstream: "C19",
        argv: &[
            "pack",
            "perf-frame-budget",
            "inspect",
            "--args",
            "{\"mode\":\"playback\",\"frame_ms\":12.5}",
        ],
        check: |out| {
            assert_eq!(out["event"], "pack.result", "C19 D29 event: {out}");
            assert_eq!(out["result"]["report"]["measured"], false, "C19 unmeasured");
            assert!(
                num(&out["result"]["report"]["budget_ms"]) > 0.0,
                "C19 budget"
            );
        },
    },
    CliCase {
        workstream: "C20",
        argv: &[
            "material",
            "compare",
            "projects/examples/material-studio/assets/checker-base.png",
            "projects/examples/material-studio/assets/checker-base.png",
        ],
        check: |out| {
            assert_eq!(out["event"], "material.compare", "C20 D29 event: {out}");
            assert_eq!(out["comparison"]["identical"], true, "C20 identical frames");
        },
    },
];

#[cfg(test)]
fn repo_root() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

#[cfg(test)]
fn manager() -> SessionManager {
    let mut config = SessionConfig::new(repo_root());
    config.force_fallback_adapter = true;
    SessionManager::new(config).expect("session manager")
}

#[cfg(test)]
fn open(mgr: &mut SessionManager, project: Option<&str>) {
    if let Some(path) = project {
        mgr.dispatch("project_open", &json!({"path": path}))
            .unwrap_or_else(|e| panic!("open {path}: [{}] {}", e.code, e.message));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn cases_are_distinct_and_registered() {
        let mut commands = BTreeSet::new();
        for case in SURFACE_CASES {
            assert!(
                commands.insert(case.command),
                "duplicate command {}",
                case.command
            );
            assert!(
                crate::registry::COMMAND_REGISTRY
                    .iter()
                    .any(|info| info.name == case.command),
                "{} {} not in COMMAND_REGISTRY",
                case.workstream,
                case.command
            );
        }
        assert_eq!(SURFACE_CASES.len(), 20);
        let builtins = rm_script::all_builtin_names();
        for case in SCRIPT_CASES {
            assert!(
                builtins.contains(&case.builtin),
                "{} builtin {} not shipped",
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
        assert_eq!(SCRIPT_CASES.len(), 17);
        assert_eq!(CLI_CASES.len(), 20);
        let mut verbs = BTreeSet::new();
        for case in CLI_CASES {
            assert!(verbs.insert(case.argv.join(" ")), "duplicate CLI argv");
        }
    }

    #[test]
    fn d04_session_dispatch_per_workstream() {
        for case in SURFACE_CASES {
            let mut mgr = manager();
            open(&mut mgr, case.project);
            let out = mgr
                .dispatch(case.command, &(case.args)())
                .unwrap_or_else(|e| {
                    panic!(
                        "{} D04 {} failed: [{}] {}",
                        case.workstream, case.command, e.code, e.message
                    )
                });
            (case.check)(&out);
            // Mutating cases: prove the state actually changed.
            match case.workstream {
                "C07" => {
                    let mixer = mgr.dispatch("light_mixer", &json!({})).expect("mixer");
                    let key = mixer["lights"]
                        .as_array()
                        .expect("lights")
                        .iter()
                        .find(|l| l["id"] == "key")
                        .expect("key light")
                        .clone();
                    assert_eq!(key["cast_shadow"], false, "C07 shadow toggled off");
                }
                "C16" => {
                    let state = mgr.dispatch("sim_state", &json!({})).expect("sim state");
                    assert!(
                        state["emitters"].as_u64().unwrap_or(0) >= 1,
                        "C16 emitter recorded: {state}"
                    );
                }
                _ => {}
            }
        }
    }

    #[test]
    fn d07_mcp_tool_dispatch_per_workstream() {
        let tools = rm_mcp::tool_definitions();
        for case in SURFACE_CASES {
            assert!(
                tools.iter().any(|t| t["name"] == case.command),
                "{} MCP tool {} not registered",
                case.workstream,
                case.command
            );
            let mut config = SessionConfig::new(repo_root());
            config.force_fallback_adapter = true;
            let mgr = SessionManager::new(config).expect("manager");
            let mut server = rm_mcp::McpServer::new(mgr);
            let call = |server: &mut rm_mcp::McpServer, id: u64, name: &str, args: Value| {
                let line = json!({
                    "jsonrpc": "2.0", "id": id, "method": "tools/call",
                    "params": {"name": name, "arguments": args},
                })
                .to_string();
                let responses = server.handle_line(&line);
                let response = responses.last().expect("MCP response").clone();
                assert_eq!(response["id"], id, "{name} response id");
                let result = &response["result"];
                assert_eq!(result["isError"], false, "{name} MCP tool error: {result}");
                result["structuredContent"].clone()
            };
            if let Some(path) = case.project {
                call(&mut server, 1, "project_open", json!({"path": path}));
            }
            let out = call(&mut server, 2, case.command, (case.args)());
            (case.check)(&out);
        }
    }

    #[test]
    fn d05_rmscript_builtins_per_workstream() {
        for case in SCRIPT_CASES {
            let mut mgr = manager();
            open(&mut mgr, Some(case.project));
            let out = mgr
                .dispatch("script_run", &json!({"source": case.source}))
                .unwrap_or_else(|e| {
                    panic!(
                        "{} D05 {} failed: [{}] {}",
                        case.workstream, case.builtin, e.code, e.message
                    )
                });
            (case.check)(&out);
        }
    }

    fn cli_binary() -> std::path::PathBuf {
        if let Ok(path) = std::env::var("RUSTMOTION_BIN") {
            return std::path::PathBuf::from(path);
        }
        let exe = std::env::current_exe().expect("current exe");
        // target/<profile>/deps/<test-binary> -> target/<profile>/rustmotion
        let profile_dir = exe
            .parent()
            .and_then(|deps| deps.parent())
            .expect("target profile dir")
            .to_path_buf();
        let name = if cfg!(windows) {
            "rustmotion.exe"
        } else {
            "rustmotion"
        };
        let candidate = profile_dir.join(name);
        assert!(
            candidate.is_file(),
            "shipped CLI binary not found at {} — build rm-cli first \
             (workspace cargo test does) or set RUSTMOTION_BIN",
            candidate.display()
        );
        candidate
    }

    #[test]
    fn d29_cli_verbs_per_workstream() {
        let binary = cli_binary();
        for case in CLI_CASES {
            let output = std::process::Command::new(&binary)
                .args(case.argv)
                .current_dir(repo_root())
                .output()
                .unwrap_or_else(|e| panic!("{} D29 spawn: {e}", case.workstream));
            assert!(
                output.status.success(),
                "{} D29 {:?} exit {:?}: {}",
                case.workstream,
                case.argv,
                output.status.code(),
                String::from_utf8_lossy(&output.stderr)
            );
            let stdout = String::from_utf8_lossy(&output.stdout);
            let first = stdout.lines().next().unwrap_or("");
            let value: Value = serde_json::from_str(first).unwrap_or_else(|e| {
                panic!("{} D29 stdout not JSON ({e}): {first}", case.workstream)
            });
            (case.check)(&value);
        }
    }
}
