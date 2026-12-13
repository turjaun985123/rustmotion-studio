//! Phase C: session/MCP/CLI surface for the agent pack
//! (domain A, `agent_*` models in this crate). Inspect/apply
//! pairs over intent parsing, film planning, and untrusted-text
//! safety. Apply returns an effect plan (see `cmdpack_common`);
//! nothing here executes agent actions or code.

use serde_json::{json, Value};

use crate::agent_commands::lint_rmscript;
use crate::agent_coordination::estimate_tokens;
use crate::agent_intent::parse_intent;
use crate::agent_planning::{budget_report, decompose_film};
use crate::agent_routing::{builtin_catalog, validate_skill_id};
use crate::agent_safety::{redact_secrets, scan_untrusted};
use crate::cmdpack_common::{
    apply_envelope, arg, inspect_envelope, invalid, opt_bool, opt_u64, req_str, spec_for,
    str_array, unknown_command, ArgKind, PackSpec,
};
use crate::registry::{ApprovalClass, CapabilityClass, JournalExclusion};
use crate::SessionResult;

pub const SPECS: &[PackSpec] = &[
    PackSpec {
        name: "agent_intent_inspect", pack: "agent", category: "agent",
        mutating: false, journaled: false, capability: CapabilityClass::Read,
        approval: ApprovalClass::None, confirm_arg: None,
        journal_exclusion: Some(JournalExclusion::ReadOnly),
        description: "Parse a natural-language production request into a typed intent (deliverable, duration, aspect, language, constraints, open questions); no state change",
        cli: &["agent-intent", "inspect"],
        args: &[arg("text", ArgKind::Str, true, "Production request text")],
    },
    PackSpec {
        name: "agent_plan_inspect", pack: "agent", category: "agent",
        mutating: false, journaled: false, capability: CapabilityClass::Read,
        approval: ApprovalClass::None, confirm_arg: None,
        journal_exclusion: Some(JournalExclusion::ReadOnly),
        description: "Decompose a film goal into a task plan and report budget fit; no state change",
        cli: &["agent-plan", "inspect"],
        args: &[
            arg("goal", ArgKind::Str, true, "Film goal"),
            arg("scenes", ArgKind::Arr, false, "Scene names"),
            arg("with_audio", ArgKind::Bool, false, "Include audio tasks"),
            arg("budget_cost_units", ArgKind::UInt, false, "Cost budget to check against"),
        ],
    },
    PackSpec {
        name: "agent_plan_apply", pack: "agent", category: "agent",
        mutating: true, journaled: true, capability: CapabilityClass::Write,
        approval: ApprovalClass::None, confirm_arg: None, journal_exclusion: None,
        description: "Adopt a decomposed film task plan into the session (effect plan: create_task_plan); refuses an over-budget plan unless allow_over_budget",
        cli: &["agent-plan", "apply"],
        args: &[
            arg("goal", ArgKind::Str, true, "Film goal"),
            arg("scenes", ArgKind::Arr, false, "Scene names"),
            arg("with_audio", ArgKind::Bool, false, "Include audio tasks"),
            arg("budget_cost_units", ArgKind::UInt, false, "Cost budget to enforce"),
            arg("allow_over_budget", ArgKind::Bool, false, "Adopt even when over budget"),
        ],
    },
    PackSpec {
        name: "agent_safety_inspect", pack: "agent", category: "agent",
        mutating: false, journaled: false, capability: CapabilityClass::Read,
        approval: ApprovalClass::None, confirm_arg: None,
        journal_exclusion: Some(JournalExclusion::ReadOnly),
        description: "Scan untrusted text for injection/hostile findings and secret shapes before it enters agent context; returns findings, safe_as_data verdict and token estimate",
        cli: &["agent-safety", "inspect"],
        args: &[arg("text", ArgKind::Str, true, "Untrusted text to scan")],
    },
    PackSpec {
        name: "agent_script_lint_inspect", pack: "agent", category: "agent",
        mutating: false, journaled: false, capability: CapabilityClass::Read,
        approval: ApprovalClass::None, confirm_arg: None,
        journal_exclusion: Some(JournalExclusion::ReadOnly),
        description: "Lint agent-authored RMScript against the known-builtin surface (repair-loop diagnostics); never executes code",
        cli: &["agent-script-lint", "inspect"],
        args: &[arg("source", ArgKind::Str, true, "RMScript source")],
    },
    PackSpec {
        name: "agent_skill_apply", pack: "agent", category: "agent",
        mutating: true, journaled: true, capability: CapabilityClass::Write,
        approval: ApprovalClass::None, confirm_arg: None, journal_exclusion: None,
        description: "Assign a builtin-catalog skill to a plan task (effect plan: assign_skill); unknown skill ids are refused",
        cli: &["agent-skill", "apply"],
        args: &[
            arg("task_id", ArgKind::Str, true, "Plan task id"),
            arg("skill_id", ArgKind::Str, true, "Skill id from the builtin catalog"),
        ],
    },
];

