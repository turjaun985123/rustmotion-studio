//! RMScript — the deterministic scripting language for RustMotion
//! scene construction (Plan 2, RM-1051..RM-1100).
//!
//! Design rules, enforced by construction:
//! - **Deterministic.** No wall clock, no ambient randomness
//!   (seeded `random(seed, index)` only), record iteration is
//!   sorted (BTreeMap), and every run of the same script against
//!   the same host state produces the same edits and output.
//! - **Capability-scoped.** Scripts have no filesystem, network,
//!   process, or environment access. The only effects are typed
//!   Edit JSON values collected through scene builtins and read
//!   queries answered by the [`ScriptHost`]; the host applies the
//!   edits through the normal validated, undoable, audit-logged
//!   session path. A script cannot bypass validation.
//! - **Resource-bounded.** Step budget, call-depth limit, and a
//!   wall-clock deadline are checked during interpretation.
//! - **Span-precise errors.** Every error carries a source span
//!   (line/column) plus the offending source line.

mod builtins;
mod interp;
mod lexer;
mod parser;

use std::collections::BTreeMap;
use std::fmt;
use std::rc::Rc;

pub use builtins::builtin_names;

/// A source span: byte offsets plus 1-based line/column of the
/// start. Columns count Unicode scalar values, so Bangla text
/// before an error does not skew the reported column.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
pub struct Span {
    pub start: usize,
    pub end: usize,
    pub line: u32,
    pub col: u32,
}

impl Span {
    pub fn new(start: usize, end: usize, line: u32, col: u32) -> Span {
        Span {
            start,
            end,
            line,
            col,
        }
    }
}

/// Error kinds, stable for tooling.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ErrorKind {
    Lex,
    Parse,
    Type,
    Name,
    Arity,
    Runtime,
    Budget,
    Host,
}

/// One script error with span and source snippet.
#[derive(Debug, Clone, serde::Serialize)]
pub struct ScriptError {
    pub kind: ErrorKind,
    pub message: String,
    pub span: Option<Span>,
    /// The full source line containing the span, when known.
    pub snippet: Option<String>,
    /// "did you mean" suggestion for unknown names, when close.
    pub suggestion: Option<String>,
}

impl ScriptError {
    pub fn new(kind: ErrorKind, message: impl Into<String>, span: Option<Span>) -> ScriptError {
        ScriptError {
            kind,
            message: message.into(),
            span,
            snippet: None,
            suggestion: None,
        }
    }

    pub fn with_snippet(mut self, source: &str) -> ScriptError {
        if let Some(span) = self.span {
            self.snippet = source
                .lines()
                .nth((span.line.saturating_sub(1)) as usize)
                .map(|l| l.trim_end().to_string());
        }
        self
    }
}

impl fmt::Display for ScriptError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.span {
            Some(span) => write!(f, "{}:{}: {}", span.line, span.col, self.message)?,
            None => write!(f, "{}", self.message)?,
        }
        if let Some(s) = &self.suggestion {
            write!(f, " (did you mean '{s}'?)")?;
        }
        if let Some(snippet) = &self.snippet {
            write!(f, "\n  {snippet}")?;
            if let Some(span) = self.span {
                let pad: String = snippet
                    .chars()
                    .take((span.col.saturating_sub(1)) as usize)
                    .map(|c| if c == '\t' { '\t' } else { ' ' })
                    .collect();
                write!(f, "\n  {pad}^")?;
            }
        }
        Ok(())
    }
}

impl std::error::Error for ScriptError {}

pub type ScriptResult<T> = Result<T, ScriptError>;

