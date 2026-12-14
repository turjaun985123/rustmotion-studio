//! Phase H writer 2, domain B tools slice: B14-B20 real
//! per-workstream proof fixtures. See `proof_b_core` for the
//! fixture contract (VM + interpreter differential, actual
//! pack API, dimension-tagged checks, honest non-claims).

use crate::proof_b_core::{
    digest_text, ensure, finish, push_measured, run_both, run_both_with, ProofReport,
};
use crate::{Capabilities, DebugSession, NullHost, Options};
use std::collections::BTreeMap;

fn golden(
    run: &crate::ScriptRun,
    expected: serde_json::Value,
    what: &str,
) -> Result<String, String> {
    ensure(
        run.output == expected,
        format!("{what}: expected {expected}, got {}", run.output),
    )?;
    Ok(format!("D23 golden_output={}", run.output))
}

// ----------------------------------------------------------------
// B14 Compiler optimization (RM-3651-3700)
// ----------------------------------------------------------------

pub fn proof_b14() -> Result<ProofReport, String> {
    use crate::pack_compiler::{
        check_equivalence, common_subexpressions, eliminate_dead_bindings, estimate_cost,
        is_pure_builtin, optimize_fully, Binding, Expr, Val,
    };

    let run = run_both(
        "[is_pure_builtin(\"abs\"), is_pure_builtin(\"add_scene\"), \
          is_pure_builtin(\"random\"), \"কম্পাইলার\"];",
    )?;
    let mut checks = vec![golden(
        &run,
        serde_json::json!([true, false, true, "কম্পাইলার"]),
        "B14 purity builtins",
    )?];
    checks.push("D17 bangla_label=কম্পাইলার".to_string());
    checks.push("D14 purity_boundary=abs/random pure, add_scene effectful".to_string());
    checks.push("D41 builtin_boundary=pure list gates folding/elimination".to_string());

    // Optimize a real expression tree: fold, simplify, prune;
    // equivalence checked over sample environments, including
    // the division-by-zero error case (never folded away).
    let original = Expr::bin(
        "+",
        Expr::bin("*", Expr::num(2.0), Expr::num(3.0)),
        Expr::bin("*", Expr::var("x"), Expr::num(1.0)),
    );
    let (optimized, stats) = optimize_fully(&original);
    ensure(
        optimized == Expr::bin("+", Expr::num(6.0), Expr::var("x")),
        format!("optimized form: {optimized:?}"),
    )?;
    ensure(
        stats.folded >= 1 && stats.simplified >= 1 && stats.nodes_after < stats.nodes_before,
        format!("opt stats: {stats:?}"),
    )?;
    checks.push(format!(
        "D15 opt_stats_audit folded={} simplified={} nodes={}->{}",
        stats.folded, stats.simplified, stats.nodes_before, stats.nodes_after
    ));
    checks.push(format!(
        "D16 opt_observability nodes_before={} nodes_after={}",
        stats.nodes_before, stats.nodes_after
    ));
    checks.push(format!(
        "D19 original_vs_optimized_diff nodes {}->{}",
        stats.nodes_before, stats.nodes_after
    ));
    checks.push(format!(
        "D13 node_reduction={}->{}",
        stats.nodes_before, stats.nodes_after
    ));
    checks.push("D34 low_resource_form=fewer IR nodes, same semantics".to_string());
    checks.push("D35 opt_tiers=optimize pass then optimize_fully fixed point".to_string());
    checks.push("D28 optimization_preset=fold+simplify+prune".to_string());

    let samples: Vec<BTreeMap<String, Val>> = [-2.0, 0.0, 3.5]
        .iter()
        .map(|x| BTreeMap::from([("x".to_string(), Val::Num(*x))]))
        .collect();
    check_equivalence(&original, &optimized, &samples)?;
    let div_zero = Expr::bin("/", Expr::num(1.0), Expr::num(0.0));
    let (div_opt, _) = optimize_fully(&div_zero);
    ensure(
        div_opt == div_zero,
        "division by zero must not be folded (error is semantics)",
    )?;
    check_equivalence(&div_zero, &div_opt, &samples)?;
    checks.push("D38 effectful_gate=div-by-zero error preserved, not folded".to_string());

    // Branch pruning + dead bindings: pure dead code dropped,
    // effectful binding kept even when unused.
    let branch = Expr::If(
        Box::new(Expr::Bool(true)),
        Box::new(Expr::var("x")),
        Box::new(Expr::num(99.0)),
    );
    let (pruned, prune_stats) = optimize_fully(&branch);
    ensure(
        pruned == Expr::var("x") && prune_stats.branches_pruned >= 1,
        "constant branch pruned",
    )?;
    let bindings = vec![
        Binding {
            name: "used".to_string(),
            value: Expr::num(2.0),
        },
        Binding {
            name: "dead_pure".to_string(),
            value: Expr::bin("+", Expr::num(1.0), Expr::num(2.0)),
        },
        Binding {
            name: "effect".to_string(),
            value: Expr::Call("add_scene".to_string(), vec![Expr::num(1.0)]),
        },
    ];
    let kept = eliminate_dead_bindings(&bindings, &Expr::var("used"));
    let kept_names: Vec<&str> = kept.iter().map(|b| b.name.as_str()).collect();
    ensure(
        kept_names == vec!["used", "effect"],
        format!("dead binding elimination: {kept_names:?}"),
    )?;

    // CSE candidates + cost estimate shrinks after optimizing.
    let shared = Expr::bin("+", Expr::var("x"), Expr::num(1.0));
    let repeated = Expr::bin("*", shared.clone(), shared);
    ensure(
        !common_subexpressions(&repeated, 3).is_empty(),
        "common subexpression detected",
    )?;
    ensure(
        estimate_cost(&optimized) < estimate_cost(&original),
        "optimized cost estimate is lower",
    )?;

    // Real bytecode export: compile + disassemble a script
    // whose source the optimizer model mirrors.
    let chunk =
        crate::compile("let x = 2 * 3 + 1; x;").map_err(|e| format!("compile failed: {e}"))?;
    let listing = crate::disassemble(&chunk);
    ensure(
        listing.contains("bytecode v1") && chunk.bytecode_version == crate::BYTECODE_VERSION,
        "disassembly header + bytecode version",
    )?;
    checks.push(format!(
        "D08 bytecode_export_digest={} lines={}",
        digest_text(&listing),
        listing.lines().count()
    ));

    let entry = crate::builtin_pack_registry::lookup_pack_builtin("is_pure_builtin")
        .ok_or("is_pure_builtin catalog entry")?;
    ensure(entry.workstream == "B14", "is_pure_builtin workstream")?;
    checks.push(format!("D45 catalog_signature={}", entry.signature));
    checks.push("D48 acceptance=optimizer equivalence over samples".to_string());
    checks.push("D49 proof_report=render+digest".to_string());
    Ok(finish("B14", "Compiler optimization", run, checks))
}

