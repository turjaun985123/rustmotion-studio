//! RMScript REPL session (RM-1117).
//!
//! Bindings persist across inputs; each input compiles to its
//! own chunk and runs on the VM inside the session's capability
//! scope and limits. Edits and logs accumulate across inputs
//! and are reported per input. Multi-line input is detected by
//! brace balance and unterminated strings, so the CLI can keep
//! reading until the chunk is complete.

use crate::vm::{compile_program, Vm};
use crate::{Options, ScriptHost, ScriptResult, ScriptRun, Value};
use std::collections::BTreeMap;

pub struct ReplSession {
    options: Options,
    globals: BTreeMap<String, Value>,
    inputs: usize,
}

impl ReplSession {
    pub fn new(options: &Options) -> ReplSession {
        ReplSession {
            options: options.clone(),
            globals: BTreeMap::new(),
            inputs: 0,
        }
    }

    pub fn inputs(&self) -> usize {
        self.inputs
    }

    /// Names currently bound in the REPL scope (sorted).
    pub fn binding_names(&self) -> Vec<String> {
        self.globals.keys().cloned().collect()
    }

    /// Evaluate one complete input. A trailing expression
    /// without `;` is accepted and its value reported, REPL
    /// style; statements otherwise follow RMScript syntax.
    pub fn eval(&mut self, input: &str, host: &mut dyn ScriptHost) -> ScriptResult<ScriptRun> {
        let source = normalize_input(input);
        let program = crate::parser::parse(&source).map_err(|e| e.with_snippet(&source))?;
        let chunk = compile_program(&program);
        let mut vm = Vm::new(&self.options);
        let (run, globals) = vm.run_with_globals(chunk, self.globals.clone(), host)?;
        self.globals = globals;
        self.inputs += 1;
        Ok(run)
    }

    /// True when `input` looks incomplete (unbalanced braces,
    /// brackets, parens, or an unterminated string) and the
    /// REPL should read another line.
    pub fn is_incomplete(input: &str) -> bool {
        let mut depth = 0i32;
        let mut chars = input.chars().peekable();
        let mut in_string = false;
        while let Some(c) = chars.next() {
            if in_string {
                if c == '\\' {
                    chars.next();
                } else if c == '"' {
                    in_string = false;
                }
                continue;
            }
            match c {
                '"' => in_string = true,
                '/' if chars.peek() == Some(&'/') => {
                    for next in chars.by_ref() {
                        if next == '\n' {
                            break;
                        }
                    }
                }
                '{' | '[' | '(' => depth += 1,
                '}' | ']' | ')' => depth -= 1,
                _ => {}
            }
        }
        in_string || depth > 0
    }
}

/// Accept a bare trailing expression: when the input does not
/// parse as statements, retry with a semicolon appended. The
/// original parse error wins when both fail.
fn normalize_input(input: &str) -> String {
    let trimmed = input.trim();
    if crate::parser::parse(trimmed).is_ok() {
        return trimmed.to_string();
    }
    let with_semicolon = format!("{trimmed};");
    if crate::parser::parse(&with_semicolon).is_ok() {
        return with_semicolon;
    }
    trimmed.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::NullHost;

    #[test]
    fn bindings_persist_across_inputs() {
        let mut repl = ReplSession::new(&Options::default());
        let mut host = NullHost;
        repl.eval("let x = 40;", &mut host).expect("let");
        let run = repl.eval("x + 2", &mut host).expect("expr");
        assert_eq!(run.output, serde_json::json!(42.0));
        assert_eq!(repl.binding_names(), vec!["x".to_string()]);
        repl.eval("fn double(n) { return n * 2; }", &mut host)
            .expect("fn");
        let run = repl.eval("double(x);", &mut host).expect("call");
        assert_eq!(run.output, serde_json::json!(80.0));
    }

    #[test]
    fn incomplete_detection() {
        assert!(ReplSession::is_incomplete("fn f() {"));
        assert!(ReplSession::is_incomplete("let s = \"abc"));
        assert!(!ReplSession::is_incomplete("let x = {a: 1};"));
        assert!(!ReplSession::is_incomplete("// { comment\n1;"));
    }

    #[test]
    fn repl_respects_capabilities() {
        let mut options = Options::default();
        options.capabilities.write = false;
        let mut repl = ReplSession::new(&options);
        let err = repl
            .eval(
                "add_scene({id: \"x\", duration_frames: 10});",
                &mut NullHost,
            )
            .unwrap_err();
        assert_eq!(err.kind, crate::ErrorKind::Capability);
    }
}
