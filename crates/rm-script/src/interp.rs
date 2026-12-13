//! Tree-walking interpreter with step budget, call-depth limit,
//! and wall-clock deadline (RM-1079, RM-1068, RM-1069 closures
//! with deterministic capture-by-value).

use crate::builtins;
use crate::parser::{
    AssignOp, BinOp, Expr, ExprKind, PathSeg, Program, Stmt, StmtKind, StrSegment, UnOp,
};
use crate::{
    value_size, CallContext, Capabilities, ErrorKind, Function, Limits, ModuleSource, Options,
    ScriptError, ScriptHost, ScriptResult, ScriptRun, Span, Value,
};
use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Instant;

pub struct Interpreter<'h> {
    pub host: &'h mut dyn ScriptHost,
    pub limits: Limits,
    pub capabilities: Capabilities,
    pub modules: BTreeMap<String, ModuleSource>,
    pub edits: Vec<serde_json::Value>,
    pub logs: Vec<String>,
    steps: u64,
    depth: usize,
    started: Instant,
    heap_bytes: usize,
    call_stack: Vec<String>,
    import_cache: BTreeMap<String, Value>,
    import_stack: Vec<String>,
}

enum Flow {
    Normal,
    Break,
    Continue,
    Return(Value),
}

pub(crate) type Env = Vec<BTreeMap<String, Value>>;

