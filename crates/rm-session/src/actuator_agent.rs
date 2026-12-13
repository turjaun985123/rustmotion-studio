//! Phase D writer 2: agent pack actuators (`create_task_plan`,
//! `assign_skill`). Adopting a plan stores it in session state
//! as the working task plan; no agent is executed here.

use std::collections::BTreeSet;

use serde_json::{json, Value};

use crate::actuator_common::{
    blocked, effect_obj, opt_str, req_str, req_str_array, req_u64, EffectActuation, Inverse,
    PackState, TaskPlanState, TaskState,
};
use crate::agent_routing::{builtin_catalog, validate_skill_id};
use crate::SessionResult;

fn catalog_has(skill_id: &str) -> bool {
    validate_skill_id(skill_id).is_ok() && builtin_catalog().iter().any(|s| s.id == skill_id)
}

pub fn create_task_plan(
    effect: &Value,
    state: &mut PackState,
    digest: &str,
) -> SessionResult<EffectActuation> {
    let obj = effect_obj(effect, &["goal", "tasks"])?;
    let goal = req_str(obj, "goal")?.to_string();
    let raw_tasks = obj
        .get("tasks")
        .and_then(Value::as_array)
        .filter(|t| !t.is_empty())
        .ok_or_else(|| blocked("create_task_plan tasks must be a non-empty array"))?;
    let mut tasks: Vec<TaskState> = Vec::new();
    let mut ids: BTreeSet<String> = BTreeSet::new();
    for raw in raw_tasks {
        let task = raw
            .as_object()
            .ok_or_else(|| blocked("each plan task must be an object"))?;
        for key in task.keys() {
            if !matches!(
                key.as_str(),
                "id" | "title" | "depends_on" | "estimated_cost_units" | "skill_id"
            ) {
                return Err(blocked(format!("plan task carries unknown field '{key}'")));
            }
        }
        let id = req_str(task, "id")?.to_string();
        if !ids.insert(id.clone()) {
            return Err(blocked(format!("duplicate plan task id '{id}'")));
        }
        let skill_id = opt_str(task, "skill_id")?.map(str::to_string);
        if let Some(skill) = &skill_id {
            if !catalog_has(skill) {
                return Err(blocked(format!(
                    "plan task '{id}' names skill '{skill}' outside the builtin catalog"
                )));
            }
        }
        tasks.push(TaskState {
            id,
            title: req_str(task, "title")?.to_string(),
            depends_on: req_str_array(task, "depends_on")?,
            estimated_cost_units: req_u64(task, "estimated_cost_units")?,
            skill_id,
        });
    }
    for task in &tasks {
        for dep in &task.depends_on {
            if dep == &task.id {
                return Err(blocked(format!(
                    "plan task '{}' depends on itself",
                    task.id
                )));
            }
            if !ids.contains(dep) {
                return Err(blocked(format!(
                    "plan task '{}' depends on unknown task '{dep}'",
                    task.id
                )));
            }
        }
    }
    // Acyclicity (Kahn): a cyclic plan can never be executed
    // in dependency order, so adoption refuses it.
    let mut done: BTreeSet<&str> = BTreeSet::new();
    loop {
        let ready: Vec<&str> = tasks
            .iter()
            .filter(|t| {
                !done.contains(t.id.as_str())
                    && t.depends_on.iter().all(|d| done.contains(d.as_str()))
            })
            .map(|t| t.id.as_str())
            .collect();
        if ready.is_empty() {
            break;
        }
        done.extend(ready);
    }
    if done.len() != tasks.len() {
        let stuck: Vec<&str> = tasks
            .iter()
            .map(|t| t.id.as_str())
            .filter(|id| !done.contains(id))
            .collect();
        return Err(blocked(format!(
            "task plan has a dependency cycle involving: {}",
            stuck.join(", ")
        )));
    }
    let plan_id = format!("plan-{digest}");
    if state.task_plans.iter().any(|p| p.plan_id == plan_id) {
        return Ok(EffectActuation::noop(
            "create_task_plan",
            json!({"plan_id": plan_id, "reason": "plan already adopted"}),
            Inverse::RemoveTaskPlan { plan_id },
        ));
    }
    let total_cost: u64 = tasks.iter().map(|t| t.estimated_cost_units).sum();
    let task_count = tasks.len();
    state.task_plans.push(TaskPlanState {
        plan_id: plan_id.clone(),
        goal,
        tasks,
    });
    Ok(EffectActuation::applied(
        "create_task_plan",
        json!({
            "plan_id": plan_id,
            "task_count": task_count,
            "total_estimated_cost_units": total_cost,
        }),
        Inverse::RemoveTaskPlan { plan_id },
    ))
}

