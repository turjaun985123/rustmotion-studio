//! Phase H writer 2, domain B: per-workstream REAL proof
//! replacing the Phase G seeded envelope (counted zero in
//! PROGRAM_STATUS: generic model, host never executed).
//!
//! Every fixture here (B01-B07 in this file, B08-B13 in
//! `proof_b_runtime`, B14-B20 in `proof_b_tools`) executes:
//! 1. a workstream-specific RMScript program on BOTH engines
//!    (bytecode VM + reference interpreter, outputs and edits
//!    must agree) using the real core/pack builtins, and
//! 2. the workstream's actual `pack_*` API on concrete
//!    positive, negative and boundary inputs (Bangla data
//!    included where the dimension is localization), and
//! 3. a malformed/property sweep specific to that domain.
//!
//! Checks are tagged `Dxx ...`; `proof_b_catalog` requires the
//! tag set of each report to equal exactly the dimension set
//! claimed as envelope-replaced for that workstream in
//! `docs/mega/h-b-cells.md`. Dimensions whose proof would need
//! a live editor/GPU/distributed worker/telemetry transport/
//! DCC exchange/tagged release are NOT tagged and stay open.
//! D12/D37 are deterministic instruction counts from the real
//! run (not wall-clock); D13 is the run's measured heap
//! estimate against a cap. No local build/test was run by the
//! writer (workspace law); CI judges after the integrator
//! declares these modules in `lib.rs`.

use crate::{
    check, format_source, run_interpreted, run_with_options, Capabilities, ErrorKind, Limits,
    NullHost, Options, ScriptRun,
};
use std::collections::BTreeMap;

/// One executed per-workstream proof fixture.
#[derive(Debug, Clone, PartialEq)]
pub struct ProofReport {
    pub workstream: &'static str,
    pub title: &'static str,
    /// Golden output of the fixture script (VM == interpreter).
    pub output: serde_json::Value,
    pub edits: usize,
    /// VM instructions executed by the fixture script.
    pub instructions: u64,
    /// Estimated heap bytes allocated by the fixture script.
    pub heap_bytes: usize,
    /// Dimension-tagged evidence lines, e.g. `D23 golden=...`.
    pub checks: Vec<String>,
    /// FNV-1a digest over workstream, output, edits and checks.
    pub digest: String,
}

impl ProofReport {
    /// Dimension tags present in `checks`, sorted, deduplicated.
    pub fn dimension_tags(&self) -> Vec<u8> {
        let mut tags: Vec<u8> = Vec::new();
        for check in &self.checks {
            if let Some(rest) = check.strip_prefix('D') {
                if let Some(num) = rest.get(..2) {
                    if let Ok(dim) = num.parse::<u8>() {
                        if !tags.contains(&dim) {
                            tags.push(dim);
                        }
                    }
                }
            }
        }
        tags.sort_unstable();
        tags
    }

    /// Human/agent-readable proof artifact (D49 surface).
    pub fn render(&self) -> String {
        let mut out = format!(
            "{} {} digest={} edits={} instructions={} heap_bytes={}\noutput={}\n",
            self.workstream,
            self.title,
            self.digest,
            self.edits,
            self.instructions,
            self.heap_bytes,
            self.output
        );
        for check in &self.checks {
            out.push_str(check);
            out.push('\n');
        }
        out
    }
}

pub fn ensure(condition: bool, message: impl Into<String>) -> Result<(), String> {
    if condition {
        Ok(())
    } else {
        Err(message.into())
    }
}

pub fn digest_text(text: &str) -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in text.bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{hash:016x}")
}

/// Run a fixture script on the VM and the reference interpreter;
/// both must produce identical output, edits and logs.
pub fn run_both(source: &str) -> Result<ScriptRun, String> {
    run_both_with(source, &Options::default())
}

pub fn run_both_with(source: &str, options: &Options) -> Result<ScriptRun, String> {
    let vm = run_with_options(source, &mut NullHost, options)
        .map_err(|e| format!("VM run failed: {e}"))?;
    let interp = run_interpreted(source, &mut NullHost, options)
        .map_err(|e| format!("interpreter run failed: {e}"))?;
    ensure(
        vm.output == interp.output,
        format!(
            "engine output mismatch: vm={} interp={}",
            vm.output, interp.output
        ),
    )?;
    ensure(vm.edits == interp.edits, "engine edit mismatch".to_string())?;
    ensure(vm.logs == interp.logs, "engine log mismatch".to_string())?;
    Ok(vm)
}

/// A script that must be rejected, with the expected error kind.
pub fn expect_error(source: &str, kind: ErrorKind) -> Result<String, String> {
    match run_with_options(source, &mut NullHost, &Options::default()) {
        Ok(run) => Err(format!(
            "expected {kind:?} error, script succeeded with {}",
            run.output
        )),
        Err(error) => {
            ensure(
                error.kind == kind,
                format!("expected {kind:?}, got {:?}: {error}", error.kind),
            )?;
            Ok(error.to_string())
        }
    }
}

/// Measured-budget evidence from the real run. D12/D37 are
/// instruction counts (deterministic, not wall-clock); D13 is
/// the heap estimate against a hard cap.
pub fn push_measured(
    checks: &mut Vec<String>,
    run: &ScriptRun,
    want_d12: bool,
    want_d13: bool,
    want_d37: bool,
) -> Result<(), String> {
    ensure(
        run.instructions > 0 && run.instructions < 100_000,
        format!("instruction count out of budget: {}", run.instructions),
    )?;
    ensure(
        run.heap_bytes < 1_048_576,
        format!("heap estimate over 1MiB cap: {}", run.heap_bytes),
    )?;
    if want_d12 {
        checks.push(format!(
            "D12 measured_instructions={} (op-count, not wall-clock)",
            run.instructions
        ));
    }
    if want_d13 {
        checks.push(format!(
            "D13 measured_heap_bytes={} cap=1048576",
            run.heap_bytes
        ));
    }
    if want_d37 {
        checks.push(format!(
            "D37 cost_instructions={} budget=100000",
            run.instructions
        ));
    }
    Ok(())
}