/// A runtime value. Records iterate in sorted key order.
#[derive(Debug, Clone)]
pub enum Value {
    Null,
    Bool(bool),
    Number(f64),
    String(String),
    Vec3([f64; 3]),
    Quat([f64; 4]),
    Color([f64; 4]),
    /// Seconds. Written `2s`, `500ms`; frames via `frames(d, fps)`.
    Duration(f64),
    /// Degrees. Written `45deg`.
    Angle(f64),
    List(Vec<Value>),
    Record(BTreeMap<String, Value>),
    Function(Rc<Function>),
    Builtin(&'static str),
}

#[derive(Debug)]
pub struct Function {
    pub name: String,
    pub params: Vec<String>,
    pub body: Rc<Vec<parser::Stmt>>,
    pub captured: Vec<(String, Value)>,
    pub doc: Option<String>,
}

impl Value {
    pub fn type_name(&self) -> &'static str {
        match self {
            Value::Null => "null",
            Value::Bool(_) => "bool",
            Value::Number(_) => "number",
            Value::String(_) => "string",
            Value::Vec3(_) => "vec3",
            Value::Quat(_) => "quat",
            Value::Color(_) => "color",
            Value::Duration(_) => "duration",
            Value::Angle(_) => "angle",
            Value::List(_) => "list",
            Value::Record(_) => "record",
            Value::Function(_) | Value::Builtin(_) => "function",
        }
    }

    pub fn truthy(&self) -> bool {
        match self {
            Value::Null => false,
            Value::Bool(b) => *b,
            Value::Number(n) => *n != 0.0,
            Value::String(s) => !s.is_empty(),
            _ => true,
        }
    }

    /// Human display used by interpolation, `log`, and `str()`.
    pub fn display(&self) -> String {
        match self {
            Value::Null => "null".to_string(),
            Value::Bool(b) => b.to_string(),
            Value::Number(n) => fmt_number(*n),
            Value::String(s) => s.clone(),
            Value::Vec3(v) => format!(
                "vec3({}, {}, {})",
                fmt_number(v[0]),
                fmt_number(v[1]),
                fmt_number(v[2])
            ),
            Value::Quat(q) => format!(
                "quat({}, {}, {}, {})",
                fmt_number(q[0]),
                fmt_number(q[1]),
                fmt_number(q[2]),
                fmt_number(q[3])
            ),
            Value::Color(c) => format!(
                "color({}, {}, {}, {})",
                fmt_number(c[0]),
                fmt_number(c[1]),
                fmt_number(c[2]),
                fmt_number(c[3])
            ),
            Value::Duration(s) => format!("{}s", fmt_number(*s)),
            Value::Angle(d) => format!("{}deg", fmt_number(*d)),
            Value::List(items) => {
                let parts: Vec<String> = items.iter().map(|v| v.display()).collect();
                format!("[{}]", parts.join(", "))
            }
            Value::Record(map) => {
                let parts: Vec<String> = map
                    .iter()
                    .map(|(k, v)| format!("{k}: {}", v.display()))
                    .collect();
                format!("{{{}}}", parts.join(", "))
            }
            Value::Function(f) => format!("<fn {}>", f.name),
            Value::Builtin(name) => format!("<builtin {name}>"),
        }
    }

    /// JSON projection for host boundaries (script output, edit
    /// records). Functions project to their display string.
    pub fn to_json(&self) -> serde_json::Value {
        match self {
            Value::Null => serde_json::Value::Null,
            Value::Bool(b) => serde_json::json!(b),
            Value::Number(n) => serde_json::json!(n),
            Value::String(s) => serde_json::json!(s),
            Value::Vec3(v) => serde_json::json!({"x": v[0], "y": v[1], "z": v[2]}),
            Value::Quat(q) => serde_json::json!({"x": q[0], "y": q[1], "z": q[2], "w": q[3]}),
            Value::Color(c) => serde_json::json!({"r": c[0], "g": c[1], "b": c[2], "a": c[3]}),
            Value::Duration(s) => serde_json::json!({"duration_seconds": s}),
            Value::Angle(d) => serde_json::json!({"angle_degrees": d}),
            Value::List(items) => {
                serde_json::Value::Array(items.iter().map(|v| v.to_json()).collect())
            }
            Value::Record(map) => {
                let mut obj = serde_json::Map::new();
                for (k, v) in map {
                    obj.insert(k.clone(), v.to_json());
                }
                serde_json::Value::Object(obj)
            }
            Value::Function(_) | Value::Builtin(_) => serde_json::json!(self.display()),
        }
    }

