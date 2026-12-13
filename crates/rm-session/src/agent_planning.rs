//! Agentic Studio pack (Plan 3, domain A): planning,
//! decomposition and production scheduling.
//!
//! Covers A03 (agent planning and decomposition,
//! RM-2101..RM-2150) and A18 (agent-driven production
//! scheduling, RM-2851..RM-2900) at the pure-logic layer.
//! Phase A write-all: not yet wired into `lib.rs`; Phase B adds
//! the `mod` line and runs CI. Self-contained (std + serde),
//! no I/O, no clock: time is modelled in abstract minutes and
//! cost in abstract units supplied by the caller.
//!
//! Outcome (D01): a complex film decomposes into an inspectable
//! task DAG (scene / rig / animation / render / review) whose
//! order, parallelism, critical path and budget fit are all
//! computed deterministically before any work runs, so a human
//! can approve the plan itself (A12) and agents can claim tasks
//! without duplicating work (A10 overlap).
#![allow(dead_code)]

use serde::{Deserialize, Serialize};

pub const AGENT_PLAN_SCHEMA_VERSION: u32 = 1;
/// Bounded plan size (D13 memory budget).
pub const MAX_PLAN_TASKS: usize = 2_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskKind {
    Research,
    Scene,
    Rig,
    Animation,
    Script,
    Audio,
    Preview,
    Review,
    Render,
    Delivery,
}

impl TaskKind {
    pub const fn as_str(&self) -> &'static str {
        match self {
            TaskKind::Research => "research",
            TaskKind::Scene => "scene",
            TaskKind::Rig => "rig",
            TaskKind::Animation => "animation",
            TaskKind::Script => "script",
            TaskKind::Audio => "audio",
            TaskKind::Preview => "preview",
            TaskKind::Review => "review",
            TaskKind::Render => "render",
            TaskKind::Delivery => "delivery",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskState {
    Pending,
    Ready,
    Running,
    Blocked,
    Done,
    Failed,
    Skipped,
}

/// One unit of planned work (D02). `id` is the stable reference
/// (D03); dependencies reference ids, never positions.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlanTask {
    pub id: String,
    pub title: String,
    pub kind: TaskKind,
    pub depends_on: Vec<String>,
    pub estimated_minutes: u32,
    pub estimated_cost_units: u32,
    /// Higher runs earlier when several tasks are ready.
    pub priority: i32,
    pub state: TaskState,
    /// Skill id (see `agent_routing`) expected to do this task.
    pub skill_id: Option<String>,
}

impl PlanTask {
    pub fn new(id: &str, title: &str, kind: TaskKind) -> PlanTask {
        PlanTask {
            id: id.to_string(),
            title: title.to_string(),
            kind,
            depends_on: Vec::new(),
            estimated_minutes: 0,
            estimated_cost_units: 0,
            priority: 0,
            state: TaskState::Pending,
            skill_id: None,
        }
    }

    pub fn after(mut self, deps: &[&str]) -> PlanTask {
        self.depends_on = deps.iter().map(|d| d.to_string()).collect();
        self
    }

    pub fn estimate(mut self, minutes: u32, cost_units: u32) -> PlanTask {
        self.estimated_minutes = minutes;
        self.estimated_cost_units = cost_units;
        self
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TaskPlan {
    pub schema_version: u32,
    pub goal: String,
    pub tasks: Vec<PlanTask>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlanError {
    EmptyPlan,
    TooManyTasks,
    DuplicateTaskId(String),
    UnknownDependency { task: String, dependency: String },
    SelfDependency(String),
    CycleDetected(Vec<String>),
    InvalidTaskId(String),
}

impl PlanError {
    pub fn code(&self) -> &'static str {
        match self {
            PlanError::EmptyPlan => "agent.empty_plan",
            PlanError::TooManyTasks => "agent.plan_too_large",
            PlanError::DuplicateTaskId(_) => "agent.duplicate_task_id",
            PlanError::UnknownDependency { .. } => "agent.unknown_dependency",
            PlanError::SelfDependency(_) => "agent.self_dependency",
            PlanError::CycleDetected(_) => "agent.plan_cycle",
            PlanError::InvalidTaskId(_) => "agent.invalid_task_id",
        }
    }
}

impl std::fmt::Display for PlanError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.code())
    }
}

