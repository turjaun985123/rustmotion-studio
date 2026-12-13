//! RMScript bytecode VM (RM-1101, RM-1102).
//!
//! The AST compiles to a typed intermediate representation —
//! a flat instruction list per function with a parallel source
//! span map (RM-1144) — and executes on a deterministic stack
//! machine with bounded operand stack, heap accounting, and
//! instruction budget. Semantics deliberately mirror the
//! tree-walking interpreter (name-based scopes, capture-by-value
//! closures, sorted records, seeded randomness); the two
//! engines are differential-tested for identical output, logs,
//! edits, and error kinds/messages.
//!
//! The VM is a resumable state machine: `run_until` executes
//! until completion, error, or a debugger pause condition
//! (breakpoint line, step mode). That is what the debugger in
//! `debug.rs` drives; there is no second execution path.

use crate::builtins;
use crate::interp::{
    capture_env, field_access, index_access, set_path, Env, Interpreter, PathSegValue,
};
use crate::parser::{
    AssignOp, BinOp, Expr, ExprKind, PathSeg, Program, Stmt, StmtKind, StrSegment, UnOp,
};
use crate::{
    value_size, CallContext, Capabilities, ErrorKind, Function, Limits, ModuleSource, Options,
    ScriptError, ScriptHost, ScriptResult, ScriptRun, Span, Value,
};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use std::time::Instant;

/// Bytecode format version (RM-1132). Bump on any instruction
/// or chunk-layout change; compiled chunks are never persisted
/// across versions without recompiling from source.
pub const BYTECODE_VERSION: u32 = 1;

/// Execution profile (RM-1115): instruction counts per
/// function and per source line, builtin call counts, and
/// wall time. Counts are deterministic; time is not.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct Profile {
    pub instructions: u64,
    pub wall_ms: u64,
    pub functions: BTreeMap<String, u64>,
    pub lines: BTreeMap<u32, u64>,
    pub builtins: BTreeMap<String, u64>,
    pub peak_stack: usize,
    pub heap_bytes: usize,
}

impl Profile {
    /// Human-readable summary, hottest first.
    pub fn to_markdown(&self) -> String {
        let mut out = format!(
            "# RMScript profile\n\n- instructions: {}\n- wall time: {} ms\n- peak stack: {}\n- heap bytes (estimated allocation): {}\n\n## Functions\n\n| function | instructions |\n| --- | ---: |\n",
            self.instructions, self.wall_ms, self.peak_stack, self.heap_bytes
        );
        let mut functions: Vec<(&String, &u64)> = self.functions.iter().collect();
        functions.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
        for (name, count) in functions {
            out.push_str(&format!("| {name} | {count} |\n"));
        }
        out.push_str("\n## Hottest lines\n\n| line | instructions |\n| ---: | ---: |\n");
        let mut lines: Vec<(&u32, &u64)> = self.lines.iter().collect();
        lines.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
        for (line, count) in lines.into_iter().take(20) {
            out.push_str(&format!("| {line} | {count} |\n"));
        }
        if !self.builtins.is_empty() {
            out.push_str("\n## Builtins\n\n| builtin | calls |\n| --- | ---: |\n");
            let mut calls: Vec<(&String, &u64)> = self.builtins.iter().collect();
            calls.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
            for (name, count) in calls {
                out.push_str(&format!("| {name} | {count} |\n"));
            }
        }
        out
    }
}

/// One compiled function (or the top-level program).
#[derive(Debug)]
pub struct Chunk {
    pub name: String,
    pub params: Vec<String>,
    pub code: Vec<Instr>,
    /// Parallel to `code`: source span of each instruction.
    pub spans: Vec<Span>,
    /// Nested function templates referenced by MakeFunction.
    pub functions: Vec<FunctionTemplate>,
    /// Original AST body, retained so the reference interpreter
    /// can execute VM-created closures identically.
    pub body: Arc<Vec<Stmt>>,
    pub doc: Option<String>,
    pub bytecode_version: u32,
}

#[derive(Debug)]
pub struct FunctionTemplate {
    pub chunk: Arc<Chunk>,
}

#[derive(Debug, Clone)]
pub enum Instr {
    Const(Value),
    LoadName(String),
    /// `let` / fn declaration: define in the current scope.
    DefineName(String),
    /// Assignment to an existing binding.
    StoreName(String),
    /// `x += rhs` etc. Stack: [rhs]. Lookup happens after the
    /// rhs evaluated, matching the interpreter.
    CompoundAssign {
        name: String,
        op: BinOp,
    },
    /// Stack: [rhs, index1, index2, ...] for Index segments in
    /// path order; Field segments carry their name inline.
    AssignPath {
        name: String,
        segs: Vec<PathSegKind>,
    },
    Pop,
    Dup,
    EnterScope,
    ExitScope,
    /// Exit `n` scopes at once (break/continue unwinding).
    ExitScopes(usize),
    Jump(usize),
    /// Pop; jump when falsy.
    JumpIfFalse(usize),
    /// Peek; jump when not null (null-coalesce).
    JumpIfNotNull(usize),
    Binary(BinOp),
    Unary(UnOp),
    /// Replace top with its truthiness as a bool.
    Truthy,
    Call(usize),
    Return,
    /// Expression-statement value becomes the frame output.
    SetOutput,
    MakeList(usize),
    MakeRecord(Vec<String>),
    /// Concatenate display forms of the top n values.
    Concat(usize),
    MakeFunction(usize),
    Field(String),
    OptionalField(String),
    Index,
    /// Pop iterable, convert to an item list in hidden slots
    /// `slot` (items) and `slot + 1` (index).
    IterInit(usize),
    /// Define `var` in the current scope with the next item, or
    /// jump to `end` when exhausted.
    IterNext {
        slot: usize,
        var: String,
        end: usize,
    },
    /// Unconditional runtime error (break/continue outside a
    /// loop), raised only when reached, like the interpreter.
    Raise {
        kind: ErrorKind,
        message: String,
    },
}

#[derive(Debug, Clone)]
pub enum PathSegKind {
    Field(String),
    Index,
}

/// Compile a parsed program to the top-level chunk (RM-1101).
pub fn compile_program(program: &Program) -> Arc<Chunk> {
    let mut compiler = Compiler::new();
    compiler.compile_stmts(&program.stmts);
    Arc::new(compiler.finish("<main>", Vec::new(), Arc::new(Vec::new()), None))
}

/// Compile RMScript source to bytecode without running it.
/// Returns the chunk; use `disassemble` for a readable listing.
pub fn compile(source: &str) -> ScriptResult<Arc<Chunk>> {
    let program = crate::parser::parse(source).map_err(|e| e.with_snippet(source))?;
    Ok(compile_program(&program))
}

/// Human-readable bytecode listing with source lines.
pub fn disassemble(chunk: &Chunk) -> String {
    let mut out = format!(
        "fn {}({}) [bytecode v{}]\n",
        chunk.name,
        chunk.params.join(", "),
        chunk.bytecode_version
    );
    for (i, instr) in chunk.code.iter().enumerate() {
        let span = chunk.spans.get(i).copied().unwrap_or(Span::new(0, 0, 0, 0));
        out.push_str(&format!(
            "{i:4}  {:>3}:{:<3} {instr:?}\n",
            span.line, span.col
        ));
    }
    for template in &chunk.functions {
        out.push('\n');
        out.push_str(&disassemble(&template.chunk));
    }
    out
}

struct LoopContext {
    /// Scope depth before the loop-body scope was entered.
    base_depth: usize,
    continue_target: usize,
    break_jumps: Vec<usize>,
    /// Continue jumps that need their target patched (for-loop
    /// continue lands on the scope-exit + jump-back sequence
    /// emitted after the body).
    continue_jumps: Vec<usize>,
}

struct Compiler {
    code: Vec<Instr>,
    spans: Vec<Span>,
    functions: Vec<FunctionTemplate>,
    scope_depth: usize,
    loops: Vec<LoopContext>,
    next_slot: usize,
}

impl Compiler {
    fn new() -> Compiler {
        Compiler {
            code: Vec::new(),
            spans: Vec::new(),
            functions: Vec::new(),
            scope_depth: 0,
            loops: Vec::new(),
            next_slot: 0,
        }
    }

