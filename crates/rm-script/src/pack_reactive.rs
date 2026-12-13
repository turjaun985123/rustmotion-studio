//! Phase A pack: editor-extension boundary, reactive state,
//! event system, deterministic scheduler.
//! Plan 3 domain B: B08 UI/editor API (RM-3351..3400),
//! B09 Reactive state (RM-3401..3450), B10 Event system
//! (RM-3451..3500), B11 Deterministic scheduler (RM-3501..3550).
//!
//! Pure models: no threads, no wall clock. Time is a frame/tick
//! counter the host advances; ordering is total and documented
//! so replays are byte-identical (D11).

use std::collections::BTreeMap;

// ----------------------------------------------------------------
// B08: editor extension boundary (capability-scoped, typed)
// ----------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum EditorCapability {
    ReadScene,
    WriteScene,
    ReadSelection,
    ShowPanel,
    ShowToast,
    RegisterCommand,
    ExportFile,
}

impl EditorCapability {
    pub fn name(self) -> &'static str {
        match self {
            EditorCapability::ReadScene => "editor.read_scene",
            EditorCapability::WriteScene => "editor.write_scene",
            EditorCapability::ReadSelection => "editor.read_selection",
            EditorCapability::ShowPanel => "editor.show_panel",
            EditorCapability::ShowToast => "editor.show_toast",
            EditorCapability::RegisterCommand => "editor.register_command",
            EditorCapability::ExportFile => "editor.export_file",
        }
    }
    pub fn from_name(name: &str) -> Option<EditorCapability> {
        [
            EditorCapability::ReadScene,
            EditorCapability::WriteScene,
            EditorCapability::ReadSelection,
            EditorCapability::ShowPanel,
            EditorCapability::ShowToast,
            EditorCapability::RegisterCommand,
            EditorCapability::ExportFile,
        ]
        .into_iter()
        .find(|c| c.name() == name)
    }
    /// Destructive/external capabilities need an approval gate
    /// (D38) even when granted.
    pub fn needs_approval(self) -> bool {
        matches!(
            self,
            EditorCapability::WriteScene | EditorCapability::ExportFile
        )
    }
}

/// An editor-extension manifest as data: what it asks for, what
/// the host granted. Extension may only narrow (intersection).
#[derive(Debug, Clone)]
pub struct ExtensionManifest {
    pub id: String,
    pub version: String,
    pub requested: Vec<EditorCapability>,
    pub commands: Vec<ExtensionCommand>,
}

#[derive(Debug, Clone)]
pub struct ExtensionCommand {
    pub id: String,
    pub title: String,
    pub capability: EditorCapability,
}

impl ExtensionManifest {
    pub fn validate(&self) -> Vec<String> {
        let mut problems = Vec::new();
        if self.id.is_empty() || self.id.contains(char::is_whitespace) {
            problems.push("extension id must be non-empty, no spaces".into());
        }
        let mut seen: Vec<&str> = Vec::new();
        for cmd in &self.commands {
            if seen.contains(&cmd.id.as_str()) {
                problems.push(format!("duplicate command id '{}'", cmd.id));
            }
            seen.push(&cmd.id);
            if !self.requested.contains(&cmd.capability) {
                problems.push(format!(
                    "command '{}' needs unrequested capability {}",
                    cmd.id,
                    cmd.capability.name()
                ));
            }
            if cmd.title.trim().is_empty() {
                problems.push(format!("command '{}' needs a title", cmd.id));
            }
        }
        problems
    }
    /// Effective grants = requested ∩ host-granted.
    pub fn effective(
        &self,
        host_granted: &[EditorCapability],
    ) -> Vec<EditorCapability> {
        self.requested
            .iter()
            .copied()
            .filter(|c| host_granted.contains(c))
            .collect()
    }
    pub fn can_run(
        &self,
        command_id: &str,
        host_granted: &[EditorCapability],
        approved: bool,
    ) -> Result<(), String> {
        let cmd = self
            .commands
            .iter()
            .find(|c| c.id == command_id)
            .ok_or_else(|| format!("unknown command '{command_id}'"))?;
        if !self.effective(host_granted).contains(&cmd.capability) {
            return Err(format!(
                "capability {} not granted",
                cmd.capability.name()
            ));
        }
        if cmd.capability.needs_approval() && !approved {
            return Err(format!(
                "command '{command_id}' needs user approval"
            ));
        }
        Ok(())
    }
}

