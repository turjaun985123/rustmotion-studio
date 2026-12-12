//! RMScript debugger (RM-1111..RM-1114).
//!
//! A `DebugSession` owns a paused VM plus its host. Execution
//! pauses before the first instruction of a breakpoint line or
//! when a step condition is met; state queries expose the
//! current span, call stack with source spans, visible locals,
//! logs, and collected edits so far. Watch expressions are
//! evaluated read-only: the write capability is revoked for
//! the duration, so a watch can never collect edits.
//!
//! The same session type backs the CLI (`script debug`), the
//! session commands (`script_debug_*`), and MCP tools.

use crate::vm::{compile_program, PauseSpec, StepKind, Vm, VmStatus};
use crate::{
    apply_header_directives, Capabilities, Options, ScriptError, ScriptHost, ScriptResult,
    ScriptRun, Value,
};
use std::collections::BTreeSet;

pub use crate::vm::StepKind as StepMode;

/// Serializable debugger state snapshot.
#[derive(Debug, Clone, serde::Serialize)]
pub struct DebugState {
    /// "paused", "finished", or "error".
    pub status: String,
    /// Pause reason: "breakpoint", "step", "start", "finished".
    pub reason: String,
    pub line: u32,
    pub col: u32,
    pub call_stack: Vec<String>,
    pub locals: serde_json::Value,
    pub output: serde_json::Value,
    pub logs: Vec<String>,
    pub edits_collected: usize,
    pub breakpoints: Vec<u32>,
    /// Present when finished: the completed run.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub run: Option<ScriptRun>,
    /// Present when status is "error".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

pub struct DebugSession {
    vm: Vm,
    host: Box<dyn ScriptHost + Send>,
    source: String,
    breakpoints: BTreeSet<u32>,
    status: String,
    reason: String,
    run: Option<ScriptRun>,
    error: Option<String>,
    started: bool,
}

impl DebugSession {
    /// Compile `source` and pause before its first instruction.
    pub fn start(
        source: &str,
        host: Box<dyn ScriptHost + Send>,
        options: &Options,
        breakpoints: &[u32],
    ) -> ScriptResult<DebugSession> {
        let mut options = options.clone();
        options.engine = crate::Engine::Vm;
        apply_header_directives(source, &mut options)?;
        let program = crate::parser::parse(source).map_err(|e| e.with_snippet(source))?;
        let chunk = compile_program(&program);
        let mut vm = Vm::new(&options);
        vm.push_main(chunk);
        Ok(DebugSession {
            vm,
            host,
            source: source.to_string(),
            breakpoints: breakpoints.iter().copied().collect(),
            status: "paused".to_string(),
            reason: "start".to_string(),
            run: None,
            error: None,
            started: false,
        })
    }

    pub fn set_breakpoints(&mut self, breakpoints: &[u32]) {
        self.breakpoints = breakpoints.iter().copied().collect();
    }

    pub fn breakpoints(&self) -> Vec<u32> {
        self.breakpoints.iter().copied().collect()
    }

    pub fn is_finished(&self) -> bool {
        self.status != "paused"
    }

    fn advance(&mut self, step: Option<StepKind>) -> DebugState {
        if self.is_finished() {
            return self.state();
        }
        let pause = PauseSpec {
            breakpoints: self.breakpoints.clone(),
            step,
            start_depth: self.vm.frame_depth(),
            start_line: self.vm.current_span().map(|s| s.line).unwrap_or(0),
            skip_first: self.started,
            suppress_breakpoint: if self.started {
                self.vm
                    .current_span()
                    .map(|span| (span.line, self.vm.frame_depth()))
            } else {
                None
            },
            stop_depth: None,
        };
        self.started = true;
        match self.vm.run_until(&mut *self.host, &pause) {
            Ok(VmStatus::Finished) => {
                self.status = "finished".to_string();
                self.reason = "finished".to_string();
                self.run = Some(self.vm.take_finished_run());
            }
            Ok(VmStatus::Paused { reason, .. }) => {
                self.status = "paused".to_string();
                self.reason = reason;
            }
            Err(error) => {
                self.status = "error".to_string();
                self.reason = "error".to_string();
                self.error = Some(error.with_snippet(&self.source).to_string());
            }
        }
        self.state()
    }

    /// Run to the next breakpoint or completion.
    pub fn continue_run(&mut self) -> DebugState {
        self.advance(None)
    }

