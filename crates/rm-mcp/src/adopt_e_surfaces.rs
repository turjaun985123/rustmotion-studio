//! Adoption Wave 2 Domain E D07: the 20 SURFACE_CASES from
//! rm-session executed as real MCP tools (dev-cycle in
//! rm-session would duplicate the rm_session crate type, so
//! the MCP leg lives here where the types unify).
//! Counting: `docs/mega/adopt-e-wave2.md`.

#[cfg(test)]
mod tests {
    use rm_session::adopt_e_surfaces::SURFACE_CASES;
    use rm_session::{SessionConfig, SessionManager};
    use serde_json::{json, Value};

    #[test]
    fn d07_mcp_tool_dispatch_per_workstream() {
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
            if let Some((setup_command, setup_args)) = case.setup {
                call(&mut server, 2, setup_command, setup_args());
            }
            let out = call(&mut server, 3, case.command, (case.args)());
            (case.check)(&out);
            if case.workstream == "E13" {
                let _ = std::fs::remove_dir_all(repo_root.join("target/adopt-e-wave2-autosave"));
            }
        }
    }
}
