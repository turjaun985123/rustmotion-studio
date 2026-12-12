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
        let mut value = outcome_json(&outcome, false);
        value["state"] = self.state_json_for(session_id, false)?;
        self.emit(
            session_id,
            "state_changed",
            json!({"reason": "script_run", "edits": outcome.edits_applied}),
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
}