impl<'h> Interpreter<'h> {
    pub fn new(host: &'h mut dyn ScriptHost, options: &Options) -> Interpreter<'h> {
        Interpreter {
            host,
            limits: options.limits.clone(),
            capabilities: options.capabilities,
            modules: options.modules.clone(),
            edits: Vec::new(),
            logs: Vec::new(),
            steps: 0,
            depth: 0,
            started: Instant::now(),
            heap_bytes: 0,
            call_stack: Vec::new(),
            import_cache: BTreeMap::new(),
            import_stack: Vec::new(),
        }
    }

    /// Charge estimated allocation against the heap budget.
    pub fn charge(&mut self, value: &Value, span: Span) -> ScriptResult<()> {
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

    pub fn run_program(&mut self, program: &Program) -> ScriptResult<ScriptRun> {
        let mut env: Env = vec![BTreeMap::new()];
        // Builtins are ordinary values in the root scope, so a
        // script may shadow them with `let` in an inner scope.
        for name in builtins::all_builtin_names() {
            env[0].insert(name.to_string(), Value::Builtin(name));
        }
        let mut output = Value::Null;
        for stmt in &program.stmts {
            match self.exec(stmt, &mut env, &mut output)? {
                Flow::Return(value) => {
                    output = value;
                    break;
                }
                Flow::Break | Flow::Continue => {
                    return Err(ScriptError::new(
                        ErrorKind::Runtime,
                        "break/continue outside a loop",
                        Some(stmt.span),
                    ))
                }
                Flow::Normal => {}
            }
        }
        Ok(ScriptRun {
            output: output.to_json(),
            logs: std::mem::take(&mut self.logs),
            edits: std::mem::take(&mut self.edits),
            steps: self.steps,
            engine: "interpreter".to_string(),
            instructions: self.steps,
            peak_stack: 0,
            heap_bytes: self.heap_bytes,
            profile: None,
        })
    }

    fn step(&mut self, span: Span) -> ScriptResult<()> {
        self.steps += 1;
        if self.steps > self.limits.max_steps {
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
            && self.steps.is_multiple_of(1024)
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

    pub(crate) fn lookup(env: &Env, name: &str) -> Option<Value> {
        env.iter().rev().find_map(|scope| scope.get(name).cloned())
    }

    pub(crate) fn assign(env: &mut Env, name: &str, value: Value) -> bool {
        for scope in env.iter_mut().rev() {
            if scope.contains_key(name) {
                scope.insert(name.to_string(), value);
                return true;
            }
        }
        false
    }

    fn exec_block(
        &mut self,
        stmts: &[Stmt],
        env: &mut Env,
        output: &mut Value,
    ) -> ScriptResult<Flow> {
        env.push(BTreeMap::new());
        let mut result = Ok(Flow::Normal);
        for stmt in stmts {
            match self.exec(stmt, env, output) {
                Ok(Flow::Normal) => {}
                Ok(flow) => {
                    result = Ok(flow);
                    break;
                }
                Err(e) => {
                    result = Err(e);
                    break;
                }
            }
        }
        env.pop();
        result
    }

    fn exec(&mut self, stmt: &Stmt, env: &mut Env, output: &mut Value) -> ScriptResult<Flow> {
        self.step(stmt.span)?;
        match &stmt.kind {
            StmtKind::Let { name, value } => {
                let value = self.eval(value, env)?;
                env.last_mut()
                    .expect("env has a scope")
                    .insert(name.clone(), value);
                Ok(Flow::Normal)
            }
            StmtKind::Assign { name, op, value } => {
                let rhs = self.eval(value, env)?;
                let next = if *op == AssignOp::Set {
                    rhs
                } else {
                    let current = Self::lookup(env, name)
                        .ok_or_else(|| Self::unknown_name(name, stmt.span, env))?;
                    let binop = match op {
                        AssignOp::Add => BinOp::Add,
                        AssignOp::Sub => BinOp::Sub,
                        AssignOp::Mul => BinOp::Mul,
                        AssignOp::Div => BinOp::Div,
                        AssignOp::Set => unreachable!(),
                    };
                    Self::binary_op(&current, binop, &rhs, stmt.span)?
                };
                if !Self::assign(env, name, next) {
                    return Err(Self::unknown_name(name, stmt.span, env));
                }
                Ok(Flow::Normal)
            }
            StmtKind::AssignPath { name, path, value } => {
                let rhs = self.eval(value, env)?;
                let mut root = Self::lookup(env, name)
                    .ok_or_else(|| Self::unknown_name(name, stmt.span, env))?;
                // Resolve index expressions first.
                let mut segs: Vec<PathSegValue> = Vec::new();
                for seg in path {
                    match seg {
                        PathSeg::Field(field) => segs.push(PathSegValue::Field(field.clone())),
                        PathSeg::Index(expr) => {
                            segs.push(PathSegValue::Index(self.eval(expr, env)?))
                        }
                    }
                }
                set_path(&mut root, &segs, rhs, stmt.span)?;
                Self::assign(env, name, root);
                Ok(Flow::Normal)
            }
            StmtKind::FnDecl {
                name,
                params,
                body,
                doc,
            } => {
                let captured = capture_env(env);
                let function = Value::Function(Arc::new(Function {
                    name: name.clone(),
                    params: params.clone(),
                    body: body.clone(),
                    captured,
                    doc: doc.clone(),
                    chunk: None,
                }));
                env.last_mut()
                    .expect("env has a scope")
                    .insert(name.clone(), function);
                Ok(Flow::Normal)
            }
            StmtKind::If {
                cond,
                then,
                otherwise,
            } => {
                if self.eval(cond, env)?.truthy() {
                    self.exec_block(then, env, output)
                } else {
                    self.exec_block(otherwise, env, output)
                }
            }
            StmtKind::While { cond, body } => {
                loop {
                    self.step(stmt.span)?;
                    if !self.eval(cond, env)?.truthy() {
                        break;
                    }
                    match self.exec_block(body, env, output)? {
                        Flow::Break => break,
                        Flow::Return(v) => return Ok(Flow::Return(v)),
                        _ => {}
                    }
                }
                Ok(Flow::Normal)
            }
            StmtKind::For { var, iter, body } => {
                let iterable = self.eval(iter, env)?;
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
                            Some(stmt.span),
                        ))
                    }
                };
                for item in items {
                    self.step(stmt.span)?;
                    env.push(BTreeMap::new());
                    env.last_mut()
                        .expect("env has a scope")
                        .insert(var.clone(), item);
                    let flow = self.exec_block_inner(body, env, output);
                    env.pop();
                    match flow? {
                        Flow::Break => break,
                        Flow::Return(v) => return Ok(Flow::Return(v)),
                        _ => {}
                    }
                }
                Ok(Flow::Normal)
            }
            StmtKind::Return(value) => {
                let value = match value {
                    Some(expr) => self.eval(expr, env)?,
                    None => Value::Null,
                };
                Ok(Flow::Return(value))
            }
            StmtKind::Break => Ok(Flow::Break),
            StmtKind::Continue => Ok(Flow::Continue),
            StmtKind::Expr(expr) => {
                *output = self.eval(expr, env)?;
                Ok(Flow::Normal)
            }
            StmtKind::Block(stmts) => self.exec_block(stmts, env, output),
        }
    }

