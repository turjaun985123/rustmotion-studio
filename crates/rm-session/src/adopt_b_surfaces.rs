//! Adoption Wave 1, Domain B (RMScript RM-3001..4000), D04
//! command/session API: the 18 cells zeroed in
//! `docs/mega/fix-b-audit.md` because w-b invented
//! `script_run_bXX` names that are not in the session
//! registry. Each cell here dispatches a REAL registry
//! command through [`crate::SessionManager::dispatch`] on a
//! per-workstream RMScript subject (mostly the workstream's
//! proven `proof_b_*` program) and asserts the typed result.
//! Reused commands differ in subject, arguments, and
//! assertion per workstream. B04/B16 D04 were prior-counted
//! and are not re-claimed. Counting: docs/mega/adopt-b-wave1.md.
//!
//! [`SUBJECTS`] is shared with the D07 (rm-mcp) and D29
//! (rm-cli) adoption files so all three surfaces execute the
//! same per-workstream subject.

/// One workstream's adoption subject: a real RMScript program
/// exercising that workstream's shipped builtins, its exact
/// expected JSON output, and the number of typed edits it
/// collects.
pub struct AdoptSubject {
    pub workstream: &'static str,
    pub name: &'static str,
    pub source: &'static str,
    /// Expected script output as JSON text.
    pub expected: &'static str,
    pub edits: usize,
}