    fn finish(
        self,
        name: &str,
        params: Vec<String>,
        body: Arc<Vec<Stmt>>,
        doc: Option<String>,
    ) -> Chunk {
        Chunk {
            name: name.to_string(),
            params,
            code: self.code,
            spans: self.spans,
            functions: self.functions,
            body,
            doc,
            bytecode_version: BYTECODE_VERSION,
        }
    }

    fn emit(&mut self, instr: Instr, span: Span) -> usize {
        self.code.push(instr);
        self.spans.push(span);
        self.code.len() - 1
    }

    fn patch_jump(&mut self, at: usize, target: usize) {
        match &mut self.code[at] {
            Instr::Jump(t) | Instr::JumpIfFalse(t) | Instr::JumpIfNotNull(t) => *t = target,
            Instr::IterNext { end, .. } => *end = target,
            other => debug_assert!(false, "patch_jump on non-jump {other:?}"),
        }
    }

    fn here(&self) -> usize {
        self.code.len()
    }

    fn compile_block(&mut self, stmts: &[Stmt], span: Span) {
        self.emit(Instr::EnterScope, span);
        self.scope_depth += 1;
        self.compile_stmts(stmts);
        self.scope_depth -= 1;
        self.emit(Instr::ExitScope, span);
    }

    fn compile_stmts(&mut self, stmts: &[Stmt]) {
        for stmt in stmts {
            self.compile_stmt(stmt);
        }
    }

    fn compile_function(
        &mut self,
        name: &str,
        params: &[String],
        body: &Arc<Vec<Stmt>>,
        doc: Option<String>,
    ) -> usize {
        let mut inner = Compiler::new();
        inner.compile_stmts(body);
        let chunk = Arc::new(inner.finish(name, params.to_vec(), body.clone(), doc));
        self.functions.push(FunctionTemplate { chunk });
        self.functions.len() - 1
    }

    fn compile_stmt(&mut self, stmt: &Stmt) {
        let span = stmt.span;
        match &stmt.kind {
            StmtKind::Let { name, value } => {
                self.compile_expr(value);
                self.emit(Instr::DefineName(name.clone()), span);
            }
            StmtKind::Assign { name, op, value } => {
                self.compile_expr(value);
                match op {
                    AssignOp::Set => {
                        self.emit(Instr::StoreName(name.clone()), span);
                    }
                    AssignOp::Add => {
                        self.emit(
                            Instr::CompoundAssign {
                                name: name.clone(),
                                op: BinOp::Add,
                            },
                            span,
                        );
                    }
                    AssignOp::Sub => {
                        self.emit(
                            Instr::CompoundAssign {
                                name: name.clone(),
                                op: BinOp::Sub,
                            },
                            span,
                        );
                    }
                    AssignOp::Mul => {
                        self.emit(
                            Instr::CompoundAssign {
                                name: name.clone(),
                                op: BinOp::Mul,
                            },
                            span,
                        );
                    }
                    AssignOp::Div => {
                        self.emit(
                            Instr::CompoundAssign {
                                name: name.clone(),
                                op: BinOp::Div,
                            },
                            span,
                        );
                    }
                }
            }
            StmtKind::AssignPath { name, path, value } => {
                self.compile_expr(value);
                let mut segs = Vec::new();
                for seg in path {
                    match seg {
                        PathSeg::Field(field) => segs.push(PathSegKind::Field(field.clone())),
                        PathSeg::Index(expr) => {
                            self.compile_expr(expr);
                            segs.push(PathSegKind::Index);
                        }
                    }
                }
                self.emit(
                    Instr::AssignPath {
                        name: name.clone(),
                        segs,
                    },
                    span,
                );
            }
            StmtKind::FnDecl {
                name,
                params,
                body,
                doc,
            } => {
                let template = self.compile_function(name, params, body, doc.clone());
                self.emit(Instr::MakeFunction(template), span);
                self.emit(Instr::DefineName(name.clone()), span);
            }
            StmtKind::If {
                cond,
                then,
                otherwise,
            } => {
                self.compile_expr(cond);
                let else_jump = self.emit(Instr::JumpIfFalse(usize::MAX), span);
                self.compile_block(then, span);
                let end_jump = self.emit(Instr::Jump(usize::MAX), span);
                let else_at = self.here();
                self.patch_jump(else_jump, else_at);
                self.compile_block(otherwise, span);
                let end_at = self.here();
                self.patch_jump(end_jump, end_at);
            }
            StmtKind::While { cond, body } => {
                let loop_start = self.here();
                self.compile_expr(cond);
                let end_jump = self.emit(Instr::JumpIfFalse(usize::MAX), span);
                self.loops.push(LoopContext {
                    base_depth: self.scope_depth,
                    continue_target: loop_start,
                    break_jumps: Vec::new(),
                    continue_jumps: Vec::new(),
                });
                self.compile_block(body, span);
                self.emit(Instr::Jump(loop_start), span);
                let end_at = self.here();
                self.patch_jump(end_jump, end_at);
                let context = self.loops.pop().expect("loop context");
                for at in context.break_jumps {
                    self.patch_jump(at, end_at);
                }
            }
            StmtKind::For { var, iter, body } => {
                let slot = self.next_slot;
                self.next_slot += 2;
                self.compile_expr(iter);
                self.emit(Instr::EnterScope, span);
                self.scope_depth += 1;
                self.emit(Instr::IterInit(slot), span);
                let loop_start = self.here();
                self.emit(Instr::EnterScope, span);
                self.scope_depth += 1;
                let next_at = self.emit(
                    Instr::IterNext {
                        slot,
                        var: var.clone(),
                        end: usize::MAX,
                    },
                    span,
                );
                self.loops.push(LoopContext {
                    base_depth: self.scope_depth - 2,
                    continue_target: usize::MAX,
                    break_jumps: Vec::new(),
                    continue_jumps: Vec::new(),
                });
                self.compile_stmts(body);
                let context = self.loops.pop().expect("loop context");
                // Continue lands here: exit the iteration scope,
                // then re-enter for the next item.
                let continue_at = self.here();
                for at in context.continue_jumps {
                    self.patch_jump(at, continue_at);
                }
                self.scope_depth -= 1;
                self.emit(Instr::ExitScope, span);
                self.emit(Instr::Jump(loop_start), span);
                // Exhausted: the iteration scope was entered but
                // no item defined; exit it and the loop scope.
                let exhausted_at = self.here();
                self.patch_jump(next_at, exhausted_at);
                self.emit(Instr::ExitScopes(2), span);
                self.scope_depth -= 1;
                let end_at = self.here();
                for at in context.break_jumps {
                    self.patch_jump(at, end_at);
                }
            }
            StmtKind::Return(value) => {
                match value {
                    Some(expr) => self.compile_expr(expr),
                    None => {
                        self.emit(Instr::Const(Value::Null), span);
                    }
                }
                self.emit(Instr::Return, span);
            }
            StmtKind::Break => match self.loops.last_mut() {
                Some(context) => {
                    let exits = self.scope_depth - context.base_depth;
                    if exits > 0 {
                        self.emit(Instr::ExitScopes(exits), span);
                    }
                    let at = self.emit(Instr::Jump(usize::MAX), span);
                    self.loops
                        .last_mut()
                        .expect("loop context")
                        .break_jumps
                        .push(at);
                }
                None => {
                    self.emit(
                        Instr::Raise {
                            kind: ErrorKind::Runtime,
                            message: "break/continue outside a loop".to_string(),
                        },
                        span,
                    );
                }
            },
            StmtKind::Continue => match self.loops.last() {
                Some(context) => {
                    let exits = self.scope_depth - context.base_depth;
                    let target = context.continue_target;
                    if target == usize::MAX {
                        // For-loop: exit to the iteration scope
                        // (one above base), then jump to the
                        // continue sequence which exits it.
                        if exits > 1 {
                            self.emit(Instr::ExitScopes(exits - 1), span);
                        }
                        let at = self.emit(Instr::Jump(usize::MAX), span);
                        self.loops
                            .last_mut()
                            .expect("loop context")
                            .continue_jumps
                            .push(at);
                    } else {
                        if exits > 0 {
                            self.emit(Instr::ExitScopes(exits), span);
                        }
                        self.emit(Instr::Jump(target), span);
                    }
                }
                None => {
                    self.emit(
                        Instr::Raise {
                            kind: ErrorKind::Runtime,
                            message: "break/continue outside a loop".to_string(),
                        },
                        span,
                    );
                }
            },
            StmtKind::Expr(expr) => {
                self.compile_expr(expr);
                self.emit(Instr::SetOutput, span);
            }
            StmtKind::Block(stmts) => {
                self.compile_block(stmts, span);
            }
        }
    }

