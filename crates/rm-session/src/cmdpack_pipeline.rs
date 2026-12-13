//! Phase C: session/MCP/CLI surface for the pipeline pack
//! (`rm-distributed::pipeline_*`, domain G). `rm-session` does
//! not depend on `rm-distributed`, so these handlers validate
//! the JSON contract and mirror the model constants
//! (queue aging 2 pts/min capped at 250, visibility timeout
//! 300 s — `pipeline_queue.rs`); the integrator either adds
//! the dependency and swaps in the model calls, or keeps this
//! contract layer. Apply commands return effect plans; no
//! transport, persistence, or worker process is claimed.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{json, Value};

use crate::cmdpack_common::{
    apply_envelope, arg, inspect_envelope, invalid, opt_str, opt_u64, plan_digest, req_str,
    spec_for, str_array, unknown_command, ArgKind, PackSpec,
};
use crate::registry::{ApprovalClass, CapabilityClass, JournalExclusion};
use crate::SessionResult;

const READ: CapabilityClass = CapabilityClass::Read;
const RO: Option<JournalExclusion> = Some(JournalExclusion::ReadOnly);
/// Mirrors `pipeline_queue::AGING_POINTS_PER_MINUTE`.
pub const AGING_POINTS_PER_MINUTE: u64 = 2;
/// Mirrors `pipeline_queue::MAX_AGING_POINTS`.
pub const MAX_AGING_POINTS: u64 = 250;
/// Mirrors `pipeline_queue::DEFAULT_VISIBILITY_TIMEOUT_SECS`.
pub const DEFAULT_VISIBILITY_TIMEOUT_SECS: u64 = 300;

pub const SPECS: &[PackSpec] = &[
    PackSpec {
        name: "pipeline_job_inspect", pack: "pipeline", category: "pipeline",
        mutating: false, journaled: false, capability: READ,
        approval: ApprovalClass::None, confirm_arg: None, journal_exclusion: RO,
        description: "Validate a pipeline job submission (kind, frame range, priority class, tenant) and compute its dedupe key; no submission",
        cli: &["pipeline-job", "inspect"],
        args: &[
            arg("kind", ArgKind::Str, true, "render|export|preview|finish|custom"),
            arg("start_frame", ArgKind::UInt, false, "First frame (default 0)"),
            arg("end_frame", ArgKind::UInt, false, "End frame, exclusive"),
            arg("priority", ArgKind::Str, false, "low|normal|high|urgent (default normal)"),
            arg("tenant", ArgKind::Str, false, "Tenant id for isolation (default default)"),
            arg("project", ArgKind::Str, false, "Project identifier"),
        ],
    },
    PackSpec {
        name: "pipeline_job_apply", pack: "pipeline", category: "pipeline",
        mutating: true, journaled: false, capability: CapabilityClass::Export,
        approval: ApprovalClass::Expensive, confirm_arg: None,
        journal_exclusion: Some(JournalExclusion::JobControl),
        description: "Submit a validated pipeline job (effect plan: enqueue_job); job control is journal-excluded so recovery never restarts work silently",
        cli: &["pipeline-job", "apply"],
        args: &[
            arg("kind", ArgKind::Str, true, "render|export|preview|finish|custom"),
            arg("start_frame", ArgKind::UInt, false, "First frame (default 0)"),
            arg("end_frame", ArgKind::UInt, false, "End frame, exclusive"),
            arg("priority", ArgKind::Str, false, "low|normal|high|urgent (default normal)"),
            arg("tenant", ArgKind::Str, false, "Tenant id (default default)"),
            arg("project", ArgKind::Str, false, "Project identifier"),
        ],
    },
    PackSpec {
        name: "pipeline_queue_inspect", pack: "pipeline", category: "pipeline",
        mutating: false, journaled: false, capability: READ,
        approval: ApprovalClass::None, confirm_arg: None, journal_exclusion: RO,
        description: "Queue aging math for a waiting job: effective priority points after wait_minutes, visibility timeout",
        cli: &["pipeline-queue", "inspect"],
        args: &[
            arg("priority", ArgKind::Str, false, "low|normal|high|urgent (default normal)"),
            arg("wait_minutes", ArgKind::UInt, true, "Minutes spent waiting"),
        ],
    },
    PackSpec {
        name: "pipeline_dag_inspect", pack: "pipeline", category: "pipeline",
        mutating: false, journaled: false, capability: READ,
        approval: ApprovalClass::None, confirm_arg: None, journal_exclusion: RO,
        description: "Topological levels of a job DAG from {id, depends_on} nodes; cycles and unknown dependencies are reported, not scheduled",
        cli: &["pipeline-dag", "inspect"],
        args: &[arg("nodes", ArgKind::Arr, true, "[{id, depends_on: [ids]}]")],
    },
    PackSpec {
        name: "pipeline_job_cancel_apply", pack: "pipeline", category: "pipeline",
        mutating: true, journaled: false, capability: CapabilityClass::Write,
        approval: ApprovalClass::None, confirm_arg: None,
        journal_exclusion: Some(JournalExclusion::JobControl),
        description: "Cancel a pipeline job (effect plan: cancel_job, leases revoked, verified artifacts preserved)",
        cli: &["pipeline-job-cancel", "apply"],
        args: &[arg("job_id", ArgKind::Str, true, "Job id to cancel")],
    },
];

