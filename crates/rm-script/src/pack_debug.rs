//! Phase A pack: debugger model, profiler model, script
//! testing framework. Plan 3 domain B: B16 Debugger
//! (RM-3751..3800), B17 Profiler (RM-3801..3850),
//! B19 Testing framework (RM-3901..3950).
//!
//! Pure state machines extending the existing debug.rs /
//! vm::Profile: breakpoint kinds, stepping decisions, watch
//! expressions, call-stack rendering, profile aggregation with
//! source attribution, and a deterministic test-runner model
//! (assertions, golden comparison, seeded cases). No execution
//! here; Phase B wires these to the VM/interpreter.

use std::collections::BTreeMap;

// ----------------------------------------------------------------
// B16: debugger
// ----------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BreakpointKind {
    Line(u32),
    /// Break when a named function is entered.
    Function(String),
    /// Break when a variable changes (watchpoint).
    Watch(String),
    /// Break on script error / budget exhaustion.
    OnError,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Breakpoint {
    pub id: u64,
    pub kind: BreakpointKind,
    pub enabled: bool,
    /// Optional condition source; evaluated by the host engine.
    pub condition: Option<String>,
    pub hit_count: u64,
    /// Ignore the first N hits (break on the N+1th).
    pub ignore_count: u64,
}

#[derive(Debug, Clone, Default)]
pub struct BreakpointSet {
    breakpoints: Vec<Breakpoint>,
    next_id: u64,
}