    fn compile_expr(&mut self, expr: &Expr) {
        let span = expr.span;
        match &expr.kind {
            ExprKind::Null => {
                self.emit(Instr::Const(Value::Null), span);
            }
            ExprKind::Bool(b) => {
                self.emit(Instr::Const(Value::Bool(*b)), span);
            }
            ExprKind::Number(n) => {
                self.emit(Instr::Const(Value::Number(*n)), span);
            }
            ExprKind::Duration(s) => {
                self.emit(Instr::Const(Value::Duration(*s)), span);
            }
            ExprKind::Angle(d) => {
                self.emit(Instr::Const(Value::Angle(*d)), span);
            }
            ExprKind::Str(segments) => {
                if segments.is_empty() {
                    self.emit(Instr::Const(Value::String(String::new())), span);
                    return;
                }
                for segment in segments {
                    match segment {
                        StrSegment::Text(text) => {
                            self.emit(Instr::Const(Value::String(text.clone())), span);
                        }
                        StrSegment::Expr(inner) => self.compile_expr(inner),
                    }
                }
                self.emit(Instr::Concat(segments.len()), span);
            }
            ExprKind::Ident(name) => {
                self.emit(Instr::LoadName(name.clone()), span);
            }
            ExprKind::List(items) => {
                for item in items {
                    self.compile_expr(item);
                }
                self.emit(Instr::MakeList(items.len()), span);
            }
            ExprKind::Record(fields) => {
                let mut keys = Vec::new();
                for (key, value) in fields {
                    keys.push(key.clone());
                    self.compile_expr(value);
                }
                self.emit(Instr::MakeRecord(keys), span);
            }
            ExprKind::Unary(op, inner) => {
                self.compile_expr(inner);
                self.emit(Instr::Unary(*op), span);
            }
            ExprKind::Binary(left, op, right) => match op {
                BinOp::And => {
                    self.compile_expr(left);
                    let false_jump = self.emit(Instr::JumpIfFalse(usize::MAX), span);
                    self.compile_expr(right);
                    self.emit(Instr::Truthy, span);
                    let end_jump = self.emit(Instr::Jump(usize::MAX), span);
                    let false_at = self.here();
                    self.patch_jump(false_jump, false_at);
                    self.emit(Instr::Const(Value::Bool(false)), span);
                    let end_at = self.here();
                    self.patch_jump(end_jump, end_at);
                }
                BinOp::Or => {
                    self.compile_expr(left);
                    let false_jump = self.emit(Instr::JumpIfFalse(usize::MAX), span);
                    self.emit(Instr::Const(Value::Bool(true)), span);
                    let end_jump = self.emit(Instr::Jump(usize::MAX), span);
                    let false_at = self.here();
                    self.patch_jump(false_jump, false_at);
                    self.compile_expr(right);
                    self.emit(Instr::Truthy, span);
                    let end_at = self.here();
                    self.patch_jump(end_jump, end_at);
                }
                BinOp::NullCoalesce => {
                    self.compile_expr(left);
                    let end_jump = self.emit(Instr::JumpIfNotNull(usize::MAX), span);
                    self.emit(Instr::Pop, span);
                    self.compile_expr(right);
                    let end_at = self.here();
                    self.patch_jump(end_jump, end_at);
                }
                _ => {
                    self.compile_expr(left);
                    self.compile_expr(right);
                    self.emit(Instr::Binary(*op), span);
                }
            },
            ExprKind::Call(callee, args) => {
                self.compile_expr(callee);
                for arg in args {
                    self.compile_expr(arg);
                }
                self.emit(Instr::Call(args.len()), span);
            }
            ExprKind::Field(object, field) => {
                self.compile_expr(object);
                self.emit(Instr::Field(field.clone()), span);
            }
            ExprKind::OptionalField(object, field) => {
                self.compile_expr(object);
                self.emit(Instr::OptionalField(field.clone()), span);
            }
            ExprKind::Index(object, index) => {
                self.compile_expr(object);
                self.compile_expr(index);
                self.emit(Instr::Index, span);
            }
            ExprKind::Lambda { params, body } => {
                let template = self.compile_function("<lambda>", params, body, None);
                self.emit(Instr::MakeFunction(template), span);
            }
        }
    }
}

/// Why execution paused or finished.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VmStatus {
    Finished,
    /// Paused before executing the instruction at this span.
    Paused {
        line: u32,
        reason: String,
    },
}

/// Debugger pause conditions for one `run_until` call.
#[derive(Debug, Clone, Default)]
pub struct PauseSpec {
    pub breakpoints: BTreeSet<u32>,
    /// Step mode: None = run to breakpoint/finish.
    pub step: Option<StepKind>,
    /// Frame depth when the step was requested.
    pub start_depth: usize,
    /// Line when the step was requested.
    pub start_line: u32,
    /// Skip the first breakpoint check (resuming from a pause
    /// on that line must make progress).
    pub skip_first: bool,
    /// (line, depth) of the pause being resumed from: the
    /// breakpoint there stays suppressed until execution
    /// leaves that line at that depth, so multi-instruction
    /// lines do not immediately re-trigger.
    pub suppress_breakpoint: Option<(u32, usize)>,
    /// Stop when the frame stack shrinks to this depth
    /// (synchronous builtin callbacks).
    pub stop_depth: Option<usize>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StepKind {
    Into,
    Over,
    Out,
}

struct Frame {
    chunk: Arc<Chunk>,
    ip: usize,
    env: Env,
    stack: Vec<Value>,
    slots: Vec<Value>,
    output: Value,
    call_span: Span,
    /// Some(name) when this frame is a module import; finishing
    /// it binds its top-level names as a record.
    module: Option<String>,
}

pub struct Vm {
    limits: Limits,
    capabilities: Capabilities,
    modules: BTreeMap<String, ModuleSource>,
    pub edits: Vec<serde_json::Value>,
    pub logs: Vec<String>,
    frames: Vec<Frame>,
    instructions: u64,
    peak_stack: usize,
    heap_bytes: usize,
    started: Instant,
    profile: Option<Profile>,
    import_cache: BTreeMap<String, Value>,
    import_stack: Vec<String>,
    finished_output: Option<Value>,
    finished_globals: Option<BTreeMap<String, Value>>,
    import_pending: bool,
}

fn seeded_env() -> Env {
    let mut env: Env = vec![BTreeMap::new()];
    for name in builtins::all_builtin_names() {
        env[0].insert(name.to_string(), Value::Builtin(name));
    }
    env
}

impl Vm {
    pub fn new(options: &Options) -> Vm {
        Vm {
            limits: options.limits.clone(),
            capabilities: options.capabilities,
            modules: options.modules.clone(),
            edits: Vec::new(),
            logs: Vec::new(),
            frames: Vec::new(),
            instructions: 0,
            peak_stack: 0,
            heap_bytes: 0,
            started: Instant::now(),
            profile: if options.profile {
                Some(Profile::default())
            } else {
                None
            },
            import_cache: BTreeMap::new(),
            import_stack: Vec::new(),
            finished_output: None,
            finished_globals: None,
            import_pending: false,
        }
    }

    pub fn capabilities(&self) -> &Capabilities {
        &self.capabilities
    }

    pub fn set_capabilities(&mut self, capabilities: Capabilities) {
        self.capabilities = capabilities;
    }

    /// Push the main chunk and run to completion.
    pub fn run_main(
        &mut self,
        chunk: Arc<Chunk>,
        host: &mut dyn ScriptHost,
    ) -> ScriptResult<ScriptRun> {
        self.push_frame(chunk, seeded_env(), Span::new(0, 0, 1, 1), None);
        match self.run_until(host, &PauseSpec::default())? {
            VmStatus::Finished => Ok(self.take_run()),
            VmStatus::Paused { .. } => unreachable!("no pause spec cannot pause"),
        }
    }

