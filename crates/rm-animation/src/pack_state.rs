//! Plan 3 domain D10 (RM-5451..5500) — state machines pack.
//!
//! Pure logic: deterministic character state machine with
//! parameter conditions, exit-time transitions, crossfade weight
//! computation, 1D/2D blend trees, validation (unreachable states,
//! dead transitions), and an inspectable trace.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ParamKind {
    Float,
    Bool,
    Trigger,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PackParameter {
    pub id: String,
    pub kind: ParamKind,
    pub default_float: f32,
    pub default_bool: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ConditionOp {
    Greater,
    Less,
    Equal,
    NotEqual,
    IsTrue,
    IsFalse,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PackCondition {
    pub parameter: String,
    pub op: ConditionOp,
    pub value: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PackTransition {
    pub from: String, // "*" = any state
    pub to: String,
    pub conditions: Vec<PackCondition>,
    /// Normalized exit time in [0,1]; None = can exit anytime.
    pub exit_time: Option<f32>,
    pub crossfade_s: f32,
    pub priority: i32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PackState {
    pub id: String,
    pub clip: String,
    pub speed: f32,
    pub looping: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PackStateMachine {
    pub entry: String,
    pub parameters: Vec<PackParameter>,
    pub states: Vec<PackState>,
    pub transitions: Vec<PackTransition>,
}

/// Runtime parameter values. Triggers are consumed on use.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ParamValues {
    pub floats: BTreeMap<String, f32>,
    pub bools: BTreeMap<String, bool>,
    pub triggers: Vec<String>,
}

impl ParamValues {
    pub fn set_trigger(&mut self, id: &str) {
        if !self.triggers.iter().any(|t| t == id) {
            self.triggers.push(id.to_string());
        }
    }
    fn consume_trigger(&mut self, id: &str) -> bool {
        if let Some(pos) = self.triggers.iter().position(|t| t == id) {
            self.triggers.remove(pos);
            true
        } else {
            false
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MachineRuntime {
    pub current: String,
    /// Seconds spent in current state.
    pub state_time: f32,
    /// Crossfade source state and progress, when blending.
    pub blend_from: Option<String>,
    pub blend_elapsed: f32,
    pub blend_duration: f32,
}

impl MachineRuntime {
    pub fn new(entry: &str) -> Self {
        Self {
            current: entry.to_string(),
            state_time: 0.0,
            blend_from: None,
            blend_elapsed: 0.0,
            blend_duration: 0.0,
        }
    }
    /// (from_weight, to_weight); from is None outside crossfades.
    pub fn weights(&self) -> (Option<(String, f32)>, (String, f32)) {
        match &self.blend_from {
            Some(from) if self.blend_duration > 0.0 => {
                let t = (self.blend_elapsed / self.blend_duration).clamp(0.0, 1.0);
                let smooth = t * t * (3.0 - 2.0 * t);
                (
                    Some((from.clone(), 1.0 - smooth)),
                    (self.current.clone(), smooth),
                )
            }
            _ => (None, (self.current.clone(), 1.0)),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TraceEvent {
    pub time_s: f64,
    pub from: String,
    pub to: String,
    pub reason: String,
}

fn condition_met(cond: &PackCondition, machine: &PackStateMachine, values: &ParamValues) -> bool {
    let kind = machine
        .parameters
        .iter()
        .find(|p| p.id == cond.parameter)
        .map(|p| p.kind);
    match kind {
        Some(ParamKind::Trigger) => values.triggers.iter().any(|t| t == &cond.parameter),
        Some(ParamKind::Bool) => {
            let v = values.bools.get(&cond.parameter).copied().unwrap_or(false);
            match cond.op {
                ConditionOp::IsTrue => v,
                ConditionOp::IsFalse => !v,
                _ => false,
            }
        }
        _ => {
            let v = values.floats.get(&cond.parameter).copied().unwrap_or(0.0);
            match cond.op {
                ConditionOp::Greater => v > cond.value,
                ConditionOp::Less => v < cond.value,
                ConditionOp::Equal => (v - cond.value).abs() < 1e-6,
                ConditionOp::NotEqual => (v - cond.value).abs() >= 1e-6,
                ConditionOp::IsTrue => v != 0.0,
                ConditionOp::IsFalse => v == 0.0,
            }
        }
    }
}

/// Advance the machine by dt. `clip_duration_s` is the current
/// state's clip length (for exit-time). Returns a trace event when
/// a transition fires. Deterministic: transitions evaluated in
/// priority order, ties by declaration order.
pub fn step_machine(
    machine: &PackStateMachine,
    runtime: &mut MachineRuntime,
    values: &mut ParamValues,
    dt: f32,
    clip_duration_s: f32,
    now_s: f64,
) -> Option<TraceEvent> {
    runtime.state_time += dt.max(0.0);
    if runtime.blend_from.is_some() {
        runtime.blend_elapsed += dt.max(0.0);
        if runtime.blend_elapsed >= runtime.blend_duration {
            runtime.blend_from = None;
            runtime.blend_elapsed = 0.0;
            runtime.blend_duration = 0.0;
        }
    }
    let normalized = if clip_duration_s > 0.0 {
        (runtime.state_time / clip_duration_s).min(1.0)
    } else {
        1.0
    };
    let mut candidates: Vec<(usize, &PackTransition)> = machine
        .transitions
        .iter()
        .enumerate()
        .filter(|(_, t)| t.from == runtime.current || t.from == "*")
        .filter(|(_, t)| t.to != runtime.current)
        .collect();
    candidates.sort_by(|a, b| b.1.priority.cmp(&a.1.priority).then(a.0.cmp(&b.0)));
    for (_, transition) in candidates {
        if let Some(exit) = transition.exit_time {
            if normalized < exit.clamp(0.0, 1.0) {
                continue;
            }
        }
        if transition
            .conditions
            .iter()
            .all(|c| condition_met(c, machine, values))
        {
            // Consume triggers used by this transition.
            for cond in &transition.conditions {
                values.consume_trigger(&cond.parameter);
            }
            let event = TraceEvent {
                time_s: now_s,
                from: runtime.current.clone(),
                to: transition.to.clone(),
                reason: if transition.exit_time.is_some() {
                    "exit_time+conditions".to_string()
                } else {
                    "conditions".to_string()
                },
            };
            runtime.blend_from = Some(runtime.current.clone());
            runtime.blend_elapsed = 0.0;
            runtime.blend_duration = transition.crossfade_s.max(0.0);
            runtime.current = transition.to.clone();
            runtime.state_time = 0.0;
            return Some(event);
        }
    }
    None
}

// ---------- blend trees ----------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BlendNode1D {
    pub clip: String,
    pub threshold: f32,
}

/// 1D blend: weights for the two neighbouring clips.
pub fn blend_1d(nodes: &[BlendNode1D], value: f32) -> Vec<(String, f32)> {
    if nodes.is_empty() {
        return Vec::new();
    }
    let mut sorted: Vec<&BlendNode1D> = nodes.iter().collect();
    sorted.sort_by(|a, b| {
        a.threshold
            .partial_cmp(&b.threshold)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    if value <= sorted[0].threshold {
        return vec![(sorted[0].clip.clone(), 1.0)];
    }
    if value >= sorted[sorted.len() - 1].threshold {
        return vec![(sorted[sorted.len() - 1].clip.clone(), 1.0)];
    }
    for pair in sorted.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        if value >= a.threshold && value <= b.threshold {
            let span = (b.threshold - a.threshold).max(1e-6);
            let t = (value - a.threshold) / span;
            return vec![(a.clip.clone(), 1.0 - t), (b.clip.clone(), t)];
        }
    }
    Vec::new()
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BlendNode2D {
    pub clip: String,
    pub x: f32,
    pub y: f32,
}

/// 2D blend by inverse-distance weighting (simple, stable; exact
/// at node positions). Weights normalized to sum 1.
pub fn blend_2d(nodes: &[BlendNode2D], x: f32, y: f32) -> Vec<(String, f32)> {
    if nodes.is_empty() {
        return Vec::new();
    }
    let mut weights: Vec<(String, f32)> = Vec::new();
    let mut total = 0.0;
    for node in nodes {
        let dx = x - node.x;
        let dy = y - node.y;
        let d2 = dx * dx + dy * dy;
        if d2 < 1e-10 {
            return vec![(node.clip.clone(), 1.0)];
        }
        let w = 1.0 / d2;
        total += w;
        weights.push((node.clip.clone(), w));
    }
    for w in &mut weights {
        w.1 /= total;
    }
    weights.retain(|w| w.1 > 1e-4);
    weights
}

// ---------- validation ----------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum MachineIssue {
    UnknownEntry,
    DuplicateState {
        id: String,
    },
    UnknownFromState {
        transition: usize,
    },
    UnknownToState {
        transition: usize,
    },
    UnknownParameter {
        transition: usize,
        parameter: String,
    },
    UnreachableState {
        id: String,
    },
    BadCrossfade {
        transition: usize,
    },
}

impl MachineIssue {
    pub fn code(&self) -> &'static str {
        match self {
            MachineIssue::UnknownEntry => "SM_UNKNOWN_ENTRY",
            MachineIssue::DuplicateState { .. } => "SM_DUPLICATE_STATE",
            MachineIssue::UnknownFromState { .. } => "SM_UNKNOWN_FROM",
            MachineIssue::UnknownToState { .. } => "SM_UNKNOWN_TO",
            MachineIssue::UnknownParameter { .. } => "SM_UNKNOWN_PARAMETER",
            MachineIssue::UnreachableState { .. } => "SM_UNREACHABLE_STATE",
            MachineIssue::BadCrossfade { .. } => "SM_BAD_CROSSFADE",
        }
    }
}

pub fn validate_machine(machine: &PackStateMachine) -> Vec<MachineIssue> {
    let mut issues = Vec::new();
    let state_ids: Vec<&str> = machine.states.iter().map(|s| s.id.as_str()).collect();
    if !state_ids.contains(&machine.entry.as_str()) {
        issues.push(MachineIssue::UnknownEntry);
    }
    let mut seen: Vec<&str> = Vec::new();
    for state in &machine.states {
        if seen.contains(&state.id.as_str()) {
            issues.push(MachineIssue::DuplicateState {
                id: state.id.clone(),
            });
        }
        seen.push(state.id.as_str());
    }
    for (i, t) in machine.transitions.iter().enumerate() {
        if t.from != "*" && !state_ids.contains(&t.from.as_str()) {
            issues.push(MachineIssue::UnknownFromState { transition: i });
        }
        if !state_ids.contains(&t.to.as_str()) {
            issues.push(MachineIssue::UnknownToState { transition: i });
        }
        if !(t.crossfade_s >= 0.0) || !t.crossfade_s.is_finite() {
            issues.push(MachineIssue::BadCrossfade { transition: i });
        }
        for cond in &t.conditions {
            if !machine.parameters.iter().any(|p| p.id == cond.parameter) {
                issues.push(MachineIssue::UnknownParameter {
                    transition: i,
                    parameter: cond.parameter.clone(),
                });
            }
        }
    }
    // Reachability from entry (any-state transitions reach from all).
    let mut reachable: Vec<String> = vec![machine.entry.clone()];
    loop {
        let mut grew = false;
        for t in &machine.transitions {
            let from_reachable = t.from == "*" || reachable.contains(&t.from);
            if from_reachable && !reachable.contains(&t.to) {
                reachable.push(t.to.clone());
                grew = true;
            }
        }
        if !grew {
            break;
        }
    }
    for state in &machine.states {
        if !reachable.contains(&state.id) {
            issues.push(MachineIssue::UnreachableState {
                id: state.id.clone(),
            });
        }
    }
    issues
}

/// Locomotion machine preset: idle/walk/run by speed, jump trigger
/// from any state, land on grounded.
pub fn locomotion_machine() -> PackStateMachine {
    let state = |id: &str, looping: bool| PackState {
        id: id.to_string(),
        clip: id.to_string(),
        speed: 1.0,
        looping,
    };
    let cond = |parameter: &str, op: ConditionOp, value: f32| PackCondition {
        parameter: parameter.to_string(),
        op,
        value,
    };
    PackStateMachine {
        entry: "idle".to_string(),
        parameters: vec![
            PackParameter {
                id: "speed".into(),
                kind: ParamKind::Float,
                default_float: 0.0,
                default_bool: false,
            },
            PackParameter {
                id: "grounded".into(),
                kind: ParamKind::Bool,
                default_float: 0.0,
                default_bool: true,
            },
            PackParameter {
                id: "jump".into(),
                kind: ParamKind::Trigger,
                default_float: 0.0,
                default_bool: false,
            },
        ],
        states: vec![
            state("idle", true),
            state("walk", true),
            state("run", true),
            state("air", false),
        ],
        transitions: vec![
            PackTransition {
                from: "*".into(),
                to: "air".into(),
                conditions: vec![cond("jump", ConditionOp::IsTrue, 0.0)],
                exit_time: None,
                crossfade_s: 0.1,
                priority: 10,
            },
            PackTransition {
                from: "air".into(),
                to: "idle".into(),
                conditions: vec![cond("grounded", ConditionOp::IsTrue, 0.0)],
                exit_time: Some(0.5),
                crossfade_s: 0.15,
                priority: 5,
            },
            PackTransition {
                from: "idle".into(),
                to: "walk".into(),
                conditions: vec![cond("speed", ConditionOp::Greater, 0.1)],
                exit_time: None,
                crossfade_s: 0.2,
                priority: 0,
            },
            PackTransition {
                from: "walk".into(),
                to: "idle".into(),
                conditions: vec![cond("speed", ConditionOp::Less, 0.1)],
                exit_time: None,
                crossfade_s: 0.2,
                priority: 0,
            },
            PackTransition {
                from: "walk".into(),
                to: "run".into(),
                conditions: vec![cond("speed", ConditionOp::Greater, 2.5)],
                exit_time: None,
                crossfade_s: 0.25,
                priority: 0,
            },
            PackTransition {
                from: "run".into(),
                to: "walk".into(),
                conditions: vec![cond("speed", ConditionOp::Less, 2.5)],
                exit_time: None,
                crossfade_s: 0.25,
                priority: 0,
            },
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locomotion_machine_valid_and_transitions() {
        let machine = locomotion_machine();
        assert_eq!(validate_machine(&machine), Vec::new());
        let mut runtime = MachineRuntime::new("idle");
        let mut values = ParamValues::default();
        values.floats.insert("speed".into(), 1.4);
        values.bools.insert("grounded".into(), true);
        let event = step_machine(&machine, &mut runtime, &mut values, 0.016, 2.0, 0.0);
        assert_eq!(event.unwrap().to, "walk");
        // Crossfade weights sum to 1 mid-blend.
        step_machine(&machine, &mut runtime, &mut values, 0.1, 1.0, 0.1);
        let (from, to) = runtime.weights();
        let total = from.map(|(_, w)| w).unwrap_or(0.0) + to.1;
        assert!((total - 1.0).abs() < 1e-6);
    }

    #[test]
    fn trigger_consumed_and_exit_time_respected() {
        let machine = locomotion_machine();
        let mut runtime = MachineRuntime::new("walk");
        let mut values = ParamValues::default();
        values.floats.insert("speed".into(), 1.4);
        values.bools.insert("grounded".into(), true);
        values.set_trigger("jump");
        let event = step_machine(&machine, &mut runtime, &mut values, 0.016, 1.0, 0.0);
        assert_eq!(event.unwrap().to, "air");
        assert!(values.triggers.is_empty());
        // Exit time 0.5 of a 1s clip: no landing at 0.1s.
        let early = step_machine(&machine, &mut runtime, &mut values, 0.1, 1.0, 0.1);
        assert!(early.is_none());
        let landed = step_machine(&machine, &mut runtime, &mut values, 0.5, 1.0, 0.6);
        assert_eq!(landed.unwrap().to, "idle");
    }

    #[test]
    fn blend_trees() {
        let nodes = vec![
            BlendNode1D {
                clip: "idle".into(),
                threshold: 0.0,
            },
            BlendNode1D {
                clip: "walk".into(),
                threshold: 1.4,
            },
            BlendNode1D {
                clip: "run".into(),
                threshold: 4.0,
            },
        ];
        let w = blend_1d(&nodes, 0.7);
        assert_eq!(w.len(), 2);
        assert!((w[0].1 - 0.5).abs() < 1e-6);
        assert_eq!(blend_1d(&nodes, 99.0), vec![("run".to_string(), 1.0)]);
        let nodes2 = vec![
            BlendNode2D {
                clip: "fwd".into(),
                x: 0.0,
                y: 1.0,
            },
            BlendNode2D {
                clip: "back".into(),
                x: 0.0,
                y: -1.0,
            },
            BlendNode2D {
                clip: "left".into(),
                x: -1.0,
                y: 0.0,
            },
        ];
        let w2 = blend_2d(&nodes2, 0.0, 1.0);
        assert_eq!(w2, vec![("fwd".to_string(), 1.0)]);
        let w3 = blend_2d(&nodes2, 0.0, 0.0);
        let sum: f32 = w3.iter().map(|x| x.1).sum();
        assert!((sum - 1.0).abs() < 1e-5);
    }

    #[test]
    fn validation_finds_unreachable() {
        let mut machine = locomotion_machine();
        machine.states.push(PackState {
            id: "swim".into(),
            clip: "swim".into(),
            speed: 1.0,
            looping: true,
        });
        let codes: Vec<&str> = validate_machine(&machine)
            .iter()
            .map(|i| i.code())
            .collect();
        assert!(codes.contains(&"SM_UNREACHABLE_STATE"));
    }
}