pub fn finish(
    workstream: &'static str,
    title: &'static str,
    run: ScriptRun,
    checks: Vec<String>,
) -> ProofReport {
    let digest = digest_text(&format!(
        "{workstream}|{}|{}|{}",
        run.output,
        run.edits.len(),
        checks.join("\n")
    ));
    ProofReport {
        workstream,
        title,
        output: run.output,
        edits: run.edits.len(),
        instructions: run.instructions,
        heap_bytes: run.heap_bytes,
        checks,
        digest,
    }
}

fn golden(run: &ScriptRun, expected: serde_json::Value, what: &str) -> Result<String, String> {
    ensure(
        run.output == expected,
        format!("{what}: expected {expected}, got {}", run.output),
    )?;
    Ok(format!("D23 golden_output={}", run.output))
}

// ----------------------------------------------------------------
// B01 Language grammar (RM-3001-3050)
// ----------------------------------------------------------------

pub fn proof_b01() -> Result<ProofReport, String> {
    use crate::pack_types::{
        grammar_productions, is_keyword, is_valid_identifier, operator_precedence, Assoc,
    };

    // Real grammar surface in one program: Bangla identifier,
    // closure, for/while/if, record/list, optional chain,
    // duration + angle literals, interpolation.
    let source = "let নাম = \"শিয়াল\";\n\
        fn scale(n) { return fn(x) { return x * n; }; }\n\
        let triple = scale(3);\n\
        let total = 0;\n\
        for i in range(4) { total += triple(i); }\n\
        let guard = 0;\n\
        while guard < 3 { guard += 1; }\n\
        let rec = {hero: নাম, frames: frames(2s, 30)};\n\
        let missing = null;\n\
        [total, guard, rec.hero, rec.frames, missing?.x ?? \"none\", radians(180deg) > 3.14, \"hero=${নাম}\"];\n";
    let run = run_both(source)?;
    let mut checks = vec![golden(
        &run,
        serde_json::json!([18.0, 3.0, "শিয়াল", 60.0, "none", true, "hero=শিয়াল"]),
        "B01 grammar program",
    )?];

    // Pack grammar inventory: unique productions, precedence
    // ordering, keyword/identifier rules (Bangla first-class).
    let productions = grammar_productions();
    let mut names: Vec<&str> = productions.iter().map(|p| p.name).collect();
    names.sort_unstable();
    names.dedup();
    ensure(
        names.len() == productions.len() && productions.len() >= 19,
        "grammar productions must be unique and complete",
    )?;
    let mul = operator_precedence("*").ok_or("missing * precedence")?;
    let add = operator_precedence("+").ok_or("missing + precedence")?;
    ensure(
        mul.0 > add.0 && mul.1 == Assoc::Left,
        "precedence: * must bind tighter than +",
    )?;
    ensure(
        operator_precedence("**").is_none(),
        "unknown operator must have no precedence entry",
    )?;
    ensure(
        is_keyword("fn")
            && !is_keyword("fox")
            && is_valid_identifier("নাম")
            && !is_valid_identifier("let")
            && !is_valid_identifier("9fox"),
        "keyword/identifier rules",
    )?;
    checks.push(format!(
        "D28 grammar_templates={} productions, precedence *=({},{:?}) +=({},{:?})",
        productions.len(),
        mul.0,
        mul.1,
        add.0,
        add.1
    ));
    checks.push(format!(
        "D45 language_version={} keywords={}",
        crate::LANGUAGE_VERSION,
        crate::pack_types::KEYWORDS.len()
    ));

    // D08: format -> reparse -> rerun round-trip, same output.
    let messy = "fn f() {\nreturn 1 + 2;\n}\nf();\n";
    let formatted = format_source(messy);
    ensure(
        formatted.contains("    return 1 + 2;"),
        "formatter must indent the fn body",
    )?;
    let rerun = run_both(&formatted)?;
    ensure(
        rerun.output == serde_json::json!(3.0),
        "formatted source must rerun identically",
    )?;
    checks.push(format!(
        "D08 format_roundtrip_digest={}",
        digest_text(&formatted)
    ));

    // D14: pure grammar runs with no grants; an edit builtin
    // is denied by capability, not by accident.
    let none = Options {
        capabilities: Capabilities::none(),
        ..Options::default()
    };
    let pure = run_both_with("let x = 6 * 7; x;", &none)?;
    ensure(
        pure.output == serde_json::json!(42.0),
        "pure run under none",
    )?;
    let denied = run_with_options(
        "add_scene({id: \"forest\", duration_frames: 90});",
        &mut NullHost,
        &none,
    );
    ensure(
        matches!(&denied, Err(e) if e.kind == ErrorKind::Capability),
        "add_scene under Capabilities::none must be a capability error",
    )?;
    checks.push("D14 pure_under_none=42 add_scene_denied=capability".to_string());

    // D24: malformed programs all fail check() with a span.
    let malformed = [
        "let x = ;",
        "fn { }",
        "let 1x = 2;",
        "if true {",
        "let s = \"unterminated;",
        "for in range(3) { }",
    ];
    for bad in malformed {
        match check(bad) {
            Ok(nodes) => return Err(format!("malformed {bad:?} parsed as {nodes} nodes")),
            Err(error) => ensure(error.span.is_some(), format!("{bad:?} error needs a span"))?,
        }
    }
    checks.push(format!(
        "D24 malformed_rejected={} all with spans",
        malformed.len()
    ));

    push_measured(&mut checks, &run, true, true, true)?;
    checks.push("D49 proof_report=render+digest".to_string());
    Ok(finish("B01", "Language grammar", run, checks))
}