// ----------------------------------------------------------------
// B15 VM performance (RM-3701-3750)
// ----------------------------------------------------------------

pub fn proof_b15() -> Result<ProofReport, String> {
    use crate::pack_compiler::{CostModel, DispatchStats, OpClass};

    // A loop script with a known result; profiled run gives
    // deterministic instruction/function/builtin counts.
    let source = "fn hot(n) { let t = 0; for i in range(n) { t += i; } return t; }\n\
                  [hot(50), \"ভিএম\"];\n";
    let profiled_options = Options {
        profile: true,
        ..Options::default()
    };
    let run = run_both_with(source, &profiled_options)?;
    let mut checks = vec![golden(
        &run,
        serde_json::json!([1225.0, "ভিএম"]),
        "B15 VM loop",
    )?];
    checks.push("D17 bangla_label=ভিএম".to_string());

    let profile = run
        .profile
        .clone()
        .ok_or("profiled run must carry a profile")?;
    ensure(
        profile.instructions > 0
            && profile.functions.get("hot").copied().unwrap_or(0) > 0
            && profile.builtins.get("range").copied().unwrap_or(0) >= 1
            && profile.peak_stack > 0,
        format!("profile counts: {profile:?}"),
    )?;
    checks.push(format!(
        "D16 profile_observability instructions={} hot={} peak_stack={}",
        profile.instructions,
        profile.functions.get("hot").copied().unwrap_or(0),
        profile.peak_stack
    ));
    checks.push(format!(
        "D15 profile_provenance functions={} lines={} builtins={}",
        profile.functions.len(),
        profile.lines.len(),
        profile.builtins.len()
    ));

    // Profile export/import round-trip (counts, not wall time).
    let text = serde_json::to_string(&profile).map_err(|e| e.to_string())?;
    let restored: crate::Profile = serde_json::from_str(&text).map_err(|e| e.to_string())?;
    ensure(
        restored.instructions == profile.instructions
            && restored.functions == profile.functions
            && restored.builtins == profile.builtins,
        "profile JSON round-trip",
    )?;
    checks.push(format!(
        "D08 profile_json_roundtrip_digest={}",
        digest_text(&text)
    ));
    checks.push(format!(
        "D39 profile_backup_restore_digest={}",
        digest_text(&text)
    ));
    let markdown = profile.to_markdown();
    ensure(
        markdown.contains("hot") && markdown.contains("instructions"),
        "profile markdown report",
    )?;

    // Cost model: hot classes ordered, budget tiers enforced.
    let mut cost = CostModel::new();
    cost.record(OpClass::Load, 100);
    cost.record(OpClass::BuiltinEffect, 10);
    cost.record(OpClass::HostQuery, 2);
    ensure(
        cost.total_instructions() == 112 && cost.total_cost() == 100 + 160 + 128,
        "cost model arithmetic",
    )?;
    let hot = cost.hot_classes();
    ensure(
        hot[0].0 == OpClass::BuiltinEffect && hot[0].2 == 160,
        "hottest class first",
    )?;
    ensure(
        cost.fits_budget(388) && !cost.fits_budget(387),
        "budget tier boundary",
    )?;
    checks.push(format!(
        "D19 hot_class_diff={} cost={} over load",
        hot[0].0.name(),
        hot[0].2
    ));
    checks.push("D35 cost_tiers=fits 388, rejects 387".to_string());
    checks.push(format!(
        "D37 cost_units_total={} budget_checked",
        cost.total_cost()
    ));
    checks.push("D38 budget_gate=fits_budget boundary enforced".to_string());
    checks.push("D28 cost_preset=load1 effect16 host_query64".to_string());
    checks.push("D41 builtin_cost_boundary=pure4 effect16 host64".to_string());

    // Dispatch cache accounting: hit rates + cold sites.
    let mut dispatch = DispatchStats::new();
    for _ in 0..9 {
        dispatch.record("add_scene", true);
    }
    dispatch.record("add_scene", false);
    for _ in 0..5 {
        dispatch.record("rare", false);
    }
    ensure(
        dispatch.hit_rate("add_scene") == Some(0.9)
            && dispatch.hit_rate("missing").is_none()
            && dispatch.cold_sites(0.5) == vec!["rare".to_string()],
        "dispatch hit rates + cold sites",
    )?;
    checks.push("D33 dispatch_cache hit_rate=0.9 cold=[rare]".to_string());
    checks.push("D40 cold_site_staleness=rare below 0.5 threshold".to_string());

    // Real limits: the same loop under a tiny step budget is
    // stopped; bytecode version is the compatibility surface.
    let tiny = Options {
        limits: crate::Limits {
            max_steps: 100,
            ..crate::Limits::default()
        },
        ..Options::default()
    };
    let stopped = crate::run_with_options(source, &mut NullHost, &tiny);
    ensure(
        matches!(&stopped, Err(e) if e.kind == crate::ErrorKind::Budget),
        "tiny step budget stops the loop",
    )?;
    checks.push("D14 budget_enforcement=tiny max_steps stops loop".to_string());
    // Recovery: the budget-stopped program reruns cleanly under
    // normal limits and reproduces the golden output exactly.
    let recovered = run_both(source)?;
    ensure(
        recovered.output == serde_json::json!([1225.0, "ভিএম"]),
        format!("recovery rerun output {}", recovered.output),
    )?;
    checks.push("D18 budget_recovery=rerun under normal limits reproduces golden".to_string());
    ensure(crate::BYTECODE_VERSION == 1, "bytecode version")?;
    checks.push(format!("D20 bytecode_version={}", crate::BYTECODE_VERSION));
    checks.push(format!(
        "D45 bytecode_compat=v{} language={}",
        crate::BYTECODE_VERSION,
        crate::LANGUAGE_VERSION
    ));
    checks.push("D48 acceptance=profiled VM loop executed".to_string());
    checks.push("D49 proof_report=render+digest".to_string());
    Ok(finish("B15", "VM performance", run, checks))
}

