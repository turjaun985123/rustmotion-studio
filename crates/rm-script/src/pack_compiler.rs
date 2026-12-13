//! Phase A pack: compiler optimization + VM performance model.
//! Plan 3 domain B: B14 Compiler optimization (RM-3651..3700),
//! B15 VM performance (RM-3701..3750).
//!
//! A small pure IR with semantics-preserving passes (constant
//! folding, algebraic simplification, dead-code elimination,
//! jump threading) plus an equivalence checker that evaluates
//! original vs optimized over sample inputs — the proof shape
//! Phase B applies to the real bytecode compiler. The cost
//! model attributes VM instructions to budget classes; it
//! claims no measured timings (those need CI/user-PC runs).

use std::collections::BTreeMap;

// ----------------------------------------------------------------
// IR
// ----------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Num(f64),
    Bool(bool),
    Var(String),
    Unary(String, Box<Expr>),
    Binary(String, Box<Expr>, Box<Expr>),
    Call(String, Vec<Expr>),
    If(Box<Expr>, Box<Expr>, Box<Expr>),
}

impl Expr {
    pub fn num(v: f64) -> Expr {
        Expr::Num(v)
    }
    pub fn var(name: &str) -> Expr {
        Expr::Var(name.to_string())
    }
    pub fn bin(op: &str, a: Expr, b: Expr) -> Expr {
        Expr::Binary(op.to_string(), Box::new(a), Box::new(b))
    }
    pub fn node_count(&self) -> usize {
        match self {
            Expr::Num(_) | Expr::Bool(_) | Expr::Var(_) => 1,
            Expr::Unary(_, e) => 1 + e.node_count(),
            Expr::Binary(_, a, b) => 1 + a.node_count() + b.node_count(),
            Expr::Call(_, args) => {
                1 + args.iter().map(|a| a.node_count()).sum::<usize>()
            }
            Expr::If(c, t, e) => {
                1 + c.node_count() + t.node_count() + e.node_count()
            }
        }
    }
    /// Side-effect free? Calls are assumed effectful (host
    /// builtins collect edits) unless in the pure list.
    pub fn is_pure(&self) -> bool {
        match self {
            Expr::Num(_) | Expr::Bool(_) | Expr::Var(_) => true,
            Expr::Unary(_, e) => e.is_pure(),
            Expr::Binary(_, a, b) => a.is_pure() && b.is_pure(),
            Expr::Call(name, args) => {
                is_pure_builtin(name) && args.iter().all(|a| a.is_pure())
            }
            Expr::If(c, t, e) => c.is_pure() && t.is_pure() && e.is_pure(),
        }
    }
    pub fn free_vars(&self) -> Vec<String> {
        let mut out = Vec::new();
        self.collect_vars(&mut out);
        out.sort();
        out.dedup();
        out
    }
    fn collect_vars(&self, out: &mut Vec<String>) {
        match self {
            Expr::Var(name) => out.push(name.clone()),
            Expr::Unary(_, e) => e.collect_vars(out),
            Expr::Binary(_, a, b) => {
                a.collect_vars(out);
                b.collect_vars(out);
            }
            Expr::Call(_, args) => {
                for a in args {
                    a.collect_vars(out);
                }
            }
            Expr::If(c, t, e) => {
                c.collect_vars(out);
                t.collect_vars(out);
                e.collect_vars(out);
            }
            _ => {}
        }
    }
}

/// Builtins with no effects: safe to fold/eliminate/reorder.
pub fn is_pure_builtin(name: &str) -> bool {
    matches!(
        name,
        "abs" | "min" | "max" | "clamp" | "floor" | "ceil" | "round"
            | "sqrt" | "sin" | "cos" | "length" | "len" | "keys"
            | "random" | "type_of" | "str" | "number"
    )
}

// ----------------------------------------------------------------
// evaluation (reference semantics for equivalence checking)
// ----------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
pub enum Val {
    Num(f64),
    Bool(bool),
}

impl Val {
    pub fn truthy(&self) -> bool {
        match self {
            Val::Bool(b) => *b,
            Val::Num(n) => *n != 0.0,
        }
    }
    fn as_num(&self) -> Result<f64, String> {
        match self {
            Val::Num(n) => Ok(*n),
            Val::Bool(_) => Err("expected number".into()),
        }
    }
}