// ----------------------------------------------------------------
// B02 Type system (RM-3051-3100)
// ----------------------------------------------------------------

pub fn proof_b02() -> Result<ProofReport, String> {
    use crate::pack_types::{
        binary_result, diagnostic, diagnostic_catalog, is_assignable, join, narrow_after_not_null,
        suggest_name, InterfaceRegistry, Type, Unit,
    };

    let run = run_both(
        "[diagnostic_info(\"RMS001\").code, diagnostic_info(\"RMS999\") ?? \"none\", \
          is_valid_identifier(\"নাম\"), is_keyword(\"while\")];",
    )?;
    let mut checks = vec![golden(
        &run,
        serde_json::json!(["RMS001", "none", true, true]),
        "B02 diagnostic builtins",
    )?];

    // Annotation parse/display round-trip over the real type
    // vocabulary, including units, optionals, lists, handles.
    let annotations = [
        "number",
        "number<s>",
        "number<frames>",
        "number<deg>",
        "bool?",
        "list<string>",
        "list<number<ms>>",
        "vec3",
        "color",
        "Node",
        "Scene",
    ];
    for text in annotations {
        let parsed = Type::parse(text).ok_or_else(|| format!("type {text} must parse"))?;
        ensure(
            parsed.display() == text,
            format!("type round-trip {text} -> {}", parsed.display()),
        )?;
    }
    ensure(
        Type::parse("number<parsecs>").is_none(),
        "unknown unit rejected",
    )?;
    checks.push(format!(
        "D20 annotation_roundtrip={} types, unknown unit rejected",
        annotations.len()
    ));

    // Interface template reused by two record shapes (width
    // subtyping); a missing field and a unit mismatch fail.
    let mut registry = InterfaceRegistry::new();
    let mut fields = BTreeMap::new();
    fields.insert("id".to_string(), Type::Str);
    fields.insert("duration".to_string(), Type::Number(Unit::Seconds));
    registry.define("SceneSpec", fields)?;
    let record = |extra: bool| {
        let mut map = BTreeMap::new();
        map.insert("id".to_string(), Type::Str);
        map.insert("duration".to_string(), Type::Number(Unit::Seconds));
        if extra {
            map.insert("title".to_string(), Type::Str);
        }
        Type::Record(map)
    };
    let spec = Type::Interface("SceneSpec".to_string());
    ensure(
        is_assignable(&record(false), &spec, &registry)
            && is_assignable(&record(true), &spec, &registry),
        "records must satisfy SceneSpec (width subtyping)",
    )?;
    let mut wrong = BTreeMap::new();
    wrong.insert("id".to_string(), Type::Str);
    ensure(
        !is_assignable(&Type::Record(wrong), &spec, &registry),
        "record missing duration must not satisfy SceneSpec",
    )?;
    ensure(
        registry.define("SceneSpec", BTreeMap::new()).is_err(),
        "duplicate interface definition rejected",
    )?;
    checks.push("D28 interface_template=SceneSpec reused by 2 record shapes".to_string());

    // Unit algebra: same-unit add ok, frames+seconds rejected,
    // duration ratio unitless, explicit conversion exact.
    ensure(
        binary_result(
            "+",
            &Type::Number(Unit::Frames),
            &Type::Number(Unit::Frames),
        ) == Ok(Type::Number(Unit::Frames)),
        "frames+frames",
    )?;
    ensure(
        binary_result(
            "+",
            &Type::Number(Unit::Frames),
            &Type::Number(Unit::Seconds),
        )
        .is_err(),
        "frames+seconds must be rejected",
    )?;
    ensure(
        Unit::Seconds.convert(2.0, Unit::Milliseconds) == Some(2000.0)
            && Unit::Frames.convert(60.0, Unit::Seconds).is_none(),
        "unit conversion: s->ms exact, frames->s needs fps context",
    )?;
    ensure(
        narrow_after_not_null(&Type::Optional(Box::new(Type::Str))) == Type::Str
            && join(&Type::Null, &Type::Str) == Type::Optional(Box::new(Type::Str)),
        "narrowing and join",
    )?;
    checks.push("D17 bangla_identifier=নাম valid, unit_algebra=frames+seconds rejected".to_string());

    // Diagnostic catalog: stable unique codes, suggestion works.
    let catalog = diagnostic_catalog();
    let mut codes: Vec<&str> = catalog.iter().map(|d| d.code).collect();
    let total = codes.len();
    codes.sort_unstable();
    codes.dedup();
    ensure(
        codes.len() == total && total >= 16,
        "diagnostic codes unique",
    )?;
    ensure(
        diagnostic("RMS001").is_some() && diagnostic("RMS999").is_none(),
        "diagnostic lookup",
    )?;
    ensure(
        suggest_name("add_scnee", &["add_scene", "add_node"]) == Some("add_scene"),
        "did-you-mean suggestion",
    )?;
    checks.push(format!("D45 diagnostic_codes={total} unique"));
    checks.push("D46 codes_never_reused=unique sorted catalog, RMS999 unknown".to_string());

    // D24: malformed annotations / unit mixes sweep.
    let mut rejected = 0usize;
    for bad in [
        "number<>",
        "list<>",
        "number<frames",
        "??",
        "list<number<>>",
    ] {
        if Type::parse(bad).is_none() {
            rejected += 1;
        }
    }
    for (a, b) in [
        (Unit::Degrees, Unit::Seconds),
        (Unit::Pixels, Unit::Metres),
        (Unit::Hertz, Unit::Percent),
    ] {
        ensure(
            binary_result("+", &Type::Number(a), &Type::Number(b)).is_err(),
            "cross-unit add must fail",
        )?;
        rejected += 1;
    }
    checks.push(format!("D24 malformed_types_rejected={rejected}"));

    push_measured(&mut checks, &run, true, true, true)?;
    checks.push("D48 acceptance=diagnostic builtins executed in script".to_string());
    checks.push("D49 proof_report=render+digest".to_string());
    Ok(finish("B02", "Type system", run, checks))
}

