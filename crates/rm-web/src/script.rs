//! RMScript in the web runtime (RM-1134).
//!
//! `rm-script` is a workspace crate whose dependency tree
//! (rm-core, rm-animation, serde, serde_json, sha2) compiles
//! for `wasm32-unknown-unknown`, so the real RMScript engine
//! is linked into `rm_web.wasm` and exposed through the JSON
//! command bridge as `run_script` / `check_script` — no
//! subset re-implementation.
//!
//! Honest limit: both rm-script engines stamp
//! `std::time::Instant::now()` at construction, and std's
//! clock is unimplemented on `wasm32-unknown-unknown` (it
//! panics, which would trap and kill the whole runtime
//! instance). Until rm-script gains a cfg-gated clock,
//! `run_script` on wasm32 returns the typed error
//! `script_engine_unavailable_on_wasm` instead of trapping,
//! while `check_script` (parse + lint, no clock) executes in
//! the browser today. Native builds run scripts for real,
//! which is what the tests below prove. Removing the cfg
//! gate after the rm-script clock fix is the only step left
//! for in-browser evaluation.

use rm_core::Project;
use serde_json::{json, Value};

fn err(code: &str, message: impl Into<String>) -> Value {
    json!({"ok": false, "error": {"code": code, "message": message.into()}})
}

/// Ceilings a web caller may not exceed, whatever it asks for.
pub const MAX_SCRIPT_STEPS: u64 = 10_000_000;
pub const MAX_SCRIPT_DEADLINE_MS: u64 = 30_000;
pub const MAX_SCRIPT_EDITS: usize = 10_000;
pub const MAX_SCRIPT_SOURCE_BYTES: usize = 1_048_576;

/// Host answering RMScript read queries from the loaded
/// project. Edits are collected by the engine and returned
/// to the caller; they are never applied implicitly.
#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
pub struct WebScriptHost {
    project: Option<Project>,
}

#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
impl WebScriptHost {
    pub fn new(project: Option<Project>) -> WebScriptHost {
        WebScriptHost { project }
    }

    fn project_json(&self) -> Result<Value, String> {
        let project = self
            .project
            .as_ref()
            .ok_or_else(|| "no project loaded; call load_project first".to_string())?;
        serde_json::to_value(project).map_err(|e| e.to_string())
    }

    fn summary(&self) -> Result<Value, String> {
        let project = self
            .project
            .as_ref()
            .ok_or_else(|| "no project loaded; call load_project first".to_string())?;
        Ok(json!({
            "name": project.name,
            "width": project.width,
            "height": project.height,
            "fps": project.fps,
            "duration_frames": project.computed_duration_frames(),
            "format_version": project.format_version,
            "objects": project.objects.len(),
            "characters": project.characters.len(),
            "layers": project.layers.len(),
            "scenes": project.scenes.len(),
            "tracks": project.tracks.len(),
        }))
    }

    fn nodes(&self) -> Result<Value, String> {
        let value = self.project_json()?;
        let mut nodes = Vec::new();
        let mut collect = |items: Option<&Vec<Value>>, kind: &str, scene: Option<&str>| {
            if let Some(items) = items {
                for item in items {
                    nodes.push(json!({
                        "id": item.get("id").cloned().unwrap_or(Value::Null),
                        "kind": kind,
                        "scene": scene,
                        "visible": item.get("visible").cloned().unwrap_or(json!(true)),
                    }));
                }
            }
        };
        collect(
            value.get("objects").and_then(Value::as_array),
            "object",
            None,
        );
        collect(
            value.get("characters").and_then(Value::as_array),
            "character",
            None,
        );
        if let Some(scenes) = value.get("scenes").and_then(Value::as_array) {
            for scene in scenes {
                let scene_id = scene.get("id").and_then(Value::as_str);
                collect(
                    scene.get("objects").and_then(Value::as_array),
                    "object",
                    scene_id,
                );
                collect(
                    scene.get("characters").and_then(Value::as_array),
                    "character",
                    scene_id,
                );
            }
        }
        Ok(json!({"nodes": nodes, "count": nodes.len()}))
    }
}