pub fn handle(name: &str, args: &Value) -> SessionResult<Value> {
    let spec = spec_for(SPECS, name).ok_or_else(|| unknown_command("agent", SPECS, name))?;
    match name {
        "agent_intent_inspect" => {
            spec.check_args(args)?;
            let text = req_str(args, "text")?;
            let intent =
                parse_intent(text).map_err(|e| invalid(format!("intent parse failed: {e:?}")))?;
            Ok(inspect_envelope(
                spec,
                json!({
                    "intent": serde_json::to_value(&intent).unwrap_or(Value::Null),
                    "estimated_tokens": estimate_tokens(text),
                }),
            ))
        }
        "agent_plan_inspect" | "agent_plan_apply" => {
            let dry_run = if spec.mutating {
                spec.check_apply(args)?
            } else {
                spec.check_args(args)?;
                false
            };
            let goal = req_str(args, "goal")?;
            let scenes = str_array(args, "scenes")?;
            let scene_refs: Vec<&str> = scenes.iter().map(String::as_str).collect();
            let plan = decompose_film(goal, &scene_refs, opt_bool(args, "with_audio", false));
            let budget = opt_u64(args, "budget_cost_units").map(|b| budget_report(&plan, b));
            let report = json!({
                "plan": serde_json::to_value(&plan).unwrap_or(Value::Null),
                "task_count": plan.tasks.len(),
                "budget": budget.as_ref().map(|b| serde_json::to_value(b).unwrap_or(Value::Null)),
            });
            if !spec.mutating {
                return Ok(inspect_envelope(spec, report));
            }
            if let Some(b) = &budget {
                if !b.within_budget && !opt_bool(args, "allow_over_budget", false) {
                    return Err(invalid(format!(
                        "plan costs {} units, over budget {} by {}",
                        b.total_cost_units, b.budget_cost_units, b.over_by
                    ))
                    .hint("raise budget_cost_units or set allow_over_budget=true"));
                }
            }
            let effects = vec![json!({
                "op": "create_task_plan",
                "goal": plan.goal,
                "tasks": plan.tasks.iter().map(|t| json!({
                    "id": t.id, "title": t.title,
                    "depends_on": t.depends_on,
                    "estimated_cost_units": t.estimated_cost_units,
                    "skill_id": t.skill_id,
                })).collect::<Vec<_>>(),
            })];
            Ok(apply_envelope(spec, dry_run, effects, report))
        }
        "agent_safety_inspect" => {
            spec.check_args(args)?;
            let text = req_str(args, "text")?;
            let scan = scan_untrusted(text);
            let (_, secret_count) = redact_secrets(text);
            Ok(inspect_envelope(
                spec,
                json!({
                    "scan": serde_json::to_value(&scan).unwrap_or(Value::Null),
                    "safe_as_data": scan.safe_as_data(),
                    "secret_shapes": secret_count,
                    "estimated_tokens": estimate_tokens(text),
                }),
            ))
        }
        "agent_script_lint_inspect" => {
            spec.check_args(args)?;
            let source = req_str(args, "source")?;
            let diagnostics = lint_rmscript(source);
            Ok(inspect_envelope(
                spec,
                json!({
                    "clean": diagnostics.is_empty(),
                    "diagnostics": diagnostics.iter().map(|d| json!({
                        "code": d.code, "line": d.line, "column": d.column,
                        "message": d.message, "hint": d.hint,
                    })).collect::<Vec<_>>(),
                }),
            ))
        }
        "agent_skill_apply" => {
            let dry_run = spec.check_apply(args)?;
            let task_id = req_str(args, "task_id")?;
            let skill_id = req_str(args, "skill_id")?;
            validate_skill_id(skill_id).map_err(|e| invalid(format!("invalid skill id: {e:?}")))?;
            let catalog = builtin_catalog();
            if !catalog.iter().any(|s| s.id == skill_id) {
                return Err(
                    invalid(format!("skill '{skill_id}' is not in the builtin catalog"))
                        .hint("inspect the catalog via agent routing before assigning"),
                );
            }
            Ok(apply_envelope(
                spec,
                dry_run,
                vec![json!({"op": "assign_skill", "task_id": task_id, "skill_id": skill_id})],
                json!({"catalog_size": catalog.len()}),
            ))
        }
        _ => Err(unknown_command("agent", SPECS, name)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn specs_are_wireable_and_names_unique() {
        for spec in SPECS {
            assert!(
                spec.validate().is_empty(),
                "{}: {:?}",
                spec.name,
                spec.validate()
            );
        }
        let mut names: Vec<&str> = SPECS.iter().map(|s| s.name).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), SPECS.len());
    }

    #[test]
    fn intent_and_safety_inspect() {
        let out = handle(
            "agent_intent_inspect",
            &json!({"text": "make a 30 second short"}),
        )
        .unwrap();
        assert_eq!(out["mutating"], false);
        let out = handle("agent_safety_inspect", &json!({"text": "hello world"})).unwrap();
        assert_eq!(out["report"]["safe_as_data"], true);
    }

    #[test]
    fn plan_inspect_then_apply_dry_run() {
        let args = json!({"goal": "a short film", "scenes": ["intro", "climax"]});
        let insp = handle("agent_plan_inspect", &args).unwrap();
        assert!(insp["report"]["task_count"].as_u64().unwrap() > 0);
        let mut apply_args = args.clone();
        apply_args["dry_run"] = json!(true);
        let applied = handle("agent_plan_apply", &apply_args).unwrap();
        assert_eq!(applied["applied"], false);
        assert_eq!(applied["effects"][0]["op"], "create_task_plan");
        // A zero budget refuses adoption without the override.
        let over = handle(
            "agent_plan_apply",
            &json!({"goal": "x", "budget_cost_units": 0}),
        );
        assert!(over.is_err());
    }

    #[test]
    fn unknown_command_and_skill_refused() {
        assert!(handle("agent_nope", &json!({})).is_err());
        assert!(handle(
            "agent_skill_apply",
            &json!({"task_id": "t1", "skill_id": "not-a-real-skill-xyz"})
        )
        .is_err());
    }
}
