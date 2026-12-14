//! Adoption Wave 2, Domain G (Production/Cloud
//! RM-8001..9000), D07 agent/MCP tool: the 19 cells zeroed
//! in `docs/mega/fix-g-audit.md` for invented tools (G19 was
//! prior-counted). Each cell executes a REAL registered MCP
//! tool through JSON-RPC `tools/call` on [`crate::McpServer`]
//! (the tool must appear in `tools/list`), reusing the
//! per-workstream subject and typed check shared from
//! `rm_session::adopt_g_surfaces::SURFACE_CASES`, and asserts
//! the MCP result shape (`isError`, `content`,
//! `structuredContent`). Distinct tool per workstream.
//! Counting: `docs/mega/adopt-g-wave2.md`. Nothing counts
//! until the coordinator wires the module and CI is green.
//!
//! Also adopted: Plan 2 WS16 RM-1780 ("MCP tools for
//! submitting and monitoring production jobs") —
//! `preview_start` submits a real job on the session worker
//! thread, `job_status`/`job_events` monitor it, and the
//! pipeline queue/job inspect tools are registered and
//! execute. Honest limit: submission is a session job, not
//! enqueue into a hosted distributed queue
//! (`pipeline_job_apply` is an effect plan with no
//! transport); the coordinator may downgrade RM-1780 to
//! partial on that basis. No WS17 item is claimed: budgets
//! and judges there remain unmeasured.

/// D07 cells adopted here (19; G19 prior-counted).
pub const D07_COUNTED: &[&str] = &[
    "RM-8007", "RM-8057", "RM-8107", "RM-8157", "RM-8207", "RM-8257", "RM-8307", "RM-8357",
    "RM-8407", "RM-8457", "RM-8507", "RM-8557", "RM-8607", "RM-8657", "RM-8707", "RM-8757",
    "RM-8807", "RM-8857", "RM-8957",
];

/// Plan 2 WS16 item adopted here (see module docs for the
/// session-job limit).
pub const WS16_COUNTED: &[&str] = &["RM-1780"];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{tool_definitions, McpServer};
    use rm_session::adopt_g_surfaces::SURFACE_CASES;
    use rm_session::{SessionConfig, SessionManager};
    use serde_json::{json, Value};
    use std::collections::BTreeSet;

    fn repo_root() -> std::path::PathBuf {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    fn server() -> McpServer {
        let mut config = SessionConfig::new(repo_root());
        config.force_fallback_adapter = true;
        McpServer::new(SessionManager::new(config).expect("manager"))
    }

    /// Execute one registered tool via JSON-RPC tools/call and
    /// return its structuredContent, asserting the MCP shape.
    fn call(server: &mut McpServer, tool: &str, arguments: Value) -> Value {
        assert!(
            tool_definitions()
                .iter()
                .any(|t| t["name"].as_str() == Some(tool)),
            "{tool} must be a registered MCP tool"
        );
        let line = json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "tools/call",
            "params": {"name": tool, "arguments": arguments}
        })
        .to_string();
        let out = server.handle_line(&line);
        let result = &out.last().expect("response")["result"];
        assert_eq!(result["isError"], false, "{tool}: {result}");
        assert_eq!(result["content"][0]["type"], "text", "{tool} content");
        result["structuredContent"].clone()
    }

    #[test]
    fn d07_adopted_cells_execute_registered_mcp_tools() {
        assert_eq!(D07_COUNTED.len(), SURFACE_CASES.len(), "19 D07 cells");
        let mut tools = BTreeSet::new();
        for case in SURFACE_CASES {
            assert!(
                tools.insert(case.command),
                "D07 tool {} reused across workstreams",
                case.command
            );
        }
        let scratch = repo_root().join("target/adopt-g-wave2-mcp");
        let _ = std::fs::remove_dir_all(&scratch);
        std::fs::create_dir_all(&scratch).expect("scratch dir");
        for case in SURFACE_CASES {
            let mut srv = server();
            if let Some(project) = case.project {
                call(&mut srv, "project_open", json!({"path": project}));
            }
            let mut args = (case.args)();
            match case.command {
                "asset_pack" => {
                    args["output"] = json!(scratch.join("package.tar").display().to_string());
                }
                "asset_unpack" => {
                    args["path"] = json!(scratch.join("package.tar").display().to_string());
                    args["output"] = json!(scratch.join("unpacked").display().to_string());
                }
                _ => {}
            }
            if case.job_flow {
                let started = call(
                    &mut srv,
                    "preview_start",
                    json!({"frame": 0, "force_fallback_adapter": true}),
                );
                let job_id = started["job_id"].as_str().expect("job id").to_string();
                if case.command == "job_status" {
                    args["job_id"] = json!(job_id.clone());
                }
                let out = call(&mut srv, case.command, args);
                (case.check)(&out);
                let _ = call(&mut srv, "job_cancel", json!({"job_id": job_id}));
            } else {
                let out = call(&mut srv, case.command, args);
                (case.check)(&out);
            }
        }
        let _ = std::fs::remove_dir_all(&scratch);
    }

    #[test]
    fn ws16_rm1780_mcp_submit_and_monitor_production_job() {
        assert_eq!(WS16_COUNTED, ["RM-1780"]);
        let mut srv = server();
        call(
            &mut srv,
            "project_open",
            json!({"path": "projects/examples/spinning-cube"}),
        );
        // Submit: a real job starts on the worker thread.
        let started = call(
            &mut srv,
            "preview_start",
            json!({"frame": 0, "force_fallback_adapter": true}),
        );
        let job_id = started["job_id"].as_str().expect("job id").to_string();
        assert!(!job_id.is_empty(), "RM-1780 submitted job id");
        // Monitor: status and event stream for that job.
        let status = call(&mut srv, "job_status", json!({"job_id": job_id}));
        assert_eq!(status["job_id"], job_id, "RM-1780 monitored job");
        assert_eq!(status["kind"], "preview", "RM-1780 job kind");
        let events = call(&mut srv, "job_events", json!({}));
        assert!(
            events["events"]
                .as_array()
                .is_some_and(|e| e.iter().any(|ev| ev["kind"] == "job_started")),
            "RM-1780 job_started event: {events}"
        );
        // Queue/job inspection tools are registered and run.
        let queue = call(
            &mut srv,
            "pipeline_queue_inspect",
            json!({"priority": "normal", "wait_minutes": 5}),
        );
        assert_eq!(queue["report"]["aging_points"], 10, "RM-1780 queue aging");
        let job = call(
            &mut srv,
            "pipeline_job_inspect",
            json!({
                "kind": "render", "start_frame": 0, "end_frame": 90,
                "priority": "high", "tenant": "studio-a",
                "project": "spinning-cube",
            }),
        );
        assert_eq!(
            job["report"]["job"]["frame_count"], 90,
            "RM-1780 job frames"
        );
        let _ = call(&mut srv, "job_cancel", json!({"job_id": job_id}));
    }
}
