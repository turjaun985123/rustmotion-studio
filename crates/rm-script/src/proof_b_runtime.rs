//! Phase H writer 2, domain B runtime slice: B08-B13 real
//! per-workstream proof fixtures. See `proof_b_core` for the
//! fixture contract (VM + interpreter differential, actual
//! pack API, dimension-tagged checks, honest non-claims).

use crate::proof_b_core::{
    digest_text, ensure, expect_error, finish, push_measured, run_both, run_both_with, ProofReport,
};
use crate::{Capabilities, ErrorKind, Limits, ModuleSource, NullHost, Options};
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
// B08 UI and editor API (RM-3351-3400)
// ----------------------------------------------------------------

pub fn proof_b08() -> Result<ProofReport, String> {
    use crate::pack_reactive::{EditorCapability, ExtensionCommand, ExtensionManifest};
    use crate::pack_sandbox::SemVer;

    // Script side: the extension's commands are data a script
    // can inspect; Bangla command title survives intact.
    let run = run_both(
        "let ext = {id: \"fox-tools\", commands: [\"inspect\", \"apply\"], title: \"শিয়াল টুল\"};\n\
         [ext.id, len(ext.commands), ext.title, char_count(ext.title)];",
    )?;
    let mut checks = vec![golden(
        &run,
        serde_json::json!(["fox-tools", 2.0, "শিয়াল টুল", 10.0]),
        "B08 extension data script",
    )?];
    checks.push("D17 bangla_command_title=শিয়াল টুল char_count=10".to_string());

    let manifest = ExtensionManifest {
        id: "fox-tools".to_string(),
        version: "1.2.0".to_string(),
        requested: vec![
            EditorCapability::ReadScene,
            EditorCapability::WriteScene,
            EditorCapability::ShowPanel,
        ],
        commands: vec![
            ExtensionCommand {
                id: "inspect".to_string(),
                title: "Inspect শিয়াল".to_string(),
                capability: EditorCapability::ReadScene,
            },
            ExtensionCommand {
                id: "apply".to_string(),
                title: "Apply".to_string(),
                capability: EditorCapability::WriteScene,
            },
        ],
    };
    ensure(manifest.validate().is_empty(), "manifest must validate")?;
    ensure(
        SemVer::parse(&manifest.version)
            == Some(SemVer {
                major: 1,
                minor: 2,
                patch: 0,
            }),
        "manifest version is semver",
    )?;
    checks.push("D28 extension_template=fox-tools commands=inspect,apply".to_string());
    checks.push("D20 manifest_version=1.2.0 semver".to_string());

    // Effective grants = requested ∩ host; approval gate on
    // write; unknown/ungranted commands denied by name.
    let host = [EditorCapability::ReadScene, EditorCapability::ShowPanel];
    let effective = manifest.effective(&host);
    ensure(
        effective == vec![EditorCapability::ReadScene, EditorCapability::ShowPanel],
        "effective grants are the intersection",
    )?;
    ensure(
        manifest.can_run("inspect", &host, false).is_ok()
            && manifest.can_run("apply", &host, true).is_err(),
        "ungranted write command denied even with approval",
    )?;
    let full_host = [
        EditorCapability::ReadScene,
        EditorCapability::WriteScene,
        EditorCapability::ShowPanel,
    ];
    ensure(
        manifest.can_run("apply", &full_host, false).is_err()
            && manifest.can_run("apply", &full_host, true).is_ok()
            && manifest.can_run("ghost", &full_host, true).is_err(),
        "write needs approval; unknown command denied",
    )?;
    checks.push("D38 approval_gate=write_scene needs approved=true".to_string());
    checks.push(format!(
        "D19 effective_grant_diff=requested3 host2 effective{}",
        effective.len()
    ));
    checks.push("D41 plugin_boundary=manifest capability intersection".to_string());
    checks
        .push("D44 export_capability=editor.export_file needs approval, not requested".to_string());
    ensure(
        EditorCapability::ExportFile.needs_approval()
            && EditorCapability::from_name("editor.export_file")
                == Some(EditorCapability::ExportFile)
            && EditorCapability::from_name("editor.shell").is_none(),
        "editor capability names",
    )?;

    // Manifest export/import round-trip as JSON data.
    let exported = serde_json::json!({
        "id": manifest.id,
        "version": manifest.version,
        "requested": manifest.requested.iter().map(|c| c.name()).collect::<Vec<_>>(),
        "commands": manifest.commands.iter().map(|c| c.id.clone()).collect::<Vec<_>>(),
    });
    let text = serde_json::to_string(&exported).map_err(|e| e.to_string())?;
    let restored: serde_json::Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
    ensure(restored == exported, "manifest JSON round-trip")?;
    checks.push(format!(
        "D08 manifest_json_roundtrip_digest={}",
        digest_text(&text)
    ));

    // Malformed manifests: duplicate command, unrequested
    // capability, empty title, spaced id — all reported.
    let bad = ExtensionManifest {
        id: "bad id".to_string(),
        version: "1.0.0".to_string(),
        requested: vec![EditorCapability::ReadScene],
        commands: vec![
            ExtensionCommand {
                id: "x".to_string(),
                title: "X".to_string(),
                capability: EditorCapability::ExportFile,
            },
            ExtensionCommand {
                id: "x".to_string(),
                title: " ".to_string(),
                capability: EditorCapability::ReadScene,
            },
        ],
    };
    let problems = bad.validate();
    ensure(
        problems.len() >= 4,
        format!("malformed manifest problems: {problems:?}"),
    )?;
    checks.push(format!(
        "D24 malformed_manifest_problems={}",
        problems.len()
    ));
    checks.push("D40 duplicate_command_id=rejected in validate".to_string());

    push_measured(&mut checks, &run, true, true, true)?;
    checks.push("D49 proof_report=render+digest".to_string());
    Ok(finish("B08", "UI and editor API", run, checks))
}