// ----------------------------------------------------------------
// B09: reactive graph (cells, derived, cycle detection)
// ----------------------------------------------------------------

/// A reactive cell graph over f64 values: sources set by the
/// host/script, derived cells computed from dependencies in
/// topological order. Cycles are rejected at definition time,
/// so propagation can never loop hiddenly.
#[derive(Debug, Default)]
pub struct ReactiveGraph {
    sources: BTreeMap<String, f64>,
    derived: BTreeMap<String, Derived>,
    /// Monotonic version per cell, for stale-read detection.
    versions: BTreeMap<String, u64>,
}

#[derive(Debug, Clone)]
struct Derived {
    deps: Vec<String>,
    op: DerivedOp,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DerivedOp {
    Sum,
    Product,
    Min,
    Max,
    Mean,
    Negate,
    Identity,
}

impl DerivedOp {
    fn apply(self, values: &[f64]) -> f64 {
        match self {
            DerivedOp::Sum => values.iter().sum(),
            DerivedOp::Product => values.iter().product(),
            DerivedOp::Min => values
                .iter()
                .copied()
                .fold(f64::INFINITY, f64::min),
            DerivedOp::Max => values
                .iter()
                .copied()
                .fold(f64::NEG_INFINITY, f64::max),
            DerivedOp::Mean => {
                if values.is_empty() {
                    0.0
                } else {
                    values.iter().sum::<f64>() / values.len() as f64
                }
            }
            DerivedOp::Negate => -values.first().copied().unwrap_or(0.0),
            DerivedOp::Identity => values.first().copied().unwrap_or(0.0),
        }
    }
}

impl ReactiveGraph {
    pub fn new() -> ReactiveGraph {
        Self::default()
    }

    pub fn set_source(&mut self, name: &str, value: f64) -> Result<(), String> {
        if self.derived.contains_key(name) {
            return Err(format!("'{name}' is derived, cannot set directly"));
        }
        if !value.is_finite() {
            return Err(format!("source '{name}' must be finite"));
        }
        let changed = self.sources.get(name) != Some(&value);
        self.sources.insert(name.to_string(), value);
        if changed {
            *self.versions.entry(name.to_string()).or_insert(0) += 1;
        }
        Ok(())
    }

    pub fn define_derived(
        &mut self,
        name: &str,
        deps: &[&str],
        op: DerivedOp,
    ) -> Result<(), String> {
        if self.sources.contains_key(name) {
            return Err(format!("'{name}' is a source cell"));
        }
        if deps.is_empty() {
            return Err(format!("derived '{name}' needs dependencies"));
        }
        if matches!(op, DerivedOp::Negate | DerivedOp::Identity) && deps.len() != 1 {
            return Err(format!("derived '{name}': op needs exactly 1 dep"));
        }
        // Cycle check: name must not be reachable from its deps.
        for dep in deps {
            if *dep == name || self.reaches(dep, name) {
                return Err(format!(
                    "derived '{name}' would create a cycle via '{dep}'"
                ));
            }
        }
        self.derived.insert(
            name.to_string(),
            Derived {
                deps: deps.iter().map(|d| d.to_string()).collect(),
                op,
            },
        );
        Ok(())
    }

    fn reaches(&self, from: &str, target: &str) -> bool {
        let mut stack = vec![from.to_string()];
        let mut seen: Vec<String> = Vec::new();
        while let Some(cur) = stack.pop() {
            if cur == target {
                return true;
            }
            if seen.contains(&cur) {
                continue;
            }
            seen.push(cur.clone());
            if let Some(d) = self.derived.get(&cur) {
                stack.extend(d.deps.iter().cloned());
            }
        }
        false
    }

    /// Evaluate a cell (memoized per call). Unknown deps error
    /// by name; nothing defaults silently to zero.
    pub fn get(&self, name: &str) -> Result<f64, String> {
        let mut memo = BTreeMap::new();
        self.eval(name, &mut memo)
    }

    fn eval(
        &self,
        name: &str,
        memo: &mut BTreeMap<String, f64>,
    ) -> Result<f64, String> {
        if let Some(v) = memo.get(name) {
            return Ok(*v);
        }
        let value = if let Some(v) = self.sources.get(name) {
            *v
        } else if let Some(d) = self.derived.get(name) {
            let mut values = Vec::new();
            for dep in &d.deps {
                values.push(self.eval(dep, memo)?);
            }
            d.op.apply(&values)
        } else {
            return Err(format!("unknown cell '{name}'"));
        };
        memo.insert(name.to_string(), value);
        Ok(value)
    }

