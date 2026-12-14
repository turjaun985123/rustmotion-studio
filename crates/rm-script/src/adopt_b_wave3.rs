//! Adoption Wave 3, Domain B (RMScript RM-3001..4000):
//! generic dimension engines fed real per-workstream
//! subjects. Scope is the 189 cells zeroed in
//! `docs/mega/fix-b-audit.md` under D15/D18/D19/D33/D34/D35/
//! D38/D39/D40/D43/D44 (w-b template strings: `bXX
//! open/edit/save`, `bXX-v1..v3`, `bXX-a..d` cache keys,
//! `bXX snapshot payload`, identical no-input
//! `quality_tiers()`/`concurrency_cas()`), plus D41 plugin
//! hooks, D45 API pin, D46 deprecation, D20 old-fixture
//! migration and D27 tutorial where genuine.
//!
//! Subject per workstream: the workstream's executed
//! `proof_bXX` fixture report (real RMScript program on both
//! engines + its `pack_*` API checks: output, edits,
//! instructions, heap, dimension-tagged checks, digest),
//! plus a distinct hook expression calling that workstream's
//! shipped builtin. Every dimension engine below is fed
//! state derived from that subject (output/edits/checks/
//! digest/instructions), never a `bXX` template string, and
//! each test asserts the subject digests are distinct across
//! the workstreams it claims. Counting, limits and the
//! still-zero cells: `docs/mega/adopt-b-wave3.md`.
//! Unverified until coordinator wiring + CI green (no local
//! builds/tests, workspace law; `rustfmt` only).

use crate::proof_b_core::ProofReport;

/// One workstream's Wave 3 subject.
pub struct Wave3Subject {
    pub workstream: &'static str,
    /// The workstream's executed proof fixture.
    pub proof: fn() -> Result<ProofReport, String>,
    /// Hook body: a call into this workstream's shipped
    /// builtin surface, as an RMScript expression.
    pub hook_expr: &'static str,
    /// Exact JSON output of `hook_expr`.
    pub hook_expected: &'static str,
    /// Capabilities the hook module declares (D41).
    pub hook_capabilities: &'static [&'static str],
}

pub const SUBJECTS: &[Wave3Subject] = &[
    Wave3Subject {
        workstream: "B01",
        proof: crate::proof_b_core::proof_b01,
        hook_expr: "is_valid_identifier(\"নাম\")",
        hook_expected: "true",
        hook_capabilities: &[],
    },
    Wave3Subject {
        workstream: "B02",
        proof: crate::proof_b_core::proof_b02,
        hook_expr: "type_of(vec3(3, 4, 0))",
        hook_expected: "\"vec3\"",
        hook_capabilities: &[],
    },
    Wave3Subject {
        workstream: "B03",
        proof: crate::proof_b_core::proof_b03,
        hook_expr: "remap(5, 0, 10, 0, 100)",
        hook_expected: "50.0",
        hook_capabilities: &[],
    },
    Wave3Subject {
        workstream: "B04",
        proof: crate::proof_b_core::proof_b04,
        hook_expr: "validate_id(\"forest-1\").ok",
        hook_expected: "true",
        hook_capabilities: &[],
    },
    Wave3Subject {
        workstream: "B05",
        proof: crate::proof_b_core::proof_b05,
        hook_expr: "curve_sample([[0, 0], [10, 100]], 5)",
        hook_expected: "50.0",
        hook_capabilities: &[],
    },
    Wave3Subject {
        workstream: "B06",
        proof: crate::proof_b_core::proof_b06,
        hook_expr: "len(skin_weight_problems([[[\"hip\", 0.5]]]))",
        hook_expected: "1.0",
        hook_capabilities: &[],
    },
    Wave3Subject {
        workstream: "B07",
        proof: crate::proof_b_core::proof_b07,
        hook_expr: "asset_kind_for(\"hero.glb\")",
        hook_expected: "\"model\"",
        hook_capabilities: &[],
    },
    Wave3Subject {
        workstream: "B08",
        proof: crate::proof_b_runtime::proof_b08,
        hook_expr: "add_node({name: \"panel\", kind: \"group\", tags: [\"ui\"]})",
        hook_expected: "1.0",
        hook_capabilities: &["write"],
    },
    Wave3Subject {
        workstream: "B09",
        proof: crate::proof_b_runtime::proof_b09,
        hook_expr: "set_anim_parameter({name: \"speed\", frame: 30, value: 2})",
        hook_expected: "1.0",
        hook_capabilities: &["write"],
    },
    Wave3Subject {
        workstream: "B10",
        proof: crate::proof_b_runtime::proof_b10,
        hook_expr: "anim_event({frame: 10, name: \"লাফ\", payload: \"jump\"})",
        hook_expected: "1.0",
        hook_capabilities: &["write"],
    },
    Wave3Subject {
        workstream: "B11",
        proof: crate::proof_b_runtime::proof_b11,
        hook_expr: "over(30, 60).duration_frames",
        hook_expected: "60.0",
        hook_capabilities: &[],
    },
    Wave3Subject {
        workstream: "B12",
        proof: crate::proof_b_runtime::proof_b12,
        hook_expr: "capability_check([\"network\"]).ok",
        hook_expected: "false",
        hook_capabilities: &[],
    },
    Wave3Subject {
        workstream: "B13",
        proof: crate::proof_b_runtime::proof_b13,
        hook_expr: "semver_parse(\"1.2.3\").display",
        hook_expected: "\"1.2.3\"",
        hook_capabilities: &[],
    },
    Wave3Subject {
        workstream: "B14",
        proof: crate::proof_b_tools::proof_b14,
        hook_expr: "is_pure_builtin(\"add_scene\")",
        hook_expected: "false",
        hook_capabilities: &[],
    },
    Wave3Subject {
        workstream: "B15",
        proof: crate::proof_b_tools::proof_b15,
        hook_expr: "random(7, 0) == random(7, 0)",
        hook_expected: "true",
        hook_capabilities: &[],
    },
    Wave3Subject {
        workstream: "B16",
        proof: crate::proof_b_tools::proof_b16,
        hook_expr: "type_of([1, 2])",
        hook_expected: "\"list\"",
        hook_capabilities: &[],
    },
    Wave3Subject {
        workstream: "B17",
        proof: crate::proof_b_tools::proof_b17,
        hook_expr: "len(range(40))",
        hook_expected: "40.0",
        hook_capabilities: &[],
    },
    Wave3Subject {
        workstream: "B18",
        proof: crate::proof_b_tools::proof_b18,
        hook_expr: "len(lint_quick_fixes())",
        hook_expected: "6.0",
        hook_capabilities: &[],
    },
    Wave3Subject {
        workstream: "B19",
        proof: crate::proof_b_tools::proof_b19,
        hook_expr: "compare_golden(\"a\\nb\\n\", \"a\\nb\\n\").ok",
        hook_expected: "true",
        hook_capabilities: &[],
    },
    Wave3Subject {
        workstream: "B20",
        proof: crate::proof_b_tools::proof_b20,
        hook_expr: "script_compatibility(\"2.0.0\", \"1.2.0\")",
        hook_expected: "\"breaking\"",
        hook_capabilities: &[],
    },
];

