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

/// Monotonic clock for engine deadlines/profiling (RM-1134).
/// `std::time::Instant` panics on wasm32-unknown-unknown, so on
/// that target elapsed time reports 0 and the step budget is the
/// binding resource limit (deadline_ms cannot fire in-browser;
/// the host startup budget covers wall time there).
#[derive(Debug, Clone, Copy)]
pub(crate) struct EngineClock {
    #[cfg(not(target_arch = "wasm32"))]
    started: std::time::Instant,
}

impl EngineClock {
    pub(crate) fn now() -> Self {
        EngineClock {
            #[cfg(not(target_arch = "wasm32"))]
            started: std::time::Instant::now(),
        }
    }
    pub(crate) fn elapsed_ms(&self) -> u64 {
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.started.elapsed().as_millis() as u64
        }
        #[cfg(target_arch = "wasm32")]
        {
            0
        }
    }
}

mod analysis;
mod builtins;
mod debug;
mod interp;
mod lexer;
mod package;
mod parser;
mod repl;
mod vm;

// Phase B wiring: mega write-all modules (docs/mega/*-cells.md).
pub mod pack_compiler;
pub mod pack_debug;
pub mod pack_lsp;
pub mod pack_reactive;
pub mod pack_sandbox;
pub mod pack_scene;
pub mod pack_stdlib;
pub mod pack_types;

// Phase C wiring: pack builtin registration (docs/mega/c-scriptweb-cells.md).
pub mod builtin_pack_registry;
pub mod builtin_pack_scene;
pub mod builtin_pack_stdlib;

// Fix-phase Domain B wiring (RMScript RM-3001..4000): Phase H
// per-workstream proof (`proof_b_*`, docs/mega/h-b-cells.md),
// write-all remaining cells (`write_b_*`, docs/mega/w-b-cells.md),
// and the reachable registry over both. Counting decisions live
// in docs/mega/fix-b-audit.md; wiring alone counts nothing.
pub mod adopt_b_surfaces;
pub mod adopt_b_wave3;
pub mod domain_b_registry;
pub mod proof_b_catalog;
pub mod proof_b_core;
pub mod proof_b_runtime;
pub mod proof_b_tools;
pub mod write_b_catalog;
pub mod write_b_core;
pub mod write_b_ops;
pub mod write_b_runtime;
pub mod write_b_tools;

use std::collections::BTreeMap;
use std::fmt;
use std::sync::Arc;

pub use analysis::{
    builtin_doc, completions, definition, diagnostics, document_symbols, hover, references,
    word_at, Completion, Diagnostic, Symbol,
};
pub use builtins::{all_builtin_names, builtin_capability, builtin_names};
pub use debug::{DebugSession, DebugState, StepMode};
pub use package::{
    checksum_source, compare_versions, lockfile_from, parse_manifest, resolve, scan_registry,
    verify_lockfile, version_satisfies, LockedPackage, Lockfile, PackageManifest, ResolvedPackage,
};
pub use repl::ReplSession;
pub use vm::{compile, disassemble, Chunk, Profile, BYTECODE_VERSION};

/// RMScript language version (RM-1132). The bytecode format and
/// standard library version independently; see docs/RMSCRIPT.md
/// for the compatibility rules.
pub const LANGUAGE_VERSION: &str = "1.0";
pub const STDLIB_VERSION: &str = "1.0";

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
    Capability,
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
    /// Call-stack trace (innermost last) connecting a VM or
    /// interpreter fault to the functions and spans that led to
    /// it (RM-1142). Empty for parse/lex errors.
    #[serde(default, skip_serializing_if = "trace_is_empty")]
    pub trace: Box<Vec<String>>,
}