    /// Execute statements in the current (already pushed) scope.
    fn exec_block_inner(
        &mut self,
        stmts: &[Stmt],
        env: &mut Env,
        output: &mut Value,
    ) -> ScriptResult<Flow> {
        for stmt in stmts {
            match self.exec(stmt, env, output)? {
                Flow::Normal => {}
                flow => return Ok(flow),
            }
        }
        Ok(Flow::Normal)
    }

    pub(crate) fn unknown_name(name: &str, span: Span, env: &Env) -> ScriptError {
        let mut candidates: Vec<String> = Vec::new();
        for scope in env {
            candidates.extend(scope.keys().cloned());
        }
        let mut err = ScriptError::new(
            ErrorKind::Name,
            format!("unknown name '{name}'"),
            Some(span),
        );
        err.suggestion = builtins::suggest(name, &candidates);
        err
    }

    pub fn eval(&mut self, expr: &Expr, env: &mut Env) -> ScriptResult<Value> {
        self.step(expr.span)?;
        match &expr.kind {
            ExprKind::Null => Ok(Value::Null),
            ExprKind::Bool(b) => Ok(Value::Bool(*b)),
            ExprKind::Number(n) => Ok(Value::Number(*n)),
            ExprKind::Duration(s) => Ok(Value::Duration(*s)),
            ExprKind::Angle(d) => Ok(Value::Angle(*d)),
            ExprKind::Str(segments) => {
                let mut out = String::new();
                for segment in segments {
                    match segment {
                        StrSegment::Text(text) => out.push_str(text),
                        StrSegment::Expr(inner) => out.push_str(&self.eval(inner, env)?.display()),
                    }
                }
                let value = Value::String(out);
                self.charge(&value, expr.span)?;
                Ok(value)
            }
            ExprKind::Ident(name) => {
                Self::lookup(env, name).ok_or_else(|| Self::unknown_name(name, expr.span, env))
            }
            ExprKind::List(items) => {
                let mut values = Vec::with_capacity(items.len());
                for item in items {
                    values.push(self.eval(item, env)?);
                }
                let value = Value::List(values);
                self.charge(&value, expr.span)?;
                Ok(value)
            }
            ExprKind::Record(fields) => {
                let mut map = BTreeMap::new();
                for (key, value) in fields {
                    map.insert(key.clone(), self.eval(value, env)?);
                }
                let value = Value::Record(map);
                self.charge(&value, expr.span)?;
                Ok(value)
            }
            ExprKind::Unary(op, inner) => {
                let value = self.eval(inner, env)?;
                match (op, &value) {
                    (UnOp::Neg, Value::Number(n)) => Ok(Value::Number(-n)),
                    (UnOp::Neg, Value::Vec3(v)) => Ok(Value::Vec3([-v[0], -v[1], -v[2]])),
                    (UnOp::Neg, Value::Duration(s)) => Ok(Value::Duration(-s)),
                    (UnOp::Neg, Value::Angle(d)) => Ok(Value::Angle(-d)),
                    (UnOp::Not, _) => Ok(Value::Bool(!value.truthy())),
                    (UnOp::Neg, other) => Err(ScriptError::new(
                        ErrorKind::Type,
                        format!("cannot negate {}", other.type_name()),
                        Some(expr.span),
                    )),
                }
            }
            ExprKind::Binary(left, op, right) => {
                // Short-circuiting operators first.
                match op {
                    BinOp::And => {
                        let l = self.eval(left, env)?;
                        if !l.truthy() {
                            return Ok(Value::Bool(false));
                        }
                        return Ok(Value::Bool(self.eval(right, env)?.truthy()));
                    }
                    BinOp::Or => {
                        let l = self.eval(left, env)?;
                        if l.truthy() {
                            return Ok(Value::Bool(true));
                        }
                        return Ok(Value::Bool(self.eval(right, env)?.truthy()));
                    }
                    BinOp::NullCoalesce => {
                        let l = self.eval(left, env)?;
                        if matches!(l, Value::Null) {
                            return self.eval(right, env);
                        }
                        return Ok(l);
                    }
                    _ => {}
                }
                let l = self.eval(left, env)?;
                let r = self.eval(right, env)?;
                Self::binary_op(&l, *op, &r, expr.span)
            }
            ExprKind::Call(callee, arg_exprs) => {
                let callee_value = self.eval(callee, env)?;
                let mut args = Vec::with_capacity(arg_exprs.len());
                for arg in arg_exprs {
                    args.push(self.eval(arg, env)?);
                }
                self.call(callee_value, args, expr.span)
            }
            ExprKind::Field(object, field) => {
                let value = self.eval(object, env)?;
                field_access(&value, field, expr.span, false)
            }
            ExprKind::OptionalField(object, field) => {
                let value = self.eval(object, env)?;
                field_access(&value, field, expr.span, true)
            }
            ExprKind::Index(object, index) => {
                let value = self.eval(object, env)?;
                let index = self.eval(index, env)?;
                index_access(&value, &index, expr.span)
            }
            ExprKind::Lambda { params, body } => Ok(Value::Function(Arc::new(Function {
                name: "<lambda>".to_string(),
                params: params.clone(),
                body: body.clone(),
                captured: capture_env(env),
                doc: None,
                chunk: None,
            }))),
        }
    }