    /// Push a chunk whose global scope is `globals` (REPL:
    /// bindings persist across inputs). Returns the scope back.
    pub fn run_with_globals(
        &mut self,
        chunk: Arc<Chunk>,
        globals: BTreeMap<String, Value>,
        host: &mut dyn ScriptHost,
    ) -> ScriptResult<(ScriptRun, BTreeMap<String, Value>)> {
        let mut env = seeded_env();
        for (name, value) in globals {
            env[0].insert(name, value);
        }
        self.push_frame(chunk, env, Span::new(0, 0, 1, 1), None);
        self.run_until(host, &PauseSpec::default())?;
        let globals = self.finished_globals.take().unwrap_or_default();
        Ok((self.take_run(), globals))
    }

    /// Push the main chunk without running (debugger).
    pub fn push_main(&mut self, chunk: Arc<Chunk>) {
        self.push_frame(chunk, seeded_env(), Span::new(0, 0, 1, 1), None);
    }

    /// Take the completed run after `run_until` reported
    /// Finished (debugger).
    pub fn take_finished_run(&mut self) -> ScriptRun {
        self.take_run()
    }

    /// Evaluate a watch chunk in a clone of the innermost
    /// frame's environment. The caller revokes write
    /// capability first; logs produced by the watch are
    /// discarded so inspection has no side effects.
    pub fn eval_watch(
        &mut self,
        chunk: Arc<Chunk>,
        host: &mut dyn ScriptHost,
    ) -> ScriptResult<Value> {
        let env = self
            .frames
            .last()
            .map(|f| f.env.clone())
            .unwrap_or_else(seeded_env);
        let base_depth = self.frames.len();
        let logs_before = self.logs.len();
        self.push_frame(chunk, env, Span::new(0, 0, 1, 1), None);
        let pause = PauseSpec {
            stop_depth: Some(base_depth),
            ..PauseSpec::default()
        };
        let result = self.run_until(host, &pause);
        self.logs.truncate(logs_before);
        if let Err(error) = result {
            // A failed watch must not leave its frame (or frames
            // it called) on the debuggee's stack.
            self.frames.truncate(base_depth);
            return Err(error);
        }
        if base_depth == 0 {
            return Ok(self.finished_output.take().unwrap_or(Value::Null));
        }
        self.pop(Span::new(0, 0, 1, 1))
    }

    fn take_run(&mut self) -> ScriptRun {
        let output = self.finished_output.take().unwrap_or(Value::Null);
        let mut profile = self.profile.take();
        if let Some(profile) = &mut profile {
            profile.instructions = self.instructions;
            profile.wall_ms = self.started.elapsed().as_millis() as u64;
            profile.peak_stack = self.peak_stack;
            profile.heap_bytes = self.heap_bytes;
        }
        ScriptRun {
            output: output.to_json(),
            logs: std::mem::take(&mut self.logs),
            edits: std::mem::take(&mut self.edits),
            steps: self.instructions,
            engine: "vm".to_string(),
            instructions: self.instructions,
            peak_stack: self.peak_stack,
            heap_bytes: self.heap_bytes,
            profile,
        }
    }

    fn push_frame(&mut self, chunk: Arc<Chunk>, env: Env, call_span: Span, module: Option<String>) {
        self.frames.push(Frame {
            chunk,
            ip: 0,
            env,
            stack: Vec::new(),
            slots: Vec::new(),
            output: Value::Null,
            call_span,
            module,
        });
    }

    pub fn frame_depth(&self) -> usize {
        self.frames.len()
    }

    /// Current instruction span, when paused or running.
    pub fn current_span(&self) -> Option<Span> {
        let frame = self.frames.last()?;
        frame.chunk.spans.get(frame.ip).copied()
    }

    /// Call stack, outermost first: "name at line:col" of the
    /// call site, with the current frame's live position last.
    pub fn call_stack(&self) -> Vec<String> {
        let mut out = Vec::new();
        for (i, frame) in self.frames.iter().enumerate() {
            if i + 1 == self.frames.len() {
                let span = self.current_span().unwrap_or(frame.call_span);
                out.push(format!(
                    "{} at {}:{}",
                    frame.chunk.name, span.line, span.col
                ));
            } else {
                let next = &self.frames[i + 1];
                out.push(format!(
                    "{} at {}:{}",
                    frame.chunk.name, next.call_span.line, next.call_span.col
                ));
            }
        }
        out
    }

    /// Visible locals of the innermost frame (builtins hidden),
    /// innermost binding wins, as JSON.
    pub fn locals_json(&self) -> serde_json::Value {
        let mut map = serde_json::Map::new();
        if let Some(frame) = self.frames.last() {
            for scope in &frame.env {
                for (name, value) in scope {
                    if matches!(value, Value::Builtin(_)) {
                        continue;
                    }
                    map.insert(name.clone(), value.to_json());
                }
            }
        }
        serde_json::Value::Object(map)
    }

    pub fn output_so_far(&self) -> serde_json::Value {
        self.frames
            .last()
            .map(|f| f.output.to_json())
            .unwrap_or(serde_json::Value::Null)
    }

    fn charge(&mut self, value: &Value, span: Span) -> ScriptResult<()> {
        self.heap_bytes = self.heap_bytes.saturating_add(value_size(value));
        if self.heap_bytes > self.limits.max_heap_bytes {
            return Err(ScriptError::new(
                ErrorKind::Budget,
                format!(
                    "memory budget exhausted ({} bytes); raise max_heap_bytes or simplify the script",
                    self.limits.max_heap_bytes
                ),
                Some(span),
            ));
        }
        Ok(())
    }

    fn check_stack(&mut self, span: Span) -> ScriptResult<()> {
        let total: usize = self.frames.iter().map(|f| f.stack.len()).sum();
        if total > self.peak_stack {
            self.peak_stack = total;
        }
        if total > self.limits.max_stack {
            return Err(ScriptError::new(
                ErrorKind::Budget,
                format!(
                    "operand stack budget exhausted ({} values); raise max_stack or simplify the script",
                    self.limits.max_stack
                ),
                Some(span),
            ));
        }
        Ok(())
    }

    fn budget_tick(&mut self, span: Span) -> ScriptResult<()> {
        self.instructions += 1;
        if self.instructions > self.limits.max_steps {
            return Err(ScriptError::new(
                ErrorKind::Budget,
                format!(
                    "step budget exhausted ({} steps); raise max_steps or simplify the script",
                    self.limits.max_steps
                ),
                Some(span),
            ));
        }
        if self.limits.deadline_ms > 0
            && self.instructions.is_multiple_of(1024)
            && self.started.elapsed().as_millis() as u64 > self.limits.deadline_ms
        {
            return Err(ScriptError::new(
                ErrorKind::Budget,
                format!("script deadline exceeded ({} ms)", self.limits.deadline_ms),
                Some(span),
            ));
        }
        Ok(())
    }

    /// Execute until finished, error, or a pause condition.
    pub fn run_until(
        &mut self,
        host: &mut dyn ScriptHost,
        pause: &PauseSpec,
    ) -> ScriptResult<VmStatus> {
        let mut skip_first = pause.skip_first;
        let mut suppress = pause.suppress_breakpoint;
        loop {
            if self.frames.is_empty() {
                return Ok(VmStatus::Finished);
            }
            if let Some(stop) = pause.stop_depth {
                if self.frames.len() <= stop {
                    let line = self.current_span().map(|s| s.line).unwrap_or(0);
                    return Ok(VmStatus::Paused {
                        line,
                        reason: "return".to_string(),
                    });
                }
            }
            let (span, line) = {
                let frame = self.frames.last().expect("frame");
                if frame.ip >= frame.chunk.code.len() {
                    // Fell off the end: implicit return of output.
                    let frame = self.frames.pop().expect("frame");
                    self.finish_frame(frame, None);
                    continue;
                }
                let span = frame.chunk.spans[frame.ip];
                (span, span.line)
            };
            if suppress != Some((line, self.frames.len())) {
                suppress = None;
            }
            if !skip_first {
                if pause.breakpoints.contains(&line) && suppress.is_none() {
                    return Ok(VmStatus::Paused {
                        line,
                        reason: "breakpoint".to_string(),
                    });
                }
                if let Some(step) = pause.step {
                    let depth = self.frames.len();
                    let hit = match step {
                        StepKind::Into => line != pause.start_line || depth != pause.start_depth,
                        StepKind::Over => {
                            depth < pause.start_depth
                                || (depth == pause.start_depth && line != pause.start_line)
                        }
                        StepKind::Out => depth < pause.start_depth,
                    };
                    if hit {
                        return Ok(VmStatus::Paused {
                            line,
                            reason: "step".to_string(),
                        });
                    }
                }
            }
            skip_first = false;
            self.budget_tick(span)?;
            if let Some(profile) = &mut self.profile {
                let name = self.frames.last().expect("frame").chunk.name.clone();
                *profile.functions.entry(name).or_insert(0) += 1;
                *profile.lines.entry(line).or_insert(0) += 1;
            }
            match self.execute_one(host) {
                Ok(()) => {}
                Err(mut error) => {
                    if error.trace.is_empty() {
                        error.trace = Box::new(self.call_stack());
                    }
                    return Err(error);
                }
            }
            self.check_stack(span)?;
        }
    }