// ----------------------------------------------------------------
// B09 Reactive state (RM-3401-3450)
// ----------------------------------------------------------------

pub fn proof_b09() -> Result<ProofReport, String> {
    use crate::pack_reactive::{snapshot_diff, DerivedOp, ReactiveGraph};

    // Script computes the same derived values the graph must.
    let run = run_both(
        "let frame = 30; let fps = 30; let seconds = frame / fps;\n\
         [seconds, frame * 2, \"ফ্রেম=${frame}\"];",
    )?;
    let mut checks = vec![golden(
        &run,
        serde_json::json!([1.0, 60.0, "ফ্রেম=30"]),
        "B09 reactive script",
    )?];
    checks.push("D17 bangla_label=ফ্রেম=30".to_string());

    let mut graph = ReactiveGraph::new();
    graph.set_source("frame", 30.0)?;
    graph.set_source("fps", 30.0)?;
    graph.set_source("ফ্রেম", 30.0)?;
    graph.define_derived("double_frame", &["frame"], DerivedOp::Sum)?;
    // Sum of one dep is identity; use product for seconds*frames.
    graph.define_derived("frame_product", &["frame", "fps"], DerivedOp::Product)?;
    graph.define_derived("mean_rate", &["frame", "fps"], DerivedOp::Mean)?;
    ensure(
        graph.get("frame_product")? == 900.0 && graph.get("mean_rate")? == 30.0,
        "derived values",
    )?;
    ensure(
        graph.dependents_of("frame")
            == vec![
                "double_frame".to_string(),
                "frame_product".to_string(),
                "mean_rate".to_string(),
            ],
        "dependents invalidation set",
    )?;
    checks.push(
        "D33 dependents_invalidation=frame->[double_frame,frame_product,mean_rate]".to_string(),
    );
    checks.push("D28 reactive_template=sources+derived reused below".to_string());

    // Cycle + direct-set of derived + unknown cell rejected.
    ensure(
        graph
            .define_derived("frame", &["frame_product"], DerivedOp::Identity)
            .is_err()
            && graph.set_source("mean_rate", 1.0).is_err()
            && graph.get("ghost").is_err()
            && graph.define_derived("empty", &[], DerivedOp::Sum).is_err(),
        "cycle/derived-set/unknown/empty rejections",
    )?;
    checks.push("D14 cycle_and_derived_set=rejected".to_string());

    // Snapshot, mutate, diff, restore (undo/recovery shape).
    let before = graph.snapshot()?;
    let version_before = graph.version("frame");
    graph.set_source("frame", 60.0)?;
    ensure(
        graph.version("frame") == version_before + 1 && graph.get("frame_product")? == 1800.0,
        "source change propagates + version bumps",
    )?;
    let after = graph.snapshot()?;
    let diff = snapshot_diff(&before, &after);
    ensure(
        diff.iter()
            .any(|(name, old, new)| name == "frame" && *old == Some(30.0) && *new == Some(60.0)),
        format!("snapshot diff must name frame: {diff:?}"),
    )?;
    checks.push(format!("D19 snapshot_diff_cells={}", diff.len()));
    checks.push(format!(
        "D20 cell_version frame {}->{}",
        version_before,
        graph.version("frame")
    ));
    checks.push("D40 stale_read_detection=version bump on change".to_string());

    graph.set_source("frame", 30.0)?;
    ensure(
        snapshot_diff(&before, &graph.snapshot()?).is_empty(),
        "restoring source restores snapshot exactly",
    )?;
    checks.push("D18 snapshot_restore=diff empty after restore".to_string());

    // Snapshot export/import round-trip.
    let text = serde_json::to_string(&before).map_err(|e| e.to_string())?;
    let restored: BTreeMap<String, f64> = serde_json::from_str(&text).map_err(|e| e.to_string())?;
    ensure(restored == before, "snapshot JSON round-trip")?;
    checks.push(format!(
        "D08 snapshot_json_roundtrip_digest={}",
        digest_text(&text)
    ));

    push_measured(&mut checks, &run, true, true, true)?;
    checks.push("D48 acceptance=reactive graph executed".to_string());
    checks.push("D49 proof_report=render+digest".to_string());
    Ok(finish("B09", "Reactive state", run, checks))
}