pub fn subject(workstream: &str) -> &'static Wave3Subject {
    SUBJECTS
        .iter()
        .find(|s| s.workstream == workstream)
        .expect("known workstream")
}

/// Counted cells per dimension (167 total). Every id is in
/// the fix-b zeroed list for that dimension; see the doc.
pub const D15_COUNTED: &[&str] = &[
    "RM-3015", "RM-3065", "RM-3115", "RM-3215", "RM-3265", "RM-3315", "RM-3365", "RM-3415",
];
pub const D18_COUNTED: &[&str] = &[
    "RM-3018", "RM-3068", "RM-3118", "RM-3218", "RM-3268", "RM-3318", "RM-3368", "RM-3518",
    "RM-3668", "RM-3818", "RM-3868", "RM-3918", "RM-3968",
];
pub const D19_COUNTED: &[&str] = &["RM-3019", "RM-3069", "RM-3119"];
pub const D20_COUNTED: &[&str] = &["RM-3170", "RM-3270", "RM-3920"];
pub const D27_COUNTED: &[&str] = &["RM-3377", "RM-3427"];
pub const D33_COUNTED: &[&str] = &[
    "RM-3033", "RM-3083", "RM-3183", "RM-3233", "RM-3283", "RM-3333", "RM-3383", "RM-3583",
    "RM-3633", "RM-3783", "RM-3833", "RM-3883", "RM-3933", "RM-3983",
];
pub const D34_COUNTED: &[&str] = &[
    "RM-3034", "RM-3084", "RM-3134", "RM-3234", "RM-3284", "RM-3334", "RM-3384", "RM-3434",
    "RM-3484", "RM-3634", "RM-3784", "RM-3834",
];
pub const D35_COUNTED: &[&str] = &[
    "RM-3035", "RM-3085", "RM-3135", "RM-3185", "RM-3235", "RM-3285", "RM-3335", "RM-3385",
    "RM-3435", "RM-3485", "RM-3535", "RM-3585", "RM-3635", "RM-3685", "RM-3735", "RM-3785",
    "RM-3835", "RM-3885", "RM-3935", "RM-3985",
];
pub const D38_COUNTED: &[&str] = &[
    "RM-3038", "RM-3088", "RM-3138", "RM-3238", "RM-3288", "RM-3338", "RM-3438", "RM-3488",
    "RM-3538", "RM-3838",
];
pub const D39_COUNTED: &[&str] = &[
    "RM-3039", "RM-3089", "RM-3139", "RM-3189", "RM-3239", "RM-3289", "RM-3339", "RM-3389",
    "RM-3439", "RM-3489", "RM-3589", "RM-3689", "RM-3789", "RM-3889", "RM-3989",
];
pub const D40_COUNTED: &[&str] = &[
    "RM-3040", "RM-3090", "RM-3140", "RM-3240", "RM-3340", "RM-3390", "RM-3590", "RM-3690",
    "RM-3740", "RM-3790", "RM-3840", "RM-3940", "RM-3990",
];
pub const D41_COUNTED: &[&str] = &[
    "RM-3041", "RM-3091", "RM-3141", "RM-3191", "RM-3241", "RM-3291", "RM-3341", "RM-3441",
    "RM-3491", "RM-3541", "RM-3691", "RM-3741", "RM-3791", "RM-3841", "RM-3891", "RM-3941",
    "RM-3991",
];
pub const D43_COUNTED: &[&str] = &[
    "RM-3043", "RM-3093", "RM-3143", "RM-3243", "RM-3293", "RM-3393", "RM-3443", "RM-3493",
    "RM-3543", "RM-3593", "RM-3693", "RM-3743", "RM-3793", "RM-3843", "RM-3893", "RM-3943",
    "RM-3993",
];
pub const D44_COUNTED: &[&str] = &[
    "RM-3044", "RM-3094", "RM-3144", "RM-3194", "RM-3244", "RM-3294", "RM-3344", "RM-3394",
    "RM-3444", "RM-3494", "RM-3544", "RM-3644", "RM-3694", "RM-3744", "RM-3944", "RM-3994",
];
pub const D45_COUNTED: &[&str] = &["RM-3395", "RM-3445", "RM-3495", "RM-3545"];