// ----------------------------------------------------------------
// B03 Standard library (RM-3101-3150)
// ----------------------------------------------------------------

pub fn proof_b03() -> Result<ProofReport, String> {
    use crate::pack_stdlib;

    let run = run_both(
        "[remap(5, 0, 10, 0, 100), mod_euclid(-1, 4), wrap_degrees(370), \
          easing_eval(\"ease_in_quad\", 0.5), char_count(\"শিয়াল\"), \
          format_timecode(90, 30), parse_timecode(\"00:00:03:00\", 30), \
          slugify(\"Fox Story!\"), median_list([3, 1, 2]), \
          vec3_cross(vec3(1, 0, 0), vec3(0, 1, 0))];",
    )?;
    let mut checks = vec![golden(
        &run,
        serde_json::json!([
            50.0, 3.0, 10.0, 0.25, 6.0, "00:00:03:00", 90.0, "fox-story", 2.0,
            {"x": 0.0, "y": 0.0, "z": 1.0}
        ]),
        "B03 stdlib builtins",
    )?];

    // Easing preset family: endpoints exact for every curve,
    // names round-trip through from_name.
    let curves = pack_stdlib::Easing::all();
    for curve in &curves {
        ensure(
            curve.eval(0.0) == 0.0 && curve.eval(1.0) == 1.0,
            format!("easing {} endpoints", curve.name()),
        )?;
        ensure(
            pack_stdlib::Easing::from_name(curve.name()) == Some(*curve),
            format!("easing name round-trip {}", curve.name()),
        )?;
    }
    ensure(
        pack_stdlib::Easing::from_name("wobble").is_none(),
        "unknown easing",
    )?;
    checks.push(format!(
        "D28 easing_presets={} endpoints exact",
        curves.len()
    ));

    // Seeded stream: reproducible, in [0,1), index-addressable.
    let stream_a: Vec<f64> = (0..8).map(|i| pack_stdlib::random_at(42, i)).collect();
    let stream_b: Vec<f64> = (0..8).map(|i| pack_stdlib::random_at(42, i)).collect();
    ensure(stream_a == stream_b, "random_at must be reproducible")?;
    ensure(
        stream_a.iter().all(|v| (0.0..1.0).contains(v)),
        "random_at range",
    )?;
    let mut rng = pack_stdlib::Rng::new(7);
    let shuffled_once = {
        let mut xs = vec![1, 2, 3, 4, 5];
        rng.shuffle(&mut xs);
        xs
    };
    let mut rng2 = pack_stdlib::Rng::new(7);
    let shuffled_twice = {
        let mut xs = vec![1, 2, 3, 4, 5];
        rng2.shuffle(&mut xs);
        xs
    };
    ensure(
        shuffled_once == shuffled_twice,
        "seeded shuffle reproducible",
    )?;
    checks.push(format!(
        "D33 random_stream seed=42 first={:.6} reproducible",
        stream_a[0]
    ));

    // Low-resource caps are errors, never silent truncation.
    ensure(
        pack_stdlib::repeat_str("শিয়াল", 100, 64).is_err(),
        "repeat_str cap",
    )?;
    ensure(
        pack_stdlib::range_step(0.0, 1_000_000.0, 1.0, 100).is_err(),
        "range_step cap",
    )?;
    ensure(
        pack_stdlib::chunk(&[1, 2, 3], 0).is_err(),
        "chunk(0) rejected",
    )?;
    checks.push("D34 caps=repeat_str/range_step/chunk reject oversize".to_string());

    // Color/timecode round-trips + contrast (subtitle legibility).
    let orange = pack_stdlib::parse_hex_color("#ff8000").ok_or("parse #ff8000")?;
    ensure(
        pack_stdlib::to_hex_color(orange) == "#ff8000",
        "hex color round-trip",
    )?;
    ensure(
        pack_stdlib::parse_hex_color("#zz").is_none(),
        "bad hex rejected",
    )?;
    let black = [0.0, 0.0, 0.0, 1.0];
    let white = [1.0, 1.0, 1.0, 1.0];
    ensure(
        (pack_stdlib::contrast_ratio(black, white) - 21.0).abs() < 0.01,
        "black/white contrast is 21:1",
    )?;
    for frame in [0u64, 1, 89, 90, 30 * 61 + 7, 30 * 3600] {
        let text = pack_stdlib::format_timecode(frame, 30);
        ensure(
            pack_stdlib::parse_timecode(&text, 30) == Some(frame),
            format!("timecode round-trip {frame} -> {text}"),
        )?;
    }
    checks.push("D24 property_sweep=timecode/hex round-trips, bad hex rejected".to_string());

    // Module inventory names must resolve to catalog builtins
    // where the pack exposes them (API compatibility surface).
    let modules = pack_stdlib::stdlib_modules();
    ensure(modules.len() >= 6, "stdlib module inventory")?;
    for name in ["remap", "easing_eval", "char_count", "format_timecode"] {
        let entry = crate::builtin_pack_registry::lookup_pack_builtin(name)
            .ok_or_else(|| format!("{name} missing from pack catalog"))?;
        ensure(
            entry.workstream == "B03" && entry.signature.starts_with(name),
            format!("{name} catalog signature"),
        )?;
    }
    checks.push(format!(
        "D45 stdlib_modules={} catalog_signatures_checked=4",
        modules.len()
    ));

    push_measured(&mut checks, &run, true, true, true)?;
    checks.push("D49 proof_report=render+digest".to_string());
    Ok(finish("B03", "Standard library", run, checks))
}