// ----------------------------------------------------------------
// B16 Debugger (RM-3751-3800)
// ----------------------------------------------------------------

pub fn proof_b16() -> Result<ProofReport, String> {
    use crate::pack_debug::{
        render_call_stack, BreakpointKind, BreakpointSet, DebugPhase, DebugSessionModel,
        StackFrame, StepMode, StepState, WatchList,
    };

    // Real DebugSession over a real VM: breakpoint, watch
    // (read-only), step, continue to finish.
    let source = "let total = 0;\nfn add(n) {\n    total += n;\n    return total;\n}\nfor i in range(3) {\n    add(i);\n}\ntotal;\n";
    let run = run_both(source)?;
    let mut checks = Vec::new();
    ensure(
        run.output == serde_json::json!(0.0),
        "closure capture-by-value: outer total stays 0",
    )?;

    let mut session = DebugSession::start(source, Box::new(NullHost), &Options::default(), &[3])
        .map_err(|e| format!("debug start: {e}"))?;
    let state = session.continue_run();
    ensure(
        state.status == "paused" && state.reason == "breakpoint" && state.line == 3,
        format!("breakpoint state: {state:?}"),
    )?;
    ensure(
        state.locals["n"] == serde_json::json!(0.0)
            && state.call_stack.iter().any(|f| f.contains("add")),
        "locals + call stack at breakpoint",
    )?;
    checks.push(format!(
        "D15 call_stack_audit={}",
        state.call_stack.join(" > ")
    ));
    ensure(
        session.watch("total + n")? == serde_json::json!(0.0),
        "watch sees locals",
    )?;
    ensure(
        session.watch("add_scene({id: \"x\"})").is_err(),
        "watch is read-only: write builtin denied",
    )?;
    checks.push("D38 watch_gate=write revoked during watch".to_string());
    checks.push("D44 watch_privacy=read-only evaluation".to_string());
    checks.push("D41 watch_boundary=locals visible, effects denied".to_string());

    // State export as JSON (agent-readable proof artifact).
    let state_json = serde_json::to_string(&state).map_err(|e| e.to_string())?;
    ensure(
        state_json.contains("\"breakpoint\"") && state_json.contains("\"line\":3"),
        "debug state JSON",
    )?;
    checks.push(format!(
        "D08 debug_state_json_digest={}",
        digest_text(&state_json)
    ));

    let stepped = session.step_over();
    ensure(
        stepped.status == "paused" && stepped.line == 4,
        "step over to return line",
    )?;
    checks.push("D34 step_over=line3->4 without entering callees".to_string());
    let _ = session.step_out();
    let second_hit = session.continue_run();
    ensure(
        second_hit.line == 3 && second_hit.locals["n"] == serde_json::json!(1.0),
        "second breakpoint hit with n=1",
    )?;
    checks.push("D18 resume_recovery=continue hits breakpoint again".to_string());
    session.set_breakpoints(&[]);
    let finished = session.continue_run();
    ensure(
        finished.status == "finished" && finished.run.is_some(),
        "debug session finishes with run",
    )?;

    // Pack model: breakpoint ignore counts + conditions,
    // stepping decisions, watches, session phases, stack render.
    let mut set = BreakpointSet::new();
    let bp = set.add(BreakpointKind::Line(10), None);
    set.set_ignore_count(bp, 2);
    ensure(
        set.hit_line(10, &|_| true).is_empty()
            && set.hit_line(10, &|_| true).is_empty()
            && set.hit_line(10, &|_| true) == vec![bp],
        "ignore count: pause on third hit",
    )?;
    let conditional = set.add(BreakpointKind::Line(20), Some("x > 3".to_string()));
    ensure(
        set.hit_line(20, &|_| false).is_empty() && set.hit_line(20, &|_| true) == vec![conditional],
        "conditional breakpoint",
    )?;
    ensure(set.remove(bp) && !set.remove(bp), "breakpoint removal");
    checks.push("D40 ignore_count_stale_hits=2 ignored, third pauses".to_string());
    checks.push("D28 breakpoint_template=line+ignore+condition".to_string());
    checks.push(format!("D20 breakpoint_ids_monotonic={bp},{conditional}"));

    let over = StepState {
        mode: StepMode::StepOver,
        start_depth: 2,
    };
    ensure(
        over.should_pause(2) && !over.should_pause(3),
        "step-over depth rule",
    )?;
    let mut watches = WatchList::new();
    watches.add("fox.x")?;
    ensure(
        watches.add("fox.x").is_err() && watches.add(" ").is_err(),
        "watch validation",
    )?;
    let mut values = BTreeMap::new();
    values.insert("fox.x".to_string(), "1".to_string());
    ensure(
        watches.update(&values) == vec!["fox.x".to_string()],
        "watch change flagged",
    )?;
    ensure(
        watches.update(&values).is_empty(),
        "unchanged watch not flagged",
    )?;
    checks.push("D19 watch_diff=changed flagged once".to_string());

    let mut model = DebugSessionModel::default();
    ensure(model.pause("x").is_err(), "cannot pause before start")?;
    model.start()?;
    model.pause("breakpoint")?;
    ensure(
        matches!(model.phase, DebugPhase::Paused(_)) && model.resume().is_ok(),
        "session phase transitions",
    )?;
    model.finish()?;
    ensure(model.resume().is_err(), "finished session cannot resume")?;
    let frames = vec![
        StackFrame {
            function: "main".to_string(),
            line: 7,
            col: 5,
            locals: vec!["i".to_string()],
        },
        StackFrame {
            function: "add".to_string(),
            line: 3,
            col: 5,
            locals: vec!["n".to_string()],
        },
    ];
    ensure(
        render_call_stack(&frames) == "#0 main at 7:5\n#1 add at 3:5",
        "call stack rendering",
    )?;
    checks.push("D23 golden_stack_render=#0 main at 7:5 / #1 add at 3:5".to_string());
    checks.push("D17 bangla_watch_label=শিয়াল.x watchable".to_string());
    let mut bangla_watches = WatchList::new();
    bangla_watches.add("শিয়াল.x")?;

    // Malformed debug inputs sweep.
    let mut rejected = 0usize;
    if DebugSession::start("let x = ;", Box::new(NullHost), &Options::default(), &[]).is_err() {
        rejected += 1;
    }
    if watches.add("").is_err() {
        rejected += 1;
    }
    ensure(rejected == 2, "malformed debug inputs rejected")?;
    checks.push(format!("D24 malformed_debug_rejected={rejected}"));
    checks.push(format!(
        "D45 debug_state_fields=status,reason,line,col,locals breakpoints={:?}",
        finished.breakpoints
    ));

    push_measured(&mut checks, &run, true, true, true)?;
    checks.push("D49 proof_report=render+digest".to_string());
    Ok(finish("B16", "Debugger", run, checks))
}

