//! Adoption Wave 2, Domain F D07: the 17 SURFACE_CASES
//! from rm-session executed as real MCP tools (the MCP
//! leg lives here where the session types unify, Domain
//! C precedent). F13/F16/F18 have no MCP tool for
//! Three.js conversion / XR / streaming and stay zero.
//! Counting: `docs/mega/adopt-f-wave2.md`.

#[cfg(test)]
mod tests {
    use rm_session::adopt_f_surfaces::SURFACE_CASES;
    use rm_session::{SessionConfig, SessionManager};
    use serde_json::{json, Value};

    #[test]
    fn d07_mcp_tool_dispatch_per_workstream() {
        assert_eq!(SURFACE_CASES.len(), 17);
        let tools = crate::tool_definitions();
        let repo_root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        for case in SURFACE_CASES {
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
            if let Some(path) = case.project {
                call(&mut server, 1, "project_open", json!({"path": path}));
            }
            let out = call(&mut server, 2, case.command, (case.args)());
            (case.check)(&out);
        }
    }
}
