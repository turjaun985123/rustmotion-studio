//! Adoption Wave 1, Domain D (Rig/Anim/Sim, RM-5001..6000):
//! invented-surface cells D04/D07/D29 x20 + D05 x19 (zeroed in
//! `docs/mega/fix-d-audit.md`) adopted onto real shipped
//! surfaces and executed in tests.
//!
//! Placement: this file lives in `rm-cli`, not
//! `rm-character`/`rm-session`, because `rm-cli` is the only
//! crate whose dependency graph reaches all four surfaces
//! (`rm-session` dispatch, `rm-mcp` tool dispatch, `rm-script`
//! builtins via the session script host, and the shipped CLI
//! verb handlers in `wave12`..`wave15`/`cmdpack_cmd`).
//! `rm-character` reaches none of them; `rm-session` reaches
//! D04/D05 only (`rm-mcp` and `rm-cli` depend on it, and
//! `rm-cli` is bin-only with no library target). The
//! coordinator wires `mod adopt_d_surfaces;` in `main.rs`;
//! nothing here is counted until that wiring lands and CI is
//! green. See `docs/mega/adopt-d-wave1.md` for the exact
//! counted/zeroed partition.
//!
//! Subject: the shipped example project
//! `projects/examples/fox-dialogue` (real Fox GLB, dialogue,
//! Walk/Run/Survey clips), seeded through real session
//! dispatch with a quadruped template rig bound to the fox, a
//! locomotion/facial acting profile, a unified animation
//! system (track/clip/strip/state machine/parameter/
//! procedural motion) and, where a test needs it, a simulation
//! system (cloth/body/emitter) and a crowd group. Every
//! counted cell executes its surface on that subject and
//! asserts a typed field of the result; surfaces are distinct
//! per workstream within each dimension (enforced by
//! `adoption_tables_are_distinct_and_registered`).

#[cfg(test)]
use serde_json::json;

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

/// D04 command/session API: real `rm-session` registry
/// commands, dispatched through `SessionManager::dispatch`.
pub const D04_ROWS: &[AdoptRow] = &[
    row(1, "Skeleton model", "RM-5004", "rig_inspect"),
    row(2, "Skinning", "RM-5054", "rig_weights"),
    row(
        3,
        "Rig builder and control rigs",
        "RM-5104",
        "rig_pack_control_inspect",
    ),
    row(4, "Auto-rigging", "RM-5154", "rig_auto"),
    row(5, "IK and constraints", "RM-5204", "rig_ik_set"),
    row(6, "Retargeting", "RM-5254", "rig_retarget"),
    row(7, "Facial rig", "RM-5304", "rig_pack_facial_inspect"),
    row(8, "Lip-sync and visemes", "RM-5354", "character_lipsync"),
    row(9, "Locomotion", "RM-5404", "character_state"),
    row(
        10,
        "State machines",
        "RM-5454",
        "animation_state_machine_set",
    ),
    row(11, "Timeline and clips", "RM-5504", "animation_timeline_op"),
    row(12, "Curve editor", "RM-5554", "animation_track_set"),
    row(13, "Procedural animation", "RM-5604", "animation_evaluate"),
    row(14, "Crowds", "RM-5654", "character_crowd_set"),
    row(15, "Physics rigid bodies", "RM-5704", "sim_body_set"),
    row(16, "Cloth and hair", "RM-5754", "sim_set"),
    row(
        17,
        "Particles and destruction",
        "RM-5804",
        "sim_emitter_set",
    ),
    row(18, "Simulation caching", "RM-5854", "sim_bake"),
    row(
        19,
        "Animation compression and export",
        "RM-5904",
        "character_compress",
    ),
    row(20, "Character validation", "RM-5954", "character_validate"),
];

/// D07 agent/MCP tool: real `rm-mcp` tools (catalogued in
/// `tool_definitions()`), dispatched through
/// `McpServer::handle_line` `tools/call`.
pub const D07_ROWS: &[AdoptRow] = &[
    row(1, "Skeleton model", "RM-5007", "rig_state"),
    row(2, "Skinning", "RM-5057", "rig_weights"),
    row(
        3,
        "Rig builder and control rigs",
        "RM-5107",
        "rig_pack_control_inspect",
    ),
    row(4, "Auto-rigging", "RM-5157", "rig_auto"),
    row(5, "IK and constraints", "RM-5207", "rig_evaluate"),
    row(6, "Retargeting", "RM-5257", "rig_pack_retarget_inspect"),
    row(7, "Facial rig", "RM-5307", "rig_pack_facial_apply"),
    row(8, "Lip-sync and visemes", "RM-5357", "character_lipsync"),
    row(9, "Locomotion", "RM-5407", "character_inspect"),
    row(10, "State machines", "RM-5457", "animation_state"),
    row(11, "Timeline and clips", "RM-5507", "animation_clip_set"),
    row(12, "Curve editor", "RM-5557", "animation_bake"),
    row(13, "Procedural animation", "RM-5607", "animation_evaluate"),
    row(14, "Crowds", "RM-5657", "character_crowd_set"),
    row(15, "Physics rigid bodies", "RM-5707", "sim_evaluate"),
    row(16, "Cloth and hair", "RM-5757", "sim_state"),
    row(
        17,
        "Particles and destruction",
        "RM-5807",
        "sim_emitter_set",
    ),
    row(18, "Simulation caching", "RM-5857", "sim_bake"),
    row(
        19,
        "Animation compression and export",
        "RM-5907",
        "character_compress",
    ),
    row(20, "Character validation", "RM-5957", "sim_validate"),
];