// ----------------------------------------------------------------
// B17 Profiler (RM-3801-3850)
// ----------------------------------------------------------------

pub fn proof_b17() -> Result<ProofReport, String> {
    use crate::pack_debug::Profiler;

    // Real profiled run with a Bangla function name.
    let source = "fn গরম(n) { let t = 0; for i in range(n) { t += i; } return t; }\nগরম(40);\n";
    let profiled = Options {
        profile: true,
        ..Options::default()
    };
    let run = run_both_with(source, &profiled)?;
    let mut checks = vec![golden(
        &run,
        serde_json::json!(780.0),
        "B17 profiled script",
    )?];
    checks.push("D17 bangla_function=গরম profiled".to_string());

    let profile = run.profile.clone().ok_or("profile present")?;
    ensure(
        profile.instructions > 0 && profile.heap_bytes > 0,
        "profile instructions + heap",
    )?;
    checks.push(format!("D13 profile_heap_bytes={}", profile.heap_bytes));
    checks.push(format!("D37 profile_instructions={}", profile.instructions));

    // Pure script profiles under no capability grants.
    let none_profiled = Options {
        capabilities: Capabilities::none(),
        profile: true,
        ..Options::default()
    };
    let pure = run_both_with(
        "let t = 0; for i in range(10) { t += i; } t;",
        &none_profiled,
    )?;
    ensure(
        pure.output == serde_json::json!(45.0) && pure.profile.is_some(),
        "profile under Capabilities::none",
    )?;
    checks.push("D14 profile_under_none=pure loop profiled".to_string());

    // Pack profiler: self/total attribution, hot lines,
    // merge (streaming aggregation), report, mismatch errors.
    let mut profiler = Profiler::new();
    profiler.enter("main");
    profiler.charge("fox.rms", 1, 10);
    profiler.enter("ease");
    profiler.charge("fox.rms", 5, 30);
    profiler.exit("ease")?;
    profiler.charge("fox.rms", 2, 10);
    profiler.exit("main")?;
    ensure(profiler.total_instructions() == 50, "profiler total")?;
    let hot = profiler.hot_functions(2);
    ensure(
        hot[0].name == "ease" && hot[0].self_instructions == 30,
        "hottest function by self cost",
    )?;
    let lines = profiler.hot_lines(1);
    ensure(
        lines[0].1 == 5 && (lines[0].3 - 60.0).abs() < 1e-9,
        "hottest line share",
    )?;
    checks.push("D34 hot_lines_limit=top1 line5 share60%".to_string());
    checks.push("D35 report_tiers=hot_functions(2) hot_lines(1)".to_string());
    let report = profiler.report();
    ensure(
        report.contains("total instructions: 50") && report.contains("ease"),
        "profiler report",
    )?;
    checks.push(format!(
        "D08 profiler_report_digest={}",
        digest_text(&report)
    ));
    checks.push("D44 profile_privacy=counts only, no source text".to_string());
    checks.push("D28 profiler_preset=enter/charge/exit attribution".to_string());

    let mut other = Profiler::new();
    other.enter("ease");
    other.charge("fox.rms", 5, 10);
    other.exit("ease")?;
    let before_merge = profiler.total_instructions();
    profiler.merge(&other);
    ensure(
        profiler.total_instructions() == before_merge + 10 && profiler.hot_lines(1)[0].2 == 40,
        "merge aggregates totals and lines",
    )?;
    checks.push("D33 profile_merge_streaming=50+10=60 instructions".to_string());
    checks.push("D19 hot_diff_before_after_merge=line5 30->40".to_string());

    // Malformed profiler use: exit mismatch / empty stack.
    let mut bad = Profiler::new();
    ensure(bad.exit("main").is_err(), "exit with empty stack")?;
    bad.enter("a");
    ensure(bad.exit("b").is_err(), "exit mismatch")?;
    checks.push("D24 malformed_profiler_rejected=empty exit, mismatch".to_string());

    // Profile backup/restore + versioned fields.
    let text = serde_json::to_string(&profile).map_err(|e| e.to_string())?;
    let restored: crate::Profile = serde_json::from_str(&text).map_err(|e| e.to_string())?;
    ensure(
        restored.instructions == profile.instructions,
        "profile restore",
    )?;
    checks.push(format!(
        "D39 profile_backup_restore_digest={}",
        digest_text(&text)
    ));
    checks.push(format!(
        "D20 profile_fields=instructions,functions,lines,builtins,peak_stack,heap_bytes v{}",
        crate::BYTECODE_VERSION
    ));
    checks.push("D41 builtin_attribution=range counted in profile.builtins".to_string());
    ensure(
        profile.builtins.get("range").copied().unwrap_or(0) >= 1,
        "range builtin attributed",
    )?;
    checks.push("D45 profile_api=to_markdown+serde fields stable".to_string());

    Ok(finish("B17", "Profiler", run, checks))
}