    pub fn call(&mut self, callee: Value, args: Vec<Value>, span: Span) -> ScriptResult<Value> {
        match callee {
            Value::Builtin(name) => builtins::call_builtin(self, name, args, span),
            Value::Function(function) => {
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
                if self.depth >= self.limits.max_call_depth {
                    return Err(ScriptError::new(
                        ErrorKind::Budget,
                        format!("call depth limit exceeded ({})", self.limits.max_call_depth),
                        Some(span),
                    ));
                }
                // Fresh env: builtins + captured + params. The
                // function itself is visible for recursion.
                let mut env: Env = vec![BTreeMap::new()];
                for name in builtins::all_builtin_names() {
                    env[0].insert(name.to_string(), Value::Builtin(name));
                }
                for (name, value) in &function.captured {
                    env[0].insert(name.clone(), value.clone());
                }
                env[0].insert(function.name.clone(), Value::Function(function.clone()));
                let mut scope = BTreeMap::new();
                for (param, arg) in function.params.iter().zip(args) {
                    scope.insert(param.clone(), arg);
                }
                env.push(scope);
                self.depth += 1;
                self.call_stack
                    .push(format!("{} at {}:{}", function.name, span.line, span.col));
                let mut output = Value::Null;
                let result = self.exec_block_inner(&function.body, &mut env, &mut output);
                let trace = self.call_stack.clone();
                self.call_stack.pop();
                self.depth -= 1;
                let result = result.map_err(|mut e| {
                    if e.trace.is_empty() {
                        e.trace = Box::new(trace);
                    }
                    e
                });
                match result? {
                    Flow::Return(value) => Ok(value),
                    Flow::Break | Flow::Continue => Err(ScriptError::new(
                        ErrorKind::Runtime,
                        "break/continue outside a loop",
                        Some(span),
                    )),
                    Flow::Normal => Ok(output),
                }
            }
            other => Err(ScriptError::new(
                ErrorKind::Type,
                format!("{} is not callable", other.type_name()),
                Some(span),
            )),
        }
    }

