//! RMScript commands (Wave 7 run; Wave 8 runtime/debugger).
//!
//! `script_run` executes on the bytecode VM by default with
//! explicit capability grants and per-script limits; the
//! reference interpreter remains selectable. Debugger
//! sessions are stateful: start pauses before the first
//! instruction, step/continue advance, watch evaluates
//! read-only, and stop can apply collected edits as one
//! atomic batch when the server holds the write capability.

use super::*;

/// Parse script options from command args. Capability grants
/// in args only narrow the defaults; the server write
/// capability separately gates applying collected edits, so a
/// read-only server can still dry-run edit-collecting scripts.
pub(crate) fn script_options(args: &Value) -> SessionResult<rm_script::Options> {
    let mut options = rm_script::Options::default();
    if let Some(engine) = arg_str_opt(args, "engine") {
        options.engine = rm_script::Engine::parse(engine).ok_or_else(|| {
            invalid(format!(
                "unknown script engine '{engine}' (expected vm or interpreter)"
            ))
        })?;
    }
    if let Some(caps) = args.get("capabilities") {
        let names: Vec<String> = caps
            .as_array()
            .ok_or_else(|| invalid("capabilities must be an array of strings"))?
            .iter()
            .map(|v| {
                v.as_str()
                    .map(|s| s.to_string())
                    .ok_or_else(|| invalid("capabilities must be an array of strings"))
            })
            .collect::<SessionResult<Vec<_>>>()?;
        let declared = rm_script::Capabilities::from_names(&names).map_err(invalid)?;
        options.capabilities = options.capabilities.intersect(&declared);
    }
    if let Some(steps) = arg_u64_opt(args, "max_steps") {
        options.limits.max_steps = steps;
    }
    if let Some(deadline) = arg_u64_opt(args, "deadline_ms") {
        options.limits.deadline_ms = deadline;
    }
    if let Some(memory) = arg_u64_opt(args, "max_heap_bytes") {
        options.limits.max_heap_bytes = memory as usize;
    }
    if let Some(stack) = arg_u64_opt(args, "max_stack") {
        options.limits.max_stack = stack as usize;
    }
    options.profile = arg_bool(args, "profile", false);
    if let Some(modules) = args.get("modules") {
        let object = modules.as_object().ok_or_else(|| {
            invalid("modules must be an object of name -> {source, capabilities}")
        })?;
        for (name, module) in object {
            let source = module
                .get("source")
                .and_then(Value::as_str)
                .ok_or_else(|| invalid(format!("module '{name}' needs a source string")))?;
            let capabilities = module
                .get("capabilities")
                .and_then(Value::as_array)
                .map(|items| {
                    items
                        .iter()
                        .filter_map(|v| v.as_str().map(|s| s.to_string()))
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default();
            options.modules.insert(
                name.clone(),
                rm_script::ModuleSource {
                    source: source.to_string(),
                    capabilities,
                },
            );
        }
    }
    Ok(options)
}

/// Tracking for `script_reload` (RM-1564): the last script
/// batch applied in a session, identified by the undo depth
/// and project fingerprint right after it landed. Reload is
/// only clean while both still match — any intervening edit,
/// undo/redo, or project switch changes one of them and the
/// reload refuses instead of undoing somebody else's work.
#[derive(Debug, Clone)]
pub(crate) struct ScriptReloadState {
    /// SHA-256 of the script source that produced the batch.
    pub source_sha256: String,
    /// Edits the batch applied (0 = script collected none; the
    /// batch is then not an undo step).
    pub edits_applied: usize,
    /// Editor undo depth immediately after the batch.
    pub undo_depth_after: usize,
    /// Project fingerprint immediately after the batch.
    pub project_fingerprint: String,
}

/// Deterministic fingerprint of the in-memory project model.
fn project_fingerprint(session: &Session) -> SessionResult<String> {
    let project = session.editor()?.project();
    let text = serde_json::to_string(project)
        .map_err(|e| StructuredError::new("serialize_failed", e.to_string()))?;
    Ok(sha256_hex(text.as_bytes()))
}

fn outcome_json(outcome: &rm_editor_bridge::ScriptOutcome, dry_run: bool) -> Value {
    json!({
        "output": outcome.output,
        "logs": outcome.logs,
        "edits_applied": if dry_run { 0 } else { outcome.edits_applied },
        "edits_collected": outcome.edits_applied,
        "dry_run": dry_run,
        "engine": outcome.engine,
        "usage": {
            "instructions": outcome.instructions,
            "heap_bytes": outcome.heap_bytes,
        },
        "profile": outcome.profile,
    })
}

impl SessionManager {
    pub(crate) fn cmd_script_run_v2(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        self.require("read")?;
        let source = arg_str(args, "source")?.to_string();
        let dry_run = arg_bool(args, "dry_run", false);
        let options = script_options(args)?;
        let session = self.session_mut(session_id);
        let editor = session.editor_mut()?;
        let probe = editor.run_script_with_options(&source, true, &options)?;
        if dry_run || probe.edits_applied == 0 {
            return Ok(outcome_json(&probe, dry_run));
        }
        self.require("write")?;
        let session = self.session_mut(session_id);
        let outcome = session
            .editor_mut()?
            .run_script_with_options(&source, false, &options)?;
        self.record_script_batch(session_id, &source, outcome.edits_applied)?;
        let mut value = outcome_json(&outcome, false);
        value["state"] = self.state_json_for(session_id, false)?;
        self.emit(
            session_id,
            "state_changed",
            json!({"reason": "script_run", "edits": outcome.edits_applied}),
        );
        Ok(value)
    }

    /// Remember the batch a script just applied so a later
    /// `script_reload` can replace exactly that batch.
    fn record_script_batch(
        &mut self,
        session_id: &str,
        source: &str,
        edits_applied: usize,
    ) -> SessionResult<()> {
        let session = self.session_mut(session_id);
        let fingerprint = project_fingerprint(session)?;
        let undo_depth_after = session.editor()?.undo_depth();
        session.script_reload = Some(ScriptReloadState {
            source_sha256: sha256_hex(source.as_bytes()),
            edits_applied,
            undo_depth_after,
            project_fingerprint: fingerprint,
        });
        Ok(())
    }

    /// Hot reload (RM-1564): re-run a script replacing the
    /// previous script-applied batch, preserving session state
    /// (playhead, selection, jobs) untouched.
    ///
    /// Semantics: with no tracked batch this is `script_run`
    /// plus tracking (`mode: "initial"`). With a tracked batch
    /// whose undo depth + project fingerprint still match, the
    /// batch is undone, the new script runs against the
    /// pre-script project (so re-adding the same scene id
    /// works), and its edits land as one new atomic batch
    /// (`mode: "reloaded"`). If the new script fails after the
    /// undo, the previous batch is redone before the error
    /// returns — state is preserved, never half-reloaded. If
    /// anything else touched the project since the batch
    /// (edit, undo, redo, reopen), reload refuses with
    /// `conflict`; pass `reset: true` for the clear
    /// reset behavior: forget the tracked batch and run as a
    /// fresh `script_run` on the current project.
    pub(crate) fn cmd_script_reload(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        self.require("read")?;
        let source = arg_str(args, "source")?.to_string();
        if arg_bool(args, "dry_run", false) {
            return Err(invalid(
                "script_reload does not support dry_run; use script_run with dry_run=true to preview",
            ));
        }
        let reset = arg_bool(args, "reset", false);
        let options = script_options(args)?;
        let tracked = {
            let session = self.session_mut(session_id);
            session.editor()?;
            session.script_reload.clone()
        };
        let Some(previous) = tracked.filter(|_| !reset) else {
            // Initial load or explicit reset: fresh run + track.
            // Reset forgets the old batch first, so a zero-edit
            // reset script does not leave stale tracking behind.
            if reset {
                self.session_mut(session_id).script_reload = None;
            }
            let mut value = self.cmd_script_run_v2(session_id, args)?;
            value["reload"] = json!({
                "mode": if reset { "reset" } else { "initial" },
                "previous_edits": 0,
                "state_preserved": true,
            });
            return Ok(value);
        };
        // Staleness gate: the tracked batch must still be the
        // top undo step on an untouched project.
        {
            let session = self.session_mut(session_id);
            let editor = session.editor()?;
            if editor.undo_depth() != previous.undo_depth_after
                || project_fingerprint(session)? != previous.project_fingerprint
            {
                return Err(StructuredError::new(
                    "conflict",
                    "the project changed since the tracked script batch; reload would undo unrelated work",
                )
                .hint("pass reset=true to forget the tracked batch and run on the current project, or undo back to the script batch first")
                .details(json!({
                    "reason": "script_reload_stale",
                    "tracked_edits": previous.edits_applied,
                    "tracked_undo_depth": previous.undo_depth_after,
                    "undo_depth": editor.undo_depth(),
                })));
            }
        }
        if previous.edits_applied > 0 {
            // Undoing the previous batch is a write even when
            // the new script collects no edits.
            self.require("write")?;
            let session = self.session_mut(session_id);
            session.editor_mut()?.undo()?;
        }
        // Run against the pre-script project; on any failure
        // redo the previous batch so state is preserved.
        let run = (|| -> SessionResult<rm_editor_bridge::ScriptOutcome> {
            let session = self.session_mut(session_id);
            let probe = session
                .editor_mut()?
                .run_script_with_options(&source, true, &options)?;
            if probe.edits_applied == 0 {
                return Ok(probe);
            }
            self.require("write")?;
            let session = self.session_mut(session_id);
            Ok(session
                .editor_mut()?
                .run_script_with_options(&source, false, &options)?)
        })();
        let outcome = match run {
            Ok(outcome) => outcome,
            Err(error) => {
                if previous.edits_applied > 0 {
                    let session = self.session_mut(session_id);
                    if let Ok(editor) = session.editor_mut() {
                        let _ = editor.redo();
                    }
                }
                return Err(error);
            }
        };
        self.record_script_batch(session_id, &source, outcome.edits_applied)?;
        let mut value = outcome_json(&outcome, false);
        value["state"] = self.state_json_for(session_id, false)?;
        value["reload"] = json!({
            "mode": "reloaded",
            "previous_edits": previous.edits_applied,
            "previous_source_sha256": previous.source_sha256,
            "state_preserved": true,
        });
        self.emit(
            session_id,
            "state_changed",
            json!({"reason": "script_reload", "edits": outcome.edits_applied}),
        );
        Ok(value)
    }

    /// Diagnostics + symbols for agent tooling (RM-1148).
    pub(crate) fn cmd_script_diagnostics(
        &mut self,
        _session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        self.require("read")?;
        let source = arg_str(args, "source")?;
        Ok(json!({
            "diagnostics": rm_script::diagnostics(source),
            "symbols": rm_script::document_symbols(source),
            "language_version": rm_script::LANGUAGE_VERSION,
            "bytecode_version": rm_script::BYTECODE_VERSION,
        }))
    }

    /// Compile to bytecode and return the disassembly.
    pub(crate) fn cmd_script_compile(
        &mut self,
        _session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        self.require("read")?;
        let source = arg_str(args, "source")?;
        let chunk = rm_script::compile(source)
            .map_err(|e| StructuredError::new("script_error", e.to_string()))?;
        Ok(json!({
            "bytecode_version": chunk.bytecode_version,
            "instructions": chunk.code.len(),
            "disassembly": rm_script::disassemble(&chunk),
        }))
    }

    pub(crate) fn cmd_script_debug_start(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        self.require("read")?;
        let source = arg_str(args, "source")?.to_string();
        let breakpoints: Vec<u32> = args
            .get("breakpoints")
            .and_then(Value::as_array)
            .map(|items| {
                items
                    .iter()
                    .filter_map(|v| v.as_u64().map(|n| n as u32))
                    .collect()
            })
            .unwrap_or_default();
        let options = script_options(args)?;
        let host = {
            let session = self.session_mut(session_id);
            session.editor()?.script_host()
        };
        let debug = rm_script::DebugSession::start(&source, host, &options, &breakpoints)
            .map_err(|e| StructuredError::new("script_error", e.to_string()))?;
        self.next_debug += 1;
        let debug_id = format!("debug-{}", self.next_debug);
        let state = debug.state();
        self.debug_sessions
            .insert(debug_id.clone(), (session_id.to_string(), debug));
        Ok(json!({"debug_id": debug_id, "state": state}))
    }

    fn debug_session_mut(&mut self, args: &Value) -> SessionResult<&mut rm_script::DebugSession> {
        let debug_id = arg_str(args, "debug_id")?;
        self.debug_sessions
            .get_mut(debug_id)
            .map(|(_, debug)| debug)
            .ok_or_else(|| {
                StructuredError::new(
                    "unknown_debug_session",
                    format!("no debug session '{debug_id}'"),
                )
                .hint("start one with script_debug_start")
            })
    }

    pub(crate) fn cmd_script_debug_step(
        &mut self,
        _session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        self.require("read")?;
        let mode = arg_str_opt(args, "mode").unwrap_or("over");
        let debug = self.debug_session_mut(args)?;
        let state = match mode {
            "into" => debug.step_into(),
            "over" => debug.step_over(),
            "out" => debug.step_out(),
            "continue" => debug.continue_run(),
            other => {
                return Err(invalid(format!(
                    "unknown step mode '{other}' (expected into, over, out, continue)"
                )))
            }
        };
        Ok(json!({"state": state}))
    }

    pub(crate) fn cmd_script_debug_state(
        &mut self,
        _session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        self.require("read")?;
        if let Some(breakpoints) = args.get("breakpoints").and_then(Value::as_array) {
            let lines: Vec<u32> = breakpoints
                .iter()
                .filter_map(|v| v.as_u64().map(|n| n as u32))
                .collect();
            self.debug_session_mut(args)?.set_breakpoints(&lines);
        }
        let debug = self.debug_session_mut(args)?;
        Ok(json!({"state": debug.state()}))
    }

    pub(crate) fn cmd_script_debug_watch(
        &mut self,
        _session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        self.require("read")?;
        let expression = arg_str(args, "expression")?.to_string();
        let debug = self.debug_session_mut(args)?;
        let value = debug
            .watch(&expression)
            .map_err(|e| StructuredError::new("script_error", e))?;
        Ok(json!({"expression": expression, "value": value}))
    }

    /// Stop a debug session. With `apply: true` and a finished
    /// run, collected edits land as one atomic batch (write
    /// capability required).
    pub(crate) fn cmd_script_debug_stop(
        &mut self,
        _session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        self.require("read")?;
        let debug_id = arg_str(args, "debug_id")?.to_string();
        let apply = arg_bool(args, "apply", false);
        let (owner_session, debug) = self.debug_sessions.remove(&debug_id).ok_or_else(|| {
            StructuredError::new(
                "unknown_debug_session",
                format!("no debug session '{debug_id}'"),
            )
        })?;
        let state = debug.state();
        let mut edits_applied = 0usize;
        if apply {
            if let Some(run) = &state.run {
                if !run.edits.is_empty() {
                    self.require("write")?;
                    let session = self.session_mut(&owner_session);
                    edits_applied = session.editor_mut()?.apply_script_edits(&run.edits)?;
                    // The debug session itself is not journaled
                    // (not replayable), but its applied edits
                    // are, as the equivalent edit batch, so
                    // crash recovery keeps them.
                    self.append_journal(
                        &owner_session,
                        "edit_apply_batch",
                        &json!({"session_id": owner_session, "edits": run.edits}),
                    )?;
                    self.emit(
                        &owner_session,
                        "state_changed",
                        json!({"reason": "script_debug_apply", "edits": edits_applied}),
                    );
                }
            }
        }
        Ok(json!({
            "debug_id": debug_id,
            "state": state,
            "edits_applied": edits_applied,
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn manager() -> SessionManager {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        SessionManager::new(SessionConfig::new(root)).expect("manager")
    }

    fn open_cube(mgr: &mut SessionManager) {
        mgr.dispatch(
            "project_open",
            &json!({"path": "projects/examples/spinning-cube"}),
        )
        .expect("open");
    }

    #[test]
    fn script_run_options_capabilities_and_profile() {
        let mut mgr = manager();
        open_cube(&mut mgr);
        let outcome = mgr
            .dispatch(
                "script_run",
                &json!({
                    "source": "fn hot(n) { let t = 0; for i in range(n) { t += i; } return t; } hot(20);",
                    "profile": true,
                }),
            )
            .expect("profiled run");
        assert_eq!(outcome["engine"], "vm");
        assert_eq!(outcome["output"], 190.0);
        assert!(outcome["profile"]["instructions"].as_u64().unwrap_or(0) > 0);
        assert!(outcome["usage"]["instructions"].as_u64().unwrap_or(0) > 0);

        // Capability narrowing denies edit collection.
        let err = mgr
            .dispatch(
                "script_run",
                &json!({
                    "source": "add_scene({id: \"x\", duration_frames: 30});",
                    "dry_run": true,
                    "capabilities": ["read", "query"],
                }),
            )
            .expect_err("write capability denied");
        assert_eq!(err.code, "script_error");
        assert!(err.message.contains("write"), "{}", err.message);

        // Interpreter engine selectable, same output.
        let outcome = mgr
            .dispatch(
                "script_run",
                &json!({"source": "1 + 2;", "engine": "interpreter"}),
            )
            .expect("interp run");
        assert_eq!(outcome["engine"], "interpreter");
        assert_eq!(outcome["output"], 3.0);

        // Diagnostics + compile tools.
        let diag = mgr
            .dispatch("script_diagnostics", &json!({"source": "add_scnee({});"}))
            .expect("diagnostics");
        assert_eq!(diag["diagnostics"][0]["code"], "rmscript.unknown-function");
        let compiled = mgr
            .dispatch("script_compile", &json!({"source": "let x = 1 + 2; x;"}))
            .expect("compile");
        assert!(compiled["disassembly"]
            .as_str()
            .unwrap_or_default()
            .contains("Binary(Add)"));
    }

    #[test]
    fn script_debug_session_breakpoint_watch_apply() {
        let mut mgr = manager();
        open_cube(&mut mgr);
        let source = "let total = 0;\nfn add(n) {\n    let doubled = n * 2;\n    return doubled;\n}\ntotal = add(2);\nadd_scene({id: \"forest\", duration_frames: 90});\ntotal;\n";
        let started = mgr
            .dispatch(
                "script_debug_start",
                &json!({"source": source, "breakpoints": [4]}),
            )
            .expect("debug start");
        let debug_id = started["debug_id"].as_str().expect("debug id").to_string();
        assert_eq!(started["state"]["status"], "paused");

        let stepped = mgr
            .dispatch(
                "script_debug_step",
                &json!({"debug_id": debug_id, "mode": "continue"}),
            )
            .expect("continue to breakpoint");
        assert_eq!(stepped["state"]["line"], 4);
        assert_eq!(stepped["state"]["locals"]["n"], 2.0);

        let watch = mgr
            .dispatch(
                "script_debug_watch",
                &json!({"debug_id": debug_id, "expression": "doubled + n"}),
            )
            .expect("watch");
        assert_eq!(watch["value"], 6.0);

        let finished = mgr
            .dispatch(
                "script_debug_step",
                &json!({"debug_id": debug_id, "mode": "continue"}),
            )
            .expect("continue to finish");
        assert_eq!(finished["state"]["status"], "finished");
        assert_eq!(finished["state"]["output"], 4.0);
        assert_eq!(finished["state"]["edits_collected"], 1);

        let stopped = mgr
            .dispatch(
                "script_debug_stop",
                &json!({"debug_id": debug_id, "apply": true}),
            )
            .expect("stop + apply");
        assert_eq!(stopped["edits_applied"], 1);
        let state = mgr.dispatch("project_state", &json!({})).expect("state");
        assert_eq!(state["undo_depth"], 1);
    }

    fn project_text(mgr: &mut SessionManager) -> String {
        mgr.dispatch("project_state", &json!({"mode": "full"}))
            .expect("state")
            .to_string()
    }

    #[test]
    fn script_reload_replaces_previous_batch_preserving_session() {
        let mut mgr = manager();
        open_cube(&mut mgr);
        // Initial load via script_run is tracked.
        let first = mgr
            .dispatch(
                "script_run",
                &json!({"source": "add_scene({id: \"forest\", duration_frames: 90});"}),
            )
            .expect("initial script");
        assert_eq!(first["edits_applied"], 1);
        assert!(project_text(&mut mgr).contains("forest"));
        mgr.dispatch("playhead_set", &json!({"frame": 5}))
            .expect("playhead");

        // Reload replaces the batch: same scene id re-added with
        // new parameters, still exactly one undo step, playhead
        // untouched.
        let reloaded = mgr
            .dispatch(
                "script_reload",
                &json!({"source": "add_scene({id: \"forest\", duration_frames: 120});"}),
            )
            .expect("reload");
        assert_eq!(reloaded["reload"]["mode"], "reloaded");
        assert_eq!(reloaded["reload"]["previous_edits"], 1);
        assert_eq!(reloaded["edits_applied"], 1);
        assert_eq!(reloaded["state"]["undo_depth"], 1);
        assert_eq!(reloaded["state"]["playhead_frame"], 5);

        // Zero-edit reload removes the previous batch cleanly.
        let cleared = mgr
            .dispatch("script_reload", &json!({"source": "1 + 1;"}))
            .expect("zero-edit reload");
        assert_eq!(cleared["reload"]["mode"], "reloaded");
        assert_eq!(cleared["edits_applied"], 0);
        assert_eq!(cleared["state"]["undo_depth"], 0);
        assert!(!project_text(&mut mgr).contains("forest"));

        // Reload with nothing tracked is an initial load.
        let mut fresh = manager();
        open_cube(&mut fresh);
        let initial = fresh
            .dispatch(
                "script_reload",
                &json!({"source": "add_scene({id: \"lake\", duration_frames: 60});"}),
            )
            .expect("initial reload");
        assert_eq!(initial["reload"]["mode"], "initial");
        assert!(project_text(&mut fresh).contains("lake"));
    }

    #[test]
    fn script_reload_stale_refuses_and_reset_recovers() {
        let mut mgr = manager();
        open_cube(&mut mgr);
        mgr.dispatch(
            "script_reload",
            &json!({"source": "add_scene({id: \"forest\", duration_frames: 90});"}),
        )
        .expect("initial");
        // Intervening undo makes the tracked batch stale.
        mgr.dispatch("undo", &json!({})).expect("undo");
        let err = mgr
            .dispatch(
                "script_reload",
                &json!({"source": "add_scene({id: \"lake\", duration_frames: 60});"}),
            )
            .expect_err("stale reload refused");
        assert_eq!(err.code, "conflict");
        assert_eq!(err.details["reason"], "script_reload_stale");
        // Clear reset behavior: forget tracking, run fresh.
        let reset = mgr
            .dispatch(
                "script_reload",
                &json!({"source": "add_scene({id: \"lake\", duration_frames: 60});", "reset": true}),
            )
            .expect("reset reload");
        assert_eq!(reset["reload"]["mode"], "reset");
        assert!(project_text(&mut mgr).contains("lake"));
    }

    #[test]
    fn script_reload_failure_restores_previous_batch() {
        let mut mgr = manager();
        open_cube(&mut mgr);
        mgr.dispatch(
            "script_reload",
            &json!({"source": "add_scene({id: \"forest\", duration_frames: 90});"}),
        )
        .expect("initial");
        let err = mgr
            .dispatch("script_reload", &json!({"source": "no_such_fn();"}))
            .expect_err("bad script");
        assert_eq!(err.code, "script_error");
        // Previous batch redone: forest is back, one undo step,
        // and a corrected reload still works afterwards.
        assert!(project_text(&mut mgr).contains("forest"));
        let state = mgr.dispatch("project_state", &json!({})).expect("state");
        assert_eq!(state["undo_depth"], 1);
        let reloaded = mgr
            .dispatch(
                "script_reload",
                &json!({"source": "add_scene({id: \"lake\", duration_frames: 60});"}),
            )
            .expect("reload after failure");
        assert_eq!(reloaded["reload"]["mode"], "reloaded");
        let text = project_text(&mut mgr);
        assert!(text.contains("lake") && !text.contains("forest"));
    }
}