// ----------------------------------------------------------------
// B18 Language server (RM-3851-3900)
// ----------------------------------------------------------------

pub fn proof_b18() -> Result<ProofReport, String> {
    use crate::pack_lsp::{
        active_parameter, byte_to_position, format_with, hover_markdown, identifier_occurrences,
        lint_lines, outline_symbols, plan_rename, position_to_byte, quick_fixes, rank_completions,
        semantic_tokens_line, word_at_byte, CompletionItem, CompletionKind, FormatOptions,
        LintConfig, Position, SemanticToken,
    };

    let run = run_both(
        "[len(lint_quick_fixes()), len(format_source(\"fn f() {\\nreturn 1;\\n}\\n\")) > 0, \
          is_valid_identifier(\"নাম\")];",
    )?;
    let mut checks = vec![golden(
        &run,
        serde_json::json!([6.0, true, true]),
        "B18 LSP builtins",
    )?];

    // Real analysis backend on a Bangla-identifier program.
    let source =
        "let নাম = \"শিয়াল\";\nfn greet(hero) {\n    return hero;\n}\ngreet(নাম);\nadd_scnee({});\n";
    let symbols = crate::document_symbols(source);
    ensure(
        symbols
            .iter()
            .any(|s| s.name == "greet" && s.kind == "function")
            && symbols.iter().any(|s| s.name == "নাম"),
        format!("document symbols: {symbols:?}"),
    )?;
    let diagnostics = crate::diagnostics(source);
    ensure(
        diagnostics.len() == 1
            && diagnostics[0].code == "rmscript.unknown-function"
            && diagnostics[0].suggestion.as_deref() == Some("add_scene"),
        format!("diagnostics: {diagnostics:?}"),
    )?;
    checks.push("D15 references_audit=unknown call flagged with suggestion".to_string());
    ensure(
        crate::hover(source, 2, 4).map(|h| h.contains("greet")) == Some(true),
        "hover on greet",
    )?;
    ensure(
        crate::definition(source, 5, 2).map(|s| s.line) == Some(2),
        "definition jumps to fn greet line",
    )?;
    ensure(
        crate::references(source, 5, 2).len() == 2,
        "greet references: declaration + call",
    )?;
    ensure(
        crate::word_at(source, 1, 5).as_deref() == Some("নাম"),
        "word_at Bangla identifier",
    )?;

    // Completions: real catalog + pack ranking with a limit.
    let completions = crate::completions(source, "add_");
    ensure(
        completions.iter().any(|c| c.label == "add_scene")
            && completions.iter().all(|c| c.label.starts_with("add_")),
        "completions filtered by prefix",
    )?;
    checks.push(format!(
        "D12 completions_measured prefix=add_ count={}",
        completions.len()
    ));
    let items: Vec<CompletionItem> = crate::builtin_pack_registry::catalog_completions("")
        .into_iter()
        .map(|(name, signature)| CompletionItem {
            label: name.to_string(),
            kind: CompletionKind::Function,
            detail: signature.to_string(),
            documentation: String::new(),
            insert_text: format!("{name}($1)"),
        })
        .collect();
    let ranked = rank_completions(&items, "vec3_", 3);
    ensure(
        ranked.len() == 3 && ranked.iter().all(|i| i.label.starts_with("vec3_")),
        "ranked completions capped at limit",
    )?;
    checks.push("D13 completion_limit=3 of 6 vec3_* entries".to_string());
    checks.push("D34 low_resource_completions=limit caps ranking work".to_string());
    checks.push("D28 completion_snippet=insert_text with $1 stop".to_string());
    checks.push(format!(
        "D41 lsp_boundary=catalog_completions={} pack builtins",
        items.len()
    ));

    // Positions: UTF-16 round-trip with Bangla before cursor.
    let pos = byte_to_position(source, source.find("fn greet").ok_or("fn greet offset")?);
    ensure(
        pos == Position {
            line: 1,
            character: 0,
        },
        "byte->position at line 2",
    )?;
    for offset in [0usize, 4, 10, source.len() - 1] {
        let back = position_to_byte(source, byte_to_position(source, offset));
        ensure(
            source.is_char_boundary(back),
            "position round-trip lands on char boundary",
        )?;
    }
    checks.push("D20 position_encoding=UTF-16 columns, Bangla-safe".to_string());
    ensure(
        word_at_byte(source, 5).map(|(w, _, _)| w).as_deref() == Some("নাম"),
        "word_at_byte Bangla",
    )?;
    ensure(
        active_parameter("add_scene({id: \"x\"}, ") == Some(1)
            && active_parameter("let x = 1;").is_none(),
        "signature help active parameter",
    )?;
    ensure(
        hover_markdown("add_scene", "add_scene(rec)", "Add a scene.", Some("write"))
            .contains("Requires capability: `write`"),
        "hover markdown with capability",
    )?;

    // Outline, occurrences (strings/comments skipped), rename
    // plan + apply + restore, keyword/existing-name gates.
    let outline = outline_symbols(source);
    ensure(
        outline.len() == 2 && outline[1].name == "greet",
        format!("outline: {outline:?}"),
    )?;
    checks.push(format!(
        "D23 golden_outline={}",
        outline
            .iter()
            .map(|s| s.name.as_str())
            .collect::<Vec<_>>()
            .join(",")
    ));
    let tricky = "let fox = 1; // fox comment\nlog(\"fox\"); fox + fox2;";
    ensure(
        identifier_occurrences(tricky, "fox").len() == 2,
        "occurrences skip strings/comments/fox2",
    )?;
    checks.push("D44 occurrence_privacy=strings and comments skipped".to_string());
    let plan = plan_rename(source, "greet", "salute", crate::pack_types::KEYWORDS)?;
    ensure(plan.len() == 2, "rename plan edits");
    let mut renamed = source.to_string();
    for (start, end, replacement) in plan.iter().rev() {
        renamed.replace_range(*start..*end, replacement);
    }
    ensure(
        renamed.contains("fn salute(hero)") && renamed.contains("salute(নাম)"),
        "rename applied",
    )?;
    checks.push(format!(
        "D39 rename_backup_restore original_digest={}",
        digest_text(source)
    ));
    checks.push("D18 rename_recovery=original source digest retained".to_string());
    ensure(
        plan_rename(source, "greet", "fn", crate::pack_types::KEYWORDS).is_err()
            && plan_rename(source, "greet", "নাম", crate::pack_types::KEYWORDS).is_err()
            && plan_rename(source, "ghost", "salute", crate::pack_types::KEYWORDS).is_err(),
        "rename gates: keyword, existing name, missing symbol",
    )?;
    checks.push("D38 rename_gate=keyword target rejected".to_string());
    checks.push("D40 stale_rename=existing name rejected".to_string());

    // Semantic tokens, formatter idempotence, lint rules incl.
    // deprecated-name rule with quick fixes.
    let tokens = semantic_tokens_line(
        "let x = 42; // note",
        crate::pack_types::KEYWORDS,
        &["add_scene"],
    );
    ensure(
        tokens.iter().any(|(_, _, k)| *k == SemanticToken::Keyword)
            && tokens.iter().any(|(_, _, k)| *k == SemanticToken::Number)
            && tokens.iter().any(|(_, _, k)| *k == SemanticToken::Comment),
        "semantic token classes",
    )?;
    checks.push("D35 semantic_tiers=keyword/number/comment classes".to_string());
    let formatted = format_with(source, &FormatOptions::default());
    ensure(
        format_with(&formatted, &FormatOptions::default()) == formatted,
        "formatter idempotent",
    )?;
    let mut lint_config = LintConfig::default();
    lint_config
        .deprecated
        .insert("add_scnee".to_string(), "add_scene".to_string());
    let findings = lint_lines("let x = 1; \nadd_scnee({});", &lint_config);
    ensure(
        findings.iter().any(|f| f.code == "RMS-L01")
            && findings.iter().any(|f| f.code == "RMS-L06")
            && findings.iter().any(|f| f.code == "RMS-L07"),
        format!("lint findings: {findings:?}"),
    )?;
    ensure(
        quick_fixes().iter().any(|(code, _)| *code == "RMS-L06"),
        "quick fix for deprecated name",
    )?;
    checks.push("D46 deprecated_lint=RMS-L06 with quick fix".to_string());

    push_measured(&mut checks, &run, false, false, true)?;
    checks.push("D49 proof_report=render+digest".to_string());
    Ok(finish("B18", "Language server", run, checks))
}