pub const SUBJECTS: &[AdoptSubject] = &[
    AdoptSubject {
        workstream: "B01",
        name: "Language grammar",
        source: "let নাম = \"শিয়াল\";\nfn scale(n) { return fn(x) { return x * n; }; }\nlet triple = scale(3);\nlet total = 0;\nfor i in range(4) { total += triple(i); }\nlet guard = 0;\nwhile guard < 3 { guard += 1; }\nlet rec = {hero: নাম, frames: frames(2s, 30)};\nlet missing = null;\n[total, guard, rec.hero, rec.frames, missing?.x ?? \"none\", radians(180deg) > 3.14, \"hero=${নাম}\"];\n",
        expected: "[18.0, 3.0, \"শিয়াল\", 60.0, \"none\", true, \"hero=শিয়াল\"]",
        edits: 0,
    },
    AdoptSubject {
        workstream: "B02",
        name: "Type system",
        source: "let v = vec3(3, 4, 0); [length(v), frames(2s, 30), type_of(v), type_of(2s), type_of(90deg)];",
        expected: "[5.0, 60.0, \"vec3\", \"duration\", \"angle\"]",
        edits: 0,
    },
    AdoptSubject {
        workstream: "B03",
        name: "Standard library",
        source: "[remap(5, 0, 10, 0, 100), mod_euclid(-1, 4), wrap_degrees(370), easing_eval(\"ease_in_quad\", 0.5), char_count(\"শিয়াল\"), format_timecode(90, 30), parse_timecode(\"00:00:03:00\", 30), slugify(\"Fox Story!\"), median_list([3, 1, 2]), vec3_cross(vec3(1, 0, 0), vec3(0, 1, 0))];",
        expected: "[50.0, 3.0, 10.0, 0.25, 6.0, \"00:00:03:00\", 90.0, \"fox-story\", 2.0, {\"x\": 0.0, \"y\": 0.0, \"z\": 1.0}]",
        edits: 0,
    },
    AdoptSubject {
        workstream: "B04",
        name: "Scene API",
        source: "add_scene({id: \"forest\", duration_frames: 90});\nadd_node({name: \"set\", kind: \"group\", tags: [\"stage\"]});\nadd_node({name: \"tower\", kind: \"mesh\", parent: \"set\", position: vec3(0, 1, 0)});\ntag_node({uid: \"tower\", tag: \"prop\"});\nmove_node({uid: \"tower\", position: vec3(1, 1, 0)});\nadd_dialogue({scene: 1, character: \"fox\", text: \"ক্ষমা করো\", start_frame: 10, duration_frames: 60});\nvalidate_id(\"forest-1\").ok;\n",
        expected: "true",
        edits: 6,
    },
    AdoptSubject {
        workstream: "B05",
        name: "Animation API",
        source: "[curve_sample([[0, 0], [10, 100]], 5), curve_sample([[0, 0], [10, 100]], 5, \"step\"), state_machine_tick(\"idle\", [\"idle\", \"run\"], [[\"idle\", \"go\", \"run\"]], {current: \"idle\", guards: {go: true}}), easing_eval(\"ease_out_quad\", 0.5)];",
        expected: "[50.0, 0.0, \"run\", 0.75]",
        edits: 0,
    },
    AdoptSubject {
        workstream: "B06",
        name: "Rigging API",
        source: "let ik = two_bone_ik(3, 4, 5);\n[ik.shoulder_deg > 53.0 && ik.shoulder_deg < 53.3, ik.elbow_deg > 89.9 && ik.elbow_deg < 90.1, two_bone_ik(1, 1, 5) ?? \"unreachable\", skin_weight_problems([[[\"hip\", 0.6], [\"spine\", 0.4]]]), len(skin_weight_problems([[[\"hip\", 0.5]]]))];",
        expected: "[true, true, \"unreachable\", [], 1.0]",
        edits: 0,
    },
    AdoptSubject {
        workstream: "B07",
        name: "Asset API",
        source: "[asset_kind_for(\"hero.glb\"), asset_kind_for(\"voice.wav\"), asset_kind_for(\"hero.xyz\") ?? \"unknown\", asset_preflight([{id: \"hero\", kind: \"model\", content_hash: \"aabbccdd11223344\", license: \"CC0\"}], [\"model\", \"audio\"]).problems];",
        expected: "[\"model\", \"audio\", \"unknown\", [\"missing required audio asset\"]]",
        edits: 0,
    },
    AdoptSubject {
        workstream: "B08",
        name: "UI and editor API",
        source: "add_node({name: \"panel\", kind: \"group\", tags: [\"ui\"]});\nlet ext = {id: \"fox-tools\", commands: [\"inspect\", \"apply\"], title: \"শিয়াল টুল\"};\n[ext.id, len(ext.commands), ext.title, char_count(ext.title)];",
        expected: "[\"fox-tools\", 2.0, \"শিয়াল টুল\", 10.0]",
        edits: 1,
    },
    AdoptSubject {
        workstream: "B09",
        name: "Reactive state",
        source: "set_anim_parameter({name: \"speed\", frame: 30, value: 2});\nlet frame = 30; let fps = 30; let seconds = frame / fps;\n[seconds, frame * 2, \"ফ্রেম=${frame}\"];",
        expected: "[1.0, 60.0, \"ফ্রেম=30\"]",
        edits: 1,
    },
    AdoptSubject {
        workstream: "B10",
        name: "Event system",
        source: "anim_event({frame: 10, name: \"লাফ\", payload: \"jump\"});\nlet events = [\"step\", \"লাফ\", \"turn\"];\n[len(events), events[1], join(events, \">\")];",
        expected: "[3.0, \"লাফ\", \"step>লাফ>turn\"]",
        edits: 1,
    },
    AdoptSubject {
        workstream: "B11",
        name: "Deterministic scheduler",
        source: "let ticks = map(range(5), fn(i) { return i * 10; });\n[ticks, fold(ticks, 0, fn(a, b) { return a + b; }), frames(2s, 30), frames(seconds_of(90, 30), 30), over(30, 60).duration_frames, at(45)];",
        expected: "[[0.0, 10.0, 20.0, 30.0, 40.0], 100.0, 60.0, 90.0, 60.0, 45.0]",
        edits: 0,
    },
    AdoptSubject {
        workstream: "B12",
        name: "Sandbox and capabilities",
        source: "[capability_check([\"query.scene\", \"write.scene\"]).ok, capability_check([\"network\"]).ok, capability_check([\"bogus\"]).ok, \"স্যান্ডবক্স\"];",
        expected: "[true, false, false, \"স্যান্ডবক্স\"]",
        edits: 0,
    },
    AdoptSubject {
        workstream: "B13",
        name: "Package manager",
        source: "[semver_parse(\"1.2.3\").display, semver_parse(\"1.2\") ?? \"bad\", semver_parse(\"v2.0.0\").major, \"প্যাকেজ\"];",
        expected: "[\"1.2.3\", \"bad\", 2.0, \"প্যাকেজ\"]",
        edits: 0,
    },
    AdoptSubject {
        workstream: "B14",
        name: "Compiler optimization",
        source: "[is_pure_builtin(\"abs\"), is_pure_builtin(\"add_scene\"), is_pure_builtin(\"random\"), \"কম্পাইলার\"];",
        expected: "[true, false, true, \"কম্পাইলার\"]",
        edits: 0,
    },
    AdoptSubject {
        workstream: "B15",
        name: "VM performance",
        source: "fn hot(n) { let t = 0; for i in range(n) { t += i; } return t; }\n[hot(50), \"ভিএম\"];\n",
        expected: "[1225.0, \"ভিএম\"]",
        edits: 0,
    },
    AdoptSubject {
        workstream: "B16",
        name: "Debugger",
        source: "let total = 0;\nfn add(n) {\n    total += n;\n    return total;\n}\nfor i in range(3) {\n    add(i);\n}\ntotal;\n",
        expected: "0.0",
        edits: 0,
    },
    AdoptSubject {
        workstream: "B17",
        name: "Profiler",
        source: "fn গরম(n) { let t = 0; for i in range(n) { t += i; } return t; }\nগরম(40);\n",
        expected: "780.0",
        edits: 0,
    },
    AdoptSubject {
        workstream: "B18",
        name: "Language server",
        source: "[len(lint_quick_fixes()), len(format_source(\"fn f() {\\nreturn 1;\\n}\\n\")) > 0, is_valid_identifier(\"নাম\")];",
        expected: "[6.0, true, true]",
        edits: 0,
    },
    AdoptSubject {
        workstream: "B19",
        name: "Testing framework",
        source: "[assert_approx(3.14159, 3.14, 0.01), compare_golden(\"a\\nb\\n\", \"a\\nb\\n\").ok, compare_golden(\"a\\nx\\n\", \"a\\nb\\n\").ok, \"পরীক্ষা\"];",
        expected: "[true, true, false, \"পরীক্ষা\"]",
        edits: 0,
    },
    AdoptSubject {
        workstream: "B20",
        name: "Language evolution and compatibility",
        source: "[script_compatibility(\"1.0.0\", \"1.2.0\"), script_compatibility(\"2.0.0\", \"1.2.0\"), script_compatibility(\"1.3.0\", \"1.2.0\"), len(edition_features(1)), edition_features(99) ?? \"none\", \"সংস্করণ\"];",
        expected: "[\"compatible\", \"breaking\", \"breaking\", 8.0, \"none\", \"সংস্করণ\"]",
        edits: 0,
    },
];