fn priority_points(priority: &str) -> SessionResult<u64> {
    match priority {
        "low" => Ok(0),
        "normal" => Ok(100),
        "high" => Ok(200),
        "urgent" => Ok(400),
        other => Err(invalid(format!("unknown priority '{other}'")).hint("low|normal|high|urgent")),
    }
}

fn validated_job(args: &Value) -> SessionResult<Value> {
    let kind = req_str(args, "kind")?;
    if !matches!(kind, "render" | "export" | "preview" | "finish" | "custom") {
        return Err(invalid(format!("unknown job kind '{kind}'"))
            .hint("render|export|preview|finish|custom"));
    }
    let start = opt_u64(args, "start_frame").unwrap_or(0);
    let end = opt_u64(args, "end_frame");
    if let Some(end) = end {
        if end <= start {
            return Err(invalid("end_frame must be greater than start_frame"));
        }
    }
    let priority = opt_str(args, "priority").unwrap_or("normal");
    let points = priority_points(priority)?;
    let tenant = opt_str(args, "tenant").unwrap_or("default");
    if tenant.trim().is_empty() || tenant.contains('/') || tenant.contains('\\') {
        return Err(invalid(
            "tenant must be a non-empty id without path separators",
        ));
    }
    let job = json!({
        "kind": kind,
        "start_frame": start,
        "end_frame": end,
        "frame_count": end.map(|e| e - start),
        "priority": priority,
        "priority_points": points,
        "tenant": tenant,
        "project": opt_str(args, "project"),
    });
    Ok(job)
}