    pub(crate) fn binary_op(
        left: &Value,
        op: BinOp,
        right: &Value,
        span: Span,
    ) -> ScriptResult<Value> {
        let type_err = |l: &Value, r: &Value| {
            ScriptError::new(
                ErrorKind::Type,
                format!(
                    "cannot apply {} to {} and {}",
                    op_name(op),
                    l.type_name(),
                    r.type_name()
                ),
                Some(span),
            )
        };
        match op {
            BinOp::Eq => return Ok(Value::Bool(values_equal(left, right))),
            BinOp::NotEq => return Ok(Value::Bool(!values_equal(left, right))),
            BinOp::Lt | BinOp::LtEq | BinOp::Gt | BinOp::GtEq => {
                let ord = compare(left, right).ok_or_else(|| type_err(left, right))?;
                let result = match op {
                    BinOp::Lt => ord == std::cmp::Ordering::Less,
                    BinOp::LtEq => ord != std::cmp::Ordering::Greater,
                    BinOp::Gt => ord == std::cmp::Ordering::Greater,
                    _ => ord != std::cmp::Ordering::Less,
                };
                return Ok(Value::Bool(result));
            }
            _ => {}
        }
        match (left, right) {
            (Value::Number(a), Value::Number(b)) => {
                let result = match op {
                    BinOp::Add => a + b,
                    BinOp::Sub => a - b,
                    BinOp::Mul => a * b,
                    BinOp::Div => {
                        if *b == 0.0 {
                            return Err(ScriptError::new(
                                ErrorKind::Runtime,
                                "division by zero",
                                Some(span),
                            ));
                        }
                        a / b
                    }
                    BinOp::Mod => {
                        if *b == 0.0 {
                            return Err(ScriptError::new(
                                ErrorKind::Runtime,
                                "modulo by zero",
                                Some(span),
                            ));
                        }
                        a % b
                    }
                    _ => return Err(type_err(left, right)),
                };
                Ok(Value::Number(result))
            }
            (Value::String(a), Value::String(b)) if op == BinOp::Add => {
                Ok(Value::String(format!("{a}{b}")))
            }
            (Value::String(a), other) if op == BinOp::Add => {
                Ok(Value::String(format!("{a}{}", other.display())))
            }
            (Value::Vec3(a), Value::Vec3(b)) => match op {
                BinOp::Add => Ok(Value::Vec3([a[0] + b[0], a[1] + b[1], a[2] + b[2]])),
                BinOp::Sub => Ok(Value::Vec3([a[0] - b[0], a[1] - b[1], a[2] - b[2]])),
                _ => Err(type_err(left, right)),
            },
            (Value::Vec3(a), Value::Number(s)) => match op {
                BinOp::Mul => Ok(Value::Vec3([a[0] * s, a[1] * s, a[2] * s])),
                BinOp::Div => {
                    if *s == 0.0 {
                        Err(ScriptError::new(
                            ErrorKind::Runtime,
                            "division by zero",
                            Some(span),
                        ))
                    } else {
                        Ok(Value::Vec3([a[0] / s, a[1] / s, a[2] / s]))
                    }
                }
                _ => Err(type_err(left, right)),
            },
            (Value::Number(s), Value::Vec3(a)) if op == BinOp::Mul => {
                Ok(Value::Vec3([a[0] * s, a[1] * s, a[2] * s]))
            }
            (Value::Duration(a), Value::Duration(b)) => match op {
                BinOp::Add => Ok(Value::Duration(a + b)),
                BinOp::Sub => Ok(Value::Duration(a - b)),
                BinOp::Div => {
                    if *b == 0.0 {
                        Err(ScriptError::new(
                            ErrorKind::Runtime,
                            "division by zero",
                            Some(span),
                        ))
                    } else {
                        Ok(Value::Number(a / b))
                    }
                }
                _ => Err(type_err(left, right)),
            },
            (Value::Duration(a), Value::Number(s)) => match op {
                BinOp::Mul => Ok(Value::Duration(a * s)),
                BinOp::Div => Ok(Value::Duration(a / s)),
                _ => Err(type_err(left, right)),
            },
            (Value::Angle(a), Value::Angle(b)) => match op {
                BinOp::Add => Ok(Value::Angle(a + b)),
                BinOp::Sub => Ok(Value::Angle(a - b)),
                _ => Err(type_err(left, right)),
            },
            (Value::List(a), Value::List(b)) if op == BinOp::Add => {
                let mut out = a.clone();
                out.extend(b.iter().cloned());
                Ok(Value::List(out))
            }
            _ => Err(type_err(left, right)),
        }
    }
}

pub(crate) fn capture_env(env: &Env) -> Vec<(String, Value)> {
    // Capture-by-value, innermost binding wins; builtins are
    // re-seeded at call time so they are not captured.
    let mut seen = std::collections::BTreeSet::new();
    let mut captured = Vec::new();
    for scope in env.iter().rev() {
        for (name, value) in scope {
            if matches!(value, Value::Builtin(_)) {
                continue;
            }
            if seen.insert(name.clone()) {
                captured.push((name.clone(), value.clone()));
            }
        }
    }
    captured
}

pub(crate) enum PathSegValue {
    Field(String),
    Index(Value),
}