pub fn subject(workstream: &str) -> &'static AdoptSubject {
    SUBJECTS
        .iter()
        .find(|s| s.workstream == workstream)
        .expect("known workstream")
}

/// D04 cells adopted here (18). B04 (RM-3154) and B16
/// (RM-3754) D04 were prior-counted, not re-claimed.
pub const D04_COUNTED: &[&str] = &[
    "RM-3004", "RM-3054", "RM-3104", "RM-3204", "RM-3254", "RM-3304", "RM-3354", "RM-3404",
    "RM-3454", "RM-3504", "RM-3554", "RM-3604", "RM-3654", "RM-3704", "RM-3804", "RM-3854",
    "RM-3904", "RM-3954",
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{SessionConfig, SessionManager, COMMAND_REGISTRY};
    use serde_json::{json, Value};
    use std::path::PathBuf;

    fn manager() -> SessionManager {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let mut mgr = SessionManager::new(SessionConfig::new(root)).expect("manager");
        mgr.dispatch(
            "project_open",
            &json!({"path": "projects/examples/spinning-cube"}),
        )
        .expect("open spinning-cube");
        mgr
    }

    fn expected(subject: &AdoptSubject) -> Value {
        serde_json::from_str(subject.expected).expect("expected JSON")
    }

    /// Dispatch a real registry command; the registry row must
    /// exist (the w-b failure was dispatching invented names).
    fn dispatch(mgr: &mut SessionManager, command: &str, args: Value) -> Value {
        assert!(
            COMMAND_REGISTRY.iter().any(|info| info.name == command),
            "{command} must be a real registry command"
        );
        mgr.dispatch(command, &args)
            .unwrap_or_else(|e| panic!("{command} failed: {} {}", e.code, e.message))
    }

    fn run(mgr: &mut SessionManager, subject: &AdoptSubject, extra: Value) -> Value {
        let mut args = json!({"source": subject.source, "dry_run": true});
        if let (Some(dst), Some(src)) = (args.as_object_mut(), extra.as_object()) {
            for (key, value) in src {
                dst.insert(key.clone(), value.clone());
            }
        }
        let outcome = dispatch(mgr, "script_run", args);
        assert_eq!(
            outcome["output"],
            expected(subject),
            "{} {} output",
            subject.workstream,
            subject.name
        );
        assert_eq!(
            outcome["edits_collected"], subject.edits,
            "{} edits collected",
            subject.workstream
        );
        assert_eq!(
            outcome["edits_applied"], 0,
            "{} dry run",
            subject.workstream
        );
        outcome
    }

    #[test]
    fn d04_adopted_cells_execute_real_session_commands() {
        assert_eq!(D04_COUNTED.len(), 18);
        // RM-3004 B01 grammar on the VM.
        let mut mgr = manager();
        let out = run(&mut mgr, subject("B01"), json!({}));
        assert_eq!(out["engine"], "vm");
        // RM-3054 B02 types on the reference interpreter.
        let mut mgr = manager();
        let out = run(&mut mgr, subject("B02"), json!({"engine": "interpreter"}));
        assert_eq!(out["engine"], "interpreter");
        // RM-3104 B03 stdlib under an explicit step budget.
        let mut mgr = manager();
        let out = run(&mut mgr, subject("B03"), json!({"max_steps": 100_000}));
        assert!(out["usage"]["instructions"].as_u64().unwrap_or(0) > 0);
        // RM-3204 B05 animation builtins, dry-run collection.
        let mut mgr = manager();
        run(&mut mgr, subject("B05"), json!({}));
        // RM-3254 B06 rig builtins under read/query-only grants
        // (pure pack builtins need no write capability).
        let mut mgr = manager();
        run(
            &mut mgr,
            subject("B06"),
            json!({"capabilities": ["read", "query"]}),
        );
        // RM-3304 B07 asset API via the builtin inventory
        // command, filtered to the asset surface.
        let mut mgr = manager();
        let out = dispatch(
            &mut mgr,
            "script_pack_builtins_inspect",
            json!({"filter": "asset"}),
        );
        let names: Vec<&str> = out["report"]["builtins"]
            .as_array()
            .expect("builtins array")
            .iter()
            .filter_map(|b| b["name"].as_str())
            .collect();
        assert!(names.contains(&"asset_kind_for"), "{names:?}");
        assert!(names.contains(&"asset_preflight"), "{names:?}");
        assert!(names.contains(&"asset_report"), "{names:?}");
        // The subject itself also runs through script_run.
        run(&mut mgr, subject("B07"), json!({}));
        // RM-3354 B08 editor panel node edit collected.
        let mut mgr = manager();
        run(&mut mgr, subject("B08"), json!({}));
        // RM-3404 B09 reactive parameter edit collected.
        let mut mgr = manager();
        run(&mut mgr, subject("B09"), json!({}));
        // RM-3454 B10 animation event edit collected.
        let mut mgr = manager();
        run(&mut mgr, subject("B10"), json!({}));
        // RM-3504 B11 scheduler subject under a deadline.
        let mut mgr = manager();
        run(&mut mgr, subject("B11"), json!({"deadline_ms": 5_000}));
        // RM-3554 B12 sandbox grant plan + capability denial:
        // a query-only grant cannot collect scene edits.
        let mut mgr = manager();
        let out = dispatch(
            &mut mgr,
            "script_pack_sandbox_apply",
            json!({"package": "adopt-b12", "capabilities": ["query.scene"], "dry_run": true}),
        );
        assert_eq!(out["effects"][0]["op"], "grant_script_capabilities");
        assert_eq!(out["effects"][0]["write_capable"], false);
        run(&mut mgr, subject("B12"), json!({"capabilities": ["query"]}));
        let err = mgr
            .dispatch(
                "script_run",
                &json!({"source": "add_scene({id: \"x\", duration_frames: 30});", "dry_run": true, "capabilities": ["query"]}),
            )
            .expect_err("write denied under query-only grant");
        assert_eq!(err.code, "script_error");
        // RM-3604 B13 package import through the modules map,
        // plus the semver subject.
        let mut mgr = manager();
        let out = dispatch(
            &mut mgr,
            "script_run",
            json!({
                "source": "let m = import(\"easing\"); m.answer;",
                "dry_run": true,
                "modules": {"easing": {"source": "let answer = 42;", "capabilities": []}}
            }),
        );
        assert_eq!(out["output"], 42.0);
        run(&mut mgr, subject("B13"), json!({}));
        // RM-3654 B14 compiler: compile without running.
        let mut mgr = manager();
        let out = dispatch(
            &mut mgr,
            "script_compile",
            json!({"source": subject("B14").source}),
        );
        assert_eq!(out["bytecode_version"], rm_script::BYTECODE_VERSION);
        assert!(out["instructions"].as_u64().unwrap_or(0) > 0);
        assert!(out["disassembly"]
            .as_str()
            .unwrap_or_default()
            .contains("[bytecode v1]"));
        // RM-3704 B15 VM run with profile/usage accounting.
        let mut mgr = manager();
        let out = run(&mut mgr, subject("B15"), json!({"profile": true}));
        assert!(out["profile"]["instructions"].as_u64().unwrap_or(0) > 0);
        assert!(out["usage"]["instructions"].as_u64().unwrap_or(0) > 0);
        // RM-3804 B17 profiler: per-function attribution by
        // the Bangla function name.
        let mut mgr = manager();
        let out = run(&mut mgr, subject("B17"), json!({"profile": true}));
        assert!(
            out["profile"]["functions"]["গরম"].as_u64().unwrap_or(0) > 0,
            "profile functions: {}",
            out["profile"]["functions"]
        );
        // RM-3854 B18 language server: diagnostics + symbols
        // for a documented function, and the stable
        // unknown-function code for a typo.
        let mut mgr = manager();
        let out = dispatch(
            &mut mgr,
            "script_diagnostics",
            json!({"source": "fn greet(name) { return name; }\ngreet(\"fox\");\n"}),
        );
        assert_eq!(out["diagnostics"].as_array().map(Vec::len), Some(0));
        assert!(out["symbols"]
            .as_array()
            .expect("symbols")
            .iter()
            .any(|s| s["name"] == "greet"));
        assert_eq!(out["language_version"], rm_script::LANGUAGE_VERSION);
        let out = dispatch(
            &mut mgr,
            "script_diagnostics",
            json!({"source": "add_scnee({});"}),
        );
        assert_eq!(out["diagnostics"][0]["code"], "rmscript.unknown-function");
        // RM-3904 B19 testing subject, plus a failing assert
        // surfacing as a typed script_error.
        let mut mgr = manager();
        run(&mut mgr, subject("B19"), json!({}));
        let err = mgr
            .dispatch(
                "script_run",
                &json!({"source": "assert(1 == 2, \"boom\");", "dry_run": true}),
            )
            .expect_err("failing assert");
        assert_eq!(err.code, "script_error");
        assert!(err.message.contains("boom"), "{}", err.message);
        // RM-3954 B20 evolution: hot-reload initial load of
        // the compatibility subject.
        let mut mgr = manager();
        let out = dispatch(
            &mut mgr,
            "script_reload",
            json!({"source": subject("B20").source}),
        );
        assert_eq!(out["output"], expected(subject("B20")));
        assert_eq!(out["reload"]["mode"], "initial");
        assert_eq!(out["reload"]["state_preserved"], true);
    }
}