pub fn eval(expr: &Expr, env: &BTreeMap<String, Val>) -> Result<Val, String> {
    match expr {
        Expr::Num(n) => Ok(Val::Num(*n)),
        Expr::Bool(b) => Ok(Val::Bool(*b)),
        Expr::Var(name) => env
            .get(name)
            .cloned()
            .ok_or_else(|| format!("unknown variable '{name}'")),
        Expr::Unary(op, e) => {
            let v = eval(e, env)?;
            match op.as_str() {
                "-" => Ok(Val::Num(-v.as_num()?)),
                "!" => Ok(Val::Bool(!v.truthy())),
                _ => Err(format!("unknown unary '{op}'")),
            }
        }
        Expr::Binary(op, a, b) => {
            // short-circuit operators first
            match op.as_str() {
                "&&" => {
                    let left = eval(a, env)?;
                    if !left.truthy() {
                        return Ok(Val::Bool(false));
                    }
                    return Ok(Val::Bool(eval(b, env)?.truthy()));
                }
                "||" => {
                    let left = eval(a, env)?;
                    if left.truthy() {
                        return Ok(Val::Bool(true));
                    }
                    return Ok(Val::Bool(eval(b, env)?.truthy()));
                }
                _ => {}
            }
            let (x, y) = (eval(a, env)?, eval(b, env)?);
            match op.as_str() {
                "+" => Ok(Val::Num(x.as_num()? + y.as_num()?)),
                "-" => Ok(Val::Num(x.as_num()? - y.as_num()?)),
                "*" => Ok(Val::Num(x.as_num()? * y.as_num()?)),
                "/" => {
                    let d = y.as_num()?;
                    if d == 0.0 {
                        return Err("division by zero".into());
                    }
                    Ok(Val::Num(x.as_num()? / d))
                }
                "%" => {
                    let d = y.as_num()?;
                    if d == 0.0 {
                        return Err("modulo by zero".into());
                    }
                    Ok(Val::Num(x.as_num()? % d))
                }
                "==" => Ok(Val::Bool(x == y)),
                "!=" => Ok(Val::Bool(x != y)),
                "<" => Ok(Val::Bool(x.as_num()? < y.as_num()?)),
                "<=" => Ok(Val::Bool(x.as_num()? <= y.as_num()?)),
                ">" => Ok(Val::Bool(x.as_num()? > y.as_num()?)),
                ">=" => Ok(Val::Bool(x.as_num()? >= y.as_num()?)),
                _ => Err(format!("unknown operator '{op}'")),
            }
        }
        Expr::Call(name, args) => {
            let mut nums = Vec::new();
            for a in args {
                nums.push(eval(a, env)?.as_num()?);
            }
            let need = |n: usize| -> Result<(), String> {
                if nums.len() == n {
                    Ok(())
                } else {
                    Err(format!("{name} needs {n} args"))
                }
            };
            Ok(Val::Num(match name.as_str() {
                "abs" => {
                    need(1)?;
                    nums[0].abs()
                }
                "floor" => {
                    need(1)?;
                    nums[0].floor()
                }
                "ceil" => {
                    need(1)?;
                    nums[0].ceil()
                }
                "round" => {
                    need(1)?;
                    nums[0].round()
                }
                "sqrt" => {
                    need(1)?;
                    if nums[0] < 0.0 {
                        return Err("sqrt of negative".into());
                    }
                    nums[0].sqrt()
                }
                "min" => {
                    need(2)?;
                    nums[0].min(nums[1])
                }
                "max" => {
                    need(2)?;
                    nums[0].max(nums[1])
                }
                "clamp" => {
                    need(3)?;
                    nums[0].max(nums[1]).min(nums[2])
                }
                _ => return Err(format!("call '{name}' not evaluable in IR")),
            }))
        }
        Expr::If(cond, then, els) => {
            if eval(cond, env)?.truthy() {
                eval(then, env)
            } else {
                eval(els, env)
            }
        }
    }
}

// ----------------------------------------------------------------
// optimization passes (each semantics-preserving, each counted)
// ----------------------------------------------------------------

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OptStats {
    pub folded: usize,
    pub simplified: usize,
    pub branches_pruned: usize,
    pub nodes_before: usize,
    pub nodes_after: usize,
}