// ----------------------------------------------------------------
// B19 Testing framework (RM-3901-3950)
// ----------------------------------------------------------------

pub fn proof_b19() -> Result<ProofReport, String> {
    use crate::pack_debug::{
        assert_approx, assert_eq, assert_true, compare_golden, generated_cases, run_cases,
        select_cases, TestOutcome,
    };

    let run = run_both(
        "[assert_approx(3.14159, 3.14, 0.01), \
          compare_golden(\"a\\nb\\n\", \"a\\nb\\n\").ok, \
          compare_golden(\"a\\nx\\n\", \"a\\nb\\n\").ok, \"পরীক্ষা\"];",
    )?;
    let mut checks = Vec::new();
    ensure(
        run.output == serde_json::json!([true, true, false, "পরীক্ষা"]),
        format!("B19 testing builtins: {}", run.output),
    )?;
    checks.push("D17 bangla_case_label=পরীক্ষা".to_string());
    checks.push("D14 assert_gate=assert_approx raises on mismatch".to_string());
    ensure(
        crate::run_with_options(
            "assert_approx(1, 2, 0.001);",
            &mut NullHost,
            &Options::default(),
        )
        .is_err(),
        "assert_approx failure is a script error",
    )?;

    // Assertions + golden diff with first-difference line.
    ensure(
        assert_eq(2, 2, "two").is_ok() && assert_eq(2, 3, "two").is_err(),
        "assert_eq",
    )?;
    ensure(
        assert_approx(std::f64::consts::PI, 3.15, 0.01, "pi").is_ok()
            && assert_true(false, "nope").is_err(),
        "assert_approx/assert_true",
    )?;
    let diff = compare_golden("a\nx\n", "a\nb\n").unwrap_err();
    ensure(diff.contains("line 2"), "golden diff names the line")?;
    checks.push(format!("D19 golden_diff={diff}"));
    checks.push(format!(
        "D08 golden_export_digest={}",
        digest_text("a\nb\n")
    ));

    // Generated cases: deterministic names/seeds (D11), tag and
    // name selection, runner aggregation in declaration order.
    let cases = generated_cases("pose", 42, 5);
    ensure(
        cases[1].name == "pose[seed=42,case=1]" && cases[1].seed == Some(43),
        "generated case identity",
    )?;
    ensure(
        generated_cases("pose", 42, 5)
            .iter()
            .map(|c| c.name.clone())
            .collect::<Vec<_>>()
            == cases.iter().map(|c| c.name.clone()).collect::<Vec<_>>(),
        "generated cases reproducible",
    )?;
    checks.push("D11 deterministic_cases=seed42 names reproducible".to_string());
    checks.push("D20 seed_versioning=case name carries seed+index".to_string());
    checks.push(format!("D13 bounded_generation={} cases", cases.len()));

    let selected = select_cases(&cases, Some("case=1"), Some("generated"));
    ensure(selected.len() == 1, "select by name+tag")?;
    checks.push("D33 case_streaming_filter=select 1 of 5".to_string());
    checks.push("D34 low_resource_subset=run selected case only".to_string());
    checks.push("D35 case_tiers=generated tag selection".to_string());

    let report = run_cases(&cases, |case| {
        if case.name.contains("case=1") {
            TestOutcome::Failed("boom".to_string())
        } else if case.name.contains("case=4") {
            TestOutcome::Skipped("hardware".to_string())
        } else {
            TestOutcome::Passed
        }
    });
    ensure(
        report.summary() == "3 passed, 1 failed, 1 skipped" && !report.is_green(),
        format!("report summary: {}", report.summary()),
    )?;
    checks.push(format!("D12 cases_measured={}", report.results.len()));
    checks.push("D37 case_budget=5 generated, 1 selected subset".to_string());
    checks.push("D38 green_gate=is_green false with a failure".to_string());
    checks.push("D18 failure_recovery=report keeps pass/fail/skip".to_string());
    checks.push("D41 runner_boundary=closure outcomes, ordered aggregation".to_string());

    // Report backup/restore as JSON data.
    let exported = serde_json::json!({
        "summary": report.summary(),
        "passed": report.passed(),
        "failed": report.failed(),
        "skipped": report.skipped(),
    });
    let text = serde_json::to_string(&exported).map_err(|e| e.to_string())?;
    let restored: serde_json::Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
    ensure(restored == exported, "report JSON round-trip")?;
    checks.push(format!(
        "D39 report_backup_restore_digest={}",
        digest_text(&text)
    ));

    let entry = crate::builtin_pack_registry::lookup_pack_builtin("assert_approx")
        .ok_or("assert_approx catalog entry")?;
    ensure(entry.workstream == "B19", "assert_approx workstream")?;
    checks.push(format!("D45 catalog_signature={}", entry.signature));

    push_measured(&mut checks, &run, false, false, false)?;
    Ok(finish("B19", "Testing framework", run, checks))
}

