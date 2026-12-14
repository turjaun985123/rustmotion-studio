//! Adoption Wave 1, Domain B (RMScript RM-3001..4000), D07
//! agent/MCP tool: the 20 cells zeroed in
//! `docs/mega/fix-b-audit.md` because w-b invented
//! `script_bXX` tools that are not registered. Each cell here
//! executes a REAL registered MCP tool through JSON-RPC
//! `tools/call` on [`crate::McpServer`] (the tool must appear
//! in `tools/list`) with the per-workstream subject shared
//! from `rm_session::adopt_b_surfaces::SUBJECTS`, and asserts
//! the MCP result shape (`isError`, `content`,
//! `structuredContent`). Reused tools differ in subject,
//! arguments, and assertion per workstream. Counting:
//! docs/mega/adopt-b-wave1.md.

/// D07 cells adopted here (20, every B workstream).
pub const D07_COUNTED: &[&str] = &[
    "RM-3007", "RM-3057", "RM-3107", "RM-3157", "RM-3207", "RM-3257", "RM-3307", "RM-3357",
    "RM-3407", "RM-3457", "RM-3507", "RM-3557", "RM-3607", "RM-3657", "RM-3707", "RM-3757",
    "RM-3807", "RM-3857", "RM-3907", "RM-3957",
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{tool_definitions, McpServer};
    use rm_session::adopt_b_surfaces::{subject, AdoptSubject};
    use rm_session::{SessionConfig, SessionManager};
    use serde_json::{json, Value};

    fn server() -> McpServer {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let mut config = SessionConfig::new(root);
        config.force_fallback_adapter = true;
        let mut server = McpServer::new(SessionManager::new(config).expect("manager"));
        let opened = call(
            &mut server,
            "project_open",
            json!({"path": "projects/examples/spinning-cube"}),
        );
        assert_eq!(opened["project_name"], "spinning-cube");
        server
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

    fn expected(subject: &AdoptSubject) -> Value {
        serde_json::from_str(subject.expected).expect("expected JSON")
    }

    fn run(server: &mut McpServer, subject: &AdoptSubject, extra: Value) -> Value {
        let mut args = json!({"source": subject.source, "dry_run": true});
        if let (Some(dst), Some(src)) = (args.as_object_mut(), extra.as_object()) {
            for (key, value) in src {
                dst.insert(key.clone(), value.clone());
            }
        }
        let outcome = call(server, "script_run", args);
        assert_eq!(
            outcome["output"],
            expected(subject),
            "{} {} output",
            subject.workstream,
            subject.name
        );
        assert_eq!(
            outcome["edits_collected"], subject.edits,
            "{} edits collected",
            subject.workstream
        );
        outcome
    }

    #[test]
    fn d07_adopted_cells_execute_registered_mcp_tools() {
        assert_eq!(D07_COUNTED.len(), 20);
        // RM-3007 B01 grammar tool call on the VM.
        let mut srv = server();
        let out = run(&mut srv, subject("B01"), json!({}));
        assert_eq!(out["engine"], "vm");
        // RM-3057 B02 types on the interpreter engine.
        let mut srv = server();
        let out = run(&mut srv, subject("B02"), json!({"engine": "interpreter"}));
        assert_eq!(out["engine"], "interpreter");
        // RM-3107 B03 stdlib under an explicit step budget.
        let mut srv = server();
        let out = run(&mut srv, subject("B03"), json!({"max_steps": 100_000}));
        assert!(out["usage"]["instructions"].as_u64().unwrap_or(0) > 0);
        // RM-3157 B04 scene API: six typed edits collected.
        let mut srv = server();
        run(&mut srv, subject("B04"), json!({}));
        // RM-3207 B05 animation builtins.
        let mut srv = server();
        run(&mut srv, subject("B05"), json!({}));
        // RM-3257 B06 rig builtins, read/query grants only.
        let mut srv = server();
        run(
            &mut srv,
            subject("B06"),
            json!({"capabilities": ["read", "query"]}),
        );
        // RM-3307 B07 asset surface via builtin inventory tool.
        let mut srv = server();
        let out = call(
            &mut srv,
            "script_pack_builtins_inspect",
            json!({"filter": "asset"}),
        );
        let names: Vec<&str> = out["report"]["builtins"]
            .as_array()
            .expect("builtins array")
            .iter()
            .filter_map(|b| b["name"].as_str())
            .collect();
        assert!(names.contains(&"asset_kind_for"), "{names:?}");
        assert!(names.contains(&"asset_preflight"), "{names:?}");
        run(&mut srv, subject("B07"), json!({}));
        // RM-3357 B08 editor panel node edit.
        let mut srv = server();
        run(&mut srv, subject("B08"), json!({}));
        // RM-3407 B09 reactive parameter edit.
        let mut srv = server();
        run(&mut srv, subject("B09"), json!({}));
        // RM-3457 B10 animation event edit.
        let mut srv = server();
        run(&mut srv, subject("B10"), json!({}));
        // RM-3507 B11 scheduler subject under a deadline.
        let mut srv = server();
        run(&mut srv, subject("B11"), json!({"deadline_ms": 5_000}));
        // RM-3557 B12 sandbox grant plan tool + subject run.
        let mut srv = server();
        let out = call(
            &mut srv,
            "script_pack_sandbox_apply",
            json!({"package": "adopt-b12", "capabilities": ["query.scene"], "dry_run": true}),
        );
        assert_eq!(out["effects"][0]["op"], "grant_script_capabilities");
        assert_eq!(out["effects"][0]["write_capable"], false);
        run(&mut srv, subject("B12"), json!({"capabilities": ["query"]}));
        // RM-3607 B13 package import through the modules map.
        let mut srv = server();
        let out = call(
            &mut srv,
            "script_run",
            json!({
                "source": "let m = import(\"easing\"); m.answer;",
                "dry_run": true,
                "modules": {"easing": {"source": "let answer = 42;", "capabilities": []}}
            }),
        );
        assert_eq!(out["output"], 42.0);
        run(&mut srv, subject("B13"), json!({}));
        // RM-3657 B14 compiler tool: bytecode + disassembly.
        let mut srv = server();
        let out = call(
            &mut srv,
            "script_compile",
            json!({"source": subject("B14").source}),
        );
        assert_eq!(out["bytecode_version"], 1);
        assert!(out["instructions"].as_u64().unwrap_or(0) > 0);
        assert!(out["disassembly"]
            .as_str()
            .unwrap_or_default()
            .contains("[bytecode v1]"));
        // RM-3707 B15 VM profile accounting.
        let mut srv = server();
        let out = run(&mut srv, subject("B15"), json!({"profile": true}));
        assert!(out["profile"]["instructions"].as_u64().unwrap_or(0) > 0);
        // RM-3757 B16 debugger tools: start paused, continue
        // to the breakpoint, watch, state, continue, stop.
        let mut srv = server();
        let started = call(
            &mut srv,
            "script_debug_start",
            json!({"source": subject("B16").source, "breakpoints": [3]}),
        );
        let debug_id = started["debug_id"].as_str().expect("debug id").to_string();
        assert_eq!(started["state"]["status"], "paused");
        let stepped = call(
            &mut srv,
            "script_debug_step",
            json!({"debug_id": debug_id, "mode": "continue"}),
        );
        assert_eq!(stepped["state"]["line"], 3);
        let watch = call(
            &mut srv,
            "script_debug_watch",
            json!({"debug_id": debug_id, "expression": "n + 1"}),
        );
        assert_eq!(watch["value"], 1.0);
        let state = call(
            &mut srv,
            "script_debug_state",
            json!({"debug_id": debug_id}),
        );
        assert_eq!(state["state"]["status"], "paused");
        let finished = call(
            &mut srv,
            "script_debug_step",
            json!({"debug_id": debug_id, "mode": "continue"}),
        );
        // Breakpoint on line 3 hits again for i=1, i=2 before
        // finishing; keep continuing until finished (bounded).
        let mut state = finished["state"].clone();
        for _ in 0..4 {
            if state["status"] == "finished" {
                break;
            }
            let next = call(
                &mut srv,
                "script_debug_step",
                json!({"debug_id": debug_id, "mode": "continue"}),
            );
            state = next["state"].clone();
        }
        assert_eq!(state["status"], "finished", "{state}");
        assert_eq!(state["output"], expected(subject("B16")));
        let stopped = call(
            &mut srv,
            "script_debug_stop",
            json!({"debug_id": debug_id, "apply": false}),
        );
        assert_eq!(stopped["edits_applied"], 0);
        // RM-3807 B17 profiler attribution by function name.
        let mut srv = server();
        let out = run(&mut srv, subject("B17"), json!({"profile": true}));
        assert!(
            out["profile"]["functions"]["গরম"].as_u64().unwrap_or(0) > 0,
            "profile functions: {}",
            out["profile"]["functions"]
        );
        // RM-3857 B18 diagnostics tool: symbols + stable code.
        let mut srv = server();
        let out = call(
            &mut srv,
            "script_diagnostics",
            json!({"source": "fn greet(name) { return name; }\ngreet(\"fox\");\n"}),
        );
        assert_eq!(out["diagnostics"].as_array().map(Vec::len), Some(0));
        assert!(out["symbols"]
            .as_array()
            .expect("symbols")
            .iter()
            .any(|s| s["name"] == "greet"));
        let out = call(
            &mut srv,
            "script_diagnostics",
            json!({"source": "add_scnee({});"}),
        );
        assert_eq!(out["diagnostics"][0]["code"], "rmscript.unknown-function");
        // RM-3907 B19 testing subject through script_run.
        let mut srv = server();
        run(&mut srv, subject("B19"), json!({}));
        // RM-3957 B20 hot-reload tool, initial load.
        let mut srv = server();
        let out = call(
            &mut srv,
            "script_reload",
            json!({"source": subject("B20").source}),
        );
        assert_eq!(out["output"], expected(subject("B20")));
        assert_eq!(out["reload"]["mode"], "initial");
    }
}