    /// Cells affected by a source change (transitive dependents),
    /// sorted for deterministic invalidation order.
    pub fn dependents_of(&self, name: &str) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        let mut frontier = vec![name.to_string()];
        while let Some(cur) = frontier.pop() {
            for (cell, d) in &self.derived {
                if d.deps.contains(&cur) && !out.contains(cell) {
                    out.push(cell.clone());
                    frontier.push(cell.clone());
                }
            }
        }
        out.sort();
        out
    }

    pub fn version(&self, name: &str) -> u64 {
        self.versions.get(name).copied().unwrap_or(0)
    }

    /// Snapshot all cells (sorted) for diff/audit (D15/D19).
    pub fn snapshot(&self) -> Result<BTreeMap<String, f64>, String> {
        let mut out = BTreeMap::new();
        for name in self.sources.keys().chain(self.derived.keys()) {
            out.insert(name.clone(), self.get(name)?);
        }
        Ok(out)
    }
}

/// Diff two snapshots: (name, old, new) for changed cells.
pub fn snapshot_diff(
    old: &BTreeMap<String, f64>,
    new: &BTreeMap<String, f64>,
) -> Vec<(String, Option<f64>, Option<f64>)> {
    let mut out = Vec::new();
    for (k, v) in new {
        match old.get(k) {
            Some(o) if o == v => {}
            other => out.push((k.clone(), other.copied(), Some(*v))),
        }
    }
    for (k, v) in old {
        if !new.contains_key(k) {
            out.push((k.clone(), Some(*v), None));
        }
    }
    out.sort_by(|a, b| a.0.cmp(&b.0));
    out
}

// ----------------------------------------------------------------
// B10: event system (stable order, ownership, replay)
// ----------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum EventKind {
    Input,
    Timeline,
    Script,
    Production,
    System,
}