    fn finish_frame(&mut self, frame: Frame, returned: Option<Value>) {
        let value = returned.unwrap_or_else(|| frame.output.clone());
        if let Some(module_name) = &frame.module {
            self.import_stack.retain(|n| n != module_name);
            let bindings: BTreeMap<String, Value> = frame.env[0]
                .iter()
                .filter(|(_, v)| !matches!(v, Value::Builtin(_)))
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect();
            let record = Value::Record(bindings);
            self.import_cache
                .insert(module_name.clone(), record.clone());
            if let Some(caller) = self.frames.last_mut() {
                caller.stack.push(record);
            } else {
                self.finished_output = Some(record);
            }
            return;
        }
        if let Some(caller) = self.frames.last_mut() {
            caller.stack.push(value);
        } else {
            self.finished_globals = Some(
                frame.env[0]
                    .iter()
                    .filter(|(_, v)| !matches!(v, Value::Builtin(_)))
                    .map(|(k, v)| (k.clone(), v.clone()))
                    .collect(),
            );
            self.finished_output = Some(value);
        }
    }

    fn execute_one(&mut self, host: &mut dyn ScriptHost) -> ScriptResult<()> {
        let (instr, span) = {
            let frame = self.frames.last_mut().expect("frame");
            let instr = frame.chunk.code[frame.ip].clone();
            let span = frame.chunk.spans[frame.ip];
            frame.ip += 1;
            (instr, span)
        };
        match instr {
            Instr::Const(value) => self.push(value),
            Instr::LoadName(name) => {
                let frame = self.frames.last().expect("frame");
                match Interpreter::lookup(&frame.env, &name) {
                    Some(value) => self.push(value),
                    None => {
                        return Err(Interpreter::unknown_name(&name, span, &frame.env));
                    }
                }
            }
            Instr::DefineName(name) => {
                let value = self.pop(span)?;
                let frame = self.frames.last_mut().expect("frame");
                frame
                    .env
                    .last_mut()
                    .expect("env has a scope")
                    .insert(name, value);
            }
            Instr::StoreName(name) => {
                let value = self.pop(span)?;
                let frame = self.frames.last_mut().expect("frame");
                if !Interpreter::assign(&mut frame.env, &name, value) {
                    return Err(Interpreter::unknown_name(&name, span, &frame.env));
                }
            }
            Instr::CompoundAssign { name, op } => {
                let rhs = self.pop(span)?;
                let frame = self.frames.last().expect("frame");
                let current = Interpreter::lookup(&frame.env, &name)
                    .ok_or_else(|| Interpreter::unknown_name(&name, span, &frame.env))?;
                let next = Interpreter::binary_op(&current, op, &rhs, span)?;
                let frame = self.frames.last_mut().expect("frame");
                Interpreter::assign(&mut frame.env, &name, next);
            }
            Instr::AssignPath { name, segs } => {
                let index_count = segs
                    .iter()
                    .filter(|s| matches!(s, PathSegKind::Index))
                    .count();
                let mut indexes = Vec::new();
                for _ in 0..index_count {
                    indexes.push(self.pop(span)?);
                }
                indexes.reverse();
                let rhs = self.pop(span)?;
                let frame = self.frames.last().expect("frame");
                let mut root = Interpreter::lookup(&frame.env, &name)
                    .ok_or_else(|| Interpreter::unknown_name(&name, span, &frame.env))?;
                let mut index_iter = indexes.into_iter();
                let path: Vec<PathSegValue> = segs
                    .iter()
                    .map(|seg| match seg {
                        PathSegKind::Field(field) => PathSegValue::Field(field.clone()),
                        PathSegKind::Index => {
                            PathSegValue::Index(index_iter.next().expect("index value"))
                        }
                    })
                    .collect();
                set_path(&mut root, &path, rhs, span)?;
                let frame = self.frames.last_mut().expect("frame");
                Interpreter::assign(&mut frame.env, &name, root);
            }
            Instr::Pop => {
                self.pop(span)?;
            }
            Instr::Dup => {
                let value = self
                    .frames
                    .last()
                    .and_then(|f| f.stack.last().cloned())
                    .ok_or_else(|| stack_underflow(span))?;
                self.push(value);
            }
            Instr::EnterScope => {
                self.frames
                    .last_mut()
                    .expect("frame")
                    .env
                    .push(BTreeMap::new());
            }
            Instr::ExitScope => {
                self.frames.last_mut().expect("frame").env.pop();
            }
            Instr::ExitScopes(n) => {
                let frame = self.frames.last_mut().expect("frame");
                for _ in 0..n {
                    if frame.env.len() > 1 {
                        frame.env.pop();
                    }
                }
            }
            Instr::Jump(target) => {
                self.frames.last_mut().expect("frame").ip = target;
            }
            Instr::JumpIfFalse(target) => {
                let value = self.pop(span)?;
                if !value.truthy() {
                    self.frames.last_mut().expect("frame").ip = target;
                }
            }
            Instr::JumpIfNotNull(target) => {
                let is_null = matches!(
                    self.frames.last().and_then(|f| f.stack.last()),
                    Some(Value::Null)
                );
                if !is_null {
                    self.frames.last_mut().expect("frame").ip = target;
                }
            }
            Instr::Binary(op) => {
                let right = self.pop(span)?;
                let left = self.pop(span)?;
                let value = Interpreter::binary_op(&left, op, &right, span)?;
                self.charge(&value, span)?;
                self.push(value);
            }
            Instr::Unary(op) => {
                let value = self.pop(span)?;
                let result = match (op, &value) {
                    (UnOp::Neg, Value::Number(n)) => Value::Number(-n),
                    (UnOp::Neg, Value::Vec3(v)) => Value::Vec3([-v[0], -v[1], -v[2]]),
                    (UnOp::Neg, Value::Duration(s)) => Value::Duration(-s),
                    (UnOp::Neg, Value::Angle(d)) => Value::Angle(-d),
                    (UnOp::Not, _) => Value::Bool(!value.truthy()),
                    (UnOp::Neg, other) => {
                        return Err(ScriptError::new(
                            ErrorKind::Type,
                            format!("cannot negate {}", other.type_name()),
                            Some(span),
                        ));
                    }
                };
                self.push(result);
            }
            Instr::Truthy => {
                let value = self.pop(span)?;
                self.push(Value::Bool(value.truthy()));
            }
            Instr::Call(argc) => {
                let mut args = Vec::with_capacity(argc);
                for _ in 0..argc {
                    args.push(self.pop(span)?);
                }
                args.reverse();
                let callee = self.pop(span)?;
                self.call_value(host, callee, args, span)?;
            }
            Instr::Return => {
                let value = self.pop(span)?;
                let frame = self.frames.pop().expect("frame");
                self.finish_frame(frame, Some(value));
            }
            Instr::SetOutput => {
                let value = self.pop(span)?;
                self.frames.last_mut().expect("frame").output = value;
            }
            Instr::MakeList(count) => {
                let mut items = Vec::with_capacity(count);
                for _ in 0..count {
                    items.push(self.pop(span)?);
                }
                items.reverse();
                let value = Value::List(items);
                self.charge(&value, span)?;
                self.push(value);
            }
            Instr::MakeRecord(keys) => {
                let mut values = Vec::with_capacity(keys.len());
                for _ in 0..keys.len() {
                    values.push(self.pop(span)?);
                }
                values.reverse();
                let mut map = BTreeMap::new();
                for (key, value) in keys.into_iter().zip(values) {
                    map.insert(key, value);
                }
                let value = Value::Record(map);
                self.charge(&value, span)?;
                self.push(value);
            }
            Instr::Concat(count) => {
                let mut parts = Vec::with_capacity(count);
                for _ in 0..count {
                    parts.push(self.pop(span)?);
                }
                parts.reverse();
                let mut out = String::new();
                for part in &parts {
                    out.push_str(&part.display());
                }
                let value = Value::String(out);
                self.charge(&value, span)?;
                self.push(value);
            }
            Instr::MakeFunction(template) => {
                let frame = self.frames.last().expect("frame");
                let chunk = frame.chunk.functions[template].chunk.clone();
                let captured = capture_env(&frame.env);
                let function = Value::Function(Arc::new(Function {
                    name: chunk.name.clone(),
                    params: chunk.params.clone(),
                    body: chunk.body.clone(),
                    captured,
                    doc: chunk.doc.clone(),
                    chunk: Some(chunk),
                }));
                self.push(function);
            }
            Instr::Field(field) => {
                let value = self.pop(span)?;
                let result = field_access(&value, &field, span, false)?;
                self.push(result);
            }
            Instr::OptionalField(field) => {
                let value = self.pop(span)?;
                let result = field_access(&value, &field, span, true)?;
                self.push(result);
            }
            Instr::Index => {
                let index = self.pop(span)?;
                let value = self.pop(span)?;
                let result = index_access(&value, &index, span)?;
                self.push(result);
            }
            Instr::IterInit(slot) => {
                let iterable = self.pop(span)?;
                let items = match iterable {
                    Value::List(items) => items,
                    Value::Record(map) => map.into_keys().map(Value::String).collect::<Vec<_>>(),
                    Value::String(s) => s
                        .chars()
                        .map(|c| Value::String(c.to_string()))
                        .collect::<Vec<_>>(),
                    other => {
                        return Err(ScriptError::new(
                            ErrorKind::Type,
                            format!(
                                "for loop needs a list, record, or string, got {}",
                                other.type_name()
                            ),
                            Some(span),
                        ));
                    }
                };
                let frame = self.frames.last_mut().expect("frame");
                if frame.slots.len() < slot + 2 {
                    frame.slots.resize(slot + 2, Value::Null);
                }
                frame.slots[slot] = Value::List(items);
                frame.slots[slot + 1] = Value::Number(0.0);
            }
            Instr::IterNext { slot, var, end } => {
                let frame = self.frames.last_mut().expect("frame");
                let index = match frame.slots.get(slot + 1) {
                    Some(Value::Number(n)) => *n as usize,
                    _ => 0,
                };
                let item = match frame.slots.get(slot) {
                    Some(Value::List(items)) => items.get(index).cloned(),
                    _ => None,
                };
                match item {
                    Some(value) => {
                        frame.slots[slot + 1] = Value::Number((index + 1) as f64);
                        frame
                            .env
                            .last_mut()
                            .expect("env has a scope")
                            .insert(var, value);
                    }
                    None => {
                        frame.ip = end;
                    }
                }
            }
            Instr::Raise { kind, message } => {
                return Err(ScriptError::new(kind, message, Some(span)));
            }
        }
        Ok(())
    }