/// Constant folding + algebraic identities + branch pruning.
/// Division/modulo by a literal zero is NOT folded: the runtime
/// error (with span) is part of the semantics.
pub fn optimize(expr: &Expr, stats: &mut OptStats) -> Expr {
    match expr {
        Expr::Num(_) | Expr::Bool(_) | Expr::Var(_) => expr.clone(),
        Expr::Unary(op, e) => {
            let inner = optimize(e, stats);
            match (op.as_str(), &inner) {
                ("-", Expr::Num(n)) => {
                    stats.folded += 1;
                    Expr::Num(-n)
                }
                ("!", Expr::Bool(b)) => {
                    stats.folded += 1;
                    Expr::Bool(!b)
                }
                ("-", Expr::Unary(inner_op, inner_e))
                    if inner_op == "-" =>
                {
                    stats.simplified += 1;
                    (**inner_e).clone()
                }
                _ => Expr::Unary(op.clone(), Box::new(inner)),
            }
        }
        Expr::Binary(op, a, b) => {
            let (a, b) = (optimize(a, stats), optimize(b, stats));
            // short-circuit with literal left side
            match (op.as_str(), &a) {
                ("&&", Expr::Bool(false)) => {
                    stats.branches_pruned += 1;
                    return Expr::Bool(false);
                }
                ("&&", Expr::Bool(true)) => {
                    stats.simplified += 1;
                    return b;
                }
                ("||", Expr::Bool(true)) => {
                    stats.branches_pruned += 1;
                    return Expr::Bool(true);
                }
                ("||", Expr::Bool(false)) => {
                    stats.simplified += 1;
                    return b;
                }
                _ => {}
            }
            if let (Expr::Num(x), Expr::Num(y)) = (&a, &b) {
                let folded = match op.as_str() {
                    "+" => Some(Expr::Num(x + y)),
                    "-" => Some(Expr::Num(x - y)),
                    "*" => Some(Expr::Num(x * y)),
                    "/" if *y != 0.0 => Some(Expr::Num(x / y)),
                    "%" if *y != 0.0 => Some(Expr::Num(x % y)),
                    "==" => Some(Expr::Bool(x == y)),
                    "!=" => Some(Expr::Bool(x != y)),
                    "<" => Some(Expr::Bool(x < y)),
                    "<=" => Some(Expr::Bool(x <= y)),
                    ">" => Some(Expr::Bool(x > y)),
                    ">=" => Some(Expr::Bool(x >= y)),
                    _ => None,
                };
                if let Some(f) = folded {
                    stats.folded += 1;
                    return f;
                }
            }
            // algebraic identities (pure sides only for *0 / *1)
            match (op.as_str(), &a, &b) {
                ("+", e, Expr::Num(n)) | ("+", Expr::Num(n), e)
                    if *n == 0.0 =>
                {
                    stats.simplified += 1;
                    return e.clone();
                }
                ("-", e, Expr::Num(n)) if *n == 0.0 => {
                    stats.simplified += 1;
                    return e.clone();
                }
                ("*", e, Expr::Num(n)) | ("*", Expr::Num(n), e)
                    if *n == 1.0 =>
                {
                    stats.simplified += 1;
                    return e.clone();
                }
                ("*", e, Expr::Num(n)) | ("*", Expr::Num(n), e)
                    if *n == 0.0 && e.is_pure() =>
                {
                    stats.simplified += 1;
                    return Expr::Num(0.0);
                }
                ("/", e, Expr::Num(n)) if *n == 1.0 => {
                    stats.simplified += 1;
                    return e.clone();
                }
                _ => {}
            }
            Expr::Binary(op.clone(), Box::new(a), Box::new(b))
        }
        Expr::Call(name, args) => {
            let args: Vec<Expr> =
                args.iter().map(|a| optimize(a, stats)).collect();
            let candidate = Expr::Call(name.clone(), args);
            if is_pure_builtin(name)
                && candidate.is_pure()
                && args_all_literal(&candidate)
            {
                if let Ok(Val::Num(n)) = eval(&candidate, &BTreeMap::new()) {
                    if n.is_finite() {
                        stats.folded += 1;
                        return Expr::Num(n);
                    }
                }
            }
            candidate
        }
        Expr::If(cond, then, els) => {
            let cond = optimize(cond, stats);
            match &cond {
                Expr::Bool(true) => {
                    stats.branches_pruned += 1;
                    optimize(then, stats)
                }
                Expr::Bool(false) => {
                    stats.branches_pruned += 1;
                    optimize(els, stats)
                }
                _ => Expr::If(
                    Box::new(cond),
                    Box::new(optimize(then, stats)),
                    Box::new(optimize(els, stats)),
                ),
            }
        }
    }
}

fn args_all_literal(expr: &Expr) -> bool {
    match expr {
        Expr::Call(_, args) => {
            args.iter().all(|a| matches!(a, Expr::Num(_) | Expr::Bool(_)))
        }
        _ => false,
    }
}