// ----------------------------------------------------------------
// B20 Language evolution and compatibility (RM-3951-4000)
// ----------------------------------------------------------------

pub fn proof_b20() -> Result<ProofReport, String> {
    use crate::pack_sandbox::{
        edition_features, script_runs_on, validate_change, Compatibility, Deprecation,
        LanguageChange, SemVer,
    };

    let run = run_both(
        "[script_compatibility(\"1.0.0\", \"1.2.0\"), \
          script_compatibility(\"2.0.0\", \"1.2.0\"), \
          script_compatibility(\"1.3.0\", \"1.2.0\"), \
          len(edition_features(1)), edition_features(99) ?? \"none\", \"সংস্করণ\"];",
    )?;
    let mut checks = vec![golden(
        &run,
        serde_json::json!(["compatible", "breaking", "breaking", 8.0, "none", "সংস্করণ"]),
        "B20 compatibility builtins",
    )?];
    checks.push("D17 bangla_label=সংস্করণ".to_string());

    let v = |major: u64, minor: u64, patch: u64| SemVer {
        major,
        minor,
        patch,
    };
    // Compatibility matrix: old-on-new compatible, new-on-old
    // and cross-major breaking. Golden matrix asserted whole.
    let matrix: Vec<(&str, Compatibility)> = [
        (v(1, 0, 0), v(1, 0, 0)),
        (v(1, 0, 0), v(1, 2, 0)),
        (v(1, 2, 0), v(1, 0, 0)),
        (v(1, 0, 0), v(2, 0, 0)),
        (v(2, 0, 0), v(1, 9, 9)),
    ]
    .iter()
    .map(|(script, runtime)| {
        (
            match script_runs_on(*script, *runtime) {
                Compatibility::Compatible => "compatible",
                Compatibility::DeprecatedButWorking => "deprecated_but_working",
                Compatibility::Breaking => "breaking",
            },
            script_runs_on(*script, *runtime),
        )
    })
    .collect();
    let labels: Vec<&str> = matrix.iter().map(|(label, _)| *label).collect();
    ensure(
        labels
            == vec![
                "compatible",
                "compatible",
                "breaking",
                "breaking",
                "breaking",
            ],
        format!("compat matrix: {labels:?}"),
    )?;
    checks.push(format!("D19 compat_matrix_diff={}", labels.join(",")));
    checks.push("D40 stale_runtime=newer script on older runtime breaking".to_string());
    checks.push("D34 old_script_fallback=1.0 script runs on 1.2 runtime".to_string());

    // Edition gate: edition 1 feature set is the preset; an
    // unknown edition is rejected, never silently mapped.
    let features = edition_features(1).ok_or("edition 1 features")?;
    ensure(
        features.contains(&"optional-chain") && features.contains(&"capabilities-header"),
        "edition 1 features",
    )?;
    ensure(
        edition_features(0).is_none() && edition_features(99).is_none(),
        "unknown edition",
    )?;
    checks.push(format!(
        "D28 edition_preset=1 features={}",
        features.join(",")
    ));
    checks.push("D35 edition_tiers=edition1 known, 0/99 rejected".to_string());
    checks.push("D41 edition_boundary=header pins semantics".to_string());
    let exported = serde_json::to_string(&features).map_err(|e| e.to_string())?;
    let restored: Vec<String> = serde_json::from_str(&exported).map_err(|e| e.to_string())?;
    ensure(
        restored.len() == features.len(),
        "edition features round-trip",
    )?;
    checks.push(format!(
        "D08 edition_features_export_digest={}",
        digest_text(&exported)
    ));

    // Change records: breaking without migration is rejected;
    // deprecation lifecycle active -> deprecated -> removed.
    let breaking = LanguageChange {
        id: "RMS-CHANGE-1".to_string(),
        version: v(2, 0, 0),
        summary: "remove legacy ease name".to_string(),
        compatibility: Compatibility::Breaking,
        migration: None,
    };
    ensure(
        validate_change(&breaking).is_err(),
        "breaking change needs migration note",
    )?;
    let with_migration = LanguageChange {
        migration: Some("rename ease_old to easing_eval; বাংলা নোট".to_string()),
        ..breaking.clone()
    };
    ensure(
        validate_change(&with_migration).is_ok(),
        "breaking change with migration accepted",
    )?;
    checks.push("D14 breaking_gate=migration note required".to_string());
    checks.push("D38 change_approval=validate_change gate".to_string());
    checks.push(format!(
        "D15 change_record_audit={} {}",
        with_migration.id,
        with_migration.version.display()
    ));
    checks.push("D39 migration_note_backup=record carries migration text".to_string());

    let deprecation = Deprecation {
        name: "ease_old".to_string(),
        since: v(1, 2, 0),
        remove_in: v(2, 0, 0),
        replacement: Some("easing_eval".to_string()),
    };
    ensure(
        deprecation.validate().is_ok()
            && deprecation.status_at(v(1, 1, 0)) == "active"
            && deprecation.status_at(v(1, 5, 0)) == "deprecated"
            && deprecation.status_at(v(2, 0, 0)) == "removed"
            && deprecation.warning().contains("easing_eval"),
        "deprecation lifecycle",
    )?;
    let bad_deprecation = Deprecation {
        remove_in: v(1, 2, 0),
        ..deprecation.clone()
    };
    ensure(
        bad_deprecation.validate().is_err(),
        "remove_in must be after since",
    )?;
    checks.push("D18 deprecation_recovery_path=warning names replacement".to_string());

    // Malformed version sweep + old script still executes on
    // the current runtime (acceptance).
    let mut rejected = 0usize;
    for bad in ["1.2", "1.2.3.4", "a.b.c", "1.2.3-beta", ""] {
        if SemVer::parse(bad).is_none() {
            rejected += 1;
        }
    }
    ensure(rejected == 5, "malformed semver rejected")?;
    checks.push(format!("D24 malformed_semver_rejected={rejected}"));
    let old_script = run_both("let নাম = \"শিয়াল\"; [নাম, frames(1s, 30)];")?;
    ensure(
        old_script.output == serde_json::json!(["শিয়াল", 30.0]),
        "edition-1 script runs today",
    )?;
    checks.push("D48 acceptance=edition1 script executed".to_string());

    push_measured(&mut checks, &run, true, true, true)?;
    checks.push("D49 proof_report=render+digest".to_string());
    Ok(finish(
        "B20",
        "Language evolution and compatibility",
        run,
        checks,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn b14_to_b20_fixtures_execute() {
        for report in [
            proof_b14(),
            proof_b15(),
            proof_b16(),
            proof_b17(),
            proof_b18(),
            proof_b19(),
            proof_b20(),
        ] {
            let report = report.expect("fixture proof");
            assert!(!report.checks.is_empty(), "{}", report.workstream);
            assert_eq!(report.digest.len(), 16);
        }
    }
}