    fn push(&mut self, value: Value) {
        self.frames.last_mut().expect("frame").stack.push(value);
    }

    fn pop(&mut self, span: Span) -> ScriptResult<Value> {
        self.frames
            .last_mut()
            .expect("frame")
            .stack
            .pop()
            .ok_or_else(|| stack_underflow(span))
    }

    /// Call a value from within execution. Function calls push
    /// a frame and return immediately (the caller frame's stack
    /// receives the result when the callee finishes); builtin
    /// calls complete synchronously and push their result.
    fn call_value(
        &mut self,
        host: &mut dyn ScriptHost,
        callee: Value,
        args: Vec<Value>,
        span: Span,
    ) -> ScriptResult<()> {
        match callee {
            Value::Builtin(name) => {
                if let Some(profile) = &mut self.profile {
                    *profile.builtins.entry(name.to_string()).or_insert(0) += 1;
                }
                let result = {
                    let mut ctx = VmContext { vm: self, host };
                    builtins::call_builtin(&mut ctx, name, args, span)?
                };
                self.charge(&result, span)?;
                // Import pushes its own frame and delivers the
                // record on frame finish; detect that case by a
                // sentinel: import_module returns Null after
                // pushing a module frame. A cached import
                // returns the record directly.
                if name == "import" && matches!(result, Value::Null) && self.import_pending {
                    self.import_pending = false;
                    return Ok(());
                }
                self.push(result);
                Ok(())
            }
            Value::Function(function) => {
                self.push_call_frame(&function, args, span)?;
                Ok(())
            }
            other => Err(ScriptError::new(
                ErrorKind::Type,
                format!("{} is not callable", other.type_name()),
                Some(span),
            )),
        }
    }

    fn push_call_frame(
        &mut self,
        function: &Arc<Function>,
        args: Vec<Value>,
        span: Span,
    ) -> ScriptResult<()> {
        if args.len() != function.params.len() {
            return Err(ScriptError::new(
                ErrorKind::Arity,
                format!(
                    "function '{}' takes {} argument(s), got {}",
                    function.name,
                    function.params.len(),
                    args.len()
                ),
                Some(span),
            ));
        }
        // Depth counts function frames (main/module excluded),
        // matching the interpreter's call depth.
        let depth = self
            .frames
            .iter()
            .filter(|f| f.module.is_none() && f.chunk.name != "<main>")
            .count();
        if depth >= self.limits.max_call_depth {
            return Err(ScriptError::new(
                ErrorKind::Budget,
                format!("call depth limit exceeded ({})", self.limits.max_call_depth),
                Some(span),
            ));
        }
        let chunk = match &function.chunk {
            Some(chunk) => chunk.clone(),
            None => {
                // Interpreter-created closure: compile its body.
                let mut compiler = Compiler::new();
                compiler.compile_stmts(&function.body);
                Arc::new(compiler.finish(
                    &function.name,
                    function.params.clone(),
                    function.body.clone(),
                    function.doc.clone(),
                ))
            }
        };
        let mut env = seeded_env();
        for (name, value) in &function.captured {
            env[0].insert(name.clone(), value.clone());
        }
        env[0].insert(function.name.clone(), Value::Function(function.clone()));
        let mut scope = BTreeMap::new();
        for (param, arg) in function.params.iter().zip(args) {
            scope.insert(param.clone(), arg);
        }
        env.push(scope);
        self.push_frame(chunk, env, span, None);
        Ok(())
    }

    /// Synchronous call used by higher-order builtins
    /// (map/filter/fold) and watch expressions: runs the VM
    /// until the pushed frame completes. Debugger pause
    /// conditions do not apply inside builtin callbacks.
    fn call_sync(
        &mut self,
        host: &mut dyn ScriptHost,
        callee: Value,
        args: Vec<Value>,
        span: Span,
    ) -> ScriptResult<Value> {
        match callee {
            Value::Builtin(name) => {
                let base_depth = self.frames.len();
                let result = {
                    let mut ctx = VmContext { vm: self, host };
                    builtins::call_builtin(&mut ctx, name, args, span)?
                };
                if name == "import" && matches!(result, Value::Null) && self.import_pending {
                    self.import_pending = false;
                    let pause = PauseSpec {
                        stop_depth: Some(base_depth),
                        ..PauseSpec::default()
                    };
                    self.run_until(host, &pause)?;
                    if base_depth == 0 {
                        return Ok(self.finished_output.take().unwrap_or(Value::Null));
                    }
                    return self.pop(span);
                }
                Ok(result)
            }
            Value::Function(function) => {
                let base_depth = self.frames.len();
                self.push_call_frame(&function, args, span)?;
                let pause = PauseSpec {
                    stop_depth: Some(base_depth),
                    ..PauseSpec::default()
                };
                self.run_until(host, &pause)?;
                if base_depth == 0 {
                    return Ok(self.finished_output.take().unwrap_or(Value::Null));
                }
                self.pop(span)
            }
            other => Err(ScriptError::new(
                ErrorKind::Type,
                format!("{} is not callable", other.type_name()),
                Some(span),
            )),
        }
    }