pub fn handle(name: &str, args: &Value) -> SessionResult<Value> {
    let spec = spec_for(SPECS, name).ok_or_else(|| unknown_command("pipeline", SPECS, name))?;
    match name {
        "pipeline_job_inspect" => {
            spec.check_args(args)?;
            let job = validated_job(args)?;
            Ok(inspect_envelope(
                spec,
                json!({
                    "job": job,
                    "dedupe_key": plan_digest(std::slice::from_ref(&job)),
                    "visibility_timeout_secs": DEFAULT_VISIBILITY_TIMEOUT_SECS,
                }),
            ))
        }
        "pipeline_job_apply" => {
            let dry_run = spec.check_apply(args)?;
            let job = validated_job(args)?;
            let dedupe_key = plan_digest(std::slice::from_ref(&job));
            Ok(apply_envelope(
                spec,
                dry_run,
                vec![json!({"op": "enqueue_job", "job": job, "dedupe_key": dedupe_key})],
                json!({"dedupe_key": dedupe_key}),
            ))
        }
        "pipeline_queue_inspect" => {
            spec.check_args(args)?;
            let priority = opt_str(args, "priority").unwrap_or("normal");
            let base = priority_points(priority)?;
            let wait = opt_u64(args, "wait_minutes")
                .ok_or_else(|| invalid("missing argument 'wait_minutes'"))?;
            let aging = (wait * AGING_POINTS_PER_MINUTE).min(MAX_AGING_POINTS);
            Ok(inspect_envelope(
                spec,
                json!({
                    "priority": priority,
                    "base_points": base,
                    "aging_points": aging,
                    "effective_points": base + aging,
                    "visibility_timeout_secs": DEFAULT_VISIBILITY_TIMEOUT_SECS,
                }),
            ))
        }
        "pipeline_dag_inspect" => {
            spec.check_args(args)?;
            let raw = args
                .get("nodes")
                .and_then(Value::as_array)
                .ok_or_else(|| invalid("nodes must be an array"))?;
            let mut deps: BTreeMap<String, Vec<String>> = BTreeMap::new();
            for node in raw {
                let id = node
                    .get("id")
                    .and_then(Value::as_str)
                    .filter(|s| !s.is_empty())
                    .ok_or_else(|| invalid("each node needs a non-empty id"))?;
                if deps.contains_key(id) {
                    return Err(invalid(format!("duplicate node id '{id}'")));
                }
                let depends = match node.get("depends_on") {
                    None => Vec::new(),
                    Some(_) => str_array(node, "depends_on")?,
                };
                deps.insert(id.to_string(), depends);
            }
            for (id, depends) in &deps {
                for dep in depends {
                    if dep == id {
                        return Err(invalid(format!("node '{id}' depends on itself")));
                    }
                    if !deps.contains_key(dep) {
                        return Err(invalid(format!(
                            "node '{id}' depends on unknown node '{dep}'"
                        )));
                    }
                }
            }
            // Kahn levels, deterministic (BTreeMap order).
            let mut done: BTreeSet<String> = BTreeSet::new();
            let mut levels: Vec<Vec<String>> = Vec::new();
            while done.len() < deps.len() {
                let level: Vec<String> = deps
                    .iter()
                    .filter(|(id, depends)| {
                        !done.contains(*id) && depends.iter().all(|d| done.contains(d))
                    })
                    .map(|(id, _)| id.clone())
                    .collect();
                if level.is_empty() {
                    let stuck: Vec<&String> =
                        deps.keys().filter(|id| !done.contains(*id)).collect();
                    return Ok(inspect_envelope(
                        spec,
                        json!({"ok": false, "cycle_nodes": stuck, "levels": levels}),
                    ));
                }
                for id in &level {
                    done.insert(id.clone());
                }
                levels.push(level);
            }
            Ok(inspect_envelope(
                spec,
                json!({"ok": true, "levels": levels, "node_count": deps.len()}),
            ))
        }
        "pipeline_job_cancel_apply" => {
            let dry_run = spec.check_apply(args)?;
            let job_id = req_str(args, "job_id")?;
            Ok(apply_envelope(
                spec,
                dry_run,
                vec![json!({
                    "op": "cancel_job", "job_id": job_id,
                    "revoke_leases": true, "preserve_verified_artifacts": true,
                })],
                json!({}),
            ))
        }
        _ => Err(unknown_command("pipeline", SPECS, name)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn specs_are_wireable() {
        for spec in SPECS {
            assert!(
                spec.validate().is_empty(),
                "{}: {:?}",
                spec.name,
                spec.validate()
            );
        }
    }

    #[test]
    fn job_validate_inspect_apply_same_dedupe() {
        let args = json!({"kind": "render", "start_frame": 0, "end_frame": 90});
        let insp = handle("pipeline_job_inspect", &args).unwrap();
        assert_eq!(insp["report"]["job"]["frame_count"], 90);
        let mut apply = args.clone();
        apply["dry_run"] = json!(true);
        let out = handle("pipeline_job_apply", &apply).unwrap();
        assert_eq!(out["result"]["dedupe_key"], insp["report"]["dedupe_key"]);
        assert!(handle(
            "pipeline_job_inspect",
            &json!({"kind": "render", "start_frame": 90, "end_frame": 90})
        )
        .is_err());
    }

    #[test]
    fn queue_aging_caps_and_dag_levels() {
        let q = handle(
            "pipeline_queue_inspect",
            &json!({"priority": "low", "wait_minutes": 1000}),
        )
        .unwrap();
        assert_eq!(q["report"]["aging_points"], MAX_AGING_POINTS);
        let dag = handle(
            "pipeline_dag_inspect",
            &json!({"nodes": [
                {"id": "a"}, {"id": "b", "depends_on": ["a"]},
                {"id": "c", "depends_on": ["a", "b"]}
            ]}),
        )
        .unwrap();
        assert_eq!(dag["report"]["levels"].as_array().unwrap().len(), 3);
        let cycle = handle(
            "pipeline_dag_inspect",
            &json!({"nodes": [
                {"id": "a", "depends_on": ["b"]}, {"id": "b", "depends_on": ["a"]}
            ]}),
        )
        .unwrap();
        assert_eq!(cycle["report"]["ok"], false);
    }
}