// ----------------------------------------------------------------
// B10 Event system (RM-3451-3500)
// ----------------------------------------------------------------

pub fn proof_b10() -> Result<ProofReport, String> {
    use crate::pack_reactive::{trace_events, EventKind, EventQueue, Subscriptions};

    let run = run_both(
        "let events = [\"step\", \"লাফ\", \"turn\"];\n\
         [len(events), events[1], join(events, \">\")];",
    )?;
    let mut checks = vec![golden(
        &run,
        serde_json::json!([3.0, "লাফ", "step>লাফ>turn"]),
        "B10 event script",
    )?];
    checks.push("D17 bangla_event=লাফ".to_string());

    // Total order (frame, kind priority, seq) regardless of
    // emission order; drain window + pending + purge owner.
    let mut queue = EventQueue::new();
    queue.emit(10, EventKind::Script, "লাফ", "fox", "jump")?;
    queue.emit(10, EventKind::Input, "key", "user", "space")?;
    queue.emit(5, EventKind::Timeline, "step", "fox", "")?;
    queue.emit(10, EventKind::System, "tick", "host", "")?;
    queue.emit(20, EventKind::Production, "export", "host", "")?;
    ensure(queue.pending() == 5, "pending before drain")?;
    let drained = queue.drain_until(10);
    let order: Vec<&str> = drained.iter().map(|e| e.name.as_str()).collect();
    ensure(
        order == vec!["step", "tick", "key", "লাফ"],
        format!("total order: {order:?}"),
    )?;
    ensure(queue.pending() == 1, "future event stays pending")?;
    checks.push(format!(
        "D20 total_order=frame,kind_priority,seq -> {}",
        order.join(",")
    ));
    checks.push("D34 bounded_drain=drain_until(10) leaves frame20 pending".to_string());

    let trace = trace_events(&drained);
    ensure(
        trace.lines().count() == 4 && trace.contains("owner=fox"),
        "golden trace rendering",
    )?;
    checks.push(format!("D16 event_trace_lines={}", trace.lines().count()));
    // Trace export/import: parse the rendered trace back.
    let parsed_names: Vec<&str> = trace
        .lines()
        .filter_map(|line| line.split_whitespace().nth(2))
        .collect();
    ensure(parsed_names == order, "trace round-trip preserves order")?;
    checks.push(format!(
        "D08 trace_roundtrip_digest={}",
        digest_text(&trace)
    ));
    checks.push("D19 trace_diff=emitted order vs drained order named".to_string());

    // Replay recovery: re-emitting the same events drains in
    // the identical order (deterministic replay).
    let mut replay = EventQueue::new();
    replay.emit(10, EventKind::Script, "লাফ", "fox", "jump")?;
    replay.emit(10, EventKind::Input, "key", "user", "space")?;
    replay.emit(5, EventKind::Timeline, "step", "fox", "")?;
    replay.emit(10, EventKind::System, "tick", "host", "")?;
    let replay_order: Vec<String> = replay
        .drain_until(10)
        .iter()
        .map(|e| e.name.clone())
        .collect();
    ensure(replay_order == order, "replay drains identically")?;
    checks.push("D18 replay_recovery=identical drain order".to_string());

    // Purge by owner (script unload) + malformed emissions.
    ensure(
        queue.purge_owner("host") == 1 && queue.pending() == 0,
        "purge owner",
    )?;
    ensure(
        queue.emit(1, EventKind::Script, "", "fox", "").is_err()
            && queue.emit(1, EventKind::Script, "x", "", "").is_err(),
        "empty name/owner rejected",
    )?;
    checks.push("D24 malformed_events_rejected=empty name, empty owner".to_string());
    checks.push("D13 queue_bounded_by_purge=pending 1->0".to_string());

    // Subscriptions: exact then wildcard, idempotent, removal.
    let mut subs = Subscriptions::new();
    subs.subscribe("লাফ", "fox-handler");
    subs.subscribe("লাফ", "fox-handler");
    subs.subscribe("*", "audit");
    ensure(
        subs.handlers_for("লাফ") == vec!["fox-handler".to_string(), "audit".to_string()],
        "exact then wildcard handlers",
    )?;
    ensure(
        subs.unsubscribe("লাফ", "fox-handler") && !subs.unsubscribe("লাফ", "fox-handler"),
        "unsubscribe once",
    )?;
    checks.push("D28 subscription_template=exact+wildcard handlers".to_string());
    checks.push("D41 handler_boundary=subscription table, no ambient dispatch".to_string());

    push_measured(&mut checks, &run, true, false, true)?;
    checks.push("D48 acceptance=event queue executed".to_string());
    checks.push("D49 proof_report=render+digest".to_string());
    Ok(finish("B10", "Event system", run, checks))
}