    fn import_module(
        &mut self,
        _host: &mut dyn ScriptHost,
        name: &str,
        span: Span,
    ) -> ScriptResult<Value> {
        if let Some(cached) = self.import_cache.get(name) {
            return Ok(cached.clone());
        }
        if self.import_stack.iter().any(|n| n == name) {
            let mut cycle = self.import_stack.clone();
            cycle.push(name.to_string());
            return Err(ScriptError::new(
                ErrorKind::Runtime,
                format!("import cycle: {}", cycle.join(" -> ")),
                Some(span),
            ));
        }
        let module = self.modules.get(name).cloned().ok_or_else(|| {
            let mut err = ScriptError::new(
                ErrorKind::Name,
                format!("unknown module '{name}' (host provided no such package)"),
                Some(span),
            );
            let candidates: Vec<String> = self.modules.keys().cloned().collect();
            err.suggestion = builtins::suggest(name, &candidates);
            err
        })?;
        if let Err(missing) = self.capabilities.covers(&module.capabilities) {
            return Err(ScriptError::new(
                ErrorKind::Capability,
                format!("module '{name}' requires capability '{missing}' which was not granted"),
                Some(span),
            ));
        }
        let program =
            crate::parser::parse(&module.source).map_err(|e| e.with_snippet(&module.source))?;
        let mut chunk = compile_program(&program);
        // Name the chunk after the module for stacks/profiles.
        let named = Chunk {
            name: format!("<module {name}>"),
            params: Vec::new(),
            code: std::mem::take(&mut Arc::get_mut(&mut chunk).expect("fresh chunk").code),
            spans: std::mem::take(&mut Arc::get_mut(&mut chunk).expect("fresh chunk").spans),
            functions: std::mem::take(
                &mut Arc::get_mut(&mut chunk).expect("fresh chunk").functions,
            ),
            body: chunk.body.clone(),
            doc: None,
            bytecode_version: BYTECODE_VERSION,
        };
        self.import_stack.push(name.to_string());
        self.import_pending = true;
        self.push_frame(Arc::new(named), seeded_env(), span, Some(name.to_string()));
        Ok(Value::Null)
    }
}

fn stack_underflow(span: Span) -> ScriptError {
    ScriptError::new(
        ErrorKind::Runtime,
        "internal error: operand stack underflow",
        Some(span),
    )
}

/// CallContext adapter so builtins run against the VM.
struct VmContext<'a> {
    vm: &'a mut Vm,
    host: &'a mut dyn ScriptHost,
}

impl CallContext for VmContext<'_> {
    fn host_query(&mut self, name: &str) -> Result<serde_json::Value, String> {
        self.host.query(name)
    }
    fn host_query_with_args(
        &mut self,
        name: &str,
        args: &serde_json::Value,
    ) -> Result<serde_json::Value, String> {
        self.host.query_with_args(name, args)
    }
    fn push_edit(&mut self, edit: serde_json::Value, span: Span) -> ScriptResult<Value> {
        if self.vm.edits.len() >= self.vm.limits.max_edits {
            return Err(ScriptError::new(
                ErrorKind::Budget,
                format!("edit budget exhausted ({} edits)", self.vm.limits.max_edits),
                Some(span),
            ));
        }
        self.vm.edits.push(edit);
        Ok(Value::Number(self.vm.edits.len() as f64))
    }
    fn push_log(&mut self, line: String) {
        if self.vm.logs.len() < self.vm.limits.max_logs {
            self.vm.logs.push(line);
        }
    }
    fn edits_len(&self) -> usize {
        self.vm.edits.len()
    }
    fn limits(&self) -> &Limits {
        &self.vm.limits
    }
    fn capabilities(&self) -> &Capabilities {
        &self.vm.capabilities
    }
    fn call(&mut self, callee: Value, args: Vec<Value>, span: Span) -> ScriptResult<Value> {
        self.vm.call_sync(self.host, callee, args, span)
    }
    fn import_module(&mut self, name: &str, span: Span) -> ScriptResult<Value> {
        self.vm.import_module(self.host, name, span)
    }
}

#[cfg(test)]
mod tests {
    use crate::{run_interpreted, run_with_options, Engine, NullHost, Options};

    /// Answers host queries with fixed data so query-using
    /// examples (fox-story's `state()`) run identically on both
    /// engines.
    struct StubHost;
    impl crate::ScriptHost for StubHost {
        fn query(&mut self, name: &str) -> Result<serde_json::Value, String> {
            Ok(match name {
                "project_state" => serde_json::json!({
                    "project_name": "Stub", "scene_count": 3,
                }),
                _ => serde_json::json!({}),
            })
        }
    }

    fn both(source: &str) -> (crate::ScriptRun, crate::ScriptRun) {
        let vm = run_with_options(source, &mut StubHost, &Options::default()).expect("vm run");
        let interp =
            run_interpreted(source, &mut StubHost, &Options::default()).expect("interp run");
        (vm, interp)
    }

    fn assert_same(source: &str) {
        let (vm, interp) = both(source);
        assert_eq!(vm.output, interp.output, "output differs for: {source}");
        assert_eq!(vm.logs, interp.logs, "logs differ for: {source}");
        assert_eq!(vm.edits, interp.edits, "edits differ for: {source}");
        assert_eq!(vm.engine, "vm");
        assert_eq!(interp.engine, "interpreter");
    }

    fn assert_same_error(source: &str) {
        let vm = run_with_options(source, &mut NullHost, &Options::default()).unwrap_err();
        let interp = run_interpreted(source, &mut NullHost, &Options::default()).unwrap_err();
        assert_eq!(vm.kind, interp.kind, "kind differs for: {source}");
        assert_eq!(vm.message, interp.message, "message differs for: {source}");
        assert_eq!(
            vm.span.map(|s| (s.line, s.col)),
            interp.span.map(|s| (s.line, s.col)),
            "span differs for: {source}"
        );
    }

    #[test]
    fn differential_corpus() {
        let programs = [
            "1 + 2 * 3;",
            "let x = 10; x += 5; x *= 2; x;",
            "let s = \"শিয়াল\"; \"আমি ${s}!\";",
            "fn fib(n) { if n < 2 { return n; } return fib(n - 1) + fib(n - 2); } fib(15);",
            "let total = 0; for i in range(10) { if i == 5 { continue; } if i == 8 { break; } total += i; } total;",
            "let xs = [3, 1, 2]; sort(xs);",
            "map([1,2,3], fn(x) { return x * x; });",
            "fold([1,2,3,4], 0, fn(a, b) { return a + b; });",
            "filter(range(10), fn(x) { return x % 2 == 0; });",
            "let rec = {b: 2, a: 1}; rec.c = 3; [keys(rec), rec.a + rec.b + rec.c];",
            "let xs = [1, 2, 3]; xs[1] = 9; xs;",
            "let a = null; [a?.x ?? \"fallback\", {x: 3}?.x, null ?? null ?? 7];",
            "true && false || true;",
            "let v = vec3(3, 4, 0); [length(v), v.x, -v];",
            "[2s + 500ms, frames(2s, 30), 45deg + 45deg];",
            "let i = 0; while i < 5 { i += 1; } i;",
            "for k in {b: 1, a: 2} { log(k); } \"done\";",
            "for c in \"অআ\" { log(c); } 1;",
            "fn make(n) { return fn(x) { return x + n; }; } let f = make(10); f(5);",
            "let x = 1; { let x = 2; log(x); } x;",
            "add_scene({id: \"forest\", duration_frames: 90}); add_dialogue({scene: 1, character: \"fox\", text: \"ক্ষমা করো\", start_frame: 10, duration_frames: 60});",
            "[random(42, 0), random(42, 1), noise1(42, 3.5)];",
            "let s = \"\"; for i in range(3) { s += \"${i},\"; } s;",
            "if 1 > 2 { \"a\"; } else if 2 > 1 { \"b\"; } else { \"c\"; }",
            "let fns = []; for i in range(3) { fns = push(fns, fn() { return i; }); } [fns[0](), fns[1](), fns[2]()];",
            "[[1,2],[3]] + [[4]];",
            "\"abc\"[1];",
            "len(\"বিশ্বাস\");",
            "let nested = {a: {b: [10, 20]}}; nested.a.b[1] = 99; nested;",
            "fn outer() { let x = 5; fn inner() { return x * 2; } return inner(); } outer();",
        ];
        for program in programs {
            assert_same(program);
        }
    }

