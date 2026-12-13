//! Phase C writer 1 index: every pack command surface in one
//! table, plus the three generated surfaces the integrator
//! wires (registry rows for D04, MCP tools for D07, CLI
//! descriptors for D29) and a single dispatch entry point.
//!
//! Wiring (Phase C integration, done): modules declared in
//! `lib.rs`; rows transcribed into `registry::COMMAND_REGISTRY`
//! (parity-checked by [`collisions`]); one dispatch arm per
//! name routing through `SessionManager::cmd_cmdpack`
//! (capability gate + effect-plan recording in session state);
//! `rm-mcp::tool_definitions` extended with [`mcp_tools`];
//! `rm-cli pack` runner resolves [`cli_descriptors`] paths and
//! snake_case names, `--json` always, `--dry-run` when
//! mutating, exit 2 on validation errors.

use serde_json::Value;

use crate::cmdpack_common::{unknown_command, PackSpec};
use crate::registry::{CommandInfo, COMMAND_REGISTRY};
use crate::SessionResult;
use crate::{
    cmdpack_agent, cmdpack_editor, cmdpack_perf, cmdpack_pipeline, cmdpack_plugin,
    cmdpack_production, cmdpack_proof, cmdpack_render, cmdpack_rig, cmdpack_script,
    cmdpack_security, cmdpack_trust, cmdpack_web,
};

/// (pack name, spec table, handler) for every Phase C pack.
pub const PACKS: &[(&str, &[PackSpec])] = &[
    ("agent", cmdpack_agent::SPECS),
    ("pipeline", cmdpack_pipeline::SPECS),
    ("perf", cmdpack_perf::SPECS),
    ("security", cmdpack_security::SPECS),
    ("plugin", cmdpack_plugin::SPECS),
    ("trust", cmdpack_trust::SPECS),
    ("proof", cmdpack_proof::SPECS),
    ("production", cmdpack_production::SPECS),
    ("script", cmdpack_script::SPECS),
    ("render", cmdpack_render::SPECS),
    ("rig", cmdpack_rig::SPECS),
    ("web", cmdpack_web::SPECS),
    ("editor", cmdpack_editor::SPECS),
];

/// Every pack spec, in pack order.
pub fn all_specs() -> Vec<&'static PackSpec> {
    PACKS.iter().flat_map(|(_, specs)| specs.iter()).collect()
}

pub fn spec_for(name: &str) -> Option<&'static PackSpec> {
    all_specs().into_iter().find(|s| s.name == name)
}

/// D04: registry rows to append to `COMMAND_REGISTRY`.
pub fn registry_rows() -> Vec<CommandInfo> {
    all_specs().iter().map(|s| s.registry_row()).collect()
}

/// D07: MCP tool definitions to extend `tool_definitions()`.
pub fn mcp_tools() -> Vec<Value> {
    all_specs().iter().map(|s| s.mcp_tool()).collect()
}

/// D29: CLI descriptors for the clap tree.
pub fn cli_descriptors() -> Vec<Value> {
    all_specs().iter().map(|s| s.cli_descriptor()).collect()
}

/// Wiring parity problems (Phase C integration): every pack
/// spec must appear exactly once in the live registry with a
/// row identical to `spec.registry_row()`, no spec may be
/// declared twice, and every spec must validate. Empty means
/// the D04 registry surface matches the pack tables exactly.
pub fn collisions() -> Vec<String> {
    let mut problems = Vec::new();
    let mut seen: Vec<&str> = Vec::new();
    for spec in all_specs() {
        let rows: Vec<_> = COMMAND_REGISTRY
            .iter()
            .filter(|c| c.name == spec.name)
            .collect();
        if rows.is_empty() {
            problems.push(format!("{} missing from COMMAND_REGISTRY", spec.name));
        } else if rows.len() > 1 {
            problems.push(format!("{} registered {} times", spec.name, rows.len()));
        } else if *rows[0] != spec.registry_row() {
            problems.push(format!(
                "{} registry row drifted from its PackSpec",
                spec.name
            ));
        }
        if seen.contains(&spec.name) {
            problems.push(format!("{} declared twice", spec.name));
        }
        seen.push(spec.name);
        for problem in spec.validate() {
            problems.push(format!("{}: {problem}", spec.name));
        }
    }
    problems
}

/// Single dispatch entry for the integrator's match arms.
pub fn handle(name: &str, args: &Value) -> SessionResult<Value> {
    let spec = spec_for(name).ok_or_else(|| {
        let all: Vec<PackSpec> = all_specs().into_iter().copied().collect();
        unknown_command("cmdpack", &all, name)
    })?;
    match spec.pack {
        "agent" => cmdpack_agent::handle(name, args),
        "pipeline" => cmdpack_pipeline::handle(name, args),
        "perf" => cmdpack_perf::handle(name, args),
        "security" => cmdpack_security::handle(name, args),
        "plugin" => cmdpack_plugin::handle(name, args),
        "trust" => cmdpack_trust::handle(name, args),
        "proof" => cmdpack_proof::handle(name, args),
        "production" => cmdpack_production::handle(name, args),
        "script" => cmdpack_script::handle(name, args),
        "render" => cmdpack_render::handle(name, args),
        "rig" => cmdpack_rig::handle(name, args),
        "web" => cmdpack_web::handle(name, args),
        "editor" => cmdpack_editor::handle(name, args),
        _ => Err(unknown_command(spec.pack, &[], name)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn registry_parity_and_all_specs_wireable() {
        assert_eq!(collisions(), Vec::<String>::new());
        // 13 packs, inspect/apply pairs throughout.
        assert_eq!(PACKS.len(), 13);
        let specs = all_specs();
        assert!(specs.len() >= 50, "only {} pack commands", specs.len());
        assert!(specs.iter().any(|s| s.mutating));
        assert!(specs.iter().any(|s| !s.mutating));
    }

    #[test]
    fn generated_surfaces_match_spec_count() {
        let n = all_specs().len();
        assert_eq!(registry_rows().len(), n);
        assert_eq!(mcp_tools().len(), n);
        assert_eq!(cli_descriptors().len(), n);
        for tool in mcp_tools() {
            assert_eq!(tool["inputSchema"]["x-schema-version"], 1);
            assert_eq!(tool["annotations"]["openWorldHint"], false);
        }
    }

    #[test]
    fn index_dispatch_routes_to_packs() {
        let out = handle("perf_profiles_inspect", &json!({})).unwrap();
        assert_eq!(out["pack"], "perf");
        assert!(handle("cmdpack_nope", &json!({})).is_err());
    }
}