pub fn assign_skill(effect: &Value, state: &mut PackState) -> SessionResult<EffectActuation> {
    let obj = effect_obj(effect, &["task_id", "skill_id"])?;
    let task_id = req_str(obj, "task_id")?;
    let skill_id = req_str(obj, "skill_id")?;
    if !catalog_has(skill_id) {
        return Err(blocked(format!(
            "skill '{skill_id}' is not in the builtin catalog"
        )));
    }
    // The effect names a task, not a plan. Exactly one adopted
    // plan may contain it; zero or several refuse rather than
    // guessing which plan the caller meant.
    let owners: Vec<String> = state
        .task_plans
        .iter()
        .filter(|p| p.tasks.iter().any(|t| t.id == task_id))
        .map(|p| p.plan_id.clone())
        .collect();
    let plan_id = match owners.as_slice() {
        [only] => only.clone(),
        [] => {
            return Err(blocked(format!(
                "no adopted task plan contains task '{task_id}'; adopt a plan first"
            )))
        }
        many => {
            return Err(blocked(format!(
                "task '{task_id}' exists in {} adopted plans ({}); assignment is ambiguous",
                many.len(),
                many.join(", ")
            )))
        }
    };
    let task = state
        .task_plans
        .iter_mut()
        .find(|p| p.plan_id == plan_id)
        .and_then(|p| p.tasks.iter_mut().find(|t| t.id == task_id))
        .expect("owner plan contains the task");
    let prior = task.skill_id.clone();
    if prior.as_deref() == Some(skill_id) {
        return Ok(EffectActuation::noop(
            "assign_skill",
            json!({"plan_id": plan_id, "task_id": task_id, "skill_id": skill_id}),
            Inverse::RestoreSkill {
                plan_id,
                task_id: task_id.to_string(),
                prior,
            },
        ));
    }
    task.skill_id = Some(skill_id.to_string());
    Ok(EffectActuation::applied(
        "assign_skill",
        json!({"plan_id": plan_id, "task_id": task_id, "skill_id": skill_id}),
        Inverse::RestoreSkill {
            plan_id,
            task_id: task_id.to_string(),
            prior,
        },
    ))
}

#[cfg(test)]
mod tests {
    use crate::actuator_common::test_support::record_for;
    use crate::actuator_common::{apply_record, commit_undo, PackState};
    use serde_json::json;

    #[test]
    fn plan_adoption_then_skill_assignment_and_undo() {
        let plan = record_for(
            "agent_plan_apply",
            json!({"goal": "A fox learns to swim", "scenes": ["pond"]}),
        );
        let mut state = PackState::default();
        let out = apply_record(&mut state, &plan, None).unwrap();
        assert_eq!(out.outcomes[0].status, "applied");
        assert_eq!(state.task_plans.len(), 1);
        let task_id = state.task_plans[0].tasks[0].id.clone();
        let skill = crate::agent_routing::builtin_catalog()[0].id.clone();
        let assign = record_for(
            "agent_skill_apply",
            json!({"task_id": task_id, "skill_id": skill}),
        );
        apply_record(&mut state, &assign, None).unwrap();
        assert_eq!(
            state.task_plans[0].tasks[0].skill_id.as_deref(),
            Some(skill.as_str())
        );
        commit_undo(&mut state).unwrap();
        commit_undo(&mut state).unwrap();
        assert!(state.task_plans.is_empty());
    }

    #[test]
    fn assign_without_plan_blocks() {
        let skill = crate::agent_routing::builtin_catalog()[0].id.clone();
        let assign = record_for(
            "agent_skill_apply",
            json!({"task_id": "nope", "skill_id": skill}),
        );
        let mut state = PackState::default();
        let err = apply_record(&mut state, &assign, None).unwrap_err();
        assert_eq!(err.code, "actuation_blocked");
        assert_eq!(state, PackState::default());
    }
}