    pub fn step_into(&mut self) -> DebugState {
        self.advance(Some(StepKind::Into))
    }

    pub fn step_over(&mut self) -> DebugState {
        self.advance(Some(StepKind::Over))
    }

    pub fn step_out(&mut self) -> DebugState {
        self.advance(Some(StepKind::Out))
    }

    pub fn state(&self) -> DebugState {
        let span = self.vm.current_span();
        DebugState {
            status: self.status.clone(),
            reason: self.reason.clone(),
            line: span.map(|s| s.line).unwrap_or(0),
            col: span.map(|s| s.col).unwrap_or(0),
            call_stack: self.vm.call_stack(),
            locals: self.vm.locals_json(),
            output: if let Some(run) = &self.run {
                run.output.clone()
            } else {
                self.vm.output_so_far()
            },
            logs: if let Some(run) = &self.run {
                run.logs.clone()
            } else {
                self.vm.logs.clone()
            },
            edits_collected: if let Some(run) = &self.run {
                run.edits.len()
            } else {
                self.vm.edits.len()
            },
            breakpoints: self.breakpoints(),
            run: self.run.clone(),
            error: self.error.clone(),
        }
    }

    /// Evaluate a watch expression in the innermost frame's
    /// scope, read-only (write capability revoked; RM-1113).
    pub fn watch(&mut self, expression: &str) -> Result<serde_json::Value, String> {
        if self.is_finished() {
            return Err("debug session is finished".to_string());
        }
        let source = format!("return {expression};");
        let program =
            crate::parser::parse(&source).map_err(|e| format!("watch expression: {e}"))?;
        let chunk = compile_program(&program);
        let saved = *self.vm.capabilities();
        let mut read_only = saved;
        read_only.write = false;
        read_only.export = false;
        self.vm.set_capabilities(read_only);
        let result = self.vm.eval_watch(chunk, &mut *self.host);
        self.vm.set_capabilities(saved);
        result
            .map(|value: Value| value.to_json())
            .map_err(|e: ScriptError| e.to_string())
    }

    /// Capabilities currently granted to the debugged script.
    pub fn capabilities(&self) -> Capabilities {
        *self.vm.capabilities()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::NullHost;

    const SOURCE: &str = "let total = 0;\nfn add(n) {\n    total += n;\n    return total;\n}\nfor i in range(3) {\n    add(i);\n}\ntotal;\n";

    #[test]
    fn breakpoint_step_watch_continue() {
        let mut session =
            DebugSession::start(SOURCE, Box::new(NullHost), &Options::default(), &[3])
                .expect("debug start");
        let state = session.continue_run();
        assert_eq!(state.status, "paused", "error: {:?}", state.error);
        assert_eq!(state.reason, "breakpoint");
        assert_eq!(state.line, 3);
        assert_eq!(state.locals["n"], serde_json::json!(0.0));
        assert!(state.call_stack.iter().any(|f| f.contains("add")));
        // Watch is read-only and sees locals.
        assert_eq!(
            session.watch("total + n").expect("watch"),
            serde_json::json!(0.0)
        );
        assert!(session.watch("add_scene({id: \"x\"})").is_err());
        let state = session.step_over();
        assert_eq!(state.status, "paused");
        assert_eq!(state.line, 4);
        let state = session.step_out();
        assert_eq!(state.status, "paused");
        // Next breakpoint hit: second add() call.
        let state = session.continue_run();
        assert_eq!(state.line, 3);
        assert_eq!(state.locals["n"], serde_json::json!(1.0));
        session.set_breakpoints(&[]);
        let state = session.continue_run();
        assert_eq!(state.status, "finished");
        // Closures capture by value: add() mutates its captured
        // copy of total, so the outer total stays 0. Both
        // engines agree (differential corpus covers this).
        assert_eq!(state.output, serde_json::json!(0.0));
        assert!(state.run.is_some());
    }

    #[test]
    fn step_into_enters_function() {
        let mut session = DebugSession::start(SOURCE, Box::new(NullHost), &Options::default(), &[])
            .expect("debug start");
        // Step until inside add() (line 3) or finished.
        let mut state = session.state();
        for _ in 0..40 {
            state = session.step_into();
            if state.line == 3 || state.status != "paused" {
                break;
            }
        }
        assert_eq!(state.line, 3);
        assert!(state.call_stack.len() >= 2);
    }
}