impl ScriptError {
    pub fn new(kind: ErrorKind, message: impl Into<String>, span: Option<Span>) -> ScriptError {
        ScriptError {
            kind,
            message: message.into(),
            span,
            snippet: None,
            suggestion: None,
            trace: Box::new(Vec::new()),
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
        for frame in &*self.trace {
            write!(f, "\n  at {frame}")?;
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

#[allow(clippy::borrowed_box)] // serde skip_serializing_if signature
fn trace_is_empty(trace: &Box<Vec<String>>) -> bool {
    trace.is_empty()
}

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
    Function(Arc<Function>),
    Builtin(&'static str),
}

#[derive(Debug)]
pub struct Function {
    pub name: String,
    pub params: Vec<String>,
    pub body: Arc<Vec<parser::Stmt>>,
    pub captured: Vec<(String, Value)>,
    pub doc: Option<String>,
    /// Compiled bytecode when created by the VM (Wave 8). The
    /// AST body is always retained so the reference interpreter
    /// can execute the same value; both engines are
    /// differential-tested for identical semantics.
    pub chunk: Option<Arc<vm::Chunk>>,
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

    /// Answer a query with JSON arguments (Wave 9 node queries:
    /// "scene_nodes", "node_query", "scene_stats"). Hosts that
    /// do not implement argument queries fall back to `query`.
    fn query_with_args(
        &mut self,
        name: &str,
        _args: &serde_json::Value,
    ) -> Result<serde_json::Value, String> {
        self.query(name)
    }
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
    /// Cap on total VM operand-stack values across frames.
    pub max_stack: usize,
    /// Cap on estimated heap bytes allocated by script values
    /// (strings, lists, records; see `value_size`). Accounting
    /// is cumulative allocation, not live bytes — deterministic
    /// and identical in spirit across both engines (RM-1105,
    /// RM-1108).
    pub max_heap_bytes: usize,
}

impl Default for Limits {
    fn default() -> Limits {
        Limits {
            max_steps: 1_000_000,
            max_call_depth: 64,
            deadline_ms: 10_000,
            max_edits: 10_000,
            max_logs: 1_000,
            max_stack: 8_192,
            max_heap_bytes: 64 * 1024 * 1024,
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
    /// Engine that executed the run: "vm" or "interpreter".
    pub engine: String,
    /// VM instructions executed (interpreter: same as steps).
    pub instructions: u64,
    /// Peak VM operand-stack depth (interpreter: 0).
    pub peak_stack: usize,
    /// Estimated heap bytes allocated by script values.
    pub heap_bytes: usize,
    /// Execution profile when requested (RM-1115).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profile: Option<vm::Profile>,
}

/// Explicit capability grants for one script run (RM-1106,
/// RM-1107). Scripts are sandboxed by default: no filesystem,
/// network, process, or environment access exists at all. The
/// grants gate the effectful builtins:
///
/// - `read` — `import` of provided modules;
/// - `query` — host read queries (`state`, `scene_summary`,
///   `timeline_summary`, `validate`);
/// - `write` — scene-construction builtins collecting edits;
/// - `export` — reserved for export builtins; no builtin
///   requires it yet, but hosts may grant/deny it so package
///   manifests can declare it honestly.
///
/// Pure computation (math, strings, collections, `log`,
/// `assert`) needs no grant.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Capabilities {
    pub read: bool,
    pub write: bool,
    pub export: bool,
    pub query: bool,
}

impl Default for Capabilities {
    /// The Wave 7 behavior: read/query/write granted, export not.
    fn default() -> Capabilities {
        Capabilities {
            read: true,
            write: true,
            export: false,
            query: true,
        }
    }
}

impl Capabilities {
    pub fn none() -> Capabilities {
        Capabilities {
            read: false,
            write: false,
            export: false,
            query: false,
        }
    }
    pub fn all() -> Capabilities {
        Capabilities {
            read: true,
            write: true,
            export: true,
            query: true,
        }
    }
    pub fn allows(&self, capability: &str) -> bool {
        match capability {
            "read" => self.read,
            "write" => self.write,
            "export" => self.export,
            "query" => self.query,
            _ => false,
        }
    }
    pub fn grant(&mut self, capability: &str) -> bool {
        match capability {
            "read" => self.read = true,
            "write" => self.write = true,
            "export" => self.export = true,
            "query" => self.query = true,
            _ => return false,
        }
        true
    }
    /// Names of granted capabilities, sorted.
    pub fn granted(&self) -> Vec<&'static str> {
        let mut out = Vec::new();
        for name in ["export", "query", "read", "write"] {
            if self.allows(name) {
                out.push(name);
            }
        }
        out
    }
    /// Intersection: a script may only narrow host grants.
    pub fn intersect(&self, other: &Capabilities) -> Capabilities {
        Capabilities {
            read: self.read && other.read,
            write: self.write && other.write,
            export: self.export && other.export,
            query: self.query && other.query,
        }
    }
    /// True when every capability in `required` is granted.
    pub fn covers(&self, required: &[String]) -> Result<(), String> {
        for name in required {
            if !self.allows(name) {
                return Err(name.clone());
            }
        }
        Ok(())
    }
    pub fn from_names(names: &[String]) -> Result<Capabilities, String> {
        let mut caps = Capabilities::none();
        for name in names {
            if !caps.grant(name) {
                return Err(format!("unknown capability '{name}'"));
            }
        }
        Ok(caps)
    }
}

/// One importable module provided by the host (package system,
/// RM-1118). Scripts can only `import` modules the host
/// explicitly provides; there is no filesystem access.
#[derive(Debug, Clone)]
pub struct ModuleSource {
    pub source: String,
    /// Capabilities the module declares; must be covered by the
    /// run grants or the import is denied.
    pub capabilities: Vec<String>,
}

/// Which engine executes a run. The bytecode VM is the default
/// (Wave 8); the tree-walking interpreter remains the semantic
/// reference and is differential-tested against the VM.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Engine {
    Vm,
    Interpreter,
}

impl Engine {
    pub fn name(&self) -> &'static str {
        match self {
            Engine::Vm => "vm",
            Engine::Interpreter => "interpreter",
        }
    }
    pub fn parse(name: &str) -> Option<Engine> {
        match name {
            "vm" => Some(Engine::Vm),
            "interpreter" | "interp" => Some(Engine::Interpreter),
            _ => None,
        }
    }
}

/// Full run configuration: limits, capability grants, importable
/// modules, engine choice, profiling.
#[derive(Debug, Clone)]
pub struct Options {
    pub limits: Limits,
    pub capabilities: Capabilities,
    pub modules: BTreeMap<String, ModuleSource>,
    pub engine: Engine,
    pub profile: bool,
}

impl Default for Options {
    fn default() -> Options {
        Options {
            limits: Limits::default(),
            capabilities: Capabilities::default(),
            modules: BTreeMap::new(),
            engine: Engine::Vm,
            profile: false,
        }
    }
}

/// The effect surface builtins may use. Both engines implement
/// it; builtins never touch engine internals directly.
pub trait CallContext {
    fn host_query(&mut self, name: &str) -> Result<serde_json::Value, String>;
    fn host_query_with_args(
        &mut self,
        name: &str,
        _args: &serde_json::Value,
    ) -> Result<serde_json::Value, String> {
        self.host_query(name)
    }
    fn push_edit(&mut self, edit: serde_json::Value, span: Span) -> ScriptResult<Value>;
    fn push_log(&mut self, line: String);
    fn edits_len(&self) -> usize;
    fn limits(&self) -> &Limits;
    fn capabilities(&self) -> &Capabilities;
    fn call(&mut self, callee: Value, args: Vec<Value>, span: Span) -> ScriptResult<Value>;
    fn import_module(&mut self, name: &str, span: Span) -> ScriptResult<Value>;
}

/// Estimated heap size of a script value in bytes, for the
/// allocation budget. Deterministic; functions are flat.
pub fn value_size(value: &Value) -> usize {
    match value {
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::Duration(_) | Value::Angle(_) => {
            16
        }
        Value::Vec3(_) | Value::Quat(_) | Value::Color(_) => 32,
        Value::String(s) => 24 + s.len(),
        Value::List(items) => 24 + items.iter().map(value_size).sum::<usize>(),
        Value::Record(map) => {
            24 + map
                .iter()
                .map(|(k, v)| k.len() + value_size(v))
                .sum::<usize>()
        }
        Value::Function(_) | Value::Builtin(_) => 64,
    }
}

/// Script header directives (RM-1107, RM-1108). Leading comment
/// lines may declare required capabilities and tighter limits:
///
/// ```text
/// // @capabilities: read, query
/// // @limits: steps=100000 deadline_ms=2000 memory=1048576 stack=2048
/// ```
///
/// Declared capabilities intersect the host grants (a script can
/// never widen them); declared limits take the minimum with the
/// host limits. Unknown directives are ignored; malformed known
/// directives are errors so typos cannot silently widen access.
pub fn apply_header_directives(source: &str, options: &mut Options) -> ScriptResult<()> {
    for line in source.lines().take(32) {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let Some(comment) = line.strip_prefix("//") else {
            break;
        };
        let comment = comment.trim();
        if let Some(rest) = comment.strip_prefix("@capabilities:") {
            let names: Vec<String> = rest
                .split(|c: char| c == ',' || c.is_whitespace())
                .filter(|s| !s.is_empty())
                .map(|s| s.to_string())
                .collect();
            let declared = Capabilities::from_names(&names)
                .map_err(|e| ScriptError::new(ErrorKind::Capability, e, None))?;
            options.capabilities = options.capabilities.intersect(&declared);
        } else if let Some(rest) = comment.strip_prefix("@limits:") {
            for pair in rest.split_whitespace() {
                let Some((key, value)) = pair.split_once('=') else {
                    return Err(ScriptError::new(
                        ErrorKind::Parse,
                        format!("malformed @limits entry '{pair}' (expected key=value)"),
                        None,
                    ));
                };
                let number: u64 = value.parse().map_err(|_| {
                    ScriptError::new(
                        ErrorKind::Parse,
                        format!("@limits {key}={value} is not a number"),
                        None,
                    )
                })?;
                match key {
                    "steps" => options.limits.max_steps = options.limits.max_steps.min(number),
                    "deadline_ms" => {
                        options.limits.deadline_ms = if options.limits.deadline_ms == 0 {
                            number
                        } else {
                            options.limits.deadline_ms.min(number)
                        }
                    }
                    "memory" => {
                        options.limits.max_heap_bytes =
                            options.limits.max_heap_bytes.min(number as usize)
                    }
                    "stack" => {
                        options.limits.max_stack = options.limits.max_stack.min(number as usize)
                    }
                    "edits" => {
                        options.limits.max_edits = options.limits.max_edits.min(number as usize)
                    }
                    other => {
                        return Err(ScriptError::new(
                            ErrorKind::Parse,
                            format!("unknown @limits key '{other}'"),
                            None,
                        ))
                    }
                }
            }
        }
    }
    Ok(())
}

/// Parse + run `source` against `host` with default options
/// (bytecode VM, Wave 7 capability grants).
pub fn run(source: &str, host: &mut dyn ScriptHost, limits: &Limits) -> ScriptResult<ScriptRun> {
    let options = Options {
        limits: limits.clone(),
        ..Options::default()
    };
    run_with_options(source, host, &options)
}

/// Run with the reference tree-walking interpreter.
pub fn run_interpreted(
    source: &str,
    host: &mut dyn ScriptHost,
    options: &Options,
) -> ScriptResult<ScriptRun> {
    let mut options = options.clone();
    options.engine = Engine::Interpreter;
    run_with_options(source, host, &options)
}

/// Parse + run with full options (engine, capabilities,
/// modules, profiling). Header directives in the source may
/// only narrow grants and limits.
pub fn run_with_options(
    source: &str,
    host: &mut dyn ScriptHost,
    options: &Options,
) -> ScriptResult<ScriptRun> {
    let mut options = options.clone();
    apply_header_directives(source, &mut options)?;
    let program = parser::parse(source).map_err(|e| e.with_snippet(source))?;
    match options.engine {
        Engine::Interpreter => {
            let mut interp = interp::Interpreter::new(host, &options);
            interp
                .run_program(&program)
                .map_err(|e| e.with_snippet(source))
        }
        Engine::Vm => {
            let chunk = vm::compile_program(&program);
            let mut machine = vm::Vm::new(&options);
            machine
                .run_main(chunk, host)
                .map_err(|e| e.with_snippet(source))
        }
    }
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
    let mut defined: Vec<String> = builtins::all_builtin_names()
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
    fn pack_builtins_are_callable_from_scripts() {
        // Phase C registration: pack names bind in the root env
        // and dispatch through call_builtin fallthrough, in
        // both the interpreter and (via seeded_env) the VM.
        let r =
            run_ok("[remap(5, 0, 10, 0, 100), sign(-3), char_count(\"abc\"), is_keyword(\"fn\")];");
        assert_eq!(r.output, serde_json::json!([50.0, -1.0, 3.0, true]));
        assert_eq!(all_builtin_names().len(), builtin_names().len() + 69);
        assert!(builtin_doc("remap").is_some());
        assert!(lint("remap(1, 0, 2, 0, 4);").is_empty());
    }

    #[test]
    fn wave8_summary_builtins_and_state_deprecation_are_live() {
        // Adoption Wave 8 D05 + D46 (B leg) through the
        // real script engines and a host: the 27
        // `<label>_summary` builtins and `project_state`
        // are registered query builtins, `state()` warns
        // with the exact text, `project_state()` does not.
        struct Wave8Host {
            queries: Vec<String>,
        }
        impl ScriptHost for Wave8Host {
            fn query(&mut self, name: &str) -> Result<serde_json::Value, String> {
                self.queries.push(name.to_string());
                Ok(serde_json::json!({
                    "workstream": name
                        .strip_suffix("_summary")
                        .unwrap_or(name)
                        .to_ascii_uppercase(),
                    "kind": "project",
                    "units": 3,
                    "project_name": "wave8-test",
                }))
            }
        }
        const WAVE8_SUMMARIES: [&str; 27] = [
            "b15_summary",
            "b17_summary",
            "c11_summary",
            "c12_summary",
            "c13_summary",
            "d19_summary",
            "e11_summary",
            "e12_summary",
            "e13_summary",
            "f02_summary",
            "f03_summary",
            "f09_summary",
            "f10_summary",
            "f13_summary",
            "f14_summary",
            "g05_summary",
            "g06_summary",
            "g07_summary",
            "g08_summary",
            "g10_summary",
            "g11_summary",
            "g14_summary",
            "h07_summary",
            "h09_summary",
            "h17_summary",
            "h18_summary",
            "h20_summary",
        ];
        for name in WAVE8_SUMMARIES.iter().chain(&["project_state"]) {
            assert!(builtin_names().contains(name), "{name} registered");
            assert_eq!(builtin_capability(name), Some("query"), "{name} capability");
            assert!(builtin_doc(name).is_some(), "{name} documented");
        }
        // Every summary builtin executes through the host
        // under its own name (VM engine).
        let source = format!(
            "[{}];",
            WAVE8_SUMMARIES
                .iter()
                .map(|name| format!("{name}().workstream"))
                .collect::<Vec<_>>()
                .join(", ")
        );
        let mut host = Wave8Host {
            queries: Vec::new(),
        };
        let summary_run = run(&source, &mut host, &Limits::default()).expect("summaries run");
        assert_eq!(host.queries, WAVE8_SUMMARIES);
        assert_eq!(summary_run.output[0], "B15");
        assert_eq!(summary_run.output[26], "H20");
        assert!(
            summary_run.logs.is_empty(),
            "summaries do not warn: {:?}",
            summary_run.logs
        );
        // state() warns exactly once per call with the
        // exact text; project_state() is the unwarned
        // replacement. Both engines.
        for interpreted in [false, true] {
            let mut host = Wave8Host {
                queries: Vec::new(),
            };
            let source =
                "let a = project_state(); let b = state(); [a.project_name, b.project_name];";
            let run = if interpreted {
                run_interpreted(source, &mut host, &Options::default())
            } else {
                run(source, &mut host, &Limits::default())
            }
            .expect("state alias runs");
            assert_eq!(run.output, serde_json::json!(["wave8-test", "wave8-test"]));
            assert_eq!(
                run.logs,
                vec!["state() is deprecated; use project_state()".to_string()],
                "interpreted={interpreted}"
            );
            assert_eq!(host.queries, ["project_state", "project_state"]);
        }
        // Query capability is enforced for the new names.
        let mut host = Wave8Host {
            queries: Vec::new(),
        };
        let options = Options {
            capabilities: Capabilities::none(),
            ..Options::default()
        };
        assert!(
            run_with_options("h20_summary();", &mut host, &options).is_err(),
            "summary builtin needs query capability"
        );
        // RMS-L06 lint default flags state(), not the
        // replacement.
        let findings = crate::pack_lsp::lint_lines(
            "let a = state();\nlet b = project_state();\n",
            &crate::pack_lsp::LintConfig::default(),
        );
        let deprecated: Vec<&crate::pack_lsp::LintFinding> =
            findings.iter().filter(|f| f.code == "RMS-L06").collect();
        assert_eq!(deprecated.len(), 1, "lint findings: {findings:?}");
        assert_eq!(deprecated[0].line, 1);
        assert_eq!(
            deprecated[0].fix_hint.as_deref(),
            Some("use 'project_state'")
        );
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

    #[test]
    fn node_builtins_collect_world_edits() {
        let r = run_ok(
            "add_prefab({id: \"lamp\", nodes: [{name: \"bulb\", kind: \"mesh\", geometry: \"sphere\"}]});\n             add_node({name: \"set\", kind: \"group\", tags: [\"stage\"]});\n             add_node({name: \"tower\", kind: \"mesh\", parent: \"set\", position: vec3(0, 1, 0), color: color(\"#ff3300\")});\n             instantiate_prefab({prefab: \"lamp\", name: \"lamp-1\", parent: \"set\"});\n             tag_node({uid: \"tower\", tag: \"prop\"});\n             move_node({uid: \"tower\", position: vec3(1, 1, 0)});",
        );
        assert_eq!(r.edits.len(), 6);
        assert_eq!(r.edits[0]["type"], "addPrefab");
        assert_eq!(r.edits[1]["type"], "addNode");
        assert_eq!(
            r.edits[0]["prefab"]["nodes"][0]["kind"]["Mesh"]["geometry"],
            "Sphere"
        );
        assert_eq!(r.edits[2]["node"]["kind"]["Mesh"]["geometry"], "Cube");
        assert_eq!(r.edits[3]["type"], "instantiatePrefab");
        assert_eq!(r.edits[4]["type"], "tagNode");
        assert_eq!(r.edits[5]["type"], "setNodeTransform");
        // Interpreter agrees (differential).
        let interpreted = run_interpreted(
            "add_node({name: \"a\", kind: \"mesh\"});",
            &mut NullHost,
            &Options::default(),
        )
        .expect("interpreted");
        assert_eq!(interpreted.edits[0]["type"], "addNode");
    }
}