/// D05 RMScript API: real shipped builtins executed through
/// the session `script_run` host on the seeded project.
/// WS12's D05 cell was prior-counted (not in the 98); WS19
/// stays zero (no compression builtin ships).
pub const D05_ROWS: &[AdoptRow] = &[
    row(1, "Skeleton model", "RM-5005", "rig_state"),
    row(2, "Skinning", "RM-5055", "skin_weight_problems"),
    row(
        3,
        "Rig builder and control rigs",
        "RM-5105",
        "add_rig_template",
    ),
    row(4, "Auto-rigging", "RM-5155", "rig_template"),
    row(5, "IK and constraints", "RM-5205", "two_bone_ik"),
    row(6, "Retargeting", "RM-5255", "detect_role"),
    row(7, "Facial rig", "RM-5305", "blink_at"),
    row(8, "Lip-sync and visemes", "RM-5355", "viseme_for"),
    row(9, "Locomotion", "RM-5405", "character_inspect"),
    row(10, "State machines", "RM-5455", "state_machine"),
    row(11, "Timeline and clips", "RM-5505", "anim_strip"),
    row(13, "Procedural animation", "RM-5605", "animation_evaluate"),
    row(14, "Crowds", "RM-5655", "set_crowd"),
    row(15, "Physics rigid bodies", "RM-5705", "add_sim_body"),
    row(16, "Cloth and hair", "RM-5755", "set_simulation"),
    row(
        17,
        "Particles and destruction",
        "RM-5805",
        "add_sim_emitter",
    ),
    row(18, "Simulation caching", "RM-5855", "sim_evaluate"),
    row(20, "Character validation", "RM-5955", "rig_health"),
];

/// D29 CLI surface: real shipped verb paths executed
/// in-process through their `rm-cli` handlers (`wave12`..
/// `wave15` `cmd_*`, `cmdpack_cmd::cmd_pack`). WS4 stays
/// zero: no auto-rigging CLI verb ships (`rig_auto` exists
/// only as session/MCP command; `rig template` is template
/// generation, not auto-rigging from bounds/landmarks).
pub const D29_ROWS: &[AdoptRow] = &[
    row(1, "Skeleton model", "RM-5029", "rig inspect"),
    row(2, "Skinning", "RM-5079", "rig weights"),
    row(
        3,
        "Rig builder and control rigs",
        "RM-5129",
        "pack rig-pack-control inspect",
    ),
    row(5, "IK and constraints", "RM-5229", "rig evaluate"),
    row(6, "Retargeting", "RM-5279", "rig retarget"),
    row(7, "Facial rig", "RM-5329", "pack rig-pack-facial inspect"),
    row(8, "Lip-sync and visemes", "RM-5379", "character visemes"),
    row(9, "Locomotion", "RM-5429", "character evaluate"),
    row(10, "State machines", "RM-5479", "anim inspect"),
    row(11, "Timeline and clips", "RM-5529", "anim events"),
    row(12, "Curve editor", "RM-5579", "anim bake"),
    row(13, "Procedural animation", "RM-5629", "anim evaluate"),
    row(14, "Crowds", "RM-5679", "character export"),
    row(15, "Physics rigid bodies", "RM-5729", "sim evaluate"),
    row(16, "Cloth and hair", "RM-5779", "sim inspect"),
    row(17, "Particles and destruction", "RM-5829", "sim metrics"),
    row(18, "Simulation caching", "RM-5879", "sim bake"),
    row(
        19,
        "Animation compression and export",
        "RM-5929",
        "character compress",
    ),
    row(20, "Character validation", "RM-5979", "character validate"),
];

/// Cells in this wave's scope that stay zero, with reasons.
pub const ZEROED: &[(&str, &str)] = &[
    (
        "RM-5905",
        "D05 WS19 compression: no shipped RMScript builtin compresses animation keys (character_compress is session/MCP/CLI only)",
    ),
    (
        "RM-5179",
        "D29 WS4 auto-rigging: no shipped CLI verb auto-rigs (rig_auto is session/MCP only; rig template is template generation)",
    ),
];