impl BreakpointSet {
    pub fn new() -> BreakpointSet {
        Self::default()
    }
    pub fn add(
        &mut self,
        kind: BreakpointKind,
        condition: Option<String>,
    ) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        self.breakpoints.push(Breakpoint {
            id,
            kind,
            enabled: true,
            condition,
            hit_count: 0,
            ignore_count: 0,
        });
        id
    }
    pub fn remove(&mut self, id: u64) -> bool {
        let before = self.breakpoints.len();
        self.breakpoints.retain(|b| b.id != id);
        self.breakpoints.len() != before
    }
    pub fn set_enabled(&mut self, id: u64, enabled: bool) -> bool {
        match self.breakpoints.iter_mut().find(|b| b.id == id) {
            Some(b) => {
                b.enabled = enabled;
                true
            }
            None => false,
        }
    }
    pub fn set_ignore_count(&mut self, id: u64, n: u64) -> bool {
        match self.breakpoints.iter_mut().find(|b| b.id == id) {
            Some(b) => {
                b.ignore_count = n;
                true
            }
            None => false,
        }
    }
    /// Register a potential hit at `line`; returns breakpoint
    /// ids that should actually pause (enabled, ignore-count
    /// exhausted). Condition evaluation stays with the engine:
    /// callers pass `condition_met` per breakpoint id.
    pub fn hit_line(
        &mut self,
        line: u32,
        condition_met: &dyn Fn(u64) -> bool,
    ) -> Vec<u64> {
        let mut pause = Vec::new();
        for bp in &mut self.breakpoints {
            if !bp.enabled || bp.kind != BreakpointKind::Line(line) {
                continue;
            }
            if bp.condition.is_some() && !condition_met(bp.id) {
                continue;
            }
            bp.hit_count += 1;
            if bp.hit_count > bp.ignore_count {
                pause.push(bp.id);
            }
        }
        pause
    }
    pub fn all(&self) -> &[Breakpoint] {
        &self.breakpoints
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StepMode {
    Continue,
    StepInto,
    StepOver,
    StepOut,
    Pause,
}

/// Stepping decision: given the mode and call depths, should
/// execution pause at the next statement?
#[derive(Debug, Clone, Copy)]
pub struct StepState {
    pub mode: StepMode,
    pub start_depth: usize,
}

impl StepState {
    pub fn should_pause(&self, current_depth: usize) -> bool {
        match self.mode {
            StepMode::Continue => false,
            StepMode::Pause | StepMode::StepInto => true,
            StepMode::StepOver => current_depth <= self.start_depth,
            StepMode::StepOut => current_depth < self.start_depth,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StackFrame {
    pub function: String,
    pub line: u32,
    pub col: u32,
    /// Local variable names visible in this frame (sorted).
    pub locals: Vec<String>,
}

pub fn render_call_stack(frames: &[StackFrame]) -> String {
    frames
        .iter()
        .enumerate()
        .map(|(i, f)| format!("#{i} {} at {}:{}", f.function, f.line, f.col))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Watch expression registry: watches are re-evaluated by the
/// engine on each pause; this tracks definitions + last values
/// and flags changes for the UI.
#[derive(Debug, Clone, Default)]
pub struct WatchList {
    watches: Vec<(String, Option<String>)>, // expr, last value display
}

impl WatchList {
    pub fn new() -> WatchList {
        Self::default()
    }
    pub fn add(&mut self, expr: &str) -> Result<(), String> {
        if expr.trim().is_empty() {
            return Err("watch expression must not be empty".into());
        }
        if self.watches.iter().any(|(e, _)| e == expr) {
            return Err(format!("watch '{expr}' already exists"));
        }
        self.watches.push((expr.to_string(), None));
        Ok(())
    }
    pub fn remove(&mut self, expr: &str) -> bool {
        let before = self.watches.len();
        self.watches.retain(|(e, _)| e != expr);
        self.watches.len() != before
    }
    /// Record fresh values; returns expressions whose value
    /// changed since the last pause (for highlight).
    pub fn update(
        &mut self,
        values: &BTreeMap<String, String>,
    ) -> Vec<String> {
        let mut changed = Vec::new();
        for (expr, last) in &mut self.watches {
            if let Some(value) = values.get(expr) {
                if last.as_deref() != Some(value.as_str()) {
                    changed.push(expr.clone());
                }
                *last = Some(value.clone());
            }
        }
        changed
    }
    pub fn entries(&self) -> &[(String, Option<String>)] {
        &self.watches
    }
}

/// Debug session state machine: Running -> Paused(reason) ->
/// Running ... -> Finished. Invalid transitions error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DebugPhase {
    NotStarted,
    Running,
    Paused(String),
    Finished,
}

#[derive(Debug, Clone)]
pub struct DebugSessionModel {
    pub phase: DebugPhase,
    pub breakpoints: BreakpointSet,
    pub watches: WatchList,
}

impl Default for DebugSessionModel {
    fn default() -> Self {
        DebugSessionModel {
            phase: DebugPhase::NotStarted,
            breakpoints: BreakpointSet::new(),
            watches: WatchList::new(),
        }
    }
}

impl DebugSessionModel {
    pub fn start(&mut self) -> Result<(), String> {
        match self.phase {
            DebugPhase::NotStarted => {
                self.phase = DebugPhase::Running;
                Ok(())
            }
            _ => Err("debug session already started".into()),
        }
    }
    pub fn pause(&mut self, reason: &str) -> Result<(), String> {
        match self.phase {
            DebugPhase::Running => {
                self.phase = DebugPhase::Paused(reason.to_string());
                Ok(())
            }
            _ => Err("can only pause a running session".into()),
        }
    }
    pub fn resume(&mut self) -> Result<(), String> {
        match self.phase {
            DebugPhase::Paused(_) => {
                self.phase = DebugPhase::Running;
                Ok(())
            }
            _ => Err("can only resume a paused session".into()),
        }
    }
    pub fn finish(&mut self) -> Result<(), String> {
        match self.phase {
            DebugPhase::Running | DebugPhase::Paused(_) => {
                self.phase = DebugPhase::Finished;
                Ok(())
            }
            _ => Err("session is not active".into()),
        }
    }
}

// ----------------------------------------------------------------
// B17: profiler (source-attributed cost aggregation)
// ----------------------------------------------------------------

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FunctionProfile {
    pub name: String,
    pub calls: u64,
    pub self_instructions: u64,
    pub total_instructions: u64,
    pub max_depth: u64,
}

#[derive(Debug, Default)]
pub struct Profiler {
    functions: BTreeMap<String, FunctionProfile>,
    lines: BTreeMap<(String, u32), u64>, // (file, line) -> instructions
    stack: Vec<String>,
    total_instructions: u64,
}

impl Profiler {
    pub fn new() -> Profiler {
        Self::default()
    }
    pub fn enter(&mut self, function: &str) {
        let depth = self.stack.len() as u64 + 1;
        let entry = self
            .functions
            .entry(function.to_string())
            .or_insert_with(|| FunctionProfile {
                name: function.to_string(),
                ..FunctionProfile::default()
            });
        entry.calls += 1;
        entry.max_depth = entry.max_depth.max(depth);
        self.stack.push(function.to_string());
    }
    /// Charge instructions to the innermost frame (self) and
    /// every frame on the stack (total), plus the source line.
    pub fn charge(&mut self, file: &str, line: u32, instructions: u64) {
        self.total_instructions += instructions;
        *self.lines.entry((file.to_string(), line)).or_insert(0) +=
            instructions;
        if let Some(top) = self.stack.last().cloned() {
            if let Some(entry) = self.functions.get_mut(&top) {
                entry.self_instructions += instructions;
            }
        }
        // unique frames only: recursion counts once per charge
        // for total, documented to avoid quadratic inflation
        let mut seen: Vec<String> = Vec::new();
        for frame in &self.stack {
            if !seen.contains(frame) {
                seen.push(frame.clone());
            }
        }
        for frame in seen {
            if let Some(entry) = self.functions.get_mut(&frame) {
                entry.total_instructions += instructions;
            }
        }
    }
    pub fn exit(&mut self, function: &str) -> Result<(), String> {
        match self.stack.pop() {
            Some(top) if top == function => Ok(()),
            Some(top) => Err(format!(
                "profiler stack mismatch: exiting '{function}', top is '{top}'"
            )),
            None => Err("profiler exit with empty stack".into()),
        }
    }
    pub fn total_instructions(&self) -> u64 {
        self.total_instructions
    }
    /// Hottest functions by self cost (tie-break by name).
    pub fn hot_functions(&self, limit: usize) -> Vec<FunctionProfile> {
        let mut rows: Vec<FunctionProfile> =
            self.functions.values().cloned().collect();
        rows.sort_by(|a, b| {
            b.self_instructions
                .cmp(&a.self_instructions)
                .then_with(|| a.name.cmp(&b.name))
        });
        rows.truncate(limit);
        rows
    }
    /// Hottest source lines: (file, line, instructions, share%).
    pub fn hot_lines(&self, limit: usize) -> Vec<(String, u32, u64, f64)> {
        let mut rows: Vec<(String, u32, u64)> = self
            .lines
            .iter()
            .map(|((f, l), n)| (f.clone(), *l, *n))
            .collect();
        rows.sort_by(|a, b| b.2.cmp(&a.2).then_with(|| a.0.cmp(&b.0)));
        rows.truncate(limit);
        rows.into_iter()
            .map(|(f, l, n)| {
                let share = if self.total_instructions == 0 {
                    0.0
                } else {
                    n as f64 * 100.0 / self.total_instructions as f64
                };
                (f, l, n, share)
            })
            .collect()
    }
    /// Text report for CLI/agent consumption (D16).
    pub fn report(&self) -> String {
        let mut out = format!(
            "total instructions: {}\n",
            self.total_instructions
        );
        for f in self.hot_functions(usize::MAX) {
            out.push_str(&format!(
                "{} calls={} self={} total={} max_depth={}\n",
                f.name, f.calls, f.self_instructions, f.total_instructions,
                f.max_depth
            ));
        }
        out
    }
    /// Merge another profile (per-scene/per-worker aggregation).
    pub fn merge(&mut self, other: &Profiler) {
        self.total_instructions += other.total_instructions;
        for (name, f) in &other.functions {
            let entry =
                self.functions.entry(name.clone()).or_insert_with(|| {
                    FunctionProfile {
                        name: name.clone(),
                        ..FunctionProfile::default()
                    }
                });
            entry.calls += f.calls;
            entry.self_instructions += f.self_instructions;
            entry.total_instructions += f.total_instructions;
            entry.max_depth = entry.max_depth.max(f.max_depth);
        }
        for (key, n) in &other.lines {
            *self.lines.entry(key.clone()).or_insert(0) += n;
        }
    }
}

// ----------------------------------------------------------------
// B19: testing framework model
// ----------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TestOutcome {
    Passed,
    Failed(String),
    Skipped(String),
}

#[derive(Debug, Clone)]
pub struct TestCase {
    pub name: String,
    pub tags: Vec<String>,
    /// Seed for deterministic generated cases, when used.
    pub seed: Option<u64>,
}

#[derive(Debug, Clone, Default)]
pub struct TestReport {
    pub results: Vec<(String, TestOutcome)>,
}

impl TestReport {
    pub fn passed(&self) -> usize {
        self.results
            .iter()
            .filter(|(_, o)| *o == TestOutcome::Passed)
            .count()
    }
    pub fn failed(&self) -> usize {
        self.results
            .iter()
            .filter(|(_, o)| matches!(o, TestOutcome::Failed(_)))
            .count()
    }
    pub fn skipped(&self) -> usize {
        self.results
            .iter()
            .filter(|(_, o)| matches!(o, TestOutcome::Skipped(_)))
            .count()
    }
    pub fn is_green(&self) -> bool {
        self.failed() == 0
    }
    pub fn summary(&self) -> String {
        format!(
            "{} passed, {} failed, {} skipped",
            self.passed(),
            self.failed(),
            self.skipped()
        )
    }
}

/// Assertion helpers returning Err(message) on failure, the
/// shape script `assert_*` builtins mirror.
pub fn assert_eq<T: PartialEq + std::fmt::Debug>(
    actual: T,
    expected: T,
    what: &str,
) -> Result<(), String> {
    if actual == expected {
        Ok(())
    } else {
        Err(format!("{what}: expected {expected:?}, got {actual:?}"))
    }
}

pub fn assert_approx(
    actual: f64,
    expected: f64,
    eps: f64,
    what: &str,
) -> Result<(), String> {
    if (actual - expected).abs() <= eps.abs() {
        Ok(())
    } else {
        Err(format!(
            "{what}: expected {expected} ± {eps}, got {actual}"
        ))
    }
}

pub fn assert_true(cond: bool, what: &str) -> Result<(), String> {
    if cond {
        Ok(())
    } else {
        Err(format!("{what}: expected true"))
    }
}

/// Golden-fixture comparison with a first-difference report
/// (line number + both lines), for pose/scene/trace goldens.
pub fn compare_golden(actual: &str, expected: &str) -> Result<(), String> {
    if actual == expected {
        return Ok(());
    }
    let a_lines: Vec<&str> = actual.lines().collect();
    let e_lines: Vec<&str> = expected.lines().collect();
    for i in 0..a_lines.len().max(e_lines.len()) {
        let a = a_lines.get(i).copied().unwrap_or("<missing>");
        let e = e_lines.get(i).copied().unwrap_or("<missing>");
        if a != e {
            return Err(format!(
                "golden differs at line {}: expected {e:?}, got {a:?}",
                i + 1
            ));
        }
    }
    Err("golden differs in trailing whitespace".into())
}

/// Deterministic case generation: expand a seed into N cases
/// with stable names, so a failing generated case reproduces
/// from its name alone.
pub fn generated_cases(base: &str, seed: u64, count: usize) -> Vec<TestCase> {
    (0..count)
        .map(|i| TestCase {
            name: format!("{base}[seed={seed},case={i}]"),
            tags: vec!["generated".to_string()],
            seed: Some(seed.wrapping_add(i as u64)),
        })
        .collect()
}

/// Filter cases by tag/name substring (test-runner selection).
pub fn select_cases<'a>(
    cases: &'a [TestCase],
    filter: Option<&str>,
    tag: Option<&str>,
) -> Vec<&'a TestCase> {
    cases
        .iter()
        .filter(|c| {
            filter.map(|f| c.name.contains(f)).unwrap_or(true)
                && tag.map(|t| c.tags.iter().any(|x| x == t)).unwrap_or(true)
        })
        .collect()
}

/// Run cases through a closure; a panic-free model — the
/// closure returns the outcome, the runner only aggregates
/// in declaration order (deterministic report).
pub fn run_cases(
    cases: &[TestCase],
    mut run: impl FnMut(&TestCase) -> TestOutcome,
) -> TestReport {
    let mut report = TestReport::default();
    for case in cases {
        let outcome = run(case);
        report.results.push((case.name.clone(), outcome));
    }
    report
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn breakpoints_hit_ignore_and_condition() {
        let mut set = BreakpointSet::new();
        let id = set.add(BreakpointKind::Line(10), None);
        set.set_ignore_count(id, 2);
        let always = |_| true;
        assert!(set.hit_line(10, &always).is_empty());
        assert!(set.hit_line(10, &always).is_empty());
        assert_eq!(set.hit_line(10, &always), vec![id]);
        assert!(set.hit_line(11, &always).is_empty());
        set.set_enabled(id, false);
        assert!(set.hit_line(10, &always).is_empty());
        let cond = set.add(
            BreakpointKind::Line(20),
            Some("x > 3".into()),
        );
        assert!(set.hit_line(20, &|_| false).is_empty());
        assert_eq!(set.hit_line(20, &|_| true), vec![cond]);
        assert!(set.remove(id));
        assert!(!set.remove(id));
    }

    #[test]
    fn stepping_decisions() {
        let over = StepState {
            mode: StepMode::StepOver,
            start_depth: 2,
        };
        assert!(over.should_pause(2));
        assert!(over.should_pause(1));
        assert!(!over.should_pause(3));
        let out = StepState {
            mode: StepMode::StepOut,
            start_depth: 2,
        };
        assert!(!out.should_pause(2));
        assert!(out.should_pause(1));
        let cont = StepState {
            mode: StepMode::Continue,
            start_depth: 0,
        };
        assert!(!cont.should_pause(0));
    }

    #[test]
    fn watches_and_session_phases() {
        let mut watches = WatchList::new();
        watches.add("fox.x").unwrap();
        assert!(watches.add("fox.x").is_err());
        let mut values = BTreeMap::new();
        values.insert("fox.x".to_string(), "1".to_string());
        assert_eq!(watches.update(&values), vec!["fox.x"]);
        assert!(watches.update(&values).is_empty());
        values.insert("fox.x".to_string(), "2".to_string());
        assert_eq!(watches.update(&values), vec!["fox.x"]);

        let mut session = DebugSessionModel::default();
        assert!(session.pause("x").is_err());
        session.start().unwrap();
        session.pause("breakpoint").unwrap();
        assert!(session.pause("again").is_err());
        session.resume().unwrap();
        session.finish().unwrap();
        assert!(session.resume().is_err());

        let frames = vec![StackFrame {
            function: "main".into(),
            line: 3,
            col: 1,
            locals: vec!["x".into()],
        }];
        assert_eq!(render_call_stack(&frames), "#0 main at 3:1");
    }

    #[test]
    fn profiler_attributes_self_and_total() {
        let mut p = Profiler::new();
        p.enter("main");
        p.charge("fox.rms", 1, 10);
        p.enter("ease");
        p.charge("fox.rms", 5, 30);
        p.exit("ease").unwrap();
        p.charge("fox.rms", 2, 10);
        p.exit("main").unwrap();
        assert_eq!(p.total_instructions(), 50);
        let hot = p.hot_functions(2);
        assert_eq!(hot[0].name, "ease");
        assert_eq!(hot[0].self_instructions, 30);
        let main = p
            .hot_functions(usize::MAX)
            .into_iter()
            .find(|f| f.name == "main")
            .unwrap();
        assert_eq!(main.self_instructions, 20);
        assert_eq!(main.total_instructions, 50);
        let lines = p.hot_lines(1);
        assert_eq!(lines[0].1, 5);
        assert!((lines[0].3 - 60.0).abs() < 1e-9);
        assert!(p.report().contains("total instructions: 50"));
        assert!(p.exit("main").is_err());
    }

    #[test]
    fn profiler_merge_aggregates() {
        let mut a = Profiler::new();
        a.enter("f");
        a.charge("a.rms", 1, 5);
        a.exit("f").unwrap();
        let mut b = Profiler::new();
        b.enter("f");
        b.charge("a.rms", 1, 7);
        b.exit("f").unwrap();
        a.merge(&b);
        assert_eq!(a.total_instructions(), 12);
        assert_eq!(a.hot_functions(1)[0].calls, 2);
        assert_eq!(a.hot_lines(1)[0].2, 12);
    }

    #[test]
    fn testing_framework_model() {
        assert!(assert_eq(2, 2, "two").is_ok());
        assert!(assert_eq(2, 3, "two").is_err());
        assert!(assert_approx(3.14159, 3.14, 0.01, "pi").is_ok());
        assert!(assert_true(false, "nope").is_err());
        assert!(compare_golden("a\nb\n", "a\nb\n").is_ok());
        let err = compare_golden("a\nx\n", "a\nb\n").unwrap_err();
        assert!(err.contains("line 2"));
        let cases = generated_cases("pose", 42, 3);
        assert_eq!(cases[1].name, "pose[seed=42,case=1]");
        assert_eq!(cases[1].seed, Some(43));
        let selected = select_cases(&cases, Some("case=1"), Some("generated"));
        assert_eq!(selected.len(), 1);
        let report = run_cases(&cases, |c| {
            if c.name.contains("case=1") {
                TestOutcome::Failed("boom".into())
            } else {
                TestOutcome::Passed
            }
        });
        assert_eq!(report.summary(), "2 passed, 1 failed, 0 skipped");
        assert!(!report.is_green());
    }
}