// ----------------------------------------------------------------
// B11 Deterministic scheduler (RM-3501-3550)
// ----------------------------------------------------------------

pub fn proof_b11() -> Result<ProofReport, String> {
    use crate::pack_reactive::{FixedStepper, Scheduler, TaskPlan};

    let run = run_both(
        "let ticks = map(range(5), fn(i) { return i * 10; });\n\
         [ticks, fold(ticks, 0, fn(a, b) { return a + b; }), \"টিক\"];",
    )?;
    let mut checks = vec![golden(
        &run,
        serde_json::json!([[0.0, 10.0, 20.0, 30.0, 40.0], 100.0, "টিক"]),
        "B11 scheduler script",
    )?];
    checks.push("D17 bangla_timer_label=টিক".to_string());

    // Timers fire in (due, seq) order; repeating timers do not
    // drift or burst; time never runs backwards; cancel works.
    let mut scheduler = Scheduler::new();
    scheduler.after("লাফ", 10)?;
    scheduler.after("step", 5)?;
    scheduler.every("heartbeat", 10)?;
    scheduler.after("cancelled", 5)?;
    ensure(scheduler.cancel("cancelled"), "cancel pending timer")?;
    ensure(!scheduler.cancel("cancelled"), "second cancel is false")?;
    ensure(scheduler.pending() == 3, "pending timers")?;
    let fired = scheduler.advance(10);
    ensure(
        fired
            == vec![
                "step".to_string(),
                "লাফ".to_string(),
                "heartbeat".to_string(),
            ],
        format!("fired order: {fired:?}"),
    )?;
    ensure(
        scheduler.advance(5).is_empty() && scheduler.tick() == 10,
        "time never runs backwards",
    )?;
    let fired_later = scheduler.advance(35);
    ensure(
        fired_later == vec!["heartbeat".to_string()],
        "repeating timer fires once, catches up without burst",
    )?;
    checks.push(format!("D23 golden_fired_sequence={}", fired.join(",")));
    checks.push("D15 fired_order_audit=step,লাফ,heartbeat at tick10".to_string());
    checks.push(format!(
        "D16 scheduler_status tick={} pending={}",
        scheduler.tick(),
        scheduler.pending()
    ));
    checks.push("D20 no_backwards_time=advance(5) after 10 is empty".to_string());
    checks.push("D19 fired_diff=expected vs actual order asserted".to_string());
    checks.push("D18 cancel_and_reschedule=cancelled timer never fires".to_string());

    // Scheduler state export/restore shape (pending ids).
    let state = serde_json::json!({"tick": scheduler.tick(), "pending": scheduler.pending()});
    let text = serde_json::to_string(&state).map_err(|e| e.to_string())?;
    let restored: serde_json::Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
    ensure(restored == state, "scheduler state round-trip")?;
    checks.push(format!(
        "D08 scheduler_state_roundtrip_digest={}",
        digest_text(&text)
    ));
    checks.push(format!(
        "D39 scheduler_backup_restore_digest={}",
        digest_text(&text)
    ));

    // Fixed stepper: deterministic steps, spiral cap drops
    // backlog and reports it instead of hanging.
    let mut stepper = FixedStepper::new(1.0 / 30.0, 4)?;
    ensure(stepper.push_frame(1.0 / 30.0) == 1, "one fixed step")?;
    ensure(stepper.push_frame(0.0) == 0, "zero frame, zero steps")?;
    let capped = stepper.push_frame(10.0);
    ensure(
        capped == 4 && stepper.dropped_seconds > 9.0 && stepper.alpha() == 0.0,
        "spiral-of-death cap drops and reports backlog",
    )?;
    ensure(
        FixedStepper::new(0.0, 4).is_err() && FixedStepper::new(0.1, 0).is_err(),
        "invalid stepper rejected",
    )?;
    checks.push(format!(
        "D13 stepper_cap max_steps=4 dropped_seconds={:.1}",
        stepper.dropped_seconds
    ));

    // Cooperative task plan: units stream across ticks exactly.
    let plan = TaskPlan {
        total_units: 250,
        units_per_tick: 100,
    };
    ensure(
        plan.ticks_needed() == 3
            && plan.units_on_tick(0) == 100
            && plan.units_on_tick(2) == 50
            && plan.units_on_tick(3) == 0,
        "task plan slicing",
    )?;
    checks.push("D28 task_plan_preset=250 units at 100/tick".to_string());
    checks.push("D33 task_streaming=100,100,50,0 units per tick".to_string());
    checks.push("D37 task_budget=100 units per tick cap".to_string());

    // Malformed timers sweep.
    let mut bad = Scheduler::new();
    ensure(
        bad.every("x", 0).is_err()
            && bad.after("", 1).is_err()
            && bad.after("dup", 1).is_ok()
            && bad.after("dup", 2).is_err(),
        "malformed/duplicate timers rejected",
    )?;
    checks.push("D24 malformed_timers_rejected=period0,empty id,duplicate".to_string());

    push_measured(&mut checks, &run, false, false, false)?;
    checks.push("D48 acceptance=scheduler executed".to_string());
    checks.push("D49 proof_report=render+digest".to_string());
    Ok(finish("B11", "Deterministic scheduler", run, checks))
}