impl std::error::Error for PlanError {}

fn valid_task_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 96
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
}

impl TaskPlan {
    pub fn new(goal: &str, tasks: Vec<PlanTask>) -> TaskPlan {
        TaskPlan {
            schema_version: AGENT_PLAN_SCHEMA_VERSION,
            goal: goal.to_string(),
            tasks,
        }
    }

    fn index_of(&self, id: &str) -> Option<usize> {
        self.tasks.iter().position(|t| t.id == id)
    }

    /// Structural validation (D09): ids, duplicates, unknown or
    /// self dependencies, and cycles (reported with the cycle
    /// path, D10/D16).
    pub fn validate(&self) -> Result<(), PlanError> {
        if self.tasks.is_empty() {
            return Err(PlanError::EmptyPlan);
        }
        if self.tasks.len() > MAX_PLAN_TASKS {
            return Err(PlanError::TooManyTasks);
        }
        for (i, task) in self.tasks.iter().enumerate() {
            if !valid_task_id(&task.id) {
                return Err(PlanError::InvalidTaskId(task.id.clone()));
            }
            if self.tasks[..i].iter().any(|t| t.id == task.id) {
                return Err(PlanError::DuplicateTaskId(task.id.clone()));
            }
            for dep in &task.depends_on {
                if dep == &task.id {
                    return Err(PlanError::SelfDependency(task.id.clone()));
                }
                if self.index_of(dep).is_none() {
                    return Err(PlanError::UnknownDependency {
                        task: task.id.clone(),
                        dependency: dep.clone(),
                    });
                }
            }
        }
        // Cycle check via DFS colouring, deterministic order.
        #[derive(Clone, Copy, PartialEq)]
        enum Mark {
            White,
            Grey,
            Black,
        }
        let mut marks = vec![Mark::White; self.tasks.len()];
        let mut stack: Vec<usize> = Vec::new();
        fn visit(
            plan: &TaskPlan,
            node: usize,
            marks: &mut [Mark],
            stack: &mut Vec<usize>,
        ) -> Result<(), PlanError> {
            marks[node] = Mark::Grey;
            stack.push(node);
            for dep in &plan.tasks[node].depends_on {
                let dep_idx = plan.index_of(dep).unwrap_or(usize::MAX);
                if dep_idx == usize::MAX {
                    continue;
                }
                match marks[dep_idx] {
                    Mark::Grey => {
                        let start = stack.iter().position(|&n| n == dep_idx).unwrap_or(0);
                        let mut cycle: Vec<String> = stack[start..]
                            .iter()
                            .map(|&n| plan.tasks[n].id.clone())
                            .collect();
                        cycle.push(plan.tasks[dep_idx].id.clone());
                        return Err(PlanError::CycleDetected(cycle));
                    }
                    Mark::White => visit(plan, dep_idx, marks, stack)?,
                    Mark::Black => {}
                }
            }
            stack.pop();
            marks[node] = Mark::Black;
            Ok(())
        }
        for i in 0..self.tasks.len() {
            if marks[i] == Mark::White {
                visit(self, i, &mut marks, &mut stack)?;
            }
        }
        Ok(())
    }

    /// Deterministic topological order: Kahn's algorithm,
    /// always taking the ready task with highest priority, then
    /// smallest id (D11).
    pub fn execution_order(&self) -> Result<Vec<String>, PlanError> {
        self.validate()?;
        let mut done: Vec<String> = Vec::with_capacity(self.tasks.len());
        let mut remaining: Vec<&PlanTask> = self.tasks.iter().collect();
        while !remaining.is_empty() {
            let mut ready: Vec<&PlanTask> = remaining
                .iter()
                .copied()
                .filter(|t| t.depends_on.iter().all(|d| done.contains(d)))
                .collect();
            if ready.is_empty() {
                // validate() already rejects cycles; this is a
                // defensive unreachable arm, reported not panicked.
                return Err(PlanError::CycleDetected(
                    remaining.iter().map(|t| t.id.clone()).collect(),
                ));
            }
            ready.sort_by(|a, b| b.priority.cmp(&a.priority).then_with(|| a.id.cmp(&b.id)));
            let next = ready[0].id.clone();
            done.push(next.clone());
            remaining.retain(|t| t.id != next);
        }
        Ok(done)
    }