impl rm_script::ScriptHost for WebScriptHost {
    fn query(&mut self, name: &str) -> Result<Value, String> {
        match name {
            "project_state" | "scene_summary" => self.summary(),
            "timeline_summary" => {
                let project = self
                    .project
                    .as_ref()
                    .ok_or_else(|| "no project loaded; call load_project first".to_string())?;
                Ok(json!({
                    "fps": project.fps,
                    "duration_frames": project.computed_duration_frames(),
                    "tracks": project.tracks.len(),
                    "subtitle_cues": project.subtitle_cues.len(),
                    "scenes": project.scenes.iter().map(|scene| json!({
                        "id": scene.id,
                        "name": scene.name,
                        "duration_frames": scene.duration_frames,
                    })).collect::<Vec<_>>(),
                }))
            }
            "project_validate" => {
                let project = self
                    .project
                    .as_ref()
                    .ok_or_else(|| "no project loaded; call load_project first".to_string())?;
                match project.validate() {
                    Ok(()) => Ok(json!({"valid": true, "errors": []})),
                    Err(e) => Ok(json!({"valid": false, "errors": [e.to_string()]})),
                }
            }
            other => Err(format!("web script host does not answer query '{other}'")),
        }
    }

    fn query_with_args(&mut self, name: &str, args: &Value) -> Result<Value, String> {
        match name {
            "scene_nodes" => self.nodes(),
            "scene_stats" => {
                let summary = self.summary()?;
                let nodes = self.nodes()?;
                Ok(json!({"summary": summary, "node_count": nodes["count"]}))
            }
            "node_query" => {
                let wanted = args
                    .get("id")
                    .and_then(Value::as_str)
                    .ok_or_else(|| "node_query needs an 'id' argument".to_string())?;
                let nodes = self.nodes()?;
                let found = nodes["nodes"]
                    .as_array()
                    .and_then(|items| {
                        items
                            .iter()
                            .find(|node| node.get("id").and_then(Value::as_str) == Some(wanted))
                    })
                    .cloned();
                match found {
                    Some(node) => Ok(json!({"found": true, "node": node})),
                    None => Ok(json!({"found": false, "node": Value::Null})),
                }
            }
            other => self.query(other),
        }
    }
}

fn source_of(request: &Value) -> Result<String, Value> {
    let source = request
        .get("source")
        .and_then(Value::as_str)
        .ok_or_else(|| err("invalid_argument", "script commands need a 'source' string"))?;
    if source.len() > MAX_SCRIPT_SOURCE_BYTES {
        return Err(err(
            "script_source_too_large",
            format!(
                "source is {} bytes; limit is {MAX_SCRIPT_SOURCE_BYTES}",
                source.len()
            ),
        ));
    }
    Ok(source.to_string())
}

/// `check_script`: parse + lint. Runs identically native and
/// in the browser wasm build (no clock involved).
pub fn check_script(request: &Value) -> Value {
    let source = match source_of(request) {
        Ok(source) => source,
        Err(value) => return value,
    };
    match rm_script::check(&source) {
        Ok(nodes) => json!({
            "ok": true,
            "valid": true,
            "ast_nodes": nodes,
            "warnings": rm_script::lint(&source),
        }),
        Err(error) => json!({
            "ok": true,
            "valid": false,
            "error": serde_json::to_value(&error).unwrap_or(Value::Null),
            "message": error.to_string(),
        }),
    }
}

