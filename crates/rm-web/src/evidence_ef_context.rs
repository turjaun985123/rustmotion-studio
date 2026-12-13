//! Phase E writer 3: panel context sources, Rust mirror of
//! `editor/src/evidenceEfContext.ts`.
//!
//! `panelDispatch.translatePanelAction` needs real state it
//! must never invent: original pipeline job specs (retry)
//! and plugin lifecycle states (enable/disable). The source
//! is rm-session `PackState` JSON — `jobs: PackJobState[]`,
//! `plugins: {id: {lifecycle, grants}}` — attached to
//! pack_command outcomes as `pack_state` after a mutating
//! apply, and to session `state_json` alongside
//! project_name/fps/duration_frames. This module extracts
//! the same context from that shape for web-side dispatch,
//! defensively: malformed entries are rejected with
//! reasons, a null lifecycle (grant-first record) stays
//! unknown, and an `enabled` boolean is never promoted to
//! a lifecycle state.
//!
//! New file only: the integrator declares
//! `pub mod evidence_ef_context;` in lib.rs (Phase E wiring).

use std::collections::BTreeMap;

use serde_json::Value;

pub const JOB_KINDS: &[&str] = &["render", "export", "preview", "finish", "custom"];
pub const JOB_PRIORITIES: &[&str] = &["low", "normal", "high", "urgent"];
pub const PLUGIN_LIFECYCLE_STATES: &[&str] = &[
    "installed",
    "enabled",
    "disabled",
    "quarantined",
    "revoked",
    "uninstalled",
];
/// `PackJobState.status` today; no "failed" until a worker
/// host reports one, which is what makes panel retry real.
pub const PACK_JOB_STATUSES: &[&str] = &["queued", "cancelled"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PipelineJobSpec {
    pub kind: String,
    pub start_frame: u64,
    pub end_frame: Option<u64>,
    pub priority: Option<String>,
    pub tenant: Option<String>,
    pub project: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct JobSpecExtraction {
    pub specs: BTreeMap<String, PipelineJobSpec>,
    pub statuses: BTreeMap<String, String>,
    /// (id, reason) for entries refused, never repaired.
    pub rejected: Vec<(String, String)>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PluginLifecycleExtraction {
    pub lifecycle: BTreeMap<String, String>,
    /// Present with null lifecycle (grant-first); dispatch
    /// must keep blocking for these.
    pub unknown_state: Vec<String>,
    pub rejected: Vec<(String, String)>,
}

/// Locate PackState inside a pack_command outcome, a
/// state_json value, or a bare PackState object.
pub fn pack_state_from(input: &Value) -> Option<&Value> {
    let obj = input.as_object()?;
    if let Some(state) = obj.get("pack_state") {
        if state.is_object() {
            return Some(state);
        }
    }
    if obj.get("jobs").is_some_and(Value::is_array)
        || obj.get("plugins").is_some_and(Value::is_object)
    {
        return Some(input);
    }
    None
}

fn opt_string(obj: &serde_json::Map<String, Value>, key: &str) -> Option<String> {
    obj.get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

/// Extract retry job specs from `PackState.jobs`. Spec
/// fields are exactly the `pipeline_job_apply` argument
/// names; dedupe_key/priority_points/status are session
/// bookkeeping and are not replayed.
pub fn pipeline_job_specs_from_pack_state(input: &Value) -> JobSpecExtraction {
    let mut out = JobSpecExtraction::default();
    let Some(state) = pack_state_from(input) else {
        return out;
    };
    let Some(jobs) = state.get("jobs") else {
        return out;
    };
    let Some(jobs) = jobs.as_array() else {
        out.rejected
            .push(("jobs".into(), "jobs is not an array".into()));
        return out;
    };
    for raw in jobs {
        let Some(obj) = raw.as_object() else {
            out.rejected
                .push(("?".into(), "job entry is not an object".into()));
            continue;
        };
        let Some(job_id) = opt_string(obj, "job_id") else {
            out.rejected
                .push(("?".into(), "job entry has no job_id".into()));
            continue;
        };
        if out.specs.contains_key(&job_id) {
            out.rejected
                .push((job_id, "duplicate job_id in state".into()));
            continue;
        }
        let kind = opt_string(obj, "kind").unwrap_or_default();
        if !JOB_KINDS.contains(&kind.as_str()) {
            out.rejected.push((
                job_id,
                format!("kind '{kind}' is not render|export|preview|finish|custom"),
            ));
            continue;
        }
        let status = opt_string(obj, "status").unwrap_or_default();
        if !PACK_JOB_STATUSES.contains(&status.as_str()) {
            out.rejected.push((
                job_id,
                format!("status '{status}' is not queued|cancelled"),
            ));
            continue;
        }
        let Some(start_frame) = obj.get("start_frame").and_then(Value::as_u64) else {
            out.rejected.push((
                job_id,
                "start_frame is not a non-negative integer".into(),
            ));
            continue;
        };
        let end_frame = match obj.get("end_frame") {
            None | Some(Value::Null) => None,
            Some(value) => match value.as_u64() {
                Some(end) if end > start_frame => Some(end),
                _ => {
                    out.rejected.push((
                        job_id,
                        "end_frame must be a frame greater than start_frame".into(),
                    ));
                    continue;
                }
            },
        };
        let priority = opt_string(obj, "priority");
        if let Some(priority) = &priority {
            if !JOB_PRIORITIES.contains(&priority.as_str()) {
                out.rejected.push((
                    job_id,
                    format!("priority '{priority}' is not low|normal|high|urgent"),
                ));
                continue;
            }
        }
        out.statuses.insert(job_id.clone(), status);
        out.specs.insert(
            job_id,
            PipelineJobSpec {
                kind,
                start_frame,
                end_frame,
                priority,
                tenant: opt_string(obj, "tenant"),
                project: opt_string(obj, "project"),
            },
        );
    }
    out
}

/// Extract plugin lifecycle states from `PackState.plugins`.
pub fn plugin_lifecycle_from_pack_state(input: &Value) -> PluginLifecycleExtraction {
    let mut out = PluginLifecycleExtraction::default();
    let Some(state) = pack_state_from(input) else {
        return out;
    };
    let Some(plugins) = state.get("plugins") else {
        return out;
    };
    let Some(plugins) = plugins.as_object() else {
        out.rejected
            .push(("plugins".into(), "plugins is not an object map".into()));
        return out;
    };
    // BTreeMap iteration via sorted keys for determinism.
    let mut ids: Vec<&String> = plugins.keys().collect();
    ids.sort();
    for id in ids {
        let raw = &plugins[id];
        let Some(obj) = raw.as_object() else {
            out.rejected
                .push((id.clone(), "plugin entry is not an object".into()));
            continue;
        };
        match obj.get("lifecycle") {
            None | Some(Value::Null) => out.unknown_state.push(id.clone()),
            Some(Value::String(state))
                if PLUGIN_LIFECYCLE_STATES.contains(&state.as_str()) =>
            {
                out.lifecycle.insert(id.clone(), state.clone());
            }
            Some(other) => out.rejected.push((
                id.clone(),
                format!("lifecycle '{other}' is not a known state"),
            )),
        }
    }
    out
}

/// Project facts from a state_json value, when present.
/// Returns (name, duration_frames, fps); absent stays None.
pub fn project_from_state_json(
    input: &Value,
) -> (Option<String>, Option<u64>, Option<u64>) {
    let Some(obj) = input.as_object() else {
        return (None, None, None);
    };
    (
        opt_string(obj, "project_name"),
        obj.get("duration_frames").and_then(Value::as_u64),
        obj.get("fps").and_then(Value::as_u64),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn outcome() -> Value {
        json!({
            "pack_state": {
                "jobs": [{
                    "job_id": "pack-job-abc", "dedupe_key": "abc",
                    "kind": "render", "start_frame": 10,
                    "end_frame": 70, "priority": "high",
                    "priority_points": 200, "tenant": "default",
                    "project": "fox", "status": "queued",
                    "revoke_leases": false,
                    "preserve_verified_artifacts": false
                }],
                "plugins": {
                    "acme.lint": {"lifecycle": "enabled", "grants": ["editor"]},
                    "acme.new": {"lifecycle": null, "grants": []}
                }
            }
        })
    }

    #[test]
    fn extracts_specs_and_lifecycle_from_outcome() {
        let jobs = pipeline_job_specs_from_pack_state(&outcome());
        assert!(jobs.rejected.is_empty());
        let spec = &jobs.specs["pack-job-abc"];
        assert_eq!(spec.kind, "render");
        assert_eq!(spec.end_frame, Some(70));
        assert_eq!(jobs.statuses["pack-job-abc"], "queued");
        let plugins = plugin_lifecycle_from_pack_state(&outcome());
        assert_eq!(plugins.lifecycle["acme.lint"], "enabled");
        assert_eq!(plugins.unknown_state, vec!["acme.new".to_string()]);
    }

    #[test]
    fn inspect_outcome_without_pack_state_extracts_nothing() {
        let inspect = json!({"applied": false, "result": {}});
        assert!(pack_state_from(&inspect).is_none());
        assert!(pipeline_job_specs_from_pack_state(&inspect)
            .specs
            .is_empty());
    }

    #[test]
    fn malformed_entries_are_rejected_not_repaired() {
        let bad = json!({"jobs": [
            {"job_id": "j1", "kind": "bogus", "status": "queued",
             "start_frame": 0},
            {"job_id": "j2", "kind": "render", "status": "failed",
             "start_frame": 0},
            {"job_id": "j3", "kind": "render", "status": "queued",
             "start_frame": 5, "end_frame": 5}
        ], "plugins": {"acme.x": {"lifecycle": "sleeping"}}});
        let jobs = pipeline_job_specs_from_pack_state(&bad);
        assert!(jobs.specs.is_empty());
        assert_eq!(jobs.rejected.len(), 3);
        let plugins = plugin_lifecycle_from_pack_state(&bad);
        assert!(plugins.lifecycle.is_empty());
        assert_eq!(plugins.rejected.len(), 1);
    }

    #[test]
    fn project_facts_come_from_state_json() {
        let state = json!({
            "project_name": "fox", "duration_frames": 180,
            "fps": 30, "pack_state": {"jobs": [], "plugins": {}}
        });
        assert_eq!(
            project_from_state_json(&state),
            (Some("fox".into()), Some(180), Some(30))
        );
    }
}