    /// Parallel waves: tasks grouped by longest dependency
    /// depth. Everything in one wave may run concurrently
    /// (A10/A18, D40 concurrency surface).
    pub fn parallel_waves(&self) -> Result<Vec<Vec<String>>, PlanError> {
        let order = self.execution_order()?;
        let mut depth: Vec<(String, usize)> = Vec::new();
        for id in &order {
            let task = &self.tasks[self.index_of(id).unwrap_or(0)];
            let d = task
                .depends_on
                .iter()
                .filter_map(|dep| depth.iter().find(|(n, _)| n == dep).map(|(_, v)| *v))
                .max()
                .map(|m| m + 1)
                .unwrap_or(0);
            depth.push((id.clone(), d));
        }
        let waves_count = depth
            .iter()
            .map(|(_, d)| *d)
            .max()
            .map(|m| m + 1)
            .unwrap_or(0);
        let mut waves: Vec<Vec<String>> = vec![Vec::new(); waves_count];
        for (id, d) in depth {
            waves[d].push(id);
        }
        for wave in &mut waves {
            wave.sort();
        }
        Ok(waves)
    }

    /// Longest estimated-minutes path through the DAG, with the
    /// task ids on it (A18 schedule lower bound).
    pub fn critical_path(&self) -> Result<(u64, Vec<String>), PlanError> {
        let order = self.execution_order()?;
        let mut best: Vec<(String, u64, Vec<String>)> = Vec::new();
        for id in &order {
            let task = &self.tasks[self.index_of(id).unwrap_or(0)];
            let mut minutes = task.estimated_minutes as u64;
            let mut path = vec![id.clone()];
            for dep in &task.depends_on {
                if let Some((_, dep_minutes, dep_path)) = best.iter().find(|(n, _, _)| n == dep) {
                    let candidate = dep_minutes + task.estimated_minutes as u64;
                    if candidate > minutes {
                        minutes = candidate;
                        path = dep_path.clone();
                        path.push(id.clone());
                    }
                }
            }
            best.push((id.clone(), minutes, path));
        }
        let mut result = (0u64, Vec::new());
        for (_, minutes, path) in best {
            if minutes > result.0 {
                result = (minutes, path);
            }
        }
        Ok(result)
    }

    pub fn total_cost_units(&self) -> u64 {
        self.tasks
            .iter()
            .map(|t| t.estimated_cost_units as u64)
            .sum()
    }

    pub fn total_minutes(&self) -> u64 {
        self.tasks.iter().map(|t| t.estimated_minutes as u64).sum()
    }

    /// Tasks whose dependencies are all Done and that are not
    /// themselves finished — the claimable frontier (A10).
    pub fn ready_tasks(&self) -> Vec<String> {
        let done: Vec<&str> = self
            .tasks
            .iter()
            .filter(|t| t.state == TaskState::Done)
            .map(|t| t.id.as_str())
            .collect();
        let mut ready: Vec<&PlanTask> = self
            .tasks
            .iter()
            .filter(|t| matches!(t.state, TaskState::Pending | TaskState::Ready))
            .filter(|t| t.depends_on.iter().all(|d| done.contains(&d.as_str())))
            .collect();
        ready.sort_by(|a, b| b.priority.cmp(&a.priority).then_with(|| a.id.cmp(&b.id)));
        ready.iter().map(|t| t.id.clone()).collect()
    }
}

/// Budget fit report (A18, D37 cost controls).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BudgetReport {
    pub total_cost_units: u64,
    pub budget_cost_units: u64,
    pub within_budget: bool,
    pub over_by: u64,
    /// Most expensive tasks first: the cuts a human would make.
    pub expensive_tasks: Vec<(String, u32)>,
}

pub fn budget_report(plan: &TaskPlan, budget_cost_units: u64) -> BudgetReport {
    let total = plan.total_cost_units();
    let mut expensive: Vec<(String, u32)> = plan
        .tasks
        .iter()
        .map(|t| (t.id.clone(), t.estimated_cost_units))
        .collect();
    expensive.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    expensive.truncate(5);
    BudgetReport {
        total_cost_units: total,
        budget_cost_units,
        within_budget: total <= budget_cost_units,
        over_by: total.saturating_sub(budget_cost_units),
        expensive_tasks: expensive,
    }
}