impl EventKind {
    pub fn name(self) -> &'static str {
        match self {
            EventKind::Input => "input",
            EventKind::Timeline => "timeline",
            EventKind::Script => "script",
            EventKind::Production => "production",
            EventKind::System => "system",
        }
    }
    /// Same-frame dispatch priority: system/input first so
    /// scripts observe a settled world; production last.
    pub fn priority(self) -> u8 {
        match self {
            EventKind::System => 0,
            EventKind::Input => 1,
            EventKind::Timeline => 2,
            EventKind::Script => 3,
            EventKind::Production => 4,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    pub frame: u64,
    pub kind: EventKind,
    pub name: String,
    pub owner: String,
    pub seq: u64,
    pub payload: String,
}

/// Total order: (frame, kind priority, seq). Seq is assigned at
/// emission, so replaying the same emissions sorts identically.
#[derive(Debug, Default)]
pub struct EventQueue {
    events: Vec<Event>,
    next_seq: u64,
}

impl EventQueue {
    pub fn new() -> EventQueue {
        Self::default()
    }
    pub fn emit(
        &mut self,
        frame: u64,
        kind: EventKind,
        name: &str,
        owner: &str,
        payload: &str,
    ) -> Result<u64, String> {
        if name.is_empty() || owner.is_empty() {
            return Err("event name and owner are required".into());
        }
        let seq = self.next_seq;
        self.next_seq += 1;
        self.events.push(Event {
            frame,
            kind,
            name: name.to_string(),
            owner: owner.to_string(),
            seq,
            payload: payload.to_string(),
        });
        Ok(seq)
    }
    fn sort(&mut self) {
        self.events
            .sort_by_key(|e| (e.frame, e.kind.priority(), e.seq));
    }
    /// Drain all events at or before `frame`, in total order.
    pub fn drain_until(&mut self, frame: u64) -> Vec<Event> {
        self.sort();
        let split = self
            .events
            .iter()
            .position(|e| e.frame > frame)
            .unwrap_or(self.events.len());
        self.events.drain(..split).collect()
    }
    pub fn pending(&self) -> usize {
        self.events.len()
    }
    /// Remove every pending event owned by `owner` (script
    /// unload / scene teardown); returns how many were dropped.
    pub fn purge_owner(&mut self, owner: &str) -> usize {
        let before = self.events.len();
        self.events.retain(|e| e.owner != owner);
        before - self.events.len()
    }
}

/// Subscription table: event name -> handler ids, in subscribe
/// order; duplicate subscription is idempotent.
#[derive(Debug, Default)]
pub struct Subscriptions {
    handlers: BTreeMap<String, Vec<String>>,
}

impl Subscriptions {
    pub fn new() -> Subscriptions {
        Self::default()
    }
    pub fn subscribe(&mut self, event: &str, handler: &str) {
        let list = self.handlers.entry(event.to_string()).or_default();
        if !list.iter().any(|h| h == handler) {
            list.push(handler.to_string());
        }
    }
    pub fn unsubscribe(&mut self, event: &str, handler: &str) -> bool {
        match self.handlers.get_mut(event) {
            Some(list) => {
                let before = list.len();
                list.retain(|h| h != handler);
                list.len() != before
            }
            None => false,
        }
    }
    pub fn handlers_for(&self, event: &str) -> Vec<String> {
        // exact handlers first, then wildcard "*" handlers
        let mut out = self.handlers.get(event).cloned().unwrap_or_default();
        if event != "*" {
            for h in self.handlers.get("*").cloned().unwrap_or_default() {
                if !out.contains(&h) {
                    out.push(h);
                }
            }
        }
        out
    }
}

/// Golden-trace rendering of dispatched events (D23 fixture).
pub fn trace_events(events: &[Event]) -> String {
    events
        .iter()
        .map(|e| {
            format!(
                "f{} {} {} owner={} seq={}",
                e.frame,
                e.kind.name(),
                e.name,
                e.owner,
                e.seq
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

// ----------------------------------------------------------------
// B11: deterministic scheduler (timers, tasks, fixed timestep)
// ----------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Timer {
    pub id: String,
    pub due_tick: u64,
    pub period: Option<u64>,
    pub seq: u64,
}

/// Tick scheduler: host advances ticks; due timers fire in
/// (due_tick, seq) order. Repeating timers reschedule from
/// their due tick (no drift), missed periods fire once and
/// catch up to the next future slot (documented, no burst).
#[derive(Debug, Default)]
pub struct Scheduler {
    tick: u64,
    timers: Vec<Timer>,
    next_seq: u64,
}

impl Scheduler {
    pub fn new() -> Scheduler {
        Self::default()
    }
    pub fn tick(&self) -> u64 {
        self.tick
    }
    pub fn after(&mut self, id: &str, delay_ticks: u64) -> Result<(), String> {
        self.schedule(id, self.tick + delay_ticks, None)
    }
    pub fn every(&mut self, id: &str, period_ticks: u64) -> Result<(), String> {
        if period_ticks == 0 {
            return Err("timer period must be >= 1 tick".into());
        }
        self.schedule(id, self.tick + period_ticks, Some(period_ticks))
    }
    fn schedule(
        &mut self,
        id: &str,
        due_tick: u64,
        period: Option<u64>,
    ) -> Result<(), String> {
        if id.is_empty() {
            return Err("timer id required".into());
        }
        if self.timers.iter().any(|t| t.id == id) {
            return Err(format!("duplicate timer id '{id}'"));
        }
        let seq = self.next_seq;
        self.next_seq += 1;
        self.timers.push(Timer {
            id: id.to_string(),
            due_tick,
            period,
            seq,
        });
        Ok(())
    }
    pub fn cancel(&mut self, id: &str) -> bool {
        let before = self.timers.len();
        self.timers.retain(|t| t.id != id);
        self.timers.len() != before
    }
    /// Advance to `to_tick`, returning fired timer ids in order.
    pub fn advance(&mut self, to_tick: u64) -> Vec<String> {
        if to_tick < self.tick {
            return Vec::new(); // time never runs backwards
        }
        self.tick = to_tick;
        let mut due: Vec<Timer> = Vec::new();
        let mut keep: Vec<Timer> = Vec::new();
        for timer in self.timers.drain(..) {
            if timer.due_tick <= to_tick {
                due.push(timer);
            } else {
                keep.push(timer);
            }
        }
        due.sort_by_key(|t| (t.due_tick, t.seq));
        let fired: Vec<String> = due.iter().map(|t| t.id.clone()).collect();
        for timer in due {
            if let Some(period) = timer.period {
                let mut next = timer.due_tick + period;
                while next <= to_tick {
                    next += period;
                }
                keep.push(Timer {
                    due_tick: next,
                    ..timer
                });
            }
        }
        self.timers = keep;
        fired
    }
    pub fn pending(&self) -> usize {
        self.timers.len()
    }
}

/// Fixed-timestep accumulator: converts variable host frame
/// times into a deterministic count of simulation steps, with
/// a spiral-of-death cap that reports dropped time honestly.
#[derive(Debug, Clone)]
pub struct FixedStepper {
    pub step_seconds: f64,
    pub max_steps: u32,
    accumulator: f64,
    pub total_steps: u64,
    pub dropped_seconds: f64,
}

impl FixedStepper {
    pub fn new(step_seconds: f64, max_steps: u32) -> Result<FixedStepper, String> {
        if step_seconds <= 0.0 || !step_seconds.is_finite() {
            return Err("step_seconds must be positive".into());
        }
        if max_steps == 0 {
            return Err("max_steps must be >= 1".into());
        }
        Ok(FixedStepper {
            step_seconds,
            max_steps,
            accumulator: 0.0,
            total_steps: 0,
            dropped_seconds: 0.0,
        })
    }
    /// Feed one host frame; returns steps to run now.
    pub fn push_frame(&mut self, frame_seconds: f64) -> u32 {
        if frame_seconds <= 0.0 || !frame_seconds.is_finite() {
            return 0;
        }
        self.accumulator += frame_seconds;
        let mut steps = 0u32;
        while self.accumulator >= self.step_seconds && steps < self.max_steps {
            self.accumulator -= self.step_seconds;
            steps += 1;
        }
        if self.accumulator >= self.step_seconds {
            // cap hit: drop the backlog, record it, never spiral
            self.dropped_seconds += self.accumulator;
            self.accumulator = 0.0;
        }
        self.total_steps += steps as u64;
        steps
    }
    /// Interpolation alpha in [0,1) for render smoothing.
    pub fn alpha(&self) -> f64 {
        (self.accumulator / self.step_seconds).clamp(0.0, 1.0)
    }
}

/// Cooperative task budget: a long script job yields after N
/// work units per tick; the plan is deterministic given units.
#[derive(Debug, Clone)]
pub struct TaskPlan {
    pub total_units: u64,
    pub units_per_tick: u64,
}

impl TaskPlan {
    pub fn ticks_needed(&self) -> u64 {
        if self.units_per_tick == 0 {
            return u64::MAX;
        }
        self.total_units.div_ceil(self.units_per_tick)
    }
    /// Units scheduled on tick `tick` (0-based).
    pub fn units_on_tick(&self, tick: u64) -> u64 {
        let done = tick.saturating_mul(self.units_per_tick);
        if done >= self.total_units {
            0
        } else {
            (self.total_units - done).min(self.units_per_tick)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extension_manifest_and_gates() {
        let manifest = ExtensionManifest {
            id: "fox-tools".into(),
            version: "1.0.0".into(),
            requested: vec![
                EditorCapability::ReadScene,
                EditorCapability::WriteScene,
            ],
            commands: vec![
                ExtensionCommand {
                    id: "inspect".into(),
                    title: "Inspect".into(),
                    capability: EditorCapability::ReadScene,
                },
                ExtensionCommand {
                    id: "apply".into(),
                    title: "Apply".into(),
                    capability: EditorCapability::WriteScene,
                },
            ],
        };
        assert!(manifest.validate().is_empty());
        let granted = vec![EditorCapability::ReadScene, EditorCapability::WriteScene];
        assert!(manifest.can_run("inspect", &granted, false).is_ok());
        // write needs approval even when granted
        assert!(manifest.can_run("apply", &granted, false).is_err());
        assert!(manifest.can_run("apply", &granted, true).is_ok());
        // ungranted capability denied
        assert!(manifest
            .can_run("inspect", &[EditorCapability::ShowToast], true)
            .is_err());
        assert_eq!(
            EditorCapability::from_name("editor.read_scene"),
            Some(EditorCapability::ReadScene)
        );
    }

    #[test]
    fn reactive_graph_evaluates_and_rejects_cycles() {
        let mut g = ReactiveGraph::new();
        g.set_source("width", 4.0).unwrap();
        g.set_source("height", 3.0).unwrap();
        g.define_derived("area", &["width", "height"], DerivedOp::Product)
            .unwrap();
        g.define_derived("double_area", &["area", "area"], DerivedOp::Sum)
            .unwrap();
        assert_eq!(g.get("area").unwrap(), 12.0);
        assert_eq!(g.get("double_area").unwrap(), 24.0);
        g.set_source("width", 5.0).unwrap();
        assert_eq!(g.get("area").unwrap(), 15.0);
        assert!(g.set_source("area", 1.0).is_err());
        assert!(g.define_derived("width", &["area"], DerivedOp::Identity).is_err());
        // cycle: x from y, then y from x
        g.define_derived("x", &["width"], DerivedOp::Identity).unwrap();
        g.define_derived("y", &["x"], DerivedOp::Identity).unwrap();
        assert!(g.define_derived("x", &["y"], DerivedOp::Identity).is_err());
        assert!(g.get("nope").is_err());
        assert_eq!(g.dependents_of("width"), vec!["area", "double_area", "x", "y"]);
        assert_eq!(g.version("width"), 2);
    }

    #[test]
    fn snapshot_diff_reports_changes() {
        let old: BTreeMap<String, f64> =
            [("a".into(), 1.0), ("b".into(), 2.0)].into_iter().collect();
        let new: BTreeMap<String, f64> =
            [("a".into(), 1.0), ("b".into(), 3.0), ("c".into(), 4.0)]
                .into_iter()
                .collect();
        let diff = snapshot_diff(&old, &new);
        assert_eq!(diff.len(), 2);
        assert_eq!(diff[0], ("b".into(), Some(2.0), Some(3.0)));
    }

    #[test]
    fn event_order_is_total_and_stable() {
        let mut q = EventQueue::new();
        q.emit(5, EventKind::Script, "b", "s1", "").unwrap();
        q.emit(5, EventKind::Input, "a", "host", "").unwrap();
        q.emit(3, EventKind::Production, "early", "host", "").unwrap();
        q.emit(9, EventKind::Script, "late", "s1", "").unwrap();
        let drained = q.drain_until(5);
        let names: Vec<&str> = drained.iter().map(|e| e.name.as_str()).collect();
        assert_eq!(names, vec!["early", "a", "b"]);
        assert_eq!(q.pending(), 1);
        assert_eq!(q.purge_owner("s1"), 1);
        assert!(trace_events(&drained).contains("f3 production early"));
        assert!(q.emit(0, EventKind::Script, "", "x", "").is_err());
    }

    #[test]
    fn subscriptions_wildcard_and_idempotent() {
        let mut subs = Subscriptions::new();
        subs.subscribe("step", "h1");
        subs.subscribe("step", "h1");
        subs.subscribe("*", "audit");
        assert_eq!(subs.handlers_for("step"), vec!["h1", "audit"]);
        assert!(subs.unsubscribe("step", "h1"));
        assert!(!subs.unsubscribe("step", "h1"));
        assert_eq!(subs.handlers_for("other"), vec!["audit"]);
    }

    #[test]
    fn scheduler_timers_fire_in_order_without_drift() {
        let mut s = Scheduler::new();
        s.after("once", 5).unwrap();
        s.every("beat", 10).unwrap();
        assert!(s.after("once", 1).is_err());
        assert!(s.every("bad", 0).is_err());
        assert_eq!(s.advance(4), Vec::<String>::new());
        assert_eq!(s.advance(5), vec!["once"]);
        assert_eq!(s.advance(10), vec!["beat"]);
        // jump far: beat fires once, next slot is future-aligned
        assert_eq!(s.advance(95), vec!["beat"]);
        assert_eq!(s.advance(99), Vec::<String>::new());
        assert_eq!(s.advance(100), vec!["beat"]);
        assert!(s.cancel("beat"));
        assert_eq!(s.pending(), 0);
        // backwards advance is a no-op
        assert_eq!(s.advance(1), Vec::<String>::new());
        assert_eq!(s.tick(), 100);
    }

    #[test]
    fn fixed_stepper_caps_and_reports_drops() {
        let mut stepper = FixedStepper::new(1.0 / 60.0, 4).unwrap();
        assert_eq!(stepper.push_frame(1.0 / 60.0), 1);
        assert_eq!(stepper.push_frame(0.0), 0);
        // a 1s hitch: 4 steps run, backlog dropped + recorded
        assert_eq!(stepper.push_frame(1.0), 4);
        assert!(stepper.dropped_seconds > 0.9);
        assert_eq!(stepper.total_steps, 5);
        assert!(FixedStepper::new(0.0, 4).is_err());
        let plan = TaskPlan {
            total_units: 100,
            units_per_tick: 30,
        };
        assert_eq!(plan.ticks_needed(), 4);
        assert_eq!(plan.units_on_tick(3), 10);
        assert_eq!(plan.units_on_tick(4), 0);
    }
}