pub(crate) fn set_path(
    root: &mut Value,
    segs: &[PathSegValue],
    value: Value,
    span: Span,
) -> ScriptResult<()> {
    if segs.is_empty() {
        *root = value;
        return Ok(());
    }
    match (&segs[0], root) {
        (PathSegValue::Field(field), Value::Record(map)) => {
            let entry = map.entry(field.clone()).or_insert(Value::Null);
            set_path(entry, &segs[1..], value, span)
        }
        (PathSegValue::Index(index), Value::List(items)) => {
            let i = as_index(index, items.len(), span)?;
            set_path(&mut items[i], &segs[1..], value, span)
        }
        (PathSegValue::Index(index), Value::Record(map)) => {
            let key = match index {
                Value::String(s) => s.clone(),
                other => {
                    return Err(ScriptError::new(
                        ErrorKind::Type,
                        format!("record index must be a string, got {}", other.type_name()),
                        Some(span),
                    ))
                }
            };
            let entry = map.entry(key).or_insert(Value::Null);
            set_path(entry, &segs[1..], value, span)
        }
        (_, other) => Err(ScriptError::new(
            ErrorKind::Type,
            format!("cannot assign into {}", other.type_name()),
            Some(span),
        )),
    }
}

fn as_index(value: &Value, len: usize, span: Span) -> ScriptResult<usize> {
    match value {
        Value::Number(n) if *n >= 0.0 && n.fract() == 0.0 && (*n as usize) < len => Ok(*n as usize),
        Value::Number(n) => Err(ScriptError::new(
            ErrorKind::Runtime,
            format!("index {n} out of bounds for length {len}"),
            Some(span),
        )),
        other => Err(ScriptError::new(
            ErrorKind::Type,
            format!("index must be a number, got {}", other.type_name()),
            Some(span),
        )),
    }
}

pub(crate) fn field_access(
    value: &Value,
    field: &str,
    span: Span,
    optional: bool,
) -> ScriptResult<Value> {
    match value {
        Value::Null if optional => Ok(Value::Null),
        Value::Record(map) => match map.get(field) {
            Some(v) => Ok(v.clone()),
            None if optional => Ok(Value::Null),
            None => Err(ScriptError::new(
                ErrorKind::Name,
                format!("record has no field '{field}'"),
                Some(span),
            )),
        },
        Value::Vec3(v) => match field {
            "x" => Ok(Value::Number(v[0])),
            "y" => Ok(Value::Number(v[1])),
            "z" => Ok(Value::Number(v[2])),
            _ => Err(ScriptError::new(
                ErrorKind::Name,
                format!("vec3 has no field '{field}' (use x, y, z)"),
                Some(span),
            )),
        },
        Value::Quat(q) => match field {
            "x" => Ok(Value::Number(q[0])),
            "y" => Ok(Value::Number(q[1])),
            "z" => Ok(Value::Number(q[2])),
            "w" => Ok(Value::Number(q[3])),
            _ => Err(ScriptError::new(
                ErrorKind::Name,
                format!("quat has no field '{field}' (use x, y, z, w)"),
                Some(span),
            )),
        },
        Value::Color(c) => match field {
            "r" => Ok(Value::Number(c[0])),
            "g" => Ok(Value::Number(c[1])),
            "b" => Ok(Value::Number(c[2])),
            "a" => Ok(Value::Number(c[3])),
            _ => Err(ScriptError::new(
                ErrorKind::Name,
                format!("color has no field '{field}' (use r, g, b, a)"),
                Some(span),
            )),
        },
        Value::Duration(s) if field == "seconds" => Ok(Value::Number(*s)),
        Value::Angle(d) if field == "degrees" => Ok(Value::Number(*d)),
        Value::List(items) if field == "len" => Ok(Value::Number(items.len() as f64)),
        Value::String(s) if field == "len" => Ok(Value::Number(s.chars().count() as f64)),
        other => Err(ScriptError::new(
            ErrorKind::Type,
            format!("{} has no field '{field}'", other.type_name()),
            Some(span),
        )),
    }
}

pub(crate) fn index_access(value: &Value, index: &Value, span: Span) -> ScriptResult<Value> {
    match (value, index) {
        (Value::List(items), _) => Ok(items[as_index(index, items.len(), span)?].clone()),
        (Value::Record(map), Value::String(key)) => {
            Ok(map.get(key).cloned().unwrap_or(Value::Null))
        }
        (Value::String(s), Value::Number(n)) => {
            let chars: Vec<char> = s.chars().collect();
            let i = as_index(index, chars.len(), span)?;
            let _ = n;
            Ok(Value::String(chars[i].to_string()))
        }
        (other, _) => Err(ScriptError::new(
            ErrorKind::Type,
            format!("{} is not indexable", other.type_name()),
            Some(span),
        )),
    }
}