/// Greedy schedule under a cost cap: walk execution order,
/// keep a task only if its dependencies were kept and the cap
/// allows; report what was dropped and why (D37). Dropped
/// tasks are never silently forgotten.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CappedSchedule {
    pub kept: Vec<String>,
    pub dropped_over_budget: Vec<String>,
    pub dropped_dependency: Vec<String>,
    pub spent_cost_units: u64,
}

pub fn schedule_within_budget(
    plan: &TaskPlan,
    budget_cost_units: u64,
) -> Result<CappedSchedule, PlanError> {
    let order = plan.execution_order()?;
    let mut kept: Vec<String> = Vec::new();
    let mut dropped_over_budget = Vec::new();
    let mut dropped_dependency = Vec::new();
    let mut spent: u64 = 0;
    for id in &order {
        let task = &plan.tasks[plan.index_of(id).unwrap_or(0)];
        if !task.depends_on.iter().all(|d| kept.contains(d)) {
            dropped_dependency.push(id.clone());
            continue;
        }
        let cost = task.estimated_cost_units as u64;
        if spent + cost > budget_cost_units {
            dropped_over_budget.push(id.clone());
            continue;
        }
        spent += cost;
        kept.push(id.clone());
    }
    Ok(CappedSchedule {
        kept,
        dropped_over_budget,
        dropped_dependency,
        spent_cost_units: spent,
    })
}