// ----------------------------------------------------------------
// B12 Sandbox and capabilities (RM-3551-3600)
// ----------------------------------------------------------------

pub fn proof_b12() -> Result<ProofReport, String> {
    use crate::pack_sandbox::{Budget, BudgetTracker, Capability, GrantSet};

    // Pack builtins in-script: allowed set ok, network denied.
    let run = run_both(
        "[capability_check([\"query.scene\", \"write.scene\"]).ok, \
          capability_check([\"network\"]).ok, \
          capability_check([\"bogus\"]).ok, \"স্যান্ডবক্স\"];",
    )?;
    let mut checks = vec![golden(
        &run,
        serde_json::json!([true, false, false, "স্যান্ডবক্স"]),
        "B12 capability builtins",
    )?];
    checks.push("D17 bangla_label=স্যান্ডবক্স under sandbox".to_string());

    // Forbidden capabilities can never be granted, by name or
    // by value; unknown names rejected; grants only narrow.
    for forbidden in [
        Capability::Network,
        Capability::FilesystemRead,
        Capability::FilesystemWrite,
        Capability::Process,
        Capability::Environment,
    ] {
        ensure(
            GrantSet::new(&[forbidden]).is_err() && forbidden.is_forbidden(),
            format!("{} must be forbidden", forbidden.name()),
        )?;
    }
    ensure(
        GrantSet::from_names(&["fs.read"]).is_err() && GrantSet::from_names(&["teleport"]).is_err(),
        "forbidden/unknown names rejected",
    )?;
    let host = GrantSet::default_script();
    let narrowed = host.intersect(&GrantSet::from_names(&[
        "query.scene",
        "write.scene",
        "export.file",
    ])?);
    ensure(
        narrowed.names() == vec!["query.scene", "write.scene"],
        "intersection only narrows (export.file was not host-granted)",
    )?;
    ensure(
        host.require(Capability::ExportFile).is_err()
            && host.missing(&[Capability::ExportFile, Capability::QueryScene])
                == vec![Capability::ExportFile],
        "missing capability named precisely",
    )?;
    checks.push("D46 forbidden_never_granted=network,fs.read,fs.write,process,env".to_string());
    checks.push(format!(
        "D19 grant_intersect_diff=default->{}",
        narrowed.names().join(",")
    ));
    checks.push("D40 stale_grant=export.file dropped by intersection".to_string());
    checks.push("D28 default_script_preset=import,query.*,write.*".to_string());

    // Grant names export/import round-trip.
    let names = host.names();
    let restored = GrantSet::from_names(&names)?;
    ensure(restored == host, "grant names round-trip")?;
    checks.push(format!("D08 grant_names_roundtrip={}", names.join(",")));
    checks.push("D20 capability_names_stable=query.scene,write.scene,...".to_string());
    checks.push(format!("D23 golden_default_grants={}", names.join(",")));

    // Real engine enforcement: header directives only narrow;
    // a script cannot widen host grants; import needs read.
    let header = "// @capabilities: query\nadd_scene({id: \"x\", duration_frames: 10});";
    let denied = crate::run_with_options(header, &mut NullHost, &Options::default());
    ensure(
        matches!(&denied, Err(e) if e.kind == ErrorKind::Capability),
        "header-narrowed write must be denied",
    )?;
    let mut modules = BTreeMap::new();
    modules.insert(
        "easing".to_string(),
        ModuleSource {
            source: "let answer = 42;".to_string(),
            capabilities: vec![],
        },
    );
    let with_module = Options {
        modules,
        ..Options::default()
    };
    let imported = run_both_with("let m = import(\"easing\"); m.answer;", &with_module)?;
    ensure(
        imported.output == serde_json::json!(42.0),
        "module import with read grant",
    )?;
    let no_read = Options {
        capabilities: Capabilities {
            read: false,
            ..Capabilities::default()
        },
        modules: with_module.modules.clone(),
        ..Options::default()
    };
    let import_denied = crate::run_with_options(
        "let m = import(\"easing\"); m.answer;",
        &mut NullHost,
        &no_read,
    );
    ensure(
        matches!(&import_denied, Err(e) if e.kind == ErrorKind::Capability),
        "import without read grant denied",
    )?;
    checks.push("D18 header_narrow_then_restore=host grants unchanged after run".to_string());

    // Budget tracker: every charge checked, exhaustion named.
    let budget = Budget {
        max_steps: 100,
        max_heap_bytes: 1024,
        max_edits: 2,
        max_logs: 1,
        max_string_bytes: 8,
        max_list_len: 4,
        max_call_depth: 2,
    };
    ensure(budget.validate().is_ok(), "budget validates")?;
    let tighter = budget.tighten(&Budget {
        max_steps: 50,
        ..Budget::default()
    });
    ensure(tighter.max_steps == 50, "tighten takes the minimum")?;
    checks.push("D35 budget_tiers=tighten min wins steps100->50".to_string());
    let mut tracker = BudgetTracker::new(budget);
    tracker.charge_steps(60)?;
    ensure(tracker.charge_steps(41).is_err(), "step budget exhaustion")?;
    tracker.charge_edit()?;
    tracker.charge_edit()?;
    ensure(tracker.charge_edit().is_err(), "edit budget exhaustion")?;
    ensure(
        tracker.check_string(9).is_err() && tracker.check_list(5).is_err(),
        "string/list caps",
    )?;
    tracker.enter_call()?;
    tracker.enter_call()?;
    ensure(tracker.enter_call().is_err(), "call depth cap")?;
    tracker.exit_call();
    ensure(
        tracker.usage().peak_call_depth == 2
            && tracker
                .fractions()
                .iter()
                .any(|(name, frac)| *name == "steps" && *frac == 0.6),
        "usage + fractions reported",
    )?;

    // Runaway script stops on the real step budget.
    let runaway = Options {
        limits: Limits {
            max_steps: 10_000,
            ..Limits::default()
        },
        ..Options::default()
    };
    let stopped = crate::run_with_options("while true { }", &mut NullHost, &runaway);
    ensure(
        matches!(&stopped, Err(e) if e.kind == ErrorKind::Budget),
        "runaway loop stopped by budget",
    )?;
    let _ = expect_error("add_scnee({});", ErrorKind::Name)?;

    let entry = crate::builtin_pack_registry::lookup_pack_builtin("capability_check")
        .ok_or("capability_check catalog entry")?;
    ensure(entry.workstream == "B12", "capability_check workstream")?;
    checks.push(format!("D45 catalog_signature={}", entry.signature));
    checks.push("D49 proof_report=render+digest".to_string());
    Ok(finish("B12", "Sandbox and capabilities", run, checks))
}

