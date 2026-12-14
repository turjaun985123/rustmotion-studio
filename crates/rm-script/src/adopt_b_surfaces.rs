//! Adoption Wave 1, Domain B (RMScript RM-3001..4000):
//! D05 RMScript API x6, D02 domain model/schema x5,
//! D03 identity/references x3, D10 error taxonomy x14 —
//! the cells zeroed in `docs/mega/fix-b-audit.md` as
//! profile-pin (D05: identical `range`/`map`/`fold` trio for
//! six workstreams) or invented-surface (D02 `bXX-model`,
//! D03 `bXX-root`, D10 `RMS-BUDGET`). Every cell here
//! executes the shipped surface: each workstream's real
//! builtins run on the VM/interpreter (D05), shipped schema
//! types are produced by real runs and pinned field-by-field
//! (D02), shipped identity rules are exercised (D03), and
//! real errors are triggered and pinned to the typed
//! [`crate::ErrorKind`] plus the stable RMS001.. diagnostic
//! catalog / `rmscript.*` codes (D10). Counting:
//! docs/mega/adopt-b-wave1.md. D04/D07/D29 adoption lives in
//! rm-session / rm-mcp / rm-cli `adopt_b_surfaces` (this
//! crate cannot depend on them).

/// D05 cells adopted here (6).
pub const D05_COUNTED: &[&str] = &[
    "RM-3405", "RM-3455", "RM-3505", "RM-3705", "RM-3755", "RM-3805",
];
/// D02 cells adopted here (5).
pub const D02_COUNTED: &[&str] = &["RM-3652", "RM-3702", "RM-3802", "RM-3852", "RM-3902"];
/// D03 cells adopted here (3).
pub const D03_COUNTED: &[&str] = &["RM-3653", "RM-3703", "RM-3803"];
/// D10 cells adopted here (14).
pub const D10_COUNTED: &[&str] = &[
    "RM-3110", "RM-3210", "RM-3260", "RM-3360", "RM-3410", "RM-3460", "RM-3510", "RM-3610",
    "RM-3660", "RM-3710", "RM-3760", "RM-3810", "RM-3910", "RM-3960",
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        all_builtin_names, builtin_capability, checksum_source, compile, completions, definition,
        diagnostics, disassemble, document_symbols, parse_manifest, references, run_with_options,
        DebugSession, ErrorKind, NullHost, Options, ScriptRun, BYTECODE_VERSION,
    };
    use serde_json::json;
    use std::collections::BTreeSet;

    fn run(source: &str) -> ScriptRun {
        run_with_options(source, &mut NullHost, &Options::default())
            .unwrap_or_else(|e| panic!("run failed: {e}"))
    }

    fn run_profiled(source: &str) -> ScriptRun {
        let options = Options {
            profile: true,
            ..Options::default()
        };
        run_with_options(source, &mut NullHost, &options)
            .unwrap_or_else(|e| panic!("profiled run failed: {e}"))
    }

    fn err_kind(source: &str) -> (ErrorKind, String) {
        match run_with_options(source, &mut NullHost, &Options::default()) {
            Ok(run) => panic!("expected error, got output {}", run.output),
            Err(e) => (e.kind, e.message),
        }
    }

    /// Pin a stable catalog code: it exists, is an error, and
    /// carries the shipped title.
    fn pin_catalog(code: &str, title: &str) {
        let info = crate::pack_types::diagnostic(code)
            .unwrap_or_else(|| panic!("catalog code {code} must exist"));
        assert_eq!(info.title, title, "{code} title");
        assert_eq!(info.severity, crate::pack_types::Severity::Error, "{code}");
    }

    fn assert_builtin(name: &str, capability: Option<&str>) {
        assert!(
            all_builtin_names().contains(&name),
            "{name} must be a registered builtin"
        );
        assert_eq!(builtin_capability(name), capability, "{name} capability");
    }

    // ---- D05 RMScript API (6) ----

    #[test]
    fn d05_b09_reactive_builtins_execute() {
        // RM-3405: set_anim_parameter is the reactive-state
        // write builtin (parameter keys the animation system
        // reacts to); two keys collect two typed edits.
        assert_builtin("set_anim_parameter", Some("write"));
        let run = run(
            "set_anim_parameter({name: \"speed\", frame: 0, value: 1});\n\
             set_anim_parameter({name: \"speed\", frame: 30, value: 2});\n\
             \"speed\";",
        );
        assert_eq!(run.output, json!("speed"));
        assert_eq!(run.edits.len(), 2);
        assert_eq!(run.edits[0]["type"], "setAnimParameter");
        assert_eq!(run.edits[1]["name"], "speed");
        assert_eq!(run.edits[1]["frame"], 30);
    }

    #[test]
    fn d05_b10_event_builtins_execute() {
        // RM-3455: anim_event collects typed animation events.
        assert_builtin("anim_event", Some("write"));
        let run = run(
            "anim_event({frame: 5, name: \"step\", payload: \"left\"});\n\
             anim_event({frame: 10, name: \"লাফ\", payload: \"jump\"});\n\
             2;",
        );
        assert_eq!(run.output, json!(2.0));
        assert_eq!(run.edits.len(), 2);
        assert_eq!(run.edits[0]["type"], "addAnimEvent");
        assert_eq!(run.edits[1]["event"]["name"], "লাফ");
        assert_eq!(run.edits[1]["event"]["frame"], 10);
    }

    #[test]
    fn d05_b11_scheduler_builtins_execute() {
        // RM-3505: at/over/frames/seconds_of are the
        // deterministic-scheduler timeline builtins.
        for name in ["at", "over", "frames", "seconds_of"] {
            assert_builtin(name, None);
        }
        let run = run(
            "[at(45), over(30, 60).start_frame, over(30, 60).duration_frames, \
             frames(2s, 30), frames(seconds_of(90, 30), 30)];",
        );
        assert_eq!(run.output, json!([45.0, 30.0, 60.0, 60.0, 90.0]));
        assert!(run.edits.is_empty());
    }

    #[test]
    fn d05_b15_vm_builtins_execute_under_profile() {
        // RM-3705: no pack builtin is registered to B15; the
        // VM's script API is executed here via the seeded
        // deterministic builtins (random/noise1 — the only
        // randomness the VM admits) with per-builtin counts
        // asserted from the profile. Limit stated in the doc.
        assert_builtin("random", None);
        assert_builtin("noise1", None);
        let source = "let a = random(7, 0); let b = random(7, 0); [a == b, a >= 0 && a < 1, noise1(7, 0.5) >= 0];";
        let run = run_profiled(source);
        assert_eq!(run.output, json!([true, true, true]));
        let profile = run.profile.expect("profile");
        assert_eq!(profile.builtins.get("random"), Some(&2));
        assert_eq!(profile.builtins.get("noise1"), Some(&1));
        assert!(profile.instructions > 0);
    }

    #[test]
    fn d05_b16_debugger_builtins_execute() {
        // RM-3755: log/assert/type_of are the script-facing
        // diagnostics builtins the debugger surfaces.
        for name in ["log", "assert", "type_of"] {
            assert_builtin(name, None);
        }
        let run = run("log(\"checkpoint\");\n\
             assert(1 + 1 == 2, \"arithmetic\");\n\
             [type_of(1), type_of(\"x\"), type_of([1]), type_of({a: 1})];");
        assert_eq!(run.output, json!(["number", "string", "list", "record"]));
        assert_eq!(run.logs, vec!["checkpoint".to_string()]);
    }

    #[test]
    fn d05_b17_profiler_builtins_execute() {
        // RM-3805: no pack builtin is registered to B17; the
        // profiler API is executed by profiling a script whose
        // builtin calls (range) and function (গরম) must be
        // attributed by name. Limit stated in the doc.
        assert_builtin("range", None);
        let run = run_profiled(
            "fn গরম(n) { let t = 0; for i in range(n) { t += i; } return t; }\nগরম(40);\n",
        );
        assert_eq!(run.output, json!(780.0));
        let profile = run.profile.expect("profile");
        assert!(profile.builtins.get("range").copied().unwrap_or(0) >= 1);
        assert!(profile.functions.get("গরম").copied().unwrap_or(0) > 0);
        assert!(!profile.lines.is_empty());
    }

    // ---- D02 domain model / schema (5) ----

    #[test]
    fn d02_b14_chunk_schema() {
        // RM-3652: shipped Chunk model from a real compile.
        let chunk = compile("fn hot(n) { return n * 2; }\nhot(21);\n").expect("compile");
        assert_eq!(chunk.name, "<main>");
        assert_eq!(chunk.bytecode_version, BYTECODE_VERSION);
        assert_eq!(chunk.spans.len(), chunk.code.len());
        assert_eq!(chunk.functions.len(), 1);
        assert_eq!(chunk.functions[0].chunk.name, "hot");
        assert_eq!(chunk.functions[0].chunk.params, vec!["n".to_string()]);
        let listing = disassemble(&chunk);
        assert!(
            listing.starts_with("fn <main>() [bytecode v1]"),
            "{listing}"
        );
        assert!(listing.contains("fn hot(n) [bytecode v1]"), "{listing}");
    }

    #[test]
    fn d02_b15_script_run_schema() {
        // RM-3702: ScriptRun JSON keys from a real VM run;
        // profile appears only when requested.
        let run = run("let t = 0; for i in range(5) { t += i; } t;");
        assert_eq!(run.engine, "vm");
        assert_eq!(run.output, json!(10.0));
        let value = serde_json::to_value(&run).expect("serialize run");
        let keys: BTreeSet<&str> = value
            .as_object()
            .expect("object")
            .keys()
            .map(String::as_str)
            .collect();
        assert_eq!(
            keys,
            BTreeSet::from([
                "output",
                "logs",
                "edits",
                "steps",
                "engine",
                "instructions",
                "peak_stack",
                "heap_bytes"
            ])
        );
        let profiled = run_profiled("1 + 2;");
        let value = serde_json::to_value(&profiled).expect("serialize profiled");
        assert!(value.get("profile").is_some());
    }

    #[test]
    fn d02_b17_profile_schema() {
        // RM-3802: Profile serde round-trip from a real run.
        let run = run_profiled("fn hot(n) { return n + 1; }\nhot(1);\n");
        let profile = run.profile.expect("profile");
        let text = serde_json::to_string(&profile).expect("serialize profile");
        let restored: crate::Profile = serde_json::from_str(&text).expect("restore profile");
        assert_eq!(restored.instructions, profile.instructions);
        assert_eq!(restored.functions, profile.functions);
        assert_eq!(restored.builtins, profile.builtins);
        let value: serde_json::Value = serde_json::from_str(&text).expect("profile json");
        let keys: BTreeSet<&str> = value
            .as_object()
            .expect("object")
            .keys()
            .map(String::as_str)
            .collect();
        assert_eq!(
            keys,
            BTreeSet::from([
                "instructions",
                "wall_ms",
                "functions",
                "lines",
                "builtins",
                "peak_stack",
                "heap_bytes"
            ])
        );
        assert!(profile.to_markdown().contains("hot"));
    }

    #[test]
    fn d02_b18_analysis_schema() {
        // RM-3852: Diagnostic/Symbol/Completion JSON shapes
        // from real analysis of a documented function.
        let source = "/// Greets.\nfn greet(name) { return name; }\ngreet(\"fox\");\n";
        let symbols = document_symbols(source);
        let greet = symbols
            .iter()
            .find(|s| s.name == "greet")
            .expect("greet symbol");
        let value = serde_json::to_value(greet).expect("symbol json");
        let keys: BTreeSet<&str> = value
            .as_object()
            .expect("object")
            .keys()
            .map(String::as_str)
            .collect();
        assert_eq!(keys, BTreeSet::from(["name", "kind", "span", "detail"]));
        let diags = diagnostics("add_scnee({});");
        assert_eq!(diags.len(), 1);
        let value = serde_json::to_value(&diags[0]).expect("diagnostic json");
        let keys: BTreeSet<&str> = value
            .as_object()
            .expect("object")
            .keys()
            .map(String::as_str)
            .collect();
        assert_eq!(
            keys,
            BTreeSet::from(["code", "message", "span", "severity", "suggestion"])
        );
        assert_eq!(value["code"], "rmscript.unknown-function");
        let items = completions(source, "gre");
        assert!(items.iter().any(|c| c.label == "greet"));
        let value = serde_json::to_value(&items[0]).expect("completion json");
        let keys: BTreeSet<&str> = value
            .as_object()
            .expect("object")
            .keys()
            .map(String::as_str)
            .collect();
        assert_eq!(keys, BTreeSet::from(["label", "kind", "detail"]));
    }

    #[test]
    fn d02_b19_test_report_schema() {
        // RM-3902: shipped TestCase/TestReport model executed
        // over real script cases (pass + fail aggregation).
        use crate::pack_debug::{run_cases, TestCase, TestOutcome};
        let cases = vec![
            TestCase {
                name: "approx".to_string(),
                tags: vec!["math".to_string()],
                seed: Some(7),
            },
            TestCase {
                name: "golden".to_string(),
                tags: vec!["text".to_string()],
                seed: None,
            },
        ];
        let report = run_cases(&cases, |case| {
            let source = if case.name == "approx" {
                "assert_approx(3.14159, 3.14, 0.01);"
            } else {
                "compare_golden(\"a\\nx\\n\", \"a\\nb\\n\").ok;"
            };
            match run_with_options(source, &mut NullHost, &Options::default()) {
                Ok(run) if run.output != json!(false) => TestOutcome::Passed,
                Ok(_) => TestOutcome::Failed("golden mismatch".to_string()),
                Err(e) => TestOutcome::Failed(e.message),
            }
        });
        assert_eq!(report.passed(), 1);
        assert_eq!(report.failed(), 1);
        assert!(!report.is_green());
        assert_eq!(report.summary(), "1 passed, 1 failed, 0 skipped");
        assert_eq!(report.results[0].0, "approx");
        assert_eq!(report.results[1].0, "golden");
    }

    // ---- D03 identity / references (3) ----

    #[test]
    fn d03_b14_builtin_and_symbol_identity() {
        // RM-3653: builtin names are unique identities, and
        // definition/references resolve a function name to
        // its declaration span.
        let names = all_builtin_names();
        let unique: BTreeSet<&str> = names.iter().copied().collect();
        assert_eq!(unique.len(), names.len(), "builtin names unique");
        let source = "fn hot(n) { return n * 2; }\nhot(1);\nhot(2);\n";
        let def = definition(source, 2, 1).expect("definition of hot");
        assert_eq!(def.line, 1);
        let refs = references(source, 2, 1);
        assert_eq!(refs.len(), 3, "decl + two calls: {refs:?}");
        assert!(refs.iter().all(|span| span.line >= 1 && span.line <= 3));
    }

    #[test]
    fn d03_b15_source_checksum_identity() {
        // RM-3703: checksum_source is the shipped source
        // identity (package lockfiles): deterministic,
        // content-sensitive, lowercase hex SHA-256.
        let a = checksum_source("let x = 1;\n");
        let b = checksum_source("let x = 1;\n");
        let c = checksum_source("let x = 2;\n");
        assert_eq!(a, b);
        assert_ne!(a, c);
        assert_eq!(a.len(), 64);
        assert!(a
            .chars()
            .all(|ch| ch.is_ascii_hexdigit() && !ch.is_ascii_uppercase()));
        // Bytecode identity travels with the chunk.
        let chunk = compile("let x = 1;\n").expect("compile");
        assert_eq!(chunk.bytecode_version, BYTECODE_VERSION);
        assert_eq!(chunk.name, "<main>");
    }

    #[test]
    fn d03_b17_profile_identity_deterministic() {
        // RM-3803: profile identities are function/line/builtin
        // names, and counts are deterministic across reruns
        // (wall_ms excluded — it is not an identity).
        let source = "fn গরম(n) { let t = 0; for i in range(n) { t += i; } return t; }\nগরম(40);\n";
        let first = run_profiled(source).profile.expect("profile");
        let second = run_profiled(source).profile.expect("profile");
        assert_eq!(first.instructions, second.instructions);
        assert_eq!(first.functions, second.functions);
        assert_eq!(first.builtins, second.builtins);
        assert_eq!(first.lines, second.lines);
        assert!(first.functions.contains_key("গরম"));
        assert!(first.builtins.contains_key("range"));
    }

    // ---- D10 error taxonomy (14) ----

    #[test]
    fn d10_adopted_cells_trigger_real_errors() {
        assert_eq!(D05_COUNTED.len(), 6);
        assert_eq!(D02_COUNTED.len(), 5);
        assert_eq!(D03_COUNTED.len(), 3);
        assert_eq!(D10_COUNTED.len(), 14);
        // RM-3110 B03 stdlib type error.
        let (kind, message) = err_kind("slugify(123);");
        assert_eq!(kind, ErrorKind::Type);
        assert!(message.contains("string"), "{message}");
        pin_catalog("RMS005", "type mismatch");
        // RM-3210 B05 animation arity error.
        let (kind, _) = err_kind("curve_sample([[0, 0]]);");
        assert_eq!(kind, ErrorKind::Arity);
        pin_catalog("RMS004", "wrong argument count");
        // RM-3260 B06 rigging type error.
        let (kind, _) = err_kind("skin_weight_problems(\"fox\");");
        assert_eq!(kind, ErrorKind::Type);
        pin_catalog("RMS016", "record field missing");
        // RM-3360 B08 editor API missing required field.
        let (kind, message) = err_kind("add_node({kind: \"group\"});");
        assert_eq!(kind, ErrorKind::Type);
        assert!(message.contains("name"), "{message}");
        // RM-3410 B09 reactive parameter missing name.
        let (kind, message) = err_kind("set_anim_parameter({frame: 30, value: 2});");
        assert_eq!(kind, ErrorKind::Type);
        assert!(message.contains("name"), "{message}");
        // RM-3460 B10 event missing name.
        let (kind, message) = err_kind("anim_event({frame: 10});");
        assert_eq!(kind, ErrorKind::Type);
        assert!(message.contains("name"), "{message}");
        // RM-3510 B11 scheduler runtime error (fps 0).
        let (kind, message) = err_kind("seconds_of(90, 0);");
        assert_eq!(kind, ErrorKind::Runtime);
        assert!(message.contains("fps 0"), "{message}");
        pin_catalog("RMS006", "unit mismatch");
        // RM-3610 B13 package: unknown module is a Name error;
        // invalid manifest name is rejected by the shipped
        // manifest validator.
        let (kind, message) = err_kind("import(\"missing-package\");");
        assert_eq!(kind, ErrorKind::Name);
        assert!(message.contains("unknown module"), "{message}");
        pin_catalog("RMS003", "unknown name");
        let manifest_err = parse_manifest(
            "{\"name\": \"Bad Name!\", \"version\": \"1.0.0\", \"entry\": \"main.rms\"}",
        )
        .expect_err("invalid package name");
        assert!(
            manifest_err.contains("invalid package name"),
            "{manifest_err}"
        );
        // RM-3660 B14 compiler parse error + stable code.
        let (kind, _) = err_kind("fn hot( { return 1; }");
        assert_eq!(kind, ErrorKind::Parse);
        let diags = diagnostics("fn hot( { return 1; }");
        assert_eq!(diags[0].code, "rmscript.parse");
        pin_catalog("RMS001", "unexpected token");
        // RM-3710 B15 VM budget exhaustion is typed Budget,
        // not the invented RMS-BUDGET string.
        let options = Options {
            limits: crate::Limits {
                max_steps: 10,
                ..crate::Limits::default()
            },
            ..Options::default()
        };
        let err = run_with_options(
            "let t = 0; for i in range(1000) { t += i; } t;",
            &mut NullHost,
            &options,
        )
        .expect_err("budget exhausted");
        assert_eq!(err.kind, ErrorKind::Budget);
        assert!(err.message.contains("budget"), "{}", err.message);
        pin_catalog("RMS009", "budget exceeded");
        // RM-3760 B16 debugger watch error + unknown-function
        // diagnostic code.
        let mut session = DebugSession::start(
            "let total = 0;\nfn add(n) {\n    return n + 1;\n}\nadd(1);\n",
            Box::new(NullHost),
            &Options::default(),
            &[3],
        )
        .expect("debug start");
        let state = session.continue_run();
        assert_eq!(state.status, "paused");
        assert_eq!(state.line, 3);
        let watch_err = session.watch("no_such_local + 1").expect_err("watch error");
        assert!(!watch_err.is_empty());
        let diags = diagnostics("add_scnee({});");
        assert_eq!(diags[0].code, "rmscript.unknown-function");
        // RM-3810 B17 profiled run still surfaces typed budget
        // errors (profiling does not swallow taxonomy).
        let options = Options {
            profile: true,
            limits: crate::Limits {
                max_steps: 10,
                ..crate::Limits::default()
            },
            ..Options::default()
        };
        let err = run_with_options(
            "fn গরম(n) { let t = 0; for i in range(n) { t += i; } return t; }\nগরম(1000);\n",
            &mut NullHost,
            &options,
        )
        .expect_err("profiled budget exhausted");
        assert_eq!(err.kind, ErrorKind::Budget);
        // RM-3910 B19 testing: assert_approx failure is a
        // typed Runtime error; compare_golden reports
        // problems instead of throwing.
        let (kind, _) = err_kind("assert_approx(1, 2, 0.01);");
        assert_eq!(kind, ErrorKind::Runtime);
        let run = run("compare_golden(\"a\\nx\\n\", \"a\\nb\\n\");");
        assert_eq!(run.output["ok"], json!(false));
        assert_eq!(run.output["problems"].as_array().map(Vec::len), Some(1));
        // RM-3960 B20 evolution: deprecated-name lint carries
        // the stable RMS-L06 code; catalog RMS013 is the
        // deprecated-builtin warning.
        let mut config = crate::pack_lsp::LintConfig::default();
        config
            .deprecated
            .insert("old_name".to_string(), "new_name".to_string());
        let findings = crate::pack_lsp::lint_lines("let x = old_name;\n", &config);
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].code, "RMS-L06");
        assert_eq!(findings[0].fix_hint.as_deref(), Some("use 'new_name'"));
        let info = crate::pack_types::diagnostic("RMS013").expect("RMS013");
        assert_eq!(info.title, "deprecated builtin");
        assert_eq!(info.severity, crate::pack_types::Severity::Warning);
        // Capability taxonomy pin (B12 surface, catalog side):
        // RMS008 exists for the denial asserted in D04/D07.
        pin_catalog("RMS008", "capability denied");
    }
}