    pub fn from_json(value: &serde_json::Value) -> Value {
        match value {
            serde_json::Value::Null => Value::Null,
            serde_json::Value::Bool(b) => Value::Bool(*b),
            serde_json::Value::Number(n) => Value::Number(n.as_f64().unwrap_or(0.0)),
            serde_json::Value::String(s) => Value::String(s.clone()),
            serde_json::Value::Array(items) => {
                Value::List(items.iter().map(Value::from_json).collect())
            }
            serde_json::Value::Object(map) => Value::Record(
                map.iter()
                    .map(|(k, v)| (k.clone(), Value::from_json(v)))
                    .collect(),
            ),
        }
    }
}

pub fn fmt_number(n: f64) -> String {
    if n == n.trunc() && n.abs() < 1e15 {
        format!("{}", n as i64)
    } else {
        let s = format!("{n:.6}");
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

/// The host a script runs against. The host answers read queries
/// (state/scene/timeline summaries) and receives the collected
/// typed edits after a successful run; it never gives the script
/// direct filesystem or process access.
pub trait ScriptHost {
    /// Answer a named read query: "state", "scene_summary",
    /// "timeline_summary", "validate". Unknown names error.
    fn query(&mut self, name: &str) -> Result<serde_json::Value, String>;
}

/// A host with no project: queries error, edits still collect.
/// Used by `rustmotion script run --dry-run` without a project
/// and by language tests.
pub struct NullHost;

impl ScriptHost for NullHost {
    fn query(&mut self, name: &str) -> Result<serde_json::Value, String> {
        Err(format!("query '{name}' needs an open project"))
    }
}

/// Resource limits for one run.
#[derive(Debug, Clone)]
pub struct Limits {
    /// Interpreter steps (statements + expressions + loop turns).
    pub max_steps: u64,
    pub max_call_depth: usize,
    /// Wall-clock deadline in milliseconds; 0 disables. Checked
    /// every 1024 steps so a runaway loop still stops.
    pub deadline_ms: u64,
    /// Cap on collected edits per run.
    pub max_edits: usize,
    /// Cap on log lines kept.
    pub max_logs: usize,
}

impl Default for Limits {
    fn default() -> Limits {
        Limits {
            max_steps: 1_000_000,
            max_call_depth: 128,
            deadline_ms: 10_000,
            max_edits: 10_000,
            max_logs: 1_000,
        }
    }
}

/// Result of a successful run.
#[derive(Debug, Clone, serde::Serialize)]
pub struct ScriptRun {
    /// Value of the last expression statement, or `return` value.
    pub output: serde_json::Value,
    pub logs: Vec<String>,
    /// Typed Edit JSON values in call order, ready for the
    /// session's atomic batch application.
    pub edits: Vec<serde_json::Value>,
    pub steps: u64,
}

/// Parse + run `source` against `host`.
pub fn run(source: &str, host: &mut dyn ScriptHost, limits: &Limits) -> ScriptResult<ScriptRun> {
    let program = parser::parse(source).map_err(|e| e.with_snippet(source))?;
    let mut interp = interp::Interpreter::new(host, limits);
    interp
        .run_program(&program)
        .map_err(|e| e.with_snippet(source))
}

/// Parse only (syntax check + AST node count), for tooling.
pub fn check(source: &str) -> ScriptResult<usize> {
    let program = parser::parse(source).map_err(|e| e.with_snippet(source))?;
    Ok(program.node_count)
}

/// Format RMScript source: normalize indentation to 4 spaces per
/// brace depth, trim trailing whitespace, single trailing
/// newline. Deliberately conservative — it never rewrites tokens,
/// so strings and comments are preserved byte-for-byte.
pub fn format_source(source: &str) -> String {
    let mut out = String::new();
    let mut depth: i32 = 0;
    for raw in source.lines() {
        let line = raw.trim();
        if line.is_empty() {
            if !out.is_empty() && !out.ends_with("\n\n") {
                out.push('\n');
            }
            continue;
        }
        let mut line_depth = depth;
        if line.starts_with('}') || line.starts_with(']') || line.starts_with(')') {
            line_depth = (depth - 1).max(0);
        }
        for _ in 0..line_depth {
            out.push_str("    ");
        }
        out.push_str(line);
        out.push('\n');
        // Brace counting ignores strings/comments approximately:
        // strip string contents first.
        let stripped = strip_strings(line);
        for c in stripped.chars() {
            match c {
                '{' | '[' | '(' => depth += 1,
                '}' | ']' | ')' => depth = (depth - 1).max(0),
                _ => {}
            }
        }
    }
    if out.is_empty() {
        out.push('\n');
    }
    out
}

fn strip_strings(line: &str) -> String {
    let mut out = String::new();
    let mut chars = line.chars().peekable();
    let mut in_string = false;
    while let Some(c) = chars.next() {
        if in_string {
            if c == '\\' {
                chars.next();
            } else if c == '"' {
                in_string = false;
            }
        } else if c == '"' {
            in_string = true;
        } else if c == '/' && chars.peek() == Some(&'/') {
            break;
        } else {
            out.push(c);
        }
    }
    out
}

/// Lint: parse + report unknown top-level function calls against
/// the builtin table and locally defined functions. Returns
/// human-readable warnings; empty means clean.
pub fn lint(source: &str) -> Vec<String> {
    let program = match parser::parse(source) {
        Ok(p) => p,
        Err(e) => return vec![format!("error: {e}")],
    };
    let mut defined: Vec<String> = builtins::builtin_names()
        .iter()
        .map(|s| s.to_string())
        .collect();
    for stmt in &program.stmts {
        if let parser::StmtKind::FnDecl { name, .. } = &stmt.kind {
            defined.push(name.clone());
        }
        if let parser::StmtKind::Let { name, .. } = &stmt.kind {
            defined.push(name.clone());
        }
    }
    let mut warnings = Vec::new();
    let mut calls = Vec::new();
    for stmt in &program.stmts {
        parser::collect_calls_stmt(stmt, &mut calls);
    }
    for (name, span) in calls {
        if !defined.iter().any(|d| d == &name) {
            let suggestion = builtins::suggest(&name, &defined);
            match suggestion {
                Some(s) => warnings.push(format!(
                    "{}:{}: unknown function '{name}' (did you mean '{s}'?)",
                    span.line, span.col
                )),
                None => warnings.push(format!(
                    "{}:{}: unknown function '{name}'",
                    span.line, span.col
                )),
            }
        }
    }
    warnings
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run_ok(source: &str) -> ScriptRun {
        run(source, &mut NullHost, &Limits::default()).expect("script runs")
    }

    #[test]
    fn arithmetic_and_variables() {
        let r = run_ok("let x = 2 + 3 * 4; x;");
        assert_eq!(r.output, serde_json::json!(14.0));
    }

    #[test]
    fn functions_closures_and_loops() {
        let r = run_ok(
            "fn make_adder(n) { return fn(x) { return x + n; }; }
             let add5 = make_adder(5);
             let total = 0;
             for i in range(5) { total += add5(i); }
             total;",
        );
        // (5+0)+(5+1)+(5+2)+(5+3)+(5+4) = 35
        assert_eq!(r.output, serde_json::json!(35.0));
    }

    #[test]
    fn bangla_strings_and_interpolation() {
        let r = run_ok("let নাম = \"শিয়াল\"; \"আমি ${নাম}, বিশ্বাস করো!\";");
        assert_eq!(r.output, serde_json::json!("আমি শিয়াল, বিশ্বাস করো!"));
    }

    #[test]
    fn vec3_color_duration_angle() {
        let r = run_ok(
            "let v = vec3(3, 4, 0);
             let c = color(\"#ff8000\");
             [length(v), c.g, frames(2s, 30), radians(180deg) > 3.14];",
        );
        assert_eq!(
            r.output,
            serde_json::json!([5.0, 128.0 / 255.0, 60.0, true])
        );
    }

    #[test]
    fn records_lists_and_collections() {
        let r = run_ok(
            "let xs = map([1, 2, 3], fn(x) { return x * x; });
             let rec = {b: 2, a: 1};
             [xs, keys(rec), fold(xs, 0, fn(a, b) { return a + b; })];",
        );
        assert_eq!(
            r.output,
            serde_json::json!([[1.0, 4.0, 9.0], ["a", "b"], 14.0])
        );
    }

    #[test]
    fn seeded_random_is_reproducible() {
        let a = run_ok("[random(42, 0), random(42, 1), random(7, 0)];");
        let b = run_ok("[random(42, 0), random(42, 1), random(7, 0)];");
        assert_eq!(a.output, b.output);
        assert_ne!(a.output[0], a.output[2]);
    }

    #[test]
    fn scene_builtins_collect_edits() {
        let r = run_ok(
            "add_scene({id: \"forest\", duration_frames: 90});
             add_dialogue({scene: 1, character: \"fox\", text: \"ক্ষমা করো…\", start_frame: 10, duration_frames: 60});
             set_transition({after: 0, kind: \"fade\", duration_frames: 15});",
        );
        assert_eq!(r.edits.len(), 3);
        assert_eq!(r.edits[0]["type"], "addScene");
        assert_eq!(r.edits[1]["type"], "inScene");
        assert_eq!(r.edits[1]["edit"]["type"], "addDialogue");
        assert_eq!(r.edits[2]["kind"], "Fade");
    }

    #[test]
    fn syntax_error_has_span_and_snippet() {
        let err = run("let x = ;", &mut NullHost, &Limits::default()).unwrap_err();
        assert_eq!(err.kind, ErrorKind::Parse);
        assert_eq!(err.span.map(|s| s.line), Some(1));
        assert!(err.snippet.is_some());
    }

    #[test]
    fn type_error_and_unknown_name_suggestion() {
        let err = run("1 + true;", &mut NullHost, &Limits::default()).unwrap_err();
        assert_eq!(err.kind, ErrorKind::Type);
        let err = run("add_scnee({});", &mut NullHost, &Limits::default()).unwrap_err();
        assert_eq!(err.kind, ErrorKind::Name);
        assert_eq!(err.suggestion.as_deref(), Some("add_scene"));
    }

    #[test]
    fn step_budget_stops_runaway_loop() {
        let limits = Limits {
            max_steps: 10_000,
            ..Limits::default()
        };
        let err = run("while true { }", &mut NullHost, &limits).unwrap_err();
        assert_eq!(err.kind, ErrorKind::Budget);
    }

    #[test]
    fn recursion_depth_limited() {
        let err = run(
            "fn f(n) { return f(n + 1); } f(0);",
            &mut NullHost,
            &Limits::default(),
        )
        .unwrap_err();
        assert_eq!(err.kind, ErrorKind::Budget);
    }

    #[test]
    fn optional_chaining_and_null_coalesce() {
        let r = run_ok("let a = null; [a?.x ?? \"fallback\", {x: 3}?.x];");
        assert_eq!(r.output, serde_json::json!(["fallback", 3.0]));
    }

    #[test]
    fn format_and_lint() {
        let formatted = format_source("fn f() {\nreturn 1;\n}\n");
        assert!(formatted.contains("    return 1;"));
        assert!(lint("add_scene({id: \"x\", duration_frames: 10});").is_empty());
        assert_eq!(lint("nope();").len(), 1);
    }

    #[test]
    fn query_without_host_errors() {
        let err = run("state();", &mut NullHost, &Limits::default()).unwrap_err();
        assert_eq!(err.kind, ErrorKind::Host);
    }
}
