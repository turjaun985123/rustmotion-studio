//! Adoption Wave 2 Domain H D07: the 16 D04 rows from
//! `rm_session::adopt_h_surfaces::D04_CASES` plus the
//! H09/H18 rows (`D07_EXTRA_CASES`, whose D04 cells were
//! prior-counted) executed as real MCP tools through
//! `McpServer::handle_line` (`initialize`, `tools/list`
//! catalogue check, then `tools/call` JSON-RPC). MCP
//! tools mirror session commands 1:1 by design (ADR-002);
//! the MCP transport + catalogue are the executed
//! surface. H19/H20 stay zero for the same reason as
//! D04: no adoption-metrics or research tool exists.
//! Counting: `docs/mega/adopt-h-wave2.md`.

#[cfg(test)]
mod tests {
    use rm_session::adopt_h_surfaces::{D04_CASES, D07_EXTRA_CASES};
    use rm_session::{SessionConfig, SessionManager};
    use serde_json::{json, Value};

    #[test]
    fn d07_mcp_tool_dispatch_per_workstream() {
        let cases: Vec<_> = D04_CASES.iter().chain(D07_EXTRA_CASES.iter()).collect();
        assert_eq!(cases.len(), 18, "D07 counted rows");
        let tools = crate::tool_definitions();
        let repo_root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        for case in cases {
            assert!(
                tools.iter().any(|t| t["name"] == case.command),
                "{} MCP tool {} not registered",
                case.workstream,
                case.command
            );
            let mut config = SessionConfig::new(repo_root.clone());
            config.force_fallback_adapter = true;
            let mgr = SessionManager::new(config).expect("manager");
            let mut server = crate::McpServer::new(mgr);
            let call = |server: &mut crate::McpServer, id: u64, name: &str, args: Value| {
                let line = json!({
                    "jsonrpc": "2.0", "id": id, "method": "tools/call",
                    "params": {"name": name, "arguments": args},
                })
                .to_string();
                let responses = server.handle_line(&line);
                let response = responses.last().expect("MCP response").clone();
                assert_eq!(response["id"], id, "{name} response id");
                let result = &response["result"];
                assert_eq!(result["isError"], false, "{name} MCP tool error: {result}");
                result["structuredContent"].clone()
            };
            // Real handshake + catalogue before the call.
            let init = json!({
                "jsonrpc": "2.0", "id": 0, "method": "initialize",
                "params": {"protocolVersion": "2025-06-18"},
            })
            .to_string();
            let responses = server.handle_line(&init);
            let response = responses.last().expect("initialize response");
            assert_eq!(
                response["result"]["protocolVersion"], "2025-06-18",
                "{} initialize negotiation",
                case.workstream
            );
            let list = json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list"}).to_string();
            let responses = server.handle_line(&list);
            let listed = responses.last().expect("tools/list response")["result"]["tools"]
                .as_array()
                .expect("tools array")
                .clone();
            assert!(
                listed.iter().any(|t| t["name"] == case.command),
                "{} tool {} in tools/list catalogue",
                case.workstream,
                case.command
            );
            if let Some(path) = case.project {
                call(&mut server, 2, "project_open", json!({"path": path}));
            }
            let out = call(&mut server, 3, case.command, (case.args)());
            (case.check)(&out);
        }
    }
}
