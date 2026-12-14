//! Adoption Wave 2, Domain E (Editor/HCI RM-6001..7000), D29
//! CLI surface: the 20 cells zeroed in
//! `docs/mega/fix-e-audit.md` because w-e's argv parser was
//! invented and the shipped CLI never executed. Each cell
//! here executes a REAL shipped verb handler in-process
//! (the same entry the binary dispatches to) on a
//! per-workstream subject: shipped example projects, the
//! shipped example script, the shipped plugin tree, and
//! temp files where the verb writes output. Handlers return
//! `Result<(), CliError>` and print JSON events, so D29
//! asserts success on the real subject (plus output-file
//! contents where the verb writes one), not a typed payload.
//! Counting: `docs/mega/adopt-e-wave2.md`.
//!
//! rm-cli modules are cfg(test) here: the coordinator wires
//! `#[cfg(test)] mod adopt_e_surfaces;` in `main.rs`.

/// D29 cells adopted here (20, every E workstream).
pub const D29_COUNTED: &[&str] = &[
    "RM-6029", "RM-6079", "RM-6129", "RM-6179", "RM-6229", "RM-6279", "RM-6329", "RM-6379",
    "RM-6429", "RM-6479", "RM-6529", "RM-6579", "RM-6629", "RM-6679", "RM-6729", "RM-6779",
    "RM-6829", "RM-6879", "RM-6929", "RM-6979",
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cmdpack_cmd::{cmd_pack, PackArgs};
    use crate::host_cmd::{cmd_host, HostCommand};
    use crate::script_cmd::{cmd_script, ScriptCommand};
    use crate::wave11::{cmd_material, MaterialCommand};
    use crate::wave12::{cmd_anim, AnimCommand};
    use crate::wave13::{cmd_rig, RigCommand};
    use crate::wave18::{cmd_asset, AssetCommand};
    use crate::wave5::{cmd_comment, cmd_plugin, CommentCommand, PluginCommand};
    use std::path::PathBuf;

    fn repo_root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    fn example(name: &str) -> PathBuf {
        repo_root().join("projects/examples").join(name)
    }

    fn temp_dir(tag: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("rustmotion-adopt-e-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("temp dir");
        dir
    }

    fn run(result: Result<(), crate::CliError>, verb: &str) {
        if let Err(e) = result {
            panic!("CLI verb {verb} failed (code {}): {}", e.code, e.message);
        }
    }

    fn pack(path: &[&str], args: &str) -> PackArgs {
        PackArgs {
            path: path.iter().map(|s| s.to_string()).collect(),
            args: Some(args.to_string()),
            dry_run: false,
            json: true,
            read_only: true,
            workspace_root: Some(repo_root()),
        }
    }

    #[test]
    fn d29_cli_verbs_execute_per_workstream() {
        assert_eq!(D29_COUNTED.len(), 20);
        let fox = example("fox-dialogue");
        let scene_graph = example("scene-graph-showcase");

        // RM-6029 E01 viewport: camera fit math verb.
        run(
            cmd_pack(pack(
                &["render-pack-camera", "inspect"],
                "{\"focal_mm\": 35.0, \"subject_radius\": 1.2}",
            )),
            "pack render-pack-camera inspect",
        );
        // RM-6079 E02 outliner: world node query verb, orb row.
        run(
            crate::cmd_world(
                &scene_graph,
                0,
                0,
                None,
                None,
                Some("orb"),
                None,
                None,
                false,
            ),
            "world --name orb",
        );
        // RM-6129 E03 inspector: GLB inspect verb.
        run(
            crate::cmd_inspect(&scene_graph.join("assets/Fox.glb")),
            "inspect Fox.glb",
        );
        // RM-6179 E04 timeline: animation events verb over the
        // shipped animation-showcase timeline.
        run(
            cmd_anim(AnimCommand::Events {
                project: example("animation-showcase"),
                from: 0,
                to: Some(360),
                scene: None,
            }),
            "anim events",
        );
        // RM-6229 E05 curve editor: evaluated curve values verb.
        run(
            cmd_anim(AnimCommand::Evaluate {
                project: example("animation-showcase"),
                frame: 170,
                scene: None,
            }),
            "anim evaluate",
        );
        // RM-6279 E06 material graph: graph compile verb over
        // an authored graph file (IR + WGSL validation).
        let dir = temp_dir("graph");
        let graph_file = dir.join("graph.json");
        std::fs::write(
            &graph_file,
            "{\"nodes\":[\
             {\"id\":\"red\",\"kind\":{\"ConstantColor\":{\"color\":{\"r\":0.8,\"g\":0.1,\"b\":0.1,\"a\":1.0}}}},\
             {\"id\":\"half\",\"kind\":{\"ConstantScalar\":{\"value\":0.5}}},\
             {\"id\":\"scaled\",\"kind\":\"Multiply\",\"inputs\":[\"red\",\"half\"]},\
             {\"id\":\"out\",\"kind\":\"Output\",\"inputs\":[\"scaled\",\"half\"]}]}",
        )
        .expect("write graph");
        run(
            cmd_material(MaterialCommand::GraphCompile { file: graph_file }),
            "material graph-compile",
        );
        let _ = std::fs::remove_dir_all(&dir);
        // RM-6329 E07 rig editor: rig inspect verb (asset bones).
        run(
            cmd_rig(RigCommand::Inspect {
                project: fox.clone(),
                rig: None,
                character: Some("fox".to_string()),
                from_asset: true,
                scene: None,
            }),
            "rig inspect",
        );
        // RM-6379 E08 asset browser: asset dependency verb.
        run(
            cmd_asset(AssetCommand::Deps {
                project: fox.clone(),
            }),
            "asset deps",
        );
        // RM-6429 E09 script IDE: check verb on shipped script.
        run(
            cmd_script(ScriptCommand::Check {
                file: repo_root().join("examples/scripts/fox-story.rms"),
            }),
            "script check",
        );
        // RM-6479 E10 console/debugger: run verb (dry-run)
        // executing the shipped runtime-test script; the
        // stdin-driven `script debug` verb is not executed
        // in-process (would block on test stdin) — stated
        // limit, debugger surface itself is D04/D07 E10.
        run(
            cmd_script(ScriptCommand::Run {
                file: Some(repo_root().join("examples/scripts/runtime-test.rms")),
                project: None,
                dry_run: true,
                save: false,
                workspace_root: None,
                engine: None,
                capabilities: None,
                max_steps: None,
                deadline_ms: None,
                max_heap_bytes: None,
                package: None,
                registry: None,
            }),
            "script run --dry-run",
        );
        // RM-6529 E11 command palette: palette ranking verb.
        run(
            cmd_pack(pack(
                &["editor-pack-palette", "inspect"],
                "{\"query\": \"project_open\", \"limit\": 5}",
            )),
            "pack editor-pack-palette inspect",
        );
        // RM-6579 E12 undo/history: journal check verb over a
        // fresh history journal file.
        let dir = temp_dir("journal");
        let journal = dir.join("history.journal");
        run(
            cmd_host(HostCommand::JournalCheck {
                path: journal.clone(),
            }),
            "host journal-check",
        );
        assert!(journal.is_file(), "E12 journal file created by verb");
        let _ = std::fs::remove_dir_all(&dir);
        // RM-6629 E13 autosave/recovery: migrate verb in
        // dry-run (recovery/format report, no writes).
        run(crate::cmd_migrate(&fox, None, true), "migrate --dry-run");
        // RM-6679 E14 workspace/layout: layout apply verb
        // (dry-run effect plan; read-only pack runner).
        let mut layout = pack(
            &["editor-pack-layout", "apply"],
            "{\"visible_panels\": [\"viewport\", \"timeline\"], \"layout_name\": \"animation-role\"}",
        );
        layout.dry_run = true;
        layout.read_only = false;
        run(cmd_pack(layout), "pack editor-pack-layout apply");
        // RM-6729 E15 accessibility: a11y contract verb.
        run(
            cmd_pack(pack(
                &["editor-pack-a11y", "inspect"],
                "{\"panel\": \"timeline\", \"aria_label\": \"Timeline\", \
                  \"keyboard_path\": \"Tab to timeline\", \"mutating\": true, \
                  \"dispatches\": \"playhead_set\"}",
            )),
            "pack editor-pack-a11y inspect",
        );
        // RM-6779 E16 localization: subtitles export verb to
        // an SRT file with real cue timings.
        let dir = temp_dir("subtitles");
        let srt = dir.join("fox.srt");
        run(crate::cmd_subtitles(&fox, "srt", &srt), "subtitles srt");
        let text = std::fs::read_to_string(&srt).expect("srt output");
        assert!(text.contains("-->"), "E16 SRT cue timings: {text:.200}");
        let _ = std::fs::remove_dir_all(&dir);
        // RM-6829 E17 collaboration/review: comment list verb.
        run(
            cmd_comment(CommentCommand::List {
                project: fox.clone(),
                status: None,
                author: None,
                assignee: None,
            }),
            "comment list",
        );
        // RM-6879 E18 performance: frame-budget verb.
        run(
            cmd_pack(pack(
                &["perf-frame-budget", "inspect"],
                "{\"mode\": \"playback\", \"frame_ms\": 12.0}",
            )),
            "pack perf-frame-budget inspect",
        );
        // RM-6929 E19 plugin UI: plugin list verb over the
        // shipped plugin tree (registry in temp dir).
        let dir = temp_dir("plugins");
        run(
            cmd_plugin(PluginCommand::List {
                project: None,
                plugins_root: repo_root().join("plugins"),
                registry: dir.join("plugin-registry.json"),
            }),
            "plugin list",
        );
        let _ = std::fs::remove_dir_all(&dir);
        // RM-6979 E20 testing/telemetry: project validate verb.
        run(crate::cmd_validate(&fox), "validate fox-dialogue");
    }
}