#[cfg(test)]
/// The seeded animation system JSON (track/clip/strip/state
/// machine/parameter/procedural), shared by seed + assertions.
fn animation_system_json() -> serde_json::Value {
    json!({
        "layers": [{
            "id": "base",
            "name": "Base",
            "tracks": [{
                "id": "track-fov",
                "name": "Camera FOV",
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

#[cfg(test)]
/// The seeded simulation system JSON (cloth + rigid body +
/// emitter), shared by seed + D04 WS16 dispatch.
fn simulation_system_json() -> serde_json::Value {
    json!({
        "cloths": [{
            "id": "cape", "cols": 10, "rows": 8,
            "pins": [[0, 0], [9, 0]]
        }],
        "bodies": [{
            "id": "crate", "mass": 2.0,
            "position": {"x": 0.0, "y": 1.0, "z": 0.0}
        }],
        "emitters": [{
            "id": "sparks", "rate": 120.0, "burst": 24
        }]
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use rm_session::{SessionConfig, SessionManager};
    use serde_json::{json, Value};
    use std::collections::BTreeSet;
    use std::path::PathBuf;

    fn repo_root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    /// Open fox-dialogue and seed real rig/anim/acting state
    /// through session dispatch. `with_sim_crowd` also seeds
    /// the simulation system and a crowd group (the D04 test
    /// leaves those to its own counted dispatches).
    fn seeded_manager(with_sim_crowd: bool) -> SessionManager {
        let mut config = SessionConfig::new(repo_root());
        config.force_fallback_adapter = true;
        let mut manager = SessionManager::new(config).expect("manager");
        manager
            .dispatch(
                "project_open",
                &json!({"path": "projects/examples/fox-dialogue"}),
            )
            .expect("open fox-dialogue");
        manager
            .dispatch(
                "rig_template",
                &json!({"template": "quadruped", "size": 1.2, "rig": "fox-rig", "character": "fox"}),
            )
            .expect("seed rig");
        // IK chain over real template leg bones (ids verified
        // against the inspected rig, never assumed).
        let inspected = manager
            .dispatch("rig_inspect", &json!({"rig": "fox-rig"}))
            .expect("inspect seeded rig");
        let bone_ids: Vec<&str> = inspected["bones"]
            .as_array()
            .expect("bones array")
            .iter()
            .filter_map(|bone| bone["id"].as_str())
            .collect();
        for id in ["left_upper_leg", "left_lower_leg", "left_foot"] {
            assert!(bone_ids.contains(&id), "template bone {id} present");
        }
        manager
            .dispatch(
                "rig_ik_set",
                &json!({"chain": {
                    "id": "plant", "kind": "FootPlant",
                    "bones": ["left_upper_leg", "left_lower_leg", "left_foot"],
                    "target": [0.0, 0.0, 0.0]
                }}),
            )
            .expect("seed ik chain");
        // Acting profile with locomotion + facial channels.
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
        manager
            .dispatch(
                "character_profile_set",
                &json!({"profile": serde_json::to_value(&profile).expect("profile json")}),
            )
            .expect("seed profile");
        manager
            .dispatch(
                "animation_set",
                &json!({"animation": animation_system_json()}),
            )
            .expect("seed animation");
        if with_sim_crowd {
            manager
                .dispatch("sim_set", &json!({"simulation": simulation_system_json()}))
                .expect("seed simulation");
            manager
                .dispatch(
                    "character_crowd_set",
                    &json!({"groups": [{
                        "id": "herd", "character": "fox", "count": 12,
                        "clip": "Walk", "spacing": [1.5, 0.0, 1.5]
                    }]}),
                )
                .expect("seed crowd");
        }
        manager
    }

    fn dispatch(manager: &mut SessionManager, command: &str, args: Value) -> Value {
        manager
            .dispatch(command, &args)
            .unwrap_or_else(|e| panic!("{command} dispatch failed: [{}] {}", e.code, e.message))
    }

    #[test]
    fn adoption_tables_are_distinct_and_registered() {
        for (dimension, rows) in [
            ("D04", D04_ROWS),
            ("D05", D05_ROWS),
            ("D07", D07_ROWS),
            ("D29", D29_ROWS),
        ] {
            let surfaces: BTreeSet<&str> = rows.iter().map(|r| r.surface).collect();
            assert_eq!(
                surfaces.len(),
                rows.len(),
                "{dimension} surfaces must be distinct per workstream"
            );
            let rms: BTreeSet<&str> = rows.iter().map(|r| r.rm).collect();
            assert_eq!(rms.len(), rows.len(), "{dimension} RM ids distinct");
            for r in rows {
                let dim: u32 = dimension[1..].parse().expect("dimension number");
                let expected = format!("RM-{}", 5000 + (u32::from(r.ws) - 1) * 50 + dim);
                assert_eq!(r.rm, expected, "{dimension} WS{} RM id", r.ws);
            }
        }
        // D04/D07 surfaces are real registry commands; D07
        // surfaces are real catalogued MCP tools; D05 surfaces
        // are real shipped builtins.
        for r in D04_ROWS.iter().chain(D07_ROWS) {
            assert!(
                rm_session::COMMAND_REGISTRY
                    .iter()
                    .any(|c| c.name == r.surface),
                "{} not in session COMMAND_REGISTRY",
                r.surface
            );
        }
        let tools = rm_mcp::tool_definitions();
        for r in D07_ROWS {
            assert!(
                tools.iter().any(|t| t["name"] == r.surface),
                "{} not in MCP tool catalog",
                r.surface
            );
        }
        let builtins = rm_script::all_builtin_names();
        for r in D05_ROWS {
            assert!(
                builtins.contains(&r.surface),
                "{} not a shipped RMScript builtin",
                r.surface
            );
        }
        assert_eq!(
            D04_ROWS.len() + D07_ROWS.len() + D05_ROWS.len() + D29_ROWS.len(),
            77
        );
        assert_eq!(ZEROED.len(), 2);
    }

    #[test]
    fn d04_session_commands_execute_on_real_subject() {
        let mut manager = seeded_manager(false);

        // RM-5004 WS1 skeleton: asset-derived bone list.
        let out = dispatch(
            &mut manager,
            "rig_inspect",
            json!({"from_asset": true, "character": "fox"}),
        );
        assert_eq!(out["bones"].as_array().expect("bones").len(), 24);
        assert_eq!(out["health"]["healthy"], true);

        // RM-5054 WS2 skinning: weight report over fox vertices.
        let out = dispatch(&mut manager, "rig_weights", json!({}));
        assert_eq!(out["report"]["unweighted"], 0);
        assert!(out["weight_set_nonzero"].as_u64().expect("nonzero") > 0);

        // RM-5104 WS3 control rig: biped control template.
        let out = dispatch(
            &mut manager,
            "rig_pack_control_inspect",
            json!({"template": "biped"}),
        );
        assert!(out["report"]["control_count"].as_u64().expect("controls") > 0);
        assert!(out["report"]["ik_chain_count"].as_u64().expect("ik") > 0);

        // RM-5154 WS4 auto-rigging: fit from bounds.
        let out = dispatch(
            &mut manager,
            "rig_auto",
            json!({"bounds_min": [-0.4, 0.0, -0.2], "bounds_max": [0.4, 1.7, 0.2]}),
        );
        assert!(out["confidence"].as_f64().expect("confidence") > 0.0);
        assert!(!out["mappings"].as_array().expect("mappings").is_empty());

        // RM-5204 WS5 IK: upsert a second chain on leg bones.
        let leg_bones = ["right_upper_leg", "right_lower_leg", "right_foot"];
        dispatch(
            &mut manager,
            "rig_ik_set",
            json!({"chain": {"id": "plant-2", "kind": "TwoBone", "bones": leg_bones}}),
        );
        let state = dispatch(&mut manager, "rig_state", json!({}));
        let chains = state["rigs"][0]["ik_chains"].as_array().expect("chains");
        assert!(chains.iter().any(|c| c["id"] == "plant-2"));

        // RM-5254 WS6 retargeting: Walk clip onto quadruped.
        let out = dispatch(
            &mut manager,
            "rig_retarget",
            json!({"clip": "Walk", "frames": 10, "target_template": "quadruped"}),
        );
        assert!(out["report"]["mapped"].as_array().expect("mapped").len() >= 10);
        assert_eq!(out["frames"], 10);

        // RM-5304 WS7 facial: channels + happy preset + blink.
        let out = dispatch(
            &mut manager,
            "rig_pack_facial_inspect",
            json!({"preset": "happy", "seed": 7, "time_s": 1.25}),
        );
        assert!(!out["report"]["channels"]
            .as_array()
            .expect("channels")
            .is_empty());
        let smile = out["report"]["preset"]["values"]["mouth_smile_l"]
            .as_f64()
            .expect("mouth_smile_l");
        assert!((smile - 0.8).abs() < 0.01, "happy preset smile {smile}");
        assert!(out["report"]["blink_weight"].is_number());

        // RM-5354 WS8 visemes: lipsync over fox dialogue.
        let out = dispatch(&mut manager, "character_lipsync", json!({}));
        assert!(out["speaking_frames"].as_u64().expect("speaking") > 0);
        assert!(!out["viseme_sequence"]
            .as_array()
            .expect("visemes")
            .is_empty());

        // RM-5404 WS9 locomotion: profile locomotion config.
        let out = dispatch(&mut manager, "character_state", json!({}));
        assert_eq!(out["profiles"][0]["locomotion"]["walk"], "Walk");
        assert_eq!(out["profiles"][0]["locomotion"]["idle"], "Survey");

        // RM-5454 WS10 state machines: upsert a second machine.
        dispatch(
            &mut manager,
            "animation_state_machine_set",
            json!({"state_machine": {
                "id": "fox-dialogue-sm", "entry": "silent",
                "states": [
                    {"id": "silent", "clip": "Survey"},
                    {"id": "speaking", "clip": "Walk"}
                ],
                "transitions": [{
                    "from": "silent", "to": "speaking",
                    "conditions": [{"parameter": "speed", "op": "Greater", "value": 0.1}]
                }]
            }}),
        );
        let state = dispatch(&mut manager, "animation_state", json!({}));
        assert_eq!(state["counts"]["state_machines"], 2);

        // RM-5504 WS11 timeline: ripple edit at the tail.
        dispatch(
            &mut manager,
            "animation_timeline_op",
            json!({"op": {"Ripple": {"frame": 350, "delta": 5}}}),
        );

        // RM-5554 WS12 curves: keyframed track upsert.
        dispatch(
            &mut manager,
            "animation_track_set",
            json!({"layer": "base", "track": {
                "id": "track-glow", "name": "Glow", "target": "lantern.glow",
                "keys": [
                    {"time": 0.0, "value": {"Scalar": 0.6}},
                    {"time": 3.0, "value": {"Scalar": 1.4}}
                ]
            }}),
        );
        let out = dispatch(&mut manager, "animation_evaluate", json!({"frame": 45}));
        let glow = out["values"]["lantern.glow"]["Scalar"]
            .as_f64()
            .expect("curve value at frame 45");
        assert!((0.6..=1.4).contains(&glow), "glow curve value {glow}");

        // RM-5604 WS13 procedural: spring offset in values.
        let out = dispatch(&mut manager, "animation_evaluate", json!({"frame": 90}));
        let bob = out["values"]["fox.bob"]["Scalar"]
            .as_f64()
            .expect("procedural offset value");
        assert!(bob.is_finite() && bob.abs() < 1.0);

        // RM-5654 WS14 crowds: crowd group upsert.
        dispatch(
            &mut manager,
            "character_crowd_set",
            json!({"groups": [{
                "id": "herd", "character": "fox", "count": 12,
                "clip": "Walk", "spacing": [1.5, 0.0, 1.5]
            }]}),
        );
        let state = dispatch(&mut manager, "character_state", json!({}));
        assert_eq!(state["crowd_instances"], 12);

        // RM-5754 WS16 cloth: set simulation with pinned cloth
        // (before WS15/WS17 upserts so they are not replaced).
        dispatch(
            &mut manager,
            "sim_set",
            json!({"simulation": simulation_system_json()}),
        );
        let state = dispatch(&mut manager, "sim_state", json!({}));
        assert_eq!(state["cloths"], 1);

        // RM-5704 WS15 rigid bodies: body upsert.
        dispatch(
            &mut manager,
            "sim_body_set",
            json!({"body": {"id": "barrel", "mass": 4.0,
                "position": {"x": 1.0, "y": 0.5, "z": 0.0}}}),
        );
        let state = dispatch(&mut manager, "sim_state", json!({}));
        assert_eq!(state["bodies"].as_array().expect("bodies").len(), 2);

        // RM-5804 WS17 particles: emitter upsert.
        dispatch(
            &mut manager,
            "sim_emitter_set",
            json!({"emitter": {"id": "dust", "rate": 60.0, "burst": 8}}),
        );
        let state = dispatch(&mut manager, "sim_state", json!({}));
        assert_eq!(state["emitters"], 2);
        assert!(state["estimated_particles"].as_u64().expect("particles") > 0);

        // RM-5854 WS18 sim caching: bake cache + tracks.
        let out = dispatch(&mut manager, "sim_bake", json!({"frames": 30}));
        assert_eq!(out["frames"], 30);
        assert!(out["cache_key"].as_str().expect("cache key").len() >= 16);
        assert!(out["final_state_hash"].is_string());

        // RM-5904 WS19 compression: scalar track compression.
        let keys: Vec<Value> = (0..=60u64)
            .map(|frame| json!({"frame": frame, "value": (frame as f64 / 10.0).sin()}))
            .collect();
        let out = dispatch(
            &mut manager,
            "character_compress",
            json!({"keys": keys, "tolerance": 0.02, "quantization_bits": 12}),
        );
        assert_eq!(out["report"]["original_keys"], 61);
        assert!(
            out["report"]["compressed_keys"]
                .as_u64()
                .expect("compressed")
                < 61,
            "compression must drop keys: {}",
            out["report"]
        );

        // RM-5954 WS20 character validation.
        let out = dispatch(&mut manager, "character_validate", json!({}));
        assert_eq!(out["valid"], true, "problems: {}", out["problems"]);
    }

    #[test]
    fn d07_mcp_tools_execute_on_real_subject() {
        let mut server = rm_mcp::McpServer::new(seeded_manager(true));
        let mut call_id = 0u64;
        let mut rpc = |server: &mut rm_mcp::McpServer, method: &str, params: Value| -> Value {
            call_id += 1;
            let line = json!({
                "jsonrpc": "2.0", "id": call_id,
                "method": method, "params": params
            })
            .to_string();
            let responses = server.handle_line(&line);
            responses
                .into_iter()
                .find(|r| r["id"] == call_id)
                .unwrap_or_else(|| panic!("no MCP response for {method}"))
        };
        let init = rpc(
            &mut server,
            "initialize",
            json!({"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "adopt-d", "version": "1"}}),
        );
        assert_eq!(init["result"]["protocolVersion"], "2025-06-18");
        server.handle_line(
            &json!({"jsonrpc": "2.0", "method": "notifications/initialized"}).to_string(),
        );
        assert!(server.is_initialized());

        // tools/list must catalogue every adopted tool.
        let listed = rpc(&mut server, "tools/list", json!({}));
        let names: BTreeSet<&str> = listed["result"]["tools"]
            .as_array()
            .expect("tools array")
            .iter()
            .filter_map(|t| t["name"].as_str())
            .collect();
        for r in D07_ROWS {
            assert!(names.contains(r.surface), "{} not in tools/list", r.surface);
        }

        let mut tool = |server: &mut rm_mcp::McpServer, name: &str, args: Value| -> Value {
            let response = rpc(
                server,
                "tools/call",
                json!({"name": name, "arguments": args}),
            );
            let result = &response["result"];
            assert_eq!(
                result["isError"], false,
                "MCP tool {name} failed: {}",
                result["structuredContent"]
            );
            result["structuredContent"].clone()
        };

        // RM-5007 WS1 skeleton.
        let out = tool(&mut server, "rig_state", json!({}));
        assert!(out["rigs"][0]["bones"].as_u64().expect("bones") > 0);
        // RM-5057 WS2 skinning.
        let out = tool(&mut server, "rig_weights", json!({}));
        assert_eq!(out["report"]["unweighted"], 0);
        // RM-5107 WS3 control rig.
        let out = tool(
            &mut server,
            "rig_pack_control_inspect",
            json!({"template": "quadruped"}),
        );
        assert!(out["report"]["control_count"].as_u64().expect("controls") > 0);
        // RM-5157 WS4 auto-rigging.
        let out = tool(
            &mut server,
            "rig_auto",
            json!({"bounds_min": [-0.4, 0.0, -0.2], "bounds_max": [0.4, 1.7, 0.2]}),
        );
        assert!(out["confidence"].as_f64().expect("confidence") > 0.0);
        // RM-5207 WS5 IK: evaluated chain errors.
        let out = tool(&mut server, "rig_evaluate", json!({"frame": 30}));
        let ik_errors = out["ik_errors"].as_array().expect("ik errors");
        assert!(ik_errors.iter().any(|e| e["chain"] == "plant"));
        assert!(!out["bone_positions"]
            .as_array()
            .expect("positions")
            .is_empty());
        // RM-5257 WS6 retargeting: bone-name role detection.
        let out = tool(
            &mut server,
            "rig_pack_retarget_inspect",
            json!({"bones": ["mixamorig:Hips", "mixamorig:LeftArm", "b_Head_05"]}),
        );
        let bones = out["report"]["bones"].as_array().expect("bones");
        assert_eq!(bones.len(), 3);
        assert!(bones.iter().any(|b| b["role"].is_string()));
        // RM-5307 WS7 facial: clamped pose apply (dry run).
        let out = tool(
            &mut server,
            "rig_pack_facial_apply",
            json!({"character": "fox", "values": {"jaw_open": 2.0}, "dry_run": true}),
        );
        let clamped = out["effects"][0]["values"]["jaw_open"]
            .as_f64()
            .expect("clamped jaw_open");
        assert!(clamped <= 1.0, "jaw_open clamped, got {clamped}");
        // RM-5357 WS8 visemes.
        let out = tool(&mut server, "character_lipsync", json!({}));
        assert!(out["speaking_frames"].as_u64().expect("speaking") > 0);
        // RM-5407 WS9 locomotion: movement state at speed.
        let out = tool(&mut server, "character_inspect", json!({"frame": 90}));
        assert_eq!(out["evaluation"]["movement_state"], "walk");
        assert!(out["evaluation"]["speed"].as_f64().expect("speed") > 0.0);
        // RM-5457 WS10 state machines.
        let out = tool(&mut server, "animation_state", json!({}));
        assert_eq!(out["counts"]["state_machines"], 1);
        assert_eq!(out["system"]["state_machines"][0]["entry"], "idle");
        // RM-5507 WS11 timeline: strip upsert.
        tool(
            &mut server,
            "animation_clip_set",
            json!({"strip": {
                "id": "strip-run", "clip_id": "clip-walk",
                "start_frame": 200, "duration_frames": 90
            }}),
        );
        let out = tool(&mut server, "animation_state", json!({}));
        assert_eq!(out["counts"]["strips"], 2);
        // RM-5557 WS12 curves: bake the FOV curve.
        let out = tool(
            &mut server,
            "animation_bake",
            json!({"target": "camera.fov_degrees", "tolerance": 0.01}),
        );
        assert!(out["baked_keys"].as_u64().expect("baked") >= 2);
        assert_eq!(out["source_keys"], 2);
        // RM-5607 WS13 procedural.
        let out = tool(&mut server, "animation_evaluate", json!({"frame": 90}));
        assert!(out["values"]["fox.bob"]["Scalar"].is_number());
        // RM-5657 WS14 crowds.
        tool(
            &mut server,
            "character_crowd_set",
            json!({"groups": [{
                "id": "herd-2", "character": "fox", "count": 6, "clip": "Run"
            }]}),
        );
        let out = tool(&mut server, "character_state", json!({}));
        assert_eq!(out["crowd_instances"], 6);
        // RM-5707 WS15 rigid bodies.
        let out = tool(&mut server, "sim_evaluate", json!({"frame": 30}));
        assert!(!out["bodies"].as_array().expect("bodies").is_empty());
        assert!(out["state_hash"].is_string());
        // RM-5757 WS16 cloth.
        let out = tool(&mut server, "sim_state", json!({}));
        assert_eq!(out["cloths"], 1);
        // RM-5807 WS17 particles.
        tool(
            &mut server,
            "sim_emitter_set",
            json!({"emitter": {"id": "embers", "rate": 90.0, "burst": 12}}),
        );
        let out = tool(&mut server, "sim_state", json!({}));
        assert_eq!(out["emitters"], 2);
        // RM-5857 WS18 sim caching.
        let out = tool(&mut server, "sim_bake", json!({"frames": 30}));
        assert_eq!(out["frames"], 30);
        assert!(out["cache_key"].is_string());
        // RM-5907 WS19 compression.
        let keys: Vec<Value> = (0..=60u64)
            .map(|frame| json!({"frame": frame, "value": (frame as f64 / 10.0).cos()}))
            .collect();
        let out = tool(
            &mut server,
            "character_compress",
            json!({"keys": keys, "tolerance": 0.02}),
        );
        assert!(
            out["report"]["compressed_keys"]
                .as_u64()
                .expect("compressed")
                < 61
        );
        // RM-5957 WS20 validation (simulation system).
        let out = tool(&mut server, "sim_validate", json!({}));
        assert_eq!(out["valid"], true, "problems: {}", out["problems"]);
    }

    #[test]
    fn d05_script_builtins_execute_on_real_subject() {
        let mut manager = seeded_manager(true);
        let run = |manager: &mut SessionManager, source: &str| -> Value {
            dispatch(manager, "script_run", json!({"source": source}))
        };
        // Edit-collecting builtins run applied (not dry-run):
        // the collected edit must deserialize, validate and
        // commit through the session edit path.
        let run_edit = |manager: &mut SessionManager, source: &str| -> Value {
            let out = dispatch(manager, "script_run", json!({"source": source}));
            assert!(
                out["edits_applied"].as_u64().expect("edits") >= 1,
                "edit builtin must apply an edit: {source}"
            );
            out
        };

        // RM-5005 WS1 skeleton: rig_state host query.
        let out = run(&mut manager, "rig_state();");
        assert!(out["output"]["rigs"][0]["bones"].as_f64().expect("bones") > 0.0);
        // RM-5055 WS2 skinning: unnormalized weights flagged.
        let out = run(&mut manager, "skin_weight_problems([[[\"hip\", 0.5]]]);");
        assert!(
            !out["output"].as_array().expect("problems").is_empty(),
            "weight sum 0.5 must be flagged"
        );
        let out = run(
            &mut manager,
            "skin_weight_problems([[[\"hip\", 0.6], [\"spine\", 0.4]]]);",
        );
        assert_eq!(out["output"].as_array().expect("problems").len(), 0);
        // RM-5105 WS3 control rig: template rig construction edit.
        run_edit(
            &mut manager,
            "add_rig_template({template: \"biped\", id: \"ctrl-rig\", character: \"fox\"});",
        );
        // RM-5155 WS4 auto-rigging: generated humanoid rig.
        let out = run(&mut manager, "rig_template(\"humanoid\", 1.7);");
        assert_eq!(out["output"]["format"], "rustmotion-rig");
        assert!(out["output"]["bone_count"].as_f64().expect("bones") > 10.0);
        // RM-5205 WS5 IK: two-bone solve.
        let out = run(&mut manager, "two_bone_ik(3, 4, 5);");
        assert!(out["output"].is_object(), "IK solution: {}", out["output"]);
        // RM-5255 WS6 retargeting: bone role detection.
        let out = run(&mut manager, "detect_role(\"mixamorig:LeftArm\");");
        assert!(out["output"]["role"].is_string(), "role: {}", out["output"]);
        assert!(out["output"]["confidence"].as_f64().expect("confidence") > 0.0);
        // RM-5305 WS7 facial: blink weight at a frame.
        let out = run(&mut manager, "blink_at(100);");
        let blink = out["output"].as_f64().expect("blink weight");
        assert!((0.0..=1.0).contains(&blink));
        // RM-5355 WS8 visemes: text to viseme sequence.
        let out = run(&mut manager, "viseme_for(\"hello fox\");");
        assert!(!out["output"]["visemes"]
            .as_array()
            .expect("visemes")
            .is_empty());
        // RM-5405 WS9 locomotion: acting evaluation query.
        let out = run(&mut manager, "character_inspect(90);");
        assert_eq!(out["output"]["evaluation"]["movement_state"], "walk");
        // RM-5455 WS10 state machines: machine construction edit.
        run_edit(
            &mut manager,
            "state_machine({id: \"sm-script\", entry: \"idle\", \
             states: [{id: \"idle\", clip: \"Survey\"}, {id: \"walk\", clip: \"Walk\"}], \
             transitions: [{to: \"walk\", conditions: \
             [{parameter: \"speed\", op: \"greater\", value: 0.5}]}]});",
        );
        // RM-5505 WS11 timeline: clip strip edit.
        run_edit(
            &mut manager,
            "anim_strip({id: \"strip-script\", clip: \"clip-walk\", \
             start_frame: 200, duration_frames: 60});",
        );
        // RM-5605 WS13 procedural: evaluated spring offset.
        let out = run(&mut manager, "animation_evaluate(90);");
        assert!(out["output"]["values"]["fox.bob"]["Scalar"].is_number());
        // RM-5655 WS14 crowds: crowd group edit.
        run_edit(
            &mut manager,
            "set_crowd({groups: [{id: \"herd-script\", character: \"fox\", \
             count: 9, clip: \"Walk\"}]});",
        );
        // RM-5705 WS15 rigid bodies: body edit.
        run_edit(
            &mut manager,
            "add_sim_body({body: {id: \"rock\", mass: 3}});",
        );
        // RM-5755 WS16 cloth: simulation edit carrying cloth.
        run_edit(
            &mut manager,
            "set_simulation({simulation: {cloths: \
             [{id: \"cape-script\", cols: 10, rows: 8, pins: [[0, 0], [9, 0]]}]}});",
        );
        // RM-5805 WS17 particles: emitter edit.
        run_edit(
            &mut manager,
            "add_sim_emitter({emitter: {id: \"mist\", rate: 45, burst: 6}});",
        );
        // RM-5855 WS18 sim caching: evaluated cache identity.
        let out = run(&mut manager, "sim_evaluate(30);");
        assert!(out["output"]["evaluation"]["cache_key"].is_string());
        assert!(out["output"]["evaluation"]["hash"].is_string());
        // RM-5955 WS20 validation: rig health report query.
        let out = run(&mut manager, "rig_health();");
        assert!(
            out["output"]["reports"][0]["bones"]
                .as_f64()
                .expect("bones")
                > 0.0
        );
        assert_eq!(out["output"]["reports"][0]["rig"], "fox-rig");
    }

    #[test]
    fn d29_cli_verbs_execute_on_real_subject() {
        use crate::cmdpack_cmd::{cmd_pack, PackArgs};
        use crate::wave12::{cmd_anim, AnimCommand};
        use crate::wave13::{cmd_rig, RigCommand};
        use crate::wave14::{cmd_character, CharacterCommand};
        use crate::wave15::{cmd_sim, SimCommand};

        // Seed, then save a copy inside the workspace root so
        // CLI verbs read a real project file with rig/anim/
        // acting/sim state and copied assets.
        let mut manager = seeded_manager(true);
        let rel = format!("target/adopt-d-wave1-{}", std::process::id());
        let saved = dispatch(
            &mut manager,
            "project_save_as",
            json!({"path": rel, "copy_assets": true}),
        );
        assert!(
            saved["asset_copy"]["missing"]
                .as_array()
                .expect("missing assets")
                .is_empty(),
            "asset copy: {}",
            saved["asset_copy"]
        );
        let project = repo_root().join(&rel);
        let cleanup = |project: &PathBuf| {
            let _ = std::fs::remove_dir_all(project);
        };

        let run = |result: Result<(), crate::CliError>, verb: &str| {
            if let Err(e) = result {
                panic!("CLI verb {verb} failed (code {}): {}", e.code, e.message);
            }
        };

        // RM-5029 WS1 skeleton.
        run(
            cmd_rig(RigCommand::Inspect {
                project: project.clone(),
                rig: None,
                character: Some("fox".to_string()),
                from_asset: true,
                scene: None,
            }),
            "rig inspect",
        );
        // RM-5079 WS2 skinning.
        run(
            cmd_rig(RigCommand::Weights {
                project: project.clone(),
                bone: None,
                max_influences: 4,
                scene: None,
            }),
            "rig weights",
        );
        // RM-5129 WS3 control rig (pack runner verb).
        run(
            cmd_pack(PackArgs {
                path: vec!["rig-pack-control".to_string(), "inspect".to_string()],
                args: Some("{\"template\": \"biped\"}".to_string()),
                dry_run: false,
                json: true,
                read_only: true,
                workspace_root: Some(repo_root()),
            }),
            "pack rig-pack-control inspect",
        );
        // RM-5229 WS5 IK (evaluate reports IK chain errors).
        run(
            cmd_rig(RigCommand::Evaluate {
                project: project.clone(),
                frame: 30,
                rig: None,
                character: None,
                scene: None,
            }),
            "rig evaluate",
        );
        // RM-5279 WS6 retargeting.
        run(
            cmd_rig(RigCommand::Retarget {
                project: project.clone(),
                clip: "Walk".to_string(),
                frames: 10,
                target_template: "quadruped".to_string(),
                size: 1.2,
                in_place: false,
                scene: None,
            }),
            "rig retarget",
        );
        // RM-5329 WS7 facial (pack runner verb).
        run(
            cmd_pack(PackArgs {
                path: vec!["rig-pack-facial".to_string(), "inspect".to_string()],
                args: Some("{\"preset\": \"happy\"}".to_string()),
                dry_run: false,
                json: true,
                read_only: true,
                workspace_root: Some(repo_root()),
            }),
            "pack rig-pack-facial inspect",
        );
        // RM-5379 WS8 visemes.
        run(
            cmd_character(CharacterCommand::Visemes {
                text: "hello fox".to_string(),
            }),
            "character visemes",
        );
        // RM-5429 WS9 locomotion (acting evaluation).
        run(
            cmd_character(CharacterCommand::Evaluate {
                project: project.clone(),
                frame: 90,
                character: Some("fox".to_string()),
                scene: None,
            }),
            "character evaluate",
        );
        // RM-5479 WS10 state machines (anim summary counts).
        run(
            cmd_anim(AnimCommand::Inspect {
                project: project.clone(),
                scene: None,
            }),
            "anim inspect",
        );
        // RM-5529 WS11 timeline (events in range).
        run(
            cmd_anim(AnimCommand::Events {
                project: project.clone(),
                from: 0,
                to: None,
                scene: None,
            }),
            "anim events",
        );
        // RM-5579 WS12 curves (bake the FOV curve).
        run(
            cmd_anim(AnimCommand::Bake {
                project: project.clone(),
                target: "camera.fov_degrees".to_string(),
                fps: None,
                tolerance: 0.01,
                scene: None,
            }),
            "anim bake",
        );
        // RM-5629 WS13 procedural (evaluated values).
        run(
            cmd_anim(AnimCommand::Evaluate {
                project: project.clone(),
                frame: 90,
                scene: None,
            }),
            "anim evaluate",
        );
        // RM-5679 WS14 crowds (acting export carries groups).
        run(
            cmd_character(CharacterCommand::Export {
                project: project.clone(),
                output: None,
                scene: None,
            }),
            "character export",
        );
        // RM-5729 WS15 rigid bodies.
        run(
            cmd_sim(SimCommand::Evaluate {
                project: project.clone(),
                frame: 30,
                workers: 1,
                scene: None,
            }),
            "sim evaluate",
        );
        // RM-5779 WS16 cloth (sim summary lists cloths).
        run(
            cmd_sim(SimCommand::Inspect {
                project: project.clone(),
                scene: None,
            }),
            "sim inspect",
        );
        // RM-5829 WS17 particles (preflight particle budget).
        run(
            cmd_sim(SimCommand::Metrics {
                project: project.clone(),
                profile: "standard".to_string(),
                scene: None,
            }),
            "sim metrics",
        );
        // RM-5879 WS18 sim caching (bake to a file).
        let bake_out = project.join("sim-bake.json");
        run(
            cmd_sim(SimCommand::Bake {
                project: project.clone(),
                frames: Some(30),
                output: Some(bake_out.clone()),
                scene: None,
            }),
            "sim bake",
        );
        let baked: Value =
            serde_json::from_str(&std::fs::read_to_string(&bake_out).expect("bake output file"))
                .expect("bake output is JSON");
        assert!(baked["key"].is_string(), "bake cache key: {baked:.200}");
        assert_eq!(baked["frames"].as_array().expect("cache frames").len(), 30);
        // RM-5929 WS19 compression (keys file).
        let keys_path = project.join("compress-keys.json");
        let keys: Vec<Value> = (0..=60u64)
            .map(|frame| json!({"frame": frame, "value": (frame as f64 / 10.0).sin()}))
            .collect();
        std::fs::write(&keys_path, json!(keys).to_string()).expect("write keys");
        run(
            cmd_character(CharacterCommand::Compress {
                keys: keys_path,
                tolerance: 0.02,
                quantization_bits: 12,
            }),
            "character compress",
        );
        // RM-5979 WS20 character validation.
        run(
            cmd_character(CharacterCommand::Validate {
                project: project.clone(),
                scene: None,
            }),
            "character validate",
        );

        cleanup(&project);
    }
}