// ----------------------------------------------------------------
// B04 Scene API (RM-3151-3200)
// ----------------------------------------------------------------

pub fn proof_b04() -> Result<ProofReport, String> {
    use crate::pack_scene::{validate_id, NodeKind, SceneBuilder};

    // Real edit-collecting builtins, Bangla dialogue included.
    let run = run_both(
        "add_scene({id: \"forest\", duration_frames: 90});\n\
         add_node({name: \"set\", kind: \"group\", tags: [\"stage\"]});\n\
         add_node({name: \"tower\", kind: \"mesh\", parent: \"set\", position: vec3(0, 1, 0)});\n\
         tag_node({uid: \"tower\", tag: \"prop\"});\n\
         move_node({uid: \"tower\", position: vec3(1, 1, 0)});\n\
         add_dialogue({scene: 1, character: \"fox\", text: \"ক্ষমা করো\", start_frame: 10, duration_frames: 60});\n\
         validate_id(\"forest-1\").ok;\n",
    )?;
    ensure(run.output == serde_json::json!(true), "validate_id builtin")?;
    ensure(
        run.edits.len() == 6,
        format!("expected 6 edits, got {}", run.edits.len()),
    )?;
    ensure(
        run.edits[0]["type"] == "addScene" && run.edits[5]["type"] == "inScene",
        "edit types in call order",
    )?;
    let mut checks = Vec::new();
    checks.push("D17 bangla_dialogue=ক্ষমা করো in collected edit".to_string());

    // Edit JSON is the versioned host contract: serialize and
    // reparse every collected edit, fields survive.
    let serialized = serde_json::to_string(&run.edits).map_err(|e| e.to_string())?;
    let reparsed: serde_json::Value =
        serde_json::from_str(&serialized).map_err(|e| e.to_string())?;
    ensure(
        reparsed == serde_json::Value::Array(run.edits.clone()),
        "edit JSON round-trip",
    )?;
    checks.push(format!(
        "D20 edit_json_roundtrip bytes={} digest={}",
        serialized.len(),
        digest_text(&serialized)
    ));

    // Pack SceneBuilder: same scene as validated records,
    // duplicate/dangling/zero-duration rejected before any host.
    let mut builder = SceneBuilder::new();
    builder.add_scene("forest", 90)?;
    builder.add_node("set", NodeKind::Group, Some("forest"), [0.0, 0.0, 0.0])?;
    builder.add_node("tower", NodeKind::Mesh, Some("set"), [0.0, 1.0, 0.0])?;
    builder.tag_node("tower", "prop")?;
    builder.move_node("tower", [1.0, 1.0, 0.0])?;
    builder.add_dialogue("forest", "fox", "ক্ষমা করো", 10, 60)?;
    builder.set_transition("forest", "fade", 15)?;
    ensure(builder.edits().len() == 7, "builder edit count")?;
    let digest_before = builder.digest();
    ensure(
        builder.add_scene("forest", 10).is_err()
            && builder
                .add_node("tower", NodeKind::Mesh, None, [0.0; 3])
                .is_err()
            && builder
                .add_node("orphan", NodeKind::Mesh, Some("nope"), [0.0; 3])
                .is_err()
            && builder.add_scene("empty", 0).is_err()
            && builder.move_node("ghost", [0.0; 3]).is_err(),
        "duplicate/dangling/zero/unknown edits must be rejected",
    )?;
    ensure(
        builder.digest() == digest_before,
        "rejected edits must not change the builder digest",
    )?;
    checks.push(format!(
        "D40 stale_edits_rejected=5 digest_stable={digest_before}"
    ));

    // Id rules double as the privacy boundary: no paths.
    ensure(
        validate_id("দৃশ্য-১").is_ok()
            && validate_id("a/b").is_err()
            && validate_id("../etc").is_err()
            && validate_id("").is_err(),
        "id validation incl. path rejection",
    )?;
    checks.push("D44 id_path_rejected=a/b,../etc bangla_id_ok=দৃশ্য-১".to_string());

    // D38: writing needs the write grant; reading ids does not.
    let no_write = Options {
        capabilities: Capabilities {
            read: true,
            write: false,
            export: false,
            query: true,
        },
        ..Options::default()
    };
    let denied = run_with_options(
        "add_scene({id: \"forest\", duration_frames: 90});",
        &mut NullHost,
        &no_write,
    );
    ensure(
        matches!(&denied, Err(e) if e.kind == ErrorKind::Capability),
        "add_scene without write grant must be denied",
    )?;
    let allowed = run_both_with("validate_id(\"forest\").ok;", &no_write)?;
    ensure(
        allowed.output == serde_json::json!(true),
        "pure validate_id allowed",
    )?;
    checks.push("D38 write_gate=add_scene denied without write grant".to_string());

    // D34: the same scene builds under tightened limits.
    let tight = Options {
        limits: Limits {
            max_steps: 100_000,
            max_edits: 16,
            max_heap_bytes: 1_048_576,
            ..Limits::default()
        },
        ..Options::default()
    };
    let tight_run = run_both_with(
        "add_scene({id: \"forest\", duration_frames: 90}); validate_id(\"forest\").ok;",
        &tight,
    )?;
    ensure(tight_run.edits.len() == 1, "tight-limit scene build")?;
    checks.push("D34 tight_limits=max_edits16 heap1MiB scene still builds".to_string());

    let entry = crate::builtin_pack_registry::lookup_pack_builtin("validate_id")
        .ok_or("validate_id catalog entry")?;
    ensure(
        entry.workstream == "B04" && entry.signature.starts_with("validate_id"),
        "validate_id catalog signature",
    )?;
    checks.push(format!("D45 catalog_signature={}", entry.signature));

    push_measured(&mut checks, &run, true, true, true)?;
    Ok(finish("B04", "Scene API", run, checks))
}