fn values_equal(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Null, Value::Null) => true,
        (Value::Bool(x), Value::Bool(y)) => x == y,
        (Value::Number(x), Value::Number(y)) => x == y,
        (Value::String(x), Value::String(y)) => x == y,
        (Value::Vec3(x), Value::Vec3(y)) => x == y,
        (Value::Quat(x), Value::Quat(y)) => x == y,
        (Value::Color(x), Value::Color(y)) => x == y,
        (Value::Duration(x), Value::Duration(y)) => x == y,
        (Value::Angle(x), Value::Angle(y)) => x == y,
        (Value::List(x), Value::List(y)) => {
            x.len() == y.len() && x.iter().zip(y).all(|(p, q)| values_equal(p, q))
        }
        (Value::Record(x), Value::Record(y)) => {
            x.len() == y.len()
                && x.iter()
                    .all(|(k, v)| y.get(k).map(|w| values_equal(v, w)).unwrap_or(false))
        }
        _ => false,
    }
}

fn compare(a: &Value, b: &Value) -> Option<std::cmp::Ordering> {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => x.partial_cmp(y),
        (Value::String(x), Value::String(y)) => Some(x.cmp(y)),
        (Value::Duration(x), Value::Duration(y)) => x.partial_cmp(y),
        (Value::Angle(x), Value::Angle(y)) => x.partial_cmp(y),
        _ => None,
    }
}

fn op_name(op: BinOp) -> &'static str {
    match op {
        BinOp::Add => "'+'",
        BinOp::Sub => "'-'",
        BinOp::Mul => "'*'",
        BinOp::Div => "'/'",
        BinOp::Mod => "'%'",
        BinOp::Eq => "'=='",
        BinOp::NotEq => "'!='",
        BinOp::Lt => "'<'",
        BinOp::LtEq => "'<='",
        BinOp::Gt => "'>'",
        BinOp::GtEq => "'>='",
        BinOp::And => "'&&'",
        BinOp::Or => "'||'",
        BinOp::NullCoalesce => "'??'",
    }
}

impl CallContext for Interpreter<'_> {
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
        if self.edits.len() >= self.limits.max_edits {
            return Err(ScriptError::new(
                ErrorKind::Budget,
                format!("edit budget exhausted ({} edits)", self.limits.max_edits),
                Some(span),
            ));
        }
        self.edits.push(edit);
        Ok(Value::Number(self.edits.len() as f64))
    }
    fn push_log(&mut self, line: String) {
        if self.logs.len() < self.limits.max_logs {
            self.logs.push(line);
        }
    }
    fn edits_len(&self) -> usize {
        self.edits.len()
    }
    fn limits(&self) -> &Limits {
        &self.limits
    }
    fn capabilities(&self) -> &Capabilities {
        &self.capabilities
    }
    fn call(&mut self, callee: Value, args: Vec<Value>, span: Span) -> ScriptResult<Value> {
        Interpreter::call(self, callee, args, span)
    }
    fn import_module(&mut self, name: &str, span: Span) -> ScriptResult<Value> {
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
        let mut env: Env = vec![BTreeMap::new()];
        for builtin in builtins::all_builtin_names() {
            env[0].insert(builtin.to_string(), Value::Builtin(builtin));
        }
        self.import_stack.push(name.to_string());
        let mut output = Value::Null;
        let mut result = Ok(());
        for stmt in &program.stmts {
            match self.exec(stmt, &mut env, &mut output) {
                Ok(Flow::Normal) => {}
                Ok(Flow::Return(_)) => break,
                Ok(Flow::Break | Flow::Continue) => {
                    result = Err(ScriptError::new(
                        ErrorKind::Runtime,
                        "break/continue outside a loop",
                        Some(stmt.span),
                    ));
                    break;
                }
                Err(e) => {
                    result = Err(e);
                    break;
                }
            }
        }
        self.import_stack.pop();
        result?;
        let bindings: BTreeMap<String, Value> = env[0]
            .iter()
            .filter(|(_, v)| !matches!(v, Value::Builtin(_)))
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();
        let value = Value::Record(bindings);
        self.import_cache.insert(name.to_string(), value.clone());
        Ok(value)
    }
}