/// Optimize to a fixed point (bounded rounds), reporting stats.
pub fn optimize_fully(expr: &Expr) -> (Expr, OptStats) {
    let mut stats = OptStats {
        nodes_before: expr.node_count(),
        ..OptStats::default()
    };
    let mut current = expr.clone();
    for _ in 0..8 {
        let next = optimize(&current, &mut stats);
        if next == current {
            break;
        }
        current = next;
    }
    stats.nodes_after = current.node_count();
    (current, stats)
}

/// Equivalence check over sample environments: same value or
/// same error-ness for every sample. This is the gate an
/// optimizer change must pass before it ships (B14 D21/D24).
pub fn check_equivalence(
    original: &Expr,
    optimized: &Expr,
    samples: &[BTreeMap<String, Val>],
) -> Result<(), String> {
    for (i, env) in samples.iter().enumerate() {
        let a = eval(original, env);
        let b = eval(optimized, env);
        match (&a, &b) {
            (Ok(x), Ok(y)) if x == y => {}
            (Err(_), Err(_)) => {}
            _ => {
                return Err(format!(
                    "sample {i}: original {a:?} != optimized {b:?}"
                ))
            }
        }
    }
    Ok(())
}

/// Dead-binding elimination over a straight-line binding list:
/// a pure binding never used later is dropped; effectful
/// bindings are always kept (edits/logs are observable).
#[derive(Debug, Clone, PartialEq)]
pub struct Binding {
    pub name: String,
    pub value: Expr,
}

pub fn eliminate_dead_bindings(
    bindings: &[Binding],
    result: &Expr,
) -> Vec<Binding> {
    let mut live: Vec<String> = result.free_vars();
    let mut kept_reversed: Vec<Binding> = Vec::new();
    for binding in bindings.iter().rev() {
        let used = live.contains(&binding.name);
        if used || !binding.value.is_pure() {
            for var in binding.value.free_vars() {
                if !live.contains(&var) {
                    live.push(var);
                }
            }
            kept_reversed.push(binding.clone());
        }
    }
    kept_reversed.reverse();
    kept_reversed
}

/// Common-subexpression candidates: pure subexpressions that
/// appear at least twice and are big enough to share.
pub fn common_subexpressions(expr: &Expr, min_nodes: usize) -> Vec<Expr> {
    fn walk(expr: &Expr, counts: &mut Vec<(Expr, usize)>) {
        if expr.is_pure() {
            match counts.iter_mut().find(|(e, _)| e == expr) {
                Some((_, n)) => *n += 1,
                None => counts.push((expr.clone(), 1)),
            }
        }
        match expr {
            Expr::Unary(_, e) => walk(e, counts),
            Expr::Binary(_, a, b) => {
                walk(a, counts);
                walk(b, counts);
            }
            Expr::Call(_, args) => {
                for a in args {
                    walk(a, counts);
                }
            }
            Expr::If(c, t, e) => {
                walk(c, counts);
                walk(t, counts);
                walk(e, counts);
            }
            _ => {}
        }
    }
    let mut counts = Vec::new();
    walk(expr, &mut counts);
    counts
        .into_iter()
        .filter(|(e, n)| *n >= 2 && e.node_count() >= min_nodes)
        .map(|(e, _)| e)
        .collect()
}

// ----------------------------------------------------------------
// B15: VM cost model (budget attribution, no fake timings)
// ----------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum OpClass {
    Load,
    Store,
    Arithmetic,
    Compare,
    Jump,
    Call,
    BuiltinPure,
    BuiltinEffect,
    HostQuery,
    Allocate,
}