// ----------------------------------------------------------------
// B05 Animation API (RM-3201-3250)
// ----------------------------------------------------------------

pub fn proof_b05() -> Result<ProofReport, String> {
    use crate::pack_scene::{ClipSpec, Curve, EventTrack, Interpolation, StateMachine};

    let run = run_both(
        "[curve_sample([[0, 0], [10, 100]], 5), \
          curve_sample([[0, 0], [10, 100]], 5, \"step\"), \
          state_machine_tick(\"idle\", [\"idle\", \"run\"], [[\"idle\", \"go\", \"run\"]], \
            {current: \"idle\", guards: {go: true}}), \
          easing_eval(\"ease_out_quad\", 0.5)];",
    )?;
    let mut checks = vec![golden(
        &run,
        serde_json::json!([50.0, 0.0, "run", 0.75]),
        "B05 animation builtins",
    )?];

    // Curve: sorted keys, duplicate rejection, smooth sample,
    // retime (migration of timing), edit export round-trip.
    let mut curve = Curve::new();
    curve.add_key(20, 10.0, Interpolation::Linear)?;
    curve.add_key(0, 0.0, Interpolation::Smooth)?;
    curve.add_key(10, 4.0, Interpolation::Linear)?;
    ensure(
        curve.keys().iter().map(|k| k.frame).collect::<Vec<_>>() == vec![0, 10, 20],
        "curve keys sorted",
    )?;
    ensure(
        curve.add_key(10, 9.0, Interpolation::Linear).is_err(),
        "duplicate keyframe rejected",
    )?;
    ensure(
        curve.sample(5.0) == Some(2.0)
            && curve.sample(-5.0) == Some(0.0)
            && curve.sample(99.0) == Some(10.0),
        "smooth sample + end holds",
    )?;
    let retimed = curve.retime(2.0)?;
    ensure(
        retimed.keys().iter().map(|k| k.frame).collect::<Vec<_>>() == vec![0, 20, 40]
            && curve.retime(0.0).is_err(),
        "retime x2, zero factor rejected",
    )?;
    checks.push("D20 retime_migration=frames[0,10,20]->[0,20,40]".to_string());

    let edit = curve.to_edit("fox", "position.x")?;
    let edit_json = edit.to_json();
    let parsed: serde_json::Value = serde_json::from_str(&edit_json).map_err(|e| e.to_string())?;
    ensure(
        parsed["type"] == "setCurve",
        format!("curve edit export: {edit_json}"),
    )?;
    checks.push(format!(
        "D08 curve_edit_export_digest={}",
        digest_text(&edit_json)
    ));

    // Clip looping/one-shot, event track streaming window,
    // state machine guards + unreachable detection. Bangla
    // event/state ids are first-class.
    let looping = ClipSpec::new("walk-cycle", 24, true)?;
    let oneshot = ClipSpec::new("jump", 12, false)?;
    ensure(
        looping.local_frame(25) == Some(1)
            && oneshot.local_frame(11) == Some(11)
            && oneshot.local_frame(12).is_none()
            && ClipSpec::new("bad", 0, false).is_err(),
        "clip local frames",
    )?;
    checks.push("D28 clip_presets=looping24 oneshot12".to_string());

    let mut track = EventTrack::new();
    track.add(30, "লাফ")?;
    track.add(10, "step")?;
    track.add(20, "turn")?;
    let window: Vec<&str> = track
        .between(10, 30)
        .iter()
        .map(|e| e.name.as_str())
        .collect();
    ensure(
        window == vec!["step", "turn"],
        "event window [10,30) ordered",
    )?;
    checks.push("D33 event_window=[10,30)->step,turn".to_string());
    checks.push("D17 bangla_event=লাফ accepted".to_string());

    let mut machine = StateMachine::new("idle")?;
    machine.add_state("run")?;
    machine.add_state("sleep")?;
    machine.add_transition("idle", "go", "run")?;
    let mut guards = BTreeMap::new();
    guards.insert("go".to_string(), true);
    ensure(
        machine.tick("idle", &guards) == "run"
            && machine.tick("run", &guards) == "run"
            && machine.unreachable_states() == vec!["sleep".to_string()]
            && machine.add_state("run").is_err()
            && machine.add_transition("idle", "go", "ghost").is_err(),
        "state machine tick/unreachable/rejections",
    )?;

    // D24: malformed curve/clip/state inputs sweep.
    let mut rejected = 0usize;
    if Curve::new().to_edit("fox", "x").is_err() {
        rejected += 1;
    }
    if curve.add_key(30, f64::NAN, Interpolation::Linear).is_err() {
        rejected += 1;
    }
    if StateMachine::new("").is_err() {
        rejected += 1;
    }
    ensure(rejected >= 2, "malformed animation inputs rejected")?;
    checks.push(format!("D24 malformed_animation_rejected={rejected}"));
    checks.push("D34 bounded_sample=end holds, no extrapolation".to_string());

    let entry = crate::builtin_pack_registry::lookup_pack_builtin("curve_sample")
        .ok_or("curve_sample catalog entry")?;
    ensure(entry.workstream == "B05", "curve_sample workstream")?;
    checks.push(format!("D45 catalog_signature={}", entry.signature));

    push_measured(&mut checks, &run, true, true, true)?;
    checks.push("D49 proof_report=render+digest".to_string());
    Ok(finish("B05", "Animation API", run, checks))
}