/// Decompose a film into the standard task DAG (A03 template,
/// D28): per scene — layout, animation, preview, review — then
/// a single render and delivery gated on every review. Scene
/// names are slugified into stable task ids (D03).
pub fn decompose_film(goal: &str, scene_names: &[&str], with_audio: bool) -> TaskPlan {
    let slug = |name: &str| -> String {
        let mut out = String::new();
        for ch in name.chars() {
            if ch.is_ascii_alphanumeric() {
                out.extend(ch.to_lowercase());
            } else if !out.is_empty() && !out.ends_with('-') {
                out.push('-');
            }
        }
        let trimmed = out.trim_matches('-').to_string();
        if trimmed.is_empty() {
            "scene".to_string()
        } else {
            trimmed
        }
    };
    let mut tasks = vec![
        PlanTask::new(
            "research",
            "Research references and constraints",
            TaskKind::Research,
        )
        .estimate(15, 1),
        PlanTask::new("script", "Write RMScript / shot list", TaskKind::Script)
            .after(&["research"])
            .estimate(20, 1),
    ];
    let mut review_ids: Vec<String> = Vec::new();
    for (i, name) in scene_names.iter().enumerate() {
        let base = format!("scene-{}-{}", i + 1, slug(name));
        let layout = format!("{base}-layout");
        let anim = format!("{base}-animation");
        let preview = format!("{base}-preview");
        let review = format!("{base}-review");
        tasks.push(
            PlanTask::new(&layout, &format!("Layout: {name}"), TaskKind::Scene)
                .after(&["script"])
                .estimate(30, 2),
        );
        tasks.push(
            PlanTask::new(&anim, &format!("Animate: {name}"), TaskKind::Animation)
                .after(&[layout.as_str()])
                .estimate(45, 3),
        );
        tasks.push(
            PlanTask::new(&preview, &format!("Preview: {name}"), TaskKind::Preview)
                .after(&[anim.as_str()])
                .estimate(5, 1),
        );
        tasks.push(
            PlanTask::new(&review, &format!("Review: {name}"), TaskKind::Review)
                .after(&[preview.as_str()])
                .estimate(10, 0),
        );
        review_ids.push(review);
    }
    let mut render_deps: Vec<&str> = review_ids.iter().map(|s| s.as_str()).collect();
    if with_audio {
        tasks.push(
            PlanTask::new("audio", "Mix dialogue/music/effects", TaskKind::Audio)
                .after(&["script"])
                .estimate(25, 2),
        );
        render_deps.push("audio");
    }
    if render_deps.is_empty() {
        render_deps.push("script");
    }
    tasks.push(
        PlanTask::new("render", "Final render", TaskKind::Render)
            .after(&render_deps)
            .estimate(30, 10),
    );
    tasks.push(
        PlanTask::new("delivery", "Verify and deliver outputs", TaskKind::Delivery)
            .after(&["render"])
            .estimate(10, 1),
    );
    TaskPlan::new(goal, tasks)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> TaskPlan {
        decompose_film("fox short", &["Forest", "River Bank"], true)
    }

    #[test]
    fn decompose_film_is_valid_and_ordered() {
        let plan = sample();
        plan.validate().unwrap();
        let order = plan.execution_order().unwrap();
        assert_eq!(order.first().map(|s| s.as_str()), Some("research"));
        assert_eq!(order.last().map(|s| s.as_str()), Some("delivery"));
        let pos = |id: &str| order.iter().position(|t| t == id).unwrap();
        assert!(pos("scene-1-forest-layout") < pos("scene-1-forest-animation"));
        assert!(pos("scene-2-river-bank-review") < pos("render"));
        assert!(pos("audio") < pos("render"));
    }

    #[test]
    fn parallel_waves_group_scenes() {
        let plan = sample();
        let waves = plan.parallel_waves().unwrap();
        // Both scene layouts share a wave.
        assert!(waves
            .iter()
            .any(|w| w.contains(&"scene-1-forest-layout".to_string())
                && w.contains(&"scene-2-river-bank-layout".to_string())));
    }

    #[test]
    fn critical_path_and_totals() {
        let plan = sample();
        let (minutes, path) = plan.critical_path().unwrap();
        // research15+script20+layout30+anim45+preview5+review10
        // +render30+delivery10 = 165
        assert_eq!(minutes, 165);
        assert_eq!(path.last().map(|s| s.as_str()), Some("delivery"));
        assert!(plan.total_cost_units() > 0);
        assert!(plan.total_minutes() > minutes);
    }

    #[test]
    fn validation_catches_problems() {
        let dup = TaskPlan::new(
            "g",
            vec![
                PlanTask::new("a", "A", TaskKind::Scene),
                PlanTask::new("a", "A2", TaskKind::Scene),
            ],
        );
        assert!(matches!(dup.validate(), Err(PlanError::DuplicateTaskId(_))));
        let unknown = TaskPlan::new(
            "g",
            vec![PlanTask::new("a", "A", TaskKind::Scene).after(&["ghost"])],
        );
        assert!(matches!(
            unknown.validate(),
            Err(PlanError::UnknownDependency { .. })
        ));
        let cycle = TaskPlan::new(
            "g",
            vec![
                PlanTask::new("a", "A", TaskKind::Scene).after(&["b"]),
                PlanTask::new("b", "B", TaskKind::Scene).after(&["a"]),
            ],
        );
        match cycle.validate() {
            Err(PlanError::CycleDetected(path)) => assert!(path.len() >= 3),
            other => panic!("expected cycle, got {other:?}"),
        }
        assert_eq!(
            TaskPlan::new("g", vec![]).validate(),
            Err(PlanError::EmptyPlan)
        );
    }

    #[test]
    fn ready_frontier_moves_with_state() {
        let mut plan = sample();
        assert_eq!(plan.ready_tasks(), vec!["research".to_string()]);
        plan.tasks[0].state = TaskState::Done;
        assert_eq!(plan.ready_tasks(), vec!["script".to_string()]);
    }

    #[test]
    fn budget_cap_drops_honestly() {
        let plan = sample();
        let report = budget_report(&plan, 5);
        assert!(!report.within_budget);
        assert!(report.over_by > 0);
        assert_eq!(report.expensive_tasks[0].0, "render");
        let capped = schedule_within_budget(&plan, 5).unwrap();
        assert!(capped.spent_cost_units <= 5);
        assert!(!capped.dropped_over_budget.is_empty() || !capped.dropped_dependency.is_empty());
        let full = schedule_within_budget(&plan, u64::MAX).unwrap();
        assert_eq!(full.kept.len(), plan.tasks.len());
    }

    #[test]
    fn order_is_deterministic() {
        let plan = sample();
        assert_eq!(
            plan.execution_order().unwrap(),
            plan.execution_order().unwrap()
        );
    }
}