/// `run_script`: evaluate RMScript against the loaded
/// project. Request: `{source, capabilities?: [..],
/// engine?: "vm"|"interpreter", limits?: {max_steps,
/// deadline_ms, max_edits}}`. Capabilities default to
/// read/query/write (export off, as in rm-script); a caller
/// list replaces the default and unknown names are refused.
/// Limits are clamped to the ceilings above, never widened.
pub fn run_script(request: &Value, project: Option<Project>) -> Value {
    let source = match source_of(request) {
        Ok(source) => source,
        Err(value) => return value,
    };

    #[cfg(target_arch = "wasm32")]
    let result = {
        let _ = project;
        // Parse first so syntax errors still surface in the
        // browser; only evaluation is gated (see module docs).
        match rm_script::check(&source) {
            Err(error) => json!({
                "ok": false,
                "error": {
                    "code": "script_parse_error",
                    "message": error.to_string(),
                    "detail": serde_json::to_value(&error).unwrap_or(Value::Null),
                }
            }),
            Ok(_) => err(
                "script_engine_unavailable_on_wasm",
                "RMScript is compiled into this wasm module and check_script runs, \
                 but evaluation is gated until rm-script's std::time::Instant \
                 clock is cfg-gated for wasm32-unknown-unknown (it would trap)",
            ),
        }
    };

    #[cfg(not(target_arch = "wasm32"))]
    let result = {
        let capabilities = match request.get("capabilities") {
            None => rm_script::Capabilities::default(),
            Some(Value::Array(items)) => {
                let names: Vec<String> = items
                    .iter()
                    .filter_map(|item| item.as_str().map(str::to_string))
                    .collect();
                if names.len() != items.len() {
                    return err("invalid_argument", "capabilities must be strings");
                }
                match rm_script::Capabilities::from_names(&names) {
                    Ok(caps) => caps,
                    Err(message) => return err("invalid_argument", message),
                }
            }
            Some(_) => return err("invalid_argument", "capabilities must be an array"),
        };
        let engine = match request.get("engine").and_then(Value::as_str) {
            None => rm_script::Engine::Vm,
            Some(name) => match rm_script::Engine::parse(name) {
                Some(engine) => engine,
                None => {
                    return err(
                        "invalid_argument",
                        format!("unknown engine '{name}' (vm|interpreter)"),
                    )
                }
            },
        };
        let mut limits = rm_script::Limits::default();
        if let Some(given) = request.get("limits") {
            if let Some(steps) = given.get("max_steps").and_then(Value::as_u64) {
                limits.max_steps = steps.min(MAX_SCRIPT_STEPS);
            }
            if let Some(deadline) = given.get("deadline_ms").and_then(Value::as_u64) {
                limits.deadline_ms = if deadline == 0 {
                    MAX_SCRIPT_DEADLINE_MS
                } else {
                    deadline.min(MAX_SCRIPT_DEADLINE_MS)
                };
            }
            if let Some(edits) = given.get("max_edits").and_then(Value::as_u64) {
                limits.max_edits = (edits as usize).min(MAX_SCRIPT_EDITS);
            }
        }
        let options = rm_script::Options {
            limits,
            capabilities,
            engine,
            ..rm_script::Options::default()
        };
        let mut host = WebScriptHost::new(project);
        match rm_script::run_with_options(&source, &mut host, &options) {
            Ok(run) => json!({
                "ok": true,
                "output": run.output,
                "logs": run.logs,
                "edits": run.edits,
                "steps": run.steps,
                "engine": run.engine,
                "instructions": run.instructions,
                "capabilities": capabilities.granted(),
            }),
            Err(error) => json!({
                "ok": false,
                "error": {
                    "code": "script_error",
                    "message": error.to_string(),
                    "detail": serde_json::to_value(&error).unwrap_or(Value::Null),
                }
            }),
        }
    };
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    fn project() -> Project {
        Project::from_ron(
            "(format_version: 4, name: \"web-script\", width: 640, height: 360, \
             fps: 30, duration_frames: 60, objects: [\
             (id: \"hero\", kind: Cube, transform: (position: (x: 0.0, y: 0.5, z: 0.0)))])",
        )
        .expect("project")
    }

    #[test]
    fn run_script_evaluates_pure_rmscript() {
        let out = run_script(
            &json!({"source": "let total = 0; for i in range(10) { total += i; } total"}),
            None,
        );
        assert_eq!(out["ok"], true, "{out}");
        assert_eq!(out["output"].as_f64(), Some(45.0));
        assert_eq!(out["engine"], "vm");
    }

    #[test]
    fn run_script_queries_loaded_project() {
        let out = run_script(
            &json!({"source": "let s = scene_summary(); s.name"}),
            Some(project()),
        );
        assert_eq!(out["ok"], true, "{out}");
        assert_eq!(out["output"], "web-script");
        let nodes = run_script(&json!({"source": "scene_nodes().count"}), Some(project()));
        assert_eq!(nodes["ok"], true, "{nodes}");
        assert_eq!(nodes["output"].as_f64(), Some(1.0));
    }

    #[test]
    fn run_script_capability_gate_is_enforced() {
        // Query builtins need the query grant; narrowing the
        // caller list to nothing must refuse, not silently run.
        let out = run_script(
            &json!({"source": "scene_summary()", "capabilities": []}),
            Some(project()),
        );
        assert_eq!(out["ok"], false, "{out}");
        assert_eq!(out["error"]["code"], "script_error");
        let bad = run_script(&json!({"source": "1", "capabilities": ["teleport"]}), None);
        assert_eq!(bad["error"]["code"], "invalid_argument");
    }

    #[test]
    fn run_script_step_limit_stops_runaway() {
        let out = run_script(
            &json!({
                "source": "let x = 0; while true { x += 1; } x",
                "limits": {"max_steps": 1000, "deadline_ms": 5000}
            }),
            None,
        );
        assert_eq!(out["ok"], false, "{out}");
        assert_eq!(out["error"]["code"], "script_error");
    }

    #[test]
    fn check_script_reports_syntax_without_running() {
        let good = check_script(&json!({"source": "let x = 1; x + 2"}));
        assert_eq!(good["valid"], true, "{good}");
        assert!(good["ast_nodes"].as_u64().unwrap_or(0) > 0);
        let bad = check_script(&json!({"source": "let x = ;"}));
        assert_eq!(bad["valid"], false, "{bad}");
        let missing = check_script(&json!({}));
        assert_eq!(missing["error"]["code"], "invalid_argument");
    }
}