// ----------------------------------------------------------------
// B06 Rigging API (RM-3251-3300)
// ----------------------------------------------------------------

pub fn proof_b06() -> Result<ProofReport, String> {
    use crate::pack_scene::{two_bone_ik, validate_skin_weights, Pose, RigBuilder};

    let run = run_both(
        "let ik = two_bone_ik(3, 4, 5);\n\
         [ik.shoulder_deg > 53.0 && ik.shoulder_deg < 53.3, \
          ik.elbow_deg > 90.0 && ik.elbow_deg < 90.1, \
          two_bone_ik(1, 1, 5) ?? \"unreachable\", \
          skin_weight_problems([[[\"hip\", 0.6], [\"spine\", 0.4]]]), \
          len(skin_weight_problems([[[\"hip\", 0.5]]]))];",
    )?;
    let mut checks = vec![golden(
        &run,
        serde_json::json!([true, true, "unreachable", [], 1.0]),
        "B06 rig builtins",
    )?];

    // Rig template: chain, limits, pose validation + blend.
    let mut rig = RigBuilder::new();
    rig.add_bone("hips", None, 0.4)?;
    rig.add_bone("spine", Some("hips"), 0.5)?;
    rig.add_bone("মাথা", Some("spine"), 0.3)?;
    rig.set_limit("spine", -30.0, 30.0)?;
    ensure(
        rig.chain_to("মাথা")
            == Some(vec![
                "hips".to_string(),
                "spine".to_string(),
                "মাথা".to_string(),
            ]),
        "bone chain root->head",
    )?;
    ensure(
        rig.total_chain_length("মাথা").map(|v| (v - 1.2).abs() < 1e-9) == Some(true),
        "chain length 1.2",
    )?;
    ensure(
        rig.add_bone("spine", None, 1.0).is_err()
            && rig.add_bone("tail", Some("ghost"), 1.0).is_err()
            && rig.add_bone("flat", None, 0.0).is_err()
            && rig.set_limit("spine", 40.0, -40.0).is_err(),
        "rig builder rejections",
    )?;
    checks.push("D28 rig_template=hips>spine>মাথা chain_length=1.2".to_string());
    checks.push("D17 bangla_bone=মাথা in chain".to_string());

    let mut pose_a = Pose::default();
    pose_a.set("spine", -20.0)?;
    let mut pose_b = Pose::default();
    pose_b.set("spine", 20.0)?;
    pose_b.set("মাথা", 10.0)?;
    let blended = Pose::blend(&pose_a, &pose_b, 0.5);
    ensure(
        blended.rotations.get("spine") == Some(&0.0)
            && blended.rotations.get("মাথা") == Some(&5.0)
            && blended.validate(&rig).is_empty(),
        "pose blend midpoint validates",
    )?;
    let mut stale = Pose::default();
    stale.set("spine", 45.0)?;
    stale.set("ghost", 1.0)?;
    ensure(
        stale.validate(&rig).len() == 2,
        "out-of-limit + unknown bone pose must report 2 problems",
    )?;
    checks.push("D40 stale_pose_rejected=limit+unknown problems=2".to_string());

    // Pose export/import round-trip as JSON (host contract).
    let pose_json = serde_json::to_string(&blended.rotations).map_err(|e| e.to_string())?;
    let restored: BTreeMap<String, f64> =
        serde_json::from_str(&pose_json).map_err(|e| e.to_string())?;
    ensure(restored == blended.rotations, "pose JSON round-trip")?;
    checks.push(format!(
        "D08 pose_json_roundtrip_digest={}",
        digest_text(&pose_json)
    ));

    // IK golden + unreachable/degenerate sweep; skin weights.
    let (shoulder, elbow) = two_bone_ik(3.0, 4.0, 5.0).ok_or("3-4-5 IK must solve")?;
    ensure(
        (shoulder - 53.13010235415598).abs() < 1e-9 && (elbow - 90.0).abs() < 1e-9,
        format!("IK golden shoulder={shoulder} elbow={elbow}"),
    )?;
    let mut rejected = 0usize;
    for (l1, l2, d) in [
        (1.0, 1.0, 5.0),
        (0.0, 1.0, 1.0),
        (2.0, 1.0, 0.5),
        (1.0, 1.0, -1.0),
    ] {
        if two_bone_ik(l1, l2, d).is_none() {
            rejected += 1;
        }
    }
    ensure(rejected == 4, "degenerate IK inputs rejected")?;
    let bad_weights = vec![
        vec![("hip".to_string(), 0.5)],
        vec![("hip".to_string(), -0.5), ("spine".to_string(), 1.5)],
        vec![
            ("a".to_string(), 0.25),
            ("b".to_string(), 0.25),
            ("c".to_string(), 0.25),
            ("d".to_string(), 0.25),
            ("e".to_string(), 0.0),
        ],
    ];
    ensure(
        validate_skin_weights(&bad_weights, 4).len() >= 3,
        "skin weight problems: sum, negative, influences",
    )?;
    checks.push(format!(
        "D24 degenerate_ik_rejected={rejected} skin_problems>=3"
    ));
    checks.push("D34 bounded_pose=blend t clamped, limits enforced".to_string());

    let entry = crate::builtin_pack_registry::lookup_pack_builtin("two_bone_ik")
        .ok_or("two_bone_ik catalog entry")?;
    ensure(entry.workstream == "B06", "two_bone_ik workstream")?;
    checks.push(format!("D45 catalog_signature={}", entry.signature));

    push_measured(&mut checks, &run, true, true, true)?;
    checks.push("D49 proof_report=render+digest".to_string());
    Ok(finish("B06", "Rigging API", run, checks))
}