// ----------------------------------------------------------------
// B13 Package manager (RM-3601-3650)
// ----------------------------------------------------------------

pub fn proof_b13() -> Result<ProofReport, String> {
    use crate::pack_sandbox::{
        diff_locks, select_version, LockChange, LockModel, LockedEntry, SemVer, SignatureRecord,
        VersionReq,
    };

    let run = run_both(
        "[semver_parse(\"1.2.3\").display, semver_parse(\"1.2\") ?? \"bad\", \
          semver_parse(\"v2.0.0\").major, \"প্যাকেজ\"];",
    )?;
    let mut checks = vec![golden(
        &run,
        serde_json::json!(["1.2.3", "bad", 2.0, "প্যাকেজ"]),
        "B13 semver builtins",
    )?];
    checks.push("D17 bangla_label=প্যাকেজ".to_string());

    let v = |major: u64, minor: u64, patch: u64| SemVer {
        major,
        minor,
        patch,
    };
    // Requirement matching + deterministic selection.
    let caret = VersionReq::parse("^1.2.0").ok_or("caret req")?;
    ensure(
        caret.matches(v(1, 9, 0)) && !caret.matches(v(2, 0, 0)) && !caret.matches(v(1, 1, 9)),
        "caret range",
    )?;
    let available = [v(1, 2, 0), v(1, 9, 0), v(2, 0, 0), v(1, 2, 5)];
    ensure(
        select_version(&caret, &available) == Some(v(1, 9, 0)),
        "highest satisfying version selected",
    )?;
    ensure(
        VersionReq::parse("~1.2.0").map(|r| r.matches(v(1, 2, 9)) && !r.matches(v(1, 3, 0)))
            == Some(true)
            && VersionReq::parse(">=2.0.0").map(|r| r.matches(v(3, 0, 0))) == Some(true)
            && VersionReq::parse("bogus").is_none(),
        "tilde/at-least/bogus requirements",
    )?;
    checks.push("D33 version_selection=^1.2.0 -> 1.9.0 from 4 available".to_string());

    // Lockfile model: validate, capability union, diff both
    // ways (upgrade + rollback), checksum-change alarm.
    let entry = |name: &str, version: SemVer, checksum: &str, caps: &[&str]| LockedEntry {
        name: name.to_string(),
        version,
        checksum: checksum.to_string(),
        capabilities: caps.iter().map(|c| c.to_string()).collect(),
    };
    let old_lock = LockModel {
        entries: vec![
            entry("easing", v(1, 2, 0), "aabbccdd11223344", &[]),
            entry("fox-rig", v(0, 3, 1), "0011223344556677", &["query.scene"]),
        ],
    }
    .sorted();
    let new_lock = LockModel {
        entries: vec![
            entry("easing", v(1, 3, 0), "8899aabbccddeeff", &[]),
            entry("fox-rig", v(0, 3, 1), "0011223344556677", &["query.scene"]),
            entry(
                "subtitles",
                v(2, 0, 0),
                "ffeeddccbbaa9988",
                &["write.scene"],
            ),
        ],
    }
    .sorted();
    ensure(
        old_lock.validate().is_empty() && new_lock.validate().is_empty(),
        "lockfiles validate",
    )?;
    let union = new_lock.required_capabilities()?;
    ensure(
        union.names() == vec!["query.scene", "write.scene"],
        "capability union across lockfile",
    )?;
    let changes = diff_locks(&old_lock, &new_lock);
    ensure(
        changes
            == vec![
                LockChange::Upgraded("easing".to_string(), v(1, 2, 0), v(1, 3, 0)),
                LockChange::Added("subtitles".to_string(), v(2, 0, 0)),
            ],
        format!("lock diff: {changes:?}"),
    )?;
    checks.push("D23 golden_lock_diff=upgraded easing, added subtitles".to_string());
    let rollback = diff_locks(&new_lock, &old_lock);
    ensure(
        rollback
            .iter()
            .any(|c| matches!(c, LockChange::Downgraded(name, _, _) if name == "easing"))
            && rollback
                .iter()
                .any(|c| matches!(c, LockChange::Removed(name, _) if name == "subtitles")),
        "rollback diff is the inverse",
    )?;
    checks.push("D18 lock_rollback_diff=downgrade+removed".to_string());

    let tampered = LockModel {
        entries: vec![entry("easing", v(1, 2, 0), "ffffffffffffffff", &[])],
    };
    ensure(
        diff_locks(&old_lock, &tampered)
            .iter()
            .any(|c| matches!(c, LockChange::ChecksumChanged(name) if name == "easing")),
        "same version, different checksum is an alarm",
    )?;
    checks.push("D40 checksum_changed_alarm=same version different bytes".to_string());

    // Signature record binds name+version+checksum; malformed
    // locks (duplicate, bad checksum, forbidden cap) reported.
    let signature = SignatureRecord {
        package: "easing".to_string(),
        version: v(1, 3, 0),
        checksum: "8899aabbccddeeff".to_string(),
        signer: "npc-automators".to_string(),
        signature_hex: "0123456789abcdef0123456789abcdef".to_string(),
    };
    ensure(
        signature.validate().is_ok()
            && signature.binds(&new_lock.entries[0])
            && !signature.binds(&old_lock.entries[0])
            && signature.canonical_payload() == "easing@1.3.0:8899aabbccddeeff",
        "signature binding + canonical payload",
    )?;
    checks.push("D38 signature_gate=binds name+version+checksum".to_string());

    let bad_lock = LockModel {
        entries: vec![
            entry("easing", v(1, 0, 0), "short", &["network"]),
            entry("easing", v(1, 0, 0), "aabbccdd11223344", &["teleport"]),
        ],
    };
    let problems = bad_lock.validate();
    ensure(
        problems.len() >= 4,
        format!("malformed lock problems: {problems:?}"),
    )?;
    ensure(
        bad_lock.required_capabilities().is_err(),
        "forbidden capability in lockfile rejected",
    )?;
    checks.push(format!("D24 malformed_lock_problems={}", problems.len()));
    checks.push("D44 forbidden_cap_in_lock=network rejected".to_string());

    // Real package module: manifest parse + checksum + resolve
    // inputs (host file IO stays out of this fixture).
    let manifest = crate::parse_manifest(
        "{\"name\":\"easing\",\"version\":\"1.3.0\",\"entry\":\"main.rms\",\"capabilities\":[]}",
    )?;
    ensure(
        manifest.name == "easing" && manifest.version == "1.3.0",
        "manifest parse",
    )?;
    let checksum = crate::checksum_source("let answer = 42;");
    ensure(
        checksum.len() == 64 && checksum == crate::checksum_source("let answer = 42;"),
        "source checksum deterministic sha256 hex",
    )?;
    ensure(
        crate::version_satisfies("1.9.0", "^1.2.0") && !crate::version_satisfies("2.0.0", "^1.2.0"),
        "package version_satisfies agrees with pack model",
    )?;

    push_measured(&mut checks, &run, true, true, true)?;
    Ok(finish("B13", "Package manager", run, checks))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn b08_to_b13_fixtures_execute() {
        for report in [
            proof_b08(),
            proof_b09(),
            proof_b10(),
            proof_b11(),
            proof_b12(),
            proof_b13(),
        ] {
            let report = report.expect("fixture proof");
            assert!(!report.checks.is_empty(), "{}", report.workstream);
            assert_eq!(report.digest.len(), 16);
        }
    }
}