    #[test]
    fn differential_errors() {
        for program in [
            "1 + true;",
            "unknown_name;",
            "add_scnee({});",
            "let x = [1]; x[5];",
            "fn f(a) { return a; } f(1, 2);",
            "1 / 0;",
            "break;",
            "let r = {}; r.missing;",
            "for x in 42 { log(x); }",
            "state();",
            "\"a\" - 1;",
            "let x = 1; y = 2;",
        ] {
            assert_same_error(program);
        }
    }

    #[test]
    fn differential_generated_programs() {
        // Deterministic generator: arithmetic expression trees
        // and loop accumulators with seeded shapes.
        for seed in 0..40u64 {
            let a = seed * 7 % 13 + 1;
            let b = seed * 11 % 17 + 2;
            let c = seed * 5 % 7 + 1;
            let source = format!(
                "let total = 0; for i in range({a}) {{ total += i * {b} - {c}; if total > 100 {{ total = total % 97; }} }} [total, total * {c} + {a}];"
            );
            assert_same(&source);
        }
    }

    #[test]
    fn fox_story_example_matches_interpreter() {
        let source = include_str!("../../../examples/scripts/fox-story.rms");
        let (vm, interp) = both(source);
        assert_eq!(vm.edits, interp.edits);
        assert_eq!(vm.edits.len(), 47);
        assert_eq!(vm.output, interp.output);
    }

    #[test]
    fn budgets_are_enforced() {
        let mut options = Options::default();
        options.limits.max_steps = 5_000;
        let err = run_with_options("while true { }", &mut NullHost, &options).unwrap_err();
        assert_eq!(err.kind, crate::ErrorKind::Budget);

        let mut options = Options::default();
        options.limits.max_heap_bytes = 200;
        let err =
            run_with_options("let xs = range(1000); xs;", &mut NullHost, &options).unwrap_err();
        assert_eq!(err.kind, crate::ErrorKind::Budget);
        assert!(err.message.contains("memory budget"));

        let mut options = Options::default();
        options.limits.max_stack = 16;
        let err = run_with_options(
            "fn f(n) { return f(n + 1) + 1; } f(0);",
            &mut NullHost,
            &options,
        )
        .unwrap_err();
        assert_eq!(err.kind, crate::ErrorKind::Budget);

        let err = run_with_options(
            "fn f(n) { return f(n + 1); } f(0);",
            &mut NullHost,
            &Options::default(),
        )
        .unwrap_err();
        assert_eq!(err.kind, crate::ErrorKind::Budget);
        assert!(!err.trace.is_empty(), "error carries a call trace");
    }

    #[test]
    fn capabilities_gate_builtins() {
        let mut options = Options::default();
        options.capabilities.write = false;
        let err = run_with_options(
            "add_scene({id: \"x\", duration_frames: 10});",
            &mut NullHost,
            &options,
        )
        .unwrap_err();
        assert_eq!(err.kind, crate::ErrorKind::Capability);
        assert!(err.message.contains("write"));

        // Header directives narrow but never widen.
        let err = run_with_options(
            "// @capabilities: query\nadd_scene({id: \"x\", duration_frames: 10});",
            &mut NullHost,
            &Options::default(),
        )
        .unwrap_err();
        assert_eq!(err.kind, crate::ErrorKind::Capability);

        let options = Options {
            capabilities: crate::Capabilities::none(),
            ..Options::default()
        };
        let run = run_with_options("// @capabilities: write\n1 + 1;", &mut NullHost, &options)
            .expect("pure computation needs no grant");
        assert_eq!(run.output, serde_json::json!(2.0));

        let err = run_with_options(
            "// @capabilities: fly\n1;",
            &mut NullHost,
            &Options::default(),
        )
        .unwrap_err();
        assert_eq!(err.kind, crate::ErrorKind::Capability);
    }

    #[test]
    fn header_limits_narrow() {
        let err = run_with_options(
            "// @limits: steps=100\nlet t = 0; for i in range(10000) { t += i; } t;",
            &mut NullHost,
            &Options::default(),
        )
        .unwrap_err();
        assert_eq!(err.kind, crate::ErrorKind::Budget);
    }

    #[test]
    fn modules_import_and_cycle() {
        let mut options = Options::default();
        options.modules.insert(
            "helpers".to_string(),
            crate::ModuleSource {
                source: "fn double(n) { return n * 2; } let answer = 42;".to_string(),
                capabilities: vec![],
            },
        );
        for engine in [Engine::Vm, Engine::Interpreter] {
            options.engine = engine;
            let run = run_with_options(
                "let h = import(\"helpers\"); [h.double(21), h.answer];",
                &mut NullHost,
                &options,
            )
            .expect("import runs");
            assert_eq!(run.output, serde_json::json!([42.0, 42.0]));
        }

        options.engine = Engine::Vm;
        options.modules.insert(
            "a".to_string(),
            crate::ModuleSource {
                source: "let b = import(\"b\");".to_string(),
                capabilities: vec![],
            },
        );
        options.modules.insert(
            "b".to_string(),
            crate::ModuleSource {
                source: "let a = import(\"a\");".to_string(),
                capabilities: vec![],
            },
        );
        let err = run_with_options("import(\"a\");", &mut NullHost, &options).unwrap_err();
        assert!(err.message.contains("import cycle"), "{}", err.message);

        // Module capability requirement enforced.
        options.modules.insert(
            "writer".to_string(),
            crate::ModuleSource {
                source: "add_scene({id: \"x\", duration_frames: 10});".to_string(),
                capabilities: vec!["write".to_string()],
            },
        );
        options.capabilities.write = false;
        let err = run_with_options("import(\"writer\");", &mut NullHost, &options).unwrap_err();
        assert_eq!(err.kind, crate::ErrorKind::Capability);
    }

    #[test]
    fn profile_counts() {
        let options = Options {
            profile: true,
            ..Options::default()
        };
        let run = run_with_options(
            "fn hot(n) { let t = 0; for i in range(n) { t += i; } return t; } hot(50);",
            &mut NullHost,
            &options,
        )
        .expect("profiled run");
        let profile = run.profile.expect("profile present");
        assert!(profile.instructions > 0);
        assert!(profile.functions.get("hot").copied().unwrap_or(0) > 0);
        assert!(profile.builtins.get("range").copied().unwrap_or(0) >= 1);
        assert!(profile.to_markdown().contains("hot"));
    }

    #[test]
    fn disassembly_lists_instructions() {
        let chunk = crate::compile("let x = 1 + 2; x;").expect("compile");
        let listing = crate::disassemble(&chunk);
        assert!(listing.contains("Binary(Add)"), "{listing}");
        assert!(listing.contains("bytecode v1"));
    }

    #[test]
    fn mutated_sources_never_panic() {
        // Seeded mutation fuzz over parser/compiler/VM: every
        // outcome is Ok or a structured error, never a panic.
        let seed_source = "fn f(n) { let t = 0; for i in range(n) { t += i * 2; } return t; } let xs = [1, 2, 3]; [f(10), xs[1], \"x${f(2)}\"];";
        let bytes: Vec<char> = seed_source.chars().collect();
        for seed in 0..300u64 {
            let mut mutated = bytes.clone();
            let mut state = seed.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(1);
            for _ in 0..4 {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                let at = (state as usize) % mutated.len();
                let replacement = ['{', '}', '(', ')', ';', '+', '"', '9', 'x', '[', ']']
                    [(state >> 8) as usize % 11];
                mutated[at] = replacement;
            }
            let source: String = mutated.into_iter().collect();
            let mut options = Options::default();
            options.limits.max_steps = 50_000;
            options.limits.deadline_ms = 2_000;
            let _ = run_with_options(&source, &mut NullHost, &options);
            let _ = run_interpreted(&source, &mut NullHost, &options);
        }
    }
}