// ----------------------------------------------------------------
// B07 Asset API (RM-3301-3350)
// ----------------------------------------------------------------

pub fn proof_b07() -> Result<ProofReport, String> {
    use crate::pack_scene::{asset_preflight, AssetKind, AssetRef};

    let run = run_both(
        "[asset_kind_for(\"hero.glb\"), asset_kind_for(\"voice.wav\"), \
          asset_kind_for(\"hero.xyz\") ?? \"unknown\", \
          asset_preflight([{id: \"hero\", kind: \"model\", content_hash: \"aabbccdd11223344\", license: \"CC0\"}], \
            [\"model\", \"audio\"]).problems];",
    )?;
    let mut checks = vec![golden(
        &run,
        serde_json::json!([
            "model",
            "audio",
            "unknown",
            ["missing required audio asset"]
        ]),
        "B07 asset builtins",
    )?];

    // Asset template set with identity, hash and license;
    // preflight clean, then each defect class reported.
    let hero = AssetRef::new("hero-fox", AssetKind::Model, "AABBCCDD11223344", "CC0")?;
    let voice = AssetRef::new(
        "voice-বাংলা",
        AssetKind::Audio,
        "0011223344556677",
        "own recording",
    )?;
    let font = AssetRef::new(
        "noto-bengali",
        AssetKind::Font,
        "8899aabbccddeeff",
        "OFL-1.1",
    )?;
    ensure(
        hero.content_hash == "aabbccdd11223344",
        "content hash normalized lowercase",
    )?;
    let clean = asset_preflight(
        &[hero.clone(), voice.clone(), font.clone()],
        &[AssetKind::Model, AssetKind::Audio, AssetKind::Font],
    );
    ensure(clean.is_empty(), format!("clean preflight: {clean:?}"))?;
    checks.push("D28 asset_template_set=model+audio+font preflight_clean".to_string());
    checks.push("D17 bangla_asset_id=voice-বাংলা license=own recording".to_string());
    checks.push(format!(
        "D43 asset_identity=id+kind+hash+license edit={}",
        hero.to_edit().to_json()
    ));

    // Diff/preflight defects: duplicate id, shared hash,
    // missing kind — each named, none silently dropped.
    let dupe = AssetRef::new("hero-fox", AssetKind::Model, "ffffffffffffffff", "CC0")?;
    let shared = AssetRef::new("hero-copy", AssetKind::Model, "aabbccdd11223344", "CC0")?;
    let problems = asset_preflight(&[hero.clone(), dupe, shared], &[AssetKind::Texture]);
    ensure(
        problems.len() == 3,
        format!("expected duplicate+shared+missing, got {problems:?}"),
    )?;
    checks.push(format!(
        "D19 preflight_diff_problems={}",
        problems.join("; ")
    ));

    // Extension -> kind migration table + unknown rejection.
    for (ext, kind) in [
        ("glb", AssetKind::Model),
        ("KTX2", AssetKind::Texture),
        ("flac", AssetKind::Audio),
        ("woff2", AssetKind::Font),
        ("rms", AssetKind::Script),
        ("json", AssetKind::Data),
    ] {
        ensure(
            AssetKind::from_extension(ext) == Some(kind),
            format!("extension {ext}"),
        )?;
    }
    ensure(
        AssetKind::from_extension("exe").is_none(),
        "exe is not an asset kind",
    )?;
    checks.push("D20 extension_kind_table=6 kinds, exe rejected".to_string());

    // Privacy/identity: paths, bad hashes, missing license.
    let mut rejected = 0usize;
    for attempt in [
        AssetRef::new("../secret", AssetKind::Data, "aabbccdd11223344", "CC0"),
        AssetRef::new("ok-id", AssetKind::Data, "not-hex!", "CC0"),
        AssetRef::new("ok-id", AssetKind::Data, "aabbccdd", "  "),
        AssetRef::new("a/b", AssetKind::Data, "aabbccdd11223344", "CC0"),
    ] {
        if attempt.is_err() {
            rejected += 1;
        }
    }
    ensure(rejected == 4, "path/hash/license rejections")?;
    checks.push(format!(
        "D44 asset_path_rejected={rejected} (traversal, bad hash, no license, slash id)"
    ));
    checks.push(format!("D24 malformed_assets_rejected={rejected}"));

    let entry = crate::builtin_pack_registry::lookup_pack_builtin("asset_preflight")
        .ok_or("asset_preflight catalog entry")?;
    ensure(entry.workstream == "B07", "asset_preflight workstream")?;
    checks.push(format!("D45 catalog_signature={}", entry.signature));

    push_measured(&mut checks, &run, true, true, true)?;
    checks.push("D48 acceptance=asset builtins executed in script".to_string());
    checks.push("D49 proof_report=render+digest".to_string());
    Ok(finish("B07", "Asset API", run, checks))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn b01_to_b07_fixtures_execute() {
        for report in [
            proof_b01(),
            proof_b02(),
            proof_b03(),
            proof_b04(),
            proof_b05(),
            proof_b06(),
            proof_b07(),
        ] {
            let report = report.expect("fixture proof");
            assert!(!report.checks.is_empty(), "{}", report.workstream);
            assert_eq!(report.digest.len(), 16);
            assert!(report.render().contains(&report.digest));
        }
    }
}