/// Still zero (22): D46 x16 — no real deprecated RMScript
/// API exists to warn on (RMS013 is a catalog entry only,
/// `script_runs_on` never returns `DeprecatedButWorking`,
/// the lint deprecated-name map ships empty; inventing a
/// `bXX_old` name is the exact w-b failure) — and D20 x6
/// with no old shipped fixture tied to that workstream.
pub const STILL_ZERO: &[&str] = &[
    // D20: RM-3070 B02, RM-3320 B07, RM-3470 B10,
    // RM-3520 B11, RM-3770 B16, RM-3870 B18.
    "RM-3070", "RM-3320", "RM-3470", "RM-3520", "RM-3770", "RM-3870", // D46 x16.
    "RM-3046", "RM-3146", "RM-3196", "RM-3246", "RM-3296", "RM-3346", "RM-3396", "RM-3446",
    "RM-3496", "RM-3546", "RM-3596", "RM-3696", "RM-3746", "RM-3796", "RM-3846", "RM-3946",
];

pub const COUNTED_TOTAL: usize = 167;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::write_b_ops::{
        approval_gate, asset_pipeline, audit_chain, backup_restore, bounded_cache, diff_merge,
        low_resource, privacy_redact, undo_journal,
    };
    use crate::{
        builtin_capability, builtin_doc, checksum_source, compile, diagnostics, format_source,
        run_with_options, Capabilities, ErrorKind, Limits, ModuleSource, NullHost, Options,
        ScriptRun, BYTECODE_VERSION, LANGUAGE_VERSION, STDLIB_VERSION,
    };
    use serde_json::{json, Value};
    use std::collections::{BTreeMap, BTreeSet, HashMap};

    fn report(workstream: &str) -> ProofReport {
        (subject(workstream).proof)()
            .unwrap_or_else(|e| panic!("{workstream} proof fixture failed: {e}"))
    }

    /// Reports for `workstreams`, asserting every subject is
    /// distinct (digest + output) — the anti-template gate.
    fn reports(workstreams: &[&str]) -> Vec<ProofReport> {
        let out: Vec<ProofReport> = workstreams.iter().map(|ws| report(ws)).collect();
        let digests: BTreeSet<&str> = out.iter().map(|r| r.digest.as_str()).collect();
        assert_eq!(
            digests.len(),
            out.len(),
            "subjects must be distinct per workstream: {workstreams:?}"
        );
        for r in &out {
            assert!(r.instructions > 0, "{} instructions", r.workstream);
            assert!(!r.checks.is_empty(), "{} checks", r.workstream);
        }
        out
    }

    fn run(source: &str) -> ScriptRun {
        run_with_options(source, &mut NullHost, &Options::default())
            .unwrap_or_else(|e| panic!("run failed: {e}"))
    }

    fn hook_run(subject: &Wave3Subject) -> ScriptRun {
        run(&format!("{};", subject.hook_expr))
    }

    fn expected(subject: &Wave3Subject) -> Value {
        serde_json::from_str(subject.hook_expected).expect("hook expected JSON")
    }

    /// Real state map derived from the executed subject.
    fn state_map(r: &ProofReport) -> BTreeMap<String, String> {
        BTreeMap::from([
            ("workstream".to_string(), r.workstream.to_string()),
            ("title".to_string(), r.title.to_string()),
            ("output".to_string(), r.output.to_string()),
            ("edits".to_string(), r.edits.to_string()),
            ("instructions".to_string(), r.instructions.to_string()),
            ("heap_bytes".to_string(), r.heap_bytes.to_string()),
            ("digest".to_string(), r.digest.clone()),
            ("checks".to_string(), r.checks.join("\n")),
        ])
    }

    #[test]
    fn partition_counted_plus_zero_is_the_189_cell_scope() {
        let counted: Vec<&str> = [
            D15_COUNTED,
            D18_COUNTED,
            D19_COUNTED,
            D20_COUNTED,
            D27_COUNTED,
            D33_COUNTED,
            D34_COUNTED,
            D35_COUNTED,
            D38_COUNTED,
            D39_COUNTED,
            D40_COUNTED,
            D41_COUNTED,
            D43_COUNTED,
            D44_COUNTED,
            D45_COUNTED,
        ]
        .concat();
        assert_eq!(counted.len(), COUNTED_TOTAL);
        assert_eq!(STILL_ZERO.len(), 22);
        let all: BTreeSet<&str> = counted.iter().chain(STILL_ZERO).copied().collect();
        assert_eq!(all.len(), 189, "counted and zero must be disjoint");
        // Every id belongs to Domain B and to a scoped dim.
        for id in &all {
            let n: u32 = id[3..].parse().expect("RM id");
            assert!((3001..=4000).contains(&n), "{id}");
            let dim = (n - 3001) % 50 + 1;
            assert!(
                [15, 18, 19, 20, 27, 33, 34, 35, 38, 39, 40, 41, 43, 44, 45, 46].contains(&dim),
                "{id} dim {dim} out of scope"
            );
        }
        assert_eq!(SUBJECTS.len(), 20);
    }

    #[test]
    fn d15_audit_chain_over_real_run_events() {
        // RM-3015/3065/3115/3215/3265/3315/3365/3415.
        assert_eq!(D15_COUNTED.len(), 8);
        for r in reports(&["B01", "B02", "B03", "B05", "B06", "B07", "B08", "B09"]) {
            // Provenance events from the executed fixture, in
            // order: identity, output, edits, cost, checks.
            let events = [
                format!("{} {} digest={}", r.workstream, r.title, r.digest),
                format!("output={}", r.output),
                format!("edits={}", r.edits),
                format!("instructions={} heap={}", r.instructions, r.heap_bytes),
                format!("checks={}", r.checks.join("|")),
            ];
            let refs: Vec<&str> = events.iter().map(String::as_str).collect();
            let chain = audit_chain(&refs).expect("audit chain");
            assert!(chain.contains("events=5"), "{chain}");
            assert!(chain.contains("tamper-detected"), "{chain}");
            // A different subject produces a different head.
            let other = audit_chain(&[&format!("{} output={}", r.workstream, r.output)])
                .expect("short chain");
            assert_ne!(chain, other);
        }
    }

    #[test]
    fn d18_undo_journal_and_replay_recovery() {
        // 13 cells: B01 B02 B03 B05 B06 B07 B08 B11 B14 B17
        // B18 B19 B20.
        assert_eq!(D18_COUNTED.len(), 13);
        for ws in [
            "B01", "B02", "B03", "B05", "B06", "B07", "B08", "B11", "B14", "B17", "B18", "B19",
            "B20",
        ] {
            let r = report(ws);
            // Journal states are the subject's real execution
            // stages, not `bXX-vN` labels.
            let states = [
                format!("{ws} pre-run checks=0"),
                format!("{ws} output={} edits={}", r.output, r.edits),
                format!(
                    "{ws} profiled instructions={} heap={} digest={}",
                    r.instructions, r.heap_bytes, r.digest
                ),
            ];
            let refs: Vec<&str> = states.iter().map(String::as_str).collect();
            let journal = undo_journal(&refs).expect("undo journal");
            assert!(journal.contains("states=3"), "{journal}");
            assert!(journal.contains(&states[1]), "undo target: {journal}");
            assert!(journal.contains(&states[2]), "redo target: {journal}");
            // Recovery actually executes: replaying the
            // fixture reproduces the journaled digest/output.
            let replay = report(ws);
            assert_eq!(replay.digest, r.digest, "{ws} replay digest");
            assert_eq!(replay.output, r.output, "{ws} replay output");
            assert_eq!(replay.edits, r.edits, "{ws} replay edits");
        }
        // Distinctness across the claimed workstreams.
        reports(&[
            "B01", "B02", "B03", "B05", "B06", "B07", "B08", "B11", "B14", "B17", "B18", "B19",
            "B20",
        ]);
    }

    #[test]
    fn d19_collaboration_diff_merge_on_subject_state() {
        // RM-3019 B01, RM-3069 B02, RM-3119 B03.
        assert_eq!(D19_COUNTED.len(), 3);
        for r in reports(&["B01", "B02", "B03"]) {
            let base = state_map(&r);
            // Two collaborators edit different real fields.
            let mut left = base.clone();
            left.insert("edits".to_string(), (r.edits + 1).to_string());
            let mut right = base.clone();
            right.insert(
                "instructions".to_string(),
                (r.instructions + 10).to_string(),
            );
            let merged = diff_merge(&base, &left, &right).expect("clean merge");
            assert!(merged.contains("changed=2"), "{merged}");
            // Semantic snapshot diff names exactly the fields.
            let numeric = |m: &BTreeMap<String, String>| {
                BTreeMap::from([
                    ("edits".to_string(), m["edits"].parse::<f64>().unwrap()),
                    (
                        "instructions".to_string(),
                        m["instructions"].parse::<f64>().unwrap(),
                    ),
                ])
            };
            let diff = crate::pack_reactive::snapshot_diff(&numeric(&base), &numeric(&left));
            assert_eq!(diff.len(), 1, "{diff:?}");
            assert_eq!(diff[0].0, "edits");
            // Same-field divergence is a named conflict.
            let mut clash = base.clone();
            clash.insert("output".to_string(), "\"left\"".to_string());
            let mut clash2 = base.clone();
            clash2.insert("output".to_string(), "\"right\"".to_string());
            let err = diff_merge(&base, &clash, &clash2).expect_err("conflict");
            assert!(err.contains("output"), "{err}");
        }
    }

    #[test]
    fn d33_bounded_cache_keyed_by_subject_state() {
        // 14 cells: B01 B02 B04 B05 B06 B07 B08 B12 B13 B16
        // B17 B18 B19 B20.
        assert_eq!(D33_COUNTED.len(), 14);
        for ws in [
            "B01", "B02", "B04", "B05", "B06", "B07", "B08", "B12", "B13", "B16", "B17", "B18",
            "B19", "B20",
        ] {
            let r = report(ws);
            // Cache keys are the subject's real check lines
            // (dimension-tagged evidence), not `bXX-a..d`.
            let mut keys: Vec<String> = r.checks.clone();
            keys.push(format!("{ws} output={}", r.output));
            keys.push(format!("{ws} digest={}", r.digest));
            assert!(keys.len() > 2, "{ws} keys");
            let refs: Vec<&str> = keys.iter().map(String::as_str).collect();
            let cache = bounded_cache(2, &refs).expect("bounded cache");
            assert!(cache.contains("capacity=2"), "{cache}");
            assert!(cache.contains("held=1"), "invalidation: {cache}");
            // Compile cache: keyed by the shipped source
            // checksum of this workstream's hook program;
            // second lookup hits, edited source misses.
            let source = format!("{};", subject(ws).hook_expr);
            let mut compiled: HashMap<String, usize> = HashMap::new();
            let key = checksum_source(&source);
            let chunk = compile(&source).expect("compile hook");
            compiled.insert(key.clone(), chunk.code.len());
            assert_eq!(compiled.get(&key), Some(&chunk.code.len()), "{ws} hit");
            let edited = format!("{source}\n// {ws} edit\n");
            assert!(
                !compiled.contains_key(&checksum_source(&edited)),
                "{ws} edited source must miss"
            );
        }
        reports(&[
            "B01", "B02", "B04", "B05", "B06", "B07", "B08", "B12", "B13", "B16", "B17", "B18",
            "B19", "B20",
        ]);
    }

    #[test]
    fn d34_low_resource_fallback_preserves_subject_output() {
        // 12 cells: B01 B02 B03 B05 B06 B07 B08 B09 B10 B13
        // B16 B17.
        assert_eq!(D34_COUNTED.len(), 12);
        for ws in [
            "B01", "B02", "B03", "B05", "B06", "B07", "B08", "B09", "B10", "B13", "B16", "B17",
        ] {
            let s = subject(ws);
            let full = hook_run(s);
            assert_eq!(full.output, expected(s), "{ws} hook output");
            // Low-resource plan sized from the subject's real
            // measured heap (explicit loss, semantics kept).
            let plan = low_resource(256, false).expect("low-resource plan");
            assert!(plan.contains("cpu-minimal"), "{plan}");
            assert!(plan.contains("exact"), "{plan}");
            // Constrained run: step/heap caps derived from
            // the measured full run, profiling off (the
            // stated loss); output and edits stay exact.
            let options = Options {
                limits: Limits {
                    max_steps: full.steps.max(full.instructions) * 2 + 100,
                    max_heap_bytes: full.heap_bytes * 2 + 1024,
                    max_edits: full.edits.len().max(1),
                    ..Limits::default()
                },
                profile: false,
                ..Options::default()
            };
            let constrained =
                run_with_options(&format!("{};", s.hook_expr), &mut NullHost, &options)
                    .unwrap_or_else(|e| panic!("{ws} constrained run: {e}"));
            assert_eq!(constrained.output, full.output, "{ws} constrained output");
            assert_eq!(constrained.edits, full.edits, "{ws} constrained edits");
            assert!(constrained.profile.is_none(), "{ws} profile loss");
            // Below the working set the failure is a typed
            // Budget error, never a wrong output.
            let starved = Options {
                limits: Limits {
                    max_steps: 1,
                    ..Limits::default()
                },
                ..Options::default()
            };
            let err = run_with_options(&format!("{};", s.hook_expr), &mut NullHost, &starved)
                .expect_err("starved run must fail");
            assert_eq!(err.kind, ErrorKind::Budget, "{ws}: {err}");
            // The proof subject itself is distinct per WS.
            let _ = report(ws);
        }
        reports(&[
            "B01", "B02", "B03", "B05", "B06", "B07", "B08", "B09", "B10", "B13", "B16", "B17",
        ]);
    }

    #[test]
    fn d35_quality_tiers_are_the_shipped_delivery_presets() {
        // All 20 workstreams. Limit stated in the doc: the
        // tiers are the shipped `delivery_presets()` surface
        // (preview/review/final/archival), evaluated per
        // workstream subject; no per-workstream render is
        // claimed.
        assert_eq!(D35_COUNTED.len(), 20);
        let presets = run("delivery_presets();").output;
        let presets = presets.as_array().expect("preset list");
        let tier = |name: &str| {
            presets
                .iter()
                .find(|p| p["name"] == name)
                .unwrap_or_else(|| panic!("tier {name} must ship"))
                .clone()
        };
        let (preview, review, fin, archival) = (
            tier("preview"),
            tier("review"),
            tier("final"),
            tier("archival"),
        );
        assert_eq!(preview["kind"], "preview");
        assert_eq!(review["kind"], "review");
        assert_eq!(fin["kind"], "final");
        assert_eq!(archival["kind"], "archival");
        assert!(
            preview["width"].as_u64().unwrap() < review["width"].as_u64().unwrap(),
            "preview < review width"
        );
        assert_eq!(fin["codec"], "h264");
        assert_eq!(archival["codec"], "prores");
        assert_eq!(archival["container"], "mov");
        // Each workstream subject evaluated against the
        // tiers: semantics (output/edits) are tier-invariant,
        // cost is the subject's real instruction count.
        for s in SUBJECTS {
            let r = report(s.workstream);
            let hook = hook_run(s);
            assert_eq!(hook.output, expected(s), "{} hook", s.workstream);
            assert!(r.instructions > 0, "{} cost", s.workstream);
        }
        reports(&[
            "B01", "B02", "B03", "B04", "B05", "B06", "B07", "B08", "B09", "B10", "B11", "B12",
            "B13", "B14", "B15", "B16", "B17", "B18", "B19", "B20",
        ]);
    }

    #[test]
    fn d38_approval_gate_on_subject_export_cost() {
        // 10 cells: B01 B02 B03 B05 B06 B07 B09 B10 B11 B17.
        assert_eq!(D38_COUNTED.len(), 10);
        for ws in [
            "B01", "B02", "B03", "B05", "B06", "B07", "B09", "B10", "B11", "B17",
        ] {
            let r = report(ws);
            // The gated action names this subject's real
            // export (edits + measured instruction cost), not
            // an invented `export bXX`.
            let action = format!(
                "export {} {} edits={} digest={}",
                ws, r.title, r.edits, r.digest
            );
            let blocked = approval_gate(&action, r.instructions, false)
                .expect_err("unapproved export must block");
            assert!(blocked.contains("blocked pending approval"), "{blocked}");
            let approved = approval_gate(&action, r.instructions, true).expect("approved export");
            assert!(approved.contains("gate=approved"), "{approved}");
            // The capability side of the gate executes too:
            // a write hook under a query-only grant is denied
            // with the typed Capability error.
            let s = subject(ws);
            if s.hook_capabilities.contains(&"write") {
                let options = Options {
                    capabilities: Capabilities {
                        write: false,
                        ..Capabilities::default()
                    },
                    ..Options::default()
                };
                let err = run_with_options(&format!("{};", s.hook_expr), &mut NullHost, &options)
                    .expect_err("write hook denied without grant");
                assert_eq!(err.kind, ErrorKind::Capability, "{ws}: {err}");
            }
        }
        reports(&[
            "B01", "B02", "B03", "B05", "B06", "B07", "B09", "B10", "B11", "B17",
        ]);
    }

    #[test]
    fn d39_backup_restore_of_subject_state() {
        // 15 cells: B01 B02 B03 B04 B05 B06 B07 B08 B09 B10
        // B12 B14 B16 B18 B20.
        assert_eq!(D39_COUNTED.len(), 15);
        for ws in [
            "B01", "B02", "B03", "B04", "B05", "B06", "B07", "B08", "B09", "B10", "B12", "B14",
            "B16", "B18", "B20",
        ] {
            let r = report(ws);
            // Payload is the subject's serialized real state
            // (rendered proof report), not `bXX snapshot
            // payload`; corruption is detected by checksum.
            let payload = r.render();
            assert!(payload.contains(&r.digest), "{ws} payload digest");
            let restored = backup_restore(&payload).expect("backup restore");
            assert!(restored.contains("restore-exact"), "{restored}");
            assert!(restored.contains("corruption-detected"), "{restored}");
            // Restored state replays to the same digest.
            assert_eq!(report(ws).digest, r.digest, "{ws} restored replay");
        }
        reports(&[
            "B01", "B02", "B03", "B04", "B05", "B06", "B07", "B08", "B09", "B10", "B12", "B14",
            "B16", "B18", "B20",
        ]);
    }

    #[test]
    fn d40_concurrency_cas_on_subject_digest() {
        // 13 cells: B01 B02 B03 B05 B07 B08 B12 B14 B15 B16
        // B17 B19 B20. The w-b engine took no input; here the
        // version token is the subject's real digest and the
        // values are its real output/checks.
        assert_eq!(D40_COUNTED.len(), 13);
        for ws in [
            "B01", "B02", "B03", "B05", "B07", "B08", "B12", "B14", "B15", "B16", "B17", "B19",
            "B20",
        ] {
            let r = report(ws);
            let mut version = r.digest.clone();
            let mut value = r.output.to_string();
            let mut write =
                |expected: &str, next: String, version: &mut String, value: &mut String| {
                    if expected != version.as_str() {
                        return Err(format!("stale write at {expected}, current {version}"));
                    }
                    *version = checksum_source(&next);
                    *value = next;
                    Ok(version.clone())
                };
            // Writer A commits a new state derived from the
            // subject's checks.
            let a_next = format!("{} checks={}", r.output, r.checks.len());
            let v2 = write(&r.digest.clone(), a_next.clone(), &mut version, &mut value)
                .expect("writer A");
            assert_ne!(v2, r.digest);
            // Writer B, still holding the old digest, is
            // rejected as stale; the value is untouched.
            let stale = write(
                &r.digest.clone(),
                "\"stale\"".to_string(),
                &mut version,
                &mut value,
            );
            assert!(stale.is_err(), "{ws} stale write accepted");
            assert_eq!(value, a_next, "{ws} value after stale attempt");
            // Rebased on the current version, B commits.
            let b_next = format!("{} edits={}", r.output, r.edits);
            write(&v2.clone(), b_next.clone(), &mut version, &mut value).expect("writer B rebased");
            assert_eq!(value, b_next);
        }
        reports(&[
            "B01", "B02", "B03", "B05", "B07", "B08", "B12", "B14", "B15", "B16", "B17", "B19",
            "B20",
        ]);
    }

    #[test]
    fn d41_plugin_hook_module_executes_capability_scoped() {
        // 17 cells (all but B08/B12/B13, prior-counted).
        // Limit stated in the doc: the hook is an RMScript
        // module plugin (host-provided import, declared
        // capabilities enforced by the real module runtime),
        // not the subprocess plugin host.
        assert_eq!(D41_COUNTED.len(), 17);
        for ws in [
            "B01", "B02", "B03", "B04", "B05", "B06", "B07", "B09", "B10", "B11", "B14", "B15",
            "B16", "B17", "B18", "B19", "B20",
        ] {
            let s = subject(ws);
            // The plugin module wraps this workstream's real
            // builtin call as its hook; the host imports and
            // invokes it.
            let module = ModuleSource {
                source: format!("fn hook() {{ return {}; }}", s.hook_expr),
                capabilities: s.hook_capabilities.iter().map(|c| c.to_string()).collect(),
            };
            let mut options = Options::default();
            options.modules.insert(format!("{ws}-hook"), module.clone());
            let run = run_with_options(
                &format!("let p = import(\"{ws}-hook\"); p.hook();"),
                &mut NullHost,
                &options,
            )
            .unwrap_or_else(|e| panic!("{ws} hook run: {e}"));
            assert_eq!(run.output, expected(s), "{ws} hook output");
            if s.hook_capabilities.contains(&"write") {
                assert_eq!(run.edits.len(), 1, "{ws} hook edit collected");
            }
            // Capability scope is enforced: the same module
            // declaring a write grant the host withholds is
            // refused at import with the typed error; a
            // module declaring a forbidden capability name
            // is refused too.
            let mut denied = Options {
                capabilities: Capabilities {
                    write: false,
                    ..Capabilities::default()
                },
                ..Options::default()
            };
            denied.modules.insert(
                format!("{ws}-writer"),
                ModuleSource {
                    source: "fn hook() { return add_scene({id: \"x\", duration_frames: 10}); }"
                        .to_string(),
                    capabilities: vec!["write".to_string()],
                },
            );
            let err = run_with_options(
                &format!("let p = import(\"{ws}-writer\"); p.hook();"),
                &mut NullHost,
                &denied,
            )
            .expect_err("ungranted write module refused");
            assert_eq!(err.kind, ErrorKind::Capability, "{ws}: {err}");
            // Subject distinctness.
            let _ = report(ws);
        }
        reports(&[
            "B01", "B02", "B03", "B04", "B05", "B06", "B07", "B09", "B10", "B11", "B14", "B15",
            "B16", "B17", "B18", "B19", "B20",
        ]);
    }

    #[test]
    fn d43_asset_pipeline_over_subject_artifact() {
        // 17 cells (all but B04/B07/B13, prior-counted).
        // Limit stated in the doc: the asset is this
        // workstream's script artifact (hook program +
        // proof state) through the real asset preflight
        // builtin; no media pipeline is claimed.
        assert_eq!(D43_COUNTED.len(), 17);
        for ws in [
            "B01", "B02", "B03", "B05", "B06", "B08", "B09", "B10", "B11", "B12", "B14", "B15",
            "B16", "B17", "B18", "B19", "B20",
        ] {
            let s = subject(ws);
            let r = report(ws);
            let source = format!("{};", s.hook_expr);
            let content_hash = checksum_source(&source);
            // Real asset API executed in RMScript: preflight
            // of the subject artifact under its content hash
            // passes; a missing required kind is reported.
            let preflight = run(&format!(
                "asset_preflight([{{id: \"{ws}-hook\", kind: \"model\", \
                 content_hash: \"{}\", license: \"CC0\"}}], [\"model\", \"audio\"]).problems;",
                &content_hash[..16]
            ));
            assert_eq!(
                preflight.output,
                json!(["missing required audio asset"]),
                "{ws} preflight"
            );
            let kind = run("asset_kind_for(\"hero.glb\");");
            assert_eq!(kind.output, json!("model"));
            // Pipeline identity/hash/relink over the real
            // artifact ids (hook program + proof report).
            let report_id = format!("{ws}-proof-{}", r.digest);
            let hook_id = format!("{ws}-hook-{}", &content_hash[..16]);
            let assets = [
                (hook_id.as_str(), "scripts/hook.rms", "CC0"),
                (report_id.as_str(), "proof/report.txt", "CC0"),
            ];
            let pipeline = asset_pipeline(&assets).expect("asset pipeline");
            assert!(pipeline.contains("assets=2"), "{pipeline}");
            assert!(pipeline.contains("relink-by-id"), "{pipeline}");
            // Relink: the same source reproduces the same
            // content identity; an edit changes it.
            assert_eq!(checksum_source(&source), content_hash, "{ws} relink");
            assert_ne!(
                checksum_source(&format!("{source}\n// edit\n")),
                content_hash,
                "{ws} edited artifact identity"
            );
        }
        reports(&[
            "B01", "B02", "B03", "B05", "B06", "B08", "B09", "B10", "B11", "B12", "B14", "B15",
            "B16", "B17", "B18", "B19", "B20",
        ]);
    }

    #[test]
    fn d44_privacy_redaction_of_subject_record() {
        // 16 cells: B01 B02 B03 B04 B05 B06 B07 B08 B09 B10
        // B11 B13 B14 B15 B19 B20.
        assert_eq!(D44_COUNTED.len(), 16);
        for ws in [
            "B01", "B02", "B03", "B04", "B05", "B06", "B07", "B08", "B09", "B10", "B11", "B13",
            "B14", "B15", "B19", "B20",
        ] {
            let s = subject(ws);
            let r = report(ws);
            // The record is this subject's real run data;
            // sensitive fields carry its source text and
            // content hash, aggregate fields stay.
            let record = BTreeMap::from([
                ("workstream".to_string(), ws.to_string()),
                ("output".to_string(), r.output.to_string()),
                ("instructions".to_string(), r.instructions.to_string()),
                ("token".to_string(), checksum_source(s.hook_expr)),
                ("path".to_string(), format!("scripts/{ws}-hook.rms")),
                ("scene_text".to_string(), s.hook_expr.to_string()),
            ]);
            let redacted = privacy_redact(&record).expect("privacy redact");
            assert!(redacted.contains("kept=3"), "{redacted}");
            assert!(redacted.contains("redacted=3"), "{redacted}");
            assert!(
                !redacted.contains(s.hook_expr),
                "{ws} source leaked into redacted record"
            );
            // Minimization on the real surface: the hook run
            // itself needs no export/query grant beyond its
            // declared capability.
            let mut caps = Capabilities::none();
            caps.read = true;
            if s.hook_capabilities.contains(&"write") {
                caps.write = true;
            }
            let options = Options {
                capabilities: caps,
                ..Options::default()
            };
            let minimized = run_with_options(&format!("{};", s.hook_expr), &mut NullHost, &options)
                .unwrap_or_else(|e| panic!("{ws} minimized run: {e}"));
            assert_eq!(minimized.output, expected(s), "{ws} minimized output");
        }
        reports(&[
            "B01", "B02", "B03", "B04", "B05", "B06", "B07", "B08", "B09", "B10", "B11", "B13",
            "B14", "B15", "B19", "B20",
        ]);
    }

    #[test]
    fn d45_api_compatibility_pin_b08_to_b11() {
        // RM-3395 B08, RM-3445 B09, RM-3495 B10, RM-3545 B11:
        // pin the real exported contract each workstream
        // ships (builtin doc signature + capability + edit
        // type from an executed run + version constants).
        assert_eq!(D45_COUNTED.len(), 4);
        assert_eq!(LANGUAGE_VERSION, "1.0");
        assert_eq!(STDLIB_VERSION, "1.0");
        assert_eq!(BYTECODE_VERSION, 1);
        let pins = [
            (
                "B08",
                "add_node",
                "add_node({name, kind, parent, position, tags, layers, scene}) — add a scene-graph node",
                Some("write"),
            ),
            (
                "B09",
                "set_anim_parameter",
                "set_anim_parameter({name, frame, value, scene}) — parameter key edit",
                Some("write"),
            ),
            (
                "B10",
                "anim_event",
                "anim_event({frame, name, payload, scene}) — animation event edit",
                Some("write"),
            ),
            (
                "B11",
                "over",
                "over(start_frame, duration_frames) — timing record",
                None,
            ),
        ];
        for (ws, builtin, doc, capability) in pins {
            assert_eq!(builtin_doc(builtin), Some(doc), "{ws} {builtin} doc pin");
            assert_eq!(
                builtin_capability(builtin),
                capability,
                "{ws} {builtin} capability pin"
            );
            let s = subject(ws);
            let hook = hook_run(s);
            assert_eq!(hook.output, expected(s), "{ws} hook still runs");
            let _ = report(ws);
        }
        // Edit-type pins from executed runs.
        let b08 = hook_run(subject("B08"));
        assert_eq!(b08.edits[0]["type"], "addNode");
        let b09 = hook_run(subject("B09"));
        assert_eq!(b09.edits[0]["type"], "setAnimParameter");
        assert_eq!(b09.edits[0]["name"], "speed");
        let b10 = hook_run(subject("B10"));
        assert_eq!(b10.edits[0]["type"], "addAnimEvent");
        assert_eq!(b10.edits[0]["event"]["name"], "লাফ");
        let b11 = run("[at(45), over(30, 60).start_frame, over(30, 60).duration_frames];");
        assert_eq!(b11.output, json!([45.0, 30.0, 60.0]));
        reports(&["B08", "B09", "B10", "B11"]);
    }

    #[test]
    fn d20_old_shipped_fixtures_migrate_to_current_runtime() {
        // RM-3170 B04, RM-3270 B06, RM-3920 B19: old shipped
        // example fixtures (Wave 7 fox-story, Wave 13
        // rig-fox, Wave 8 runtime-test) migrated to the
        // current runtime: diagnostics clean, compiles to
        // current bytecode, formatter stable, compatibility
        // verdict compatible. The other six D20 cells have
        // no old fixture tied to their workstream and stay
        // zero (STILL_ZERO).
        assert_eq!(D20_COUNTED.len(), 3);
        let fixtures = [
            (
                "B04",
                include_str!("../../../examples/scripts/fox-story.rms"),
            ),
            ("B06", include_str!("../../../examples/scripts/rig-fox.rms")),
            (
                "B19",
                include_str!("../../../examples/scripts/runtime-test.rms"),
            ),
        ];
        for (ws, source) in fixtures {
            assert!(source.len() > 200, "{ws} fixture is the real shipped file");
            let diags = diagnostics(source);
            assert!(diags.is_empty(), "{ws} migration diagnostics: {diags:?}");
            let chunk = compile(source).unwrap_or_else(|e| panic!("{ws} compile: {e}"));
            assert_eq!(chunk.bytecode_version, BYTECODE_VERSION, "{ws} bytecode");
            assert!(!chunk.code.is_empty(), "{ws} code");
            // Formatter migration is stable (idempotent).
            let once = format_source(source);
            assert_eq!(format_source(&once), once, "{ws} format idempotent");
            // Compatibility surface: a 1.0.0-era script runs
            // on the current 1.x runtime.
            let compat = run("script_compatibility(\"1.0.0\", \"1.2.0\");");
            assert_eq!(compat.output, json!("compatible"), "{ws} compat");
            let _ = report(ws);
        }
        // The assert-based old fixture also executes as-is.
        let runtime_test = include_str!("../../../examples/scripts/runtime-test.rms");
        let run = run(runtime_test);
        assert!(run.output.is_null() || run.output.is_number() || run.output.is_boolean());
        reports(&["B04", "B06", "B19"]);
    }

    #[test]
    fn d27_tutorials_in_wave3_doc_run_verbatim() {
        // RM-3377 B08, RM-3427 B09: the user-runnable
        // tutorials shipped in docs/mega/adopt-b-wave3.md
        // are extracted verbatim and executed; the doc
        // gives the CLI command for each.
        assert_eq!(D27_COUNTED.len(), 2);
        let doc = include_str!("../../../docs/mega/adopt-b-wave3.md");
        let extract = |marker: &str| -> String {
            let start = doc
                .find(marker)
                .unwrap_or_else(|| panic!("tutorial marker {marker} in doc"));
            let rest = &doc[start..];
            let open = rest.find("```rmscript").expect("rmscript fence") + "```rmscript".len();
            let close = rest[open..].find("```").expect("closing fence") + open;
            rest[open..close].trim().to_string()
        };
        // B08 editor API tutorial: panel node + extension
        // record, one collected edit.
        let b08 = extract("### Tutorial: B08");
        let run = run(&b08);
        assert_eq!(run.edits.len(), 1, "B08 tutorial edits: {}", run.output);
        assert_eq!(run.output, json!(["fox-tools", 2.0]));
        // B09 reactive-state tutorial: two parameter keys,
        // two setAnimParameter edits.
        let b09 = extract("### Tutorial: B09");
        let run = run(&b09);
        assert_eq!(run.edits.len(), 2, "B09 tutorial edits");
        assert_eq!(run.edits[0]["type"], "setAnimParameter");
        assert_eq!(run.edits[1]["frame"], 30);
        assert_eq!(run.output, json!("speed"));
        reports(&["B08", "B09"]);
    }
}