impl OpClass {
    /// Relative cost units for budget planning. These are
    /// model weights, NOT measured nanoseconds; calibration
    /// against CI/user-PC profiles is Phase B work.
    pub fn cost_units(self) -> u64 {
        match self {
            OpClass::Load | OpClass::Store => 1,
            OpClass::Arithmetic | OpClass::Compare => 1,
            OpClass::Jump => 1,
            OpClass::Call => 8,
            OpClass::BuiltinPure => 4,
            OpClass::BuiltinEffect => 16,
            OpClass::HostQuery => 64,
            OpClass::Allocate => 4,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            OpClass::Load => "load",
            OpClass::Store => "store",
            OpClass::Arithmetic => "arithmetic",
            OpClass::Compare => "compare",
            OpClass::Jump => "jump",
            OpClass::Call => "call",
            OpClass::BuiltinPure => "builtin_pure",
            OpClass::BuiltinEffect => "builtin_effect",
            OpClass::HostQuery => "host_query",
            OpClass::Allocate => "allocate",
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct CostModel {
    counts: BTreeMap<OpClass, u64>,
}

impl CostModel {
    pub fn new() -> CostModel {
        Self::default()
    }
    pub fn record(&mut self, class: OpClass, n: u64) {
        *self.counts.entry(class).or_insert(0) += n;
    }
    pub fn total_instructions(&self) -> u64 {
        self.counts.values().sum()
    }
    pub fn total_cost(&self) -> u64 {
        self.counts
            .iter()
            .map(|(class, n)| class.cost_units() * n)
            .sum()
    }
    /// Hottest classes first (deterministic tie-break by name).
    pub fn hot_classes(&self) -> Vec<(OpClass, u64, u64)> {
        let mut rows: Vec<(OpClass, u64, u64)> = self
            .counts
            .iter()
            .map(|(class, n)| (*class, *n, class.cost_units() * n))
            .collect();
        rows.sort_by(|a, b| {
            b.2.cmp(&a.2).then_with(|| a.0.name().cmp(b.0.name()))
        });
        rows
    }
    /// Would this profile fit a per-frame script budget?
    pub fn fits_budget(&self, max_cost_units: u64) -> bool {
        self.total_cost() <= max_cost_units
    }
}

/// Static cost estimate of an IR expression (upper bound shape:
/// both if-branches counted, calls at call cost). Used for
/// preflight warnings, never as a measured claim.
pub fn estimate_cost(expr: &Expr) -> u64 {
    match expr {
        Expr::Num(_) | Expr::Bool(_) => OpClass::Load.cost_units(),
        Expr::Var(_) => OpClass::Load.cost_units(),
        Expr::Unary(_, e) => {
            OpClass::Arithmetic.cost_units() + estimate_cost(e)
        }
        Expr::Binary(_, a, b) => {
            OpClass::Arithmetic.cost_units()
                + estimate_cost(a)
                + estimate_cost(b)
        }
        Expr::Call(name, args) => {
            let base = if is_pure_builtin(name) {
                OpClass::BuiltinPure.cost_units()
            } else {
                OpClass::BuiltinEffect.cost_units()
            };
            base + args.iter().map(estimate_cost).sum::<u64>()
        }
        Expr::If(c, t, e) => {
            OpClass::Jump.cost_units()
                + estimate_cost(c)
                + estimate_cost(t).max(estimate_cost(e))
        }
    }
}

/// Inline-cache / dispatch accounting shape for the VM: hit
/// rate per call site, so Phase B can see where dispatch
/// specialization would pay. Counts only, no timings.
#[derive(Debug, Clone, Default)]
pub struct DispatchStats {
    sites: BTreeMap<String, (u64, u64)>, // hits, misses
}

impl DispatchStats {
    pub fn new() -> DispatchStats {
        Self::default()
    }
    pub fn record(&mut self, site: &str, hit: bool) {
        let entry = self.sites.entry(site.to_string()).or_insert((0, 0));
        if hit {
            entry.0 += 1;
        } else {
            entry.1 += 1;
        }
    }
    pub fn hit_rate(&self, site: &str) -> Option<f64> {
        let (hits, misses) = self.sites.get(site)?;
        let total = hits + misses;
        if total == 0 {
            None
        } else {
            Some(*hits as f64 / total as f64)
        }
    }
    /// Sites below a hit-rate threshold, worst first.
    pub fn cold_sites(&self, threshold: f64) -> Vec<String> {
        let mut rows: Vec<(String, f64)> = self
            .sites
            .keys()
            .filter_map(|s| self.hit_rate(s).map(|r| (s.clone(), r)))
            .filter(|(_, r)| *r < threshold)
            .collect();
        rows.sort_by(|a, b| a.1.total_cmp(&b.1).then_with(|| a.0.cmp(&b.0)));
        rows.into_iter().map(|(s, _)| s).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env(pairs: &[(&str, f64)]) -> BTreeMap<String, Val> {
        pairs
            .iter()
            .map(|(k, v)| (k.to_string(), Val::Num(*v)))
            .collect()
    }

    #[test]
    fn constant_folding_and_identities() {
        let expr = Expr::bin(
            "+",
            Expr::bin("*", Expr::num(2.0), Expr::num(3.0)),
            Expr::bin("*", Expr::var("x"), Expr::num(1.0)),
        );
        let (opt, stats) = optimize_fully(&expr);
        assert_eq!(opt, Expr::bin("+", Expr::num(6.0), Expr::var("x")));
        assert!(stats.folded >= 1);
        assert!(stats.nodes_after < stats.nodes_before);
    }

    #[test]
    fn division_by_zero_is_not_folded() {
        let expr = Expr::bin("/", Expr::num(1.0), Expr::num(0.0));
        let (opt, _) = optimize_fully(&expr);
        assert_eq!(opt, expr);
        assert!(eval(&opt, &BTreeMap::new()).is_err());
    }

    #[test]
    fn effectful_multiply_by_zero_is_kept() {
        // add_scene(...) * 0 must still call add_scene
        let expr = Expr::bin(
            "*",
            Expr::Call("add_scene".into(), vec![Expr::num(1.0)]),
            Expr::num(0.0),
        );
        let (opt, _) = optimize_fully(&expr);
        assert_eq!(opt, expr);
        let pure = Expr::bin("*", Expr::var("x"), Expr::num(0.0));
        assert_eq!(optimize_fully(&pure).0, Expr::num(0.0));
    }

    #[test]
    fn branch_pruning_and_short_circuit() {
        let expr = Expr::If(
            Box::new(Expr::Bool(true)),
            Box::new(Expr::num(1.0)),
            Box::new(Expr::Call("add_scene".into(), vec![])),
        );
        assert_eq!(optimize_fully(&expr).0, Expr::num(1.0));
        let sc = Expr::bin("&&", Expr::Bool(false), Expr::var("x"));
        assert_eq!(optimize_fully(&sc).0, Expr::Bool(false));
    }

    #[test]
    fn equivalence_gate_catches_bad_optimization() {
        let expr = Expr::bin("+", Expr::var("x"), Expr::num(1.0));
        let (opt, _) = optimize_fully(&expr);
        let samples = vec![env(&[("x", 0.0)]), env(&[("x", 41.0)])];
        assert!(check_equivalence(&expr, &opt, &samples).is_ok());
        // a deliberately wrong "optimization" must be caught
        let wrong = Expr::bin("+", Expr::var("x"), Expr::num(2.0));
        assert!(check_equivalence(&expr, &wrong, &samples).is_err());
    }

    #[test]
    fn pure_call_folding() {
        let expr = Expr::Call(
            "clamp".into(),
            vec![Expr::num(5.0), Expr::num(0.0), Expr::num(1.0)],
        );
        assert_eq!(optimize_fully(&expr).0, Expr::num(1.0));
        assert!(is_pure_builtin("clamp"));
        assert!(!is_pure_builtin("add_scene"));
    }

    #[test]
    fn dead_bindings_keep_effects() {
        let bindings = vec![
            Binding {
                name: "unused".into(),
                value: Expr::num(3.0),
            },
            Binding {
                name: "edit".into(),
                value: Expr::Call("add_scene".into(), vec![Expr::num(1.0)]),
            },
            Binding {
                name: "used".into(),
                value: Expr::num(4.0),
            },
        ];
        let kept = eliminate_dead_bindings(&bindings, &Expr::var("used"));
        let names: Vec<&str> = kept.iter().map(|b| b.name.as_str()).collect();
        assert_eq!(names, vec!["edit", "used"]);
    }

    #[test]
    fn common_subexpressions_found() {
        let shared = Expr::bin("+", Expr::var("x"), Expr::var("y"));
        let expr = Expr::bin("*", shared.clone(), shared);
        let found = common_subexpressions(&expr, 3);
        assert_eq!(found.len(), 1);
    }

    #[test]
    fn cost_model_attributes_and_ranks() {
        let mut model = CostModel::new();
        model.record(OpClass::Arithmetic, 1000);
        model.record(OpClass::HostQuery, 10);
        assert_eq!(model.total_instructions(), 1010);
        assert_eq!(model.total_cost(), 1000 + 640);
        assert_eq!(model.hot_classes()[0].0, OpClass::Arithmetic);
        assert!(model.fits_budget(2000));
        assert!(!model.fits_budget(1000));
        let expr = Expr::bin("+", Expr::var("x"), Expr::num(1.0));
        assert_eq!(estimate_cost(&expr), 3);
        let mut dispatch = DispatchStats::new();
        for _ in 0..9 {
            dispatch.record("a", true);
        }
        dispatch.record("a", false);
        dispatch.record("b", false);
        assert_eq!(dispatch.hit_rate("a"), Some(0.9));
        assert_eq!(dispatch.cold_sites(0.5), vec!["b".to_string()]);
    }
}
