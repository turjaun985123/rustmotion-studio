//! Phase C pack command runner (D29 CLI surface).
//!
//! `rustmotion pack list [--json]` prints every pack command
//! descriptor (kebab path, capability, approval, dry-run
//! support). `rustmotion pack <path...> [--args '<json>']
//! [--dry-run] [--json] [--read-only]` runs one pack command
//! through a real `rm-session` SessionManager, so capability
//! gates, handler validation, confirm gates and effect-plan
//! recording are exactly the session/MCP behaviour. The path
//! may be the descriptor's kebab segments (`agent-plan
//! inspect`) or the snake_case command name
//! (`agent_plan_inspect`).
//!
//! Honesty: this is a generic runner over the 53 generated
//! descriptors, not 53 hand-written clap subcommands with
//! per-argument flags; arguments travel as one JSON object,
//! validated by the handler schema (unknown keys rejected).
//! Exit codes follow the CLI contract: 0 success, 2
//! usage/validation (including capability denial and
//! confirmation-required, which are caller-fixable).

use clap::Args;
use rm_session::{Capabilities, SessionConfig, SessionManager};
use serde_json::{json, Value};

use crate::{log_event, CliError};

#[derive(Args, Debug)]
pub struct PackArgs {
    /// `list`, a kebab descriptor path (`agent-plan inspect`),
    /// or a snake_case pack command name.
    #[arg(required = true)]
    pub path: Vec<String>,
    /// Command arguments as one JSON object.
    #[arg(long)]
    pub args: Option<String>,
    /// Validate and return the effect plan without recording it
    /// (mutating commands only; harmless on inspect).
    #[arg(long)]
    pub dry_run: bool,
    /// Emit the result as JSON (the CLI always emits JSON;
    /// accepted for descriptor-contract compatibility).
    #[arg(long)]
    pub json: bool,
    /// Restrict the session to the read capability, so write /
    /// export pack applies are denied (exit 2).
    #[arg(long)]
    pub read_only: bool,
    /// Workspace root for the session (default: current dir).
    #[arg(long)]
    pub workspace_root: Option<std::path::PathBuf>,
}

/// Resolve a CLI path to a pack command name: exact snake_case
/// name, or kebab descriptor segments joined by spaces.
pub fn resolve_pack_command(path: &[String]) -> Option<&'static str> {
    let specs = rm_session::cmdpack_index::all_specs();
    if path.len() == 1 {
        if let Some(spec) = specs.iter().find(|s| s.name == path[0]) {
            return Some(spec.name);
        }
    }
    specs
        .iter()
        .find(|s| {
            s.cli.len() == path.len()
                && s.cli
                    .iter()
                    .zip(path.iter())
                    .all(|(segment, given)| segment == given)
        })
        .map(|s| s.name)
}

pub fn cmd_pack(args: PackArgs) -> Result<(), CliError> {
    if args.path.len() == 1 && args.path[0] == "list" {
        let descriptors = rm_session::cmdpack_index::cli_descriptors();
        log_event(json!({
            "event": "pack.list",
            "count": descriptors.len(),
            "commands": descriptors,
        }));
        return Ok(());
    }
    let name = resolve_pack_command(&args.path).ok_or_else(|| {
        CliError::validation(format!(
            "unknown pack command '{}' (try `rustmotion pack list`)",
            args.path.join(" ")
        ))
    })?;
    let mut call_args: Value = match &args.args {
        Some(text) => serde_json::from_str(text)
            .map_err(|e| CliError::validation(format!("--args is not valid JSON: {e}")))?,
        None => json!({}),
    };
    if !call_args.is_object() {
        return Err(CliError::validation("--args must be a JSON object"));
    }
    if args.dry_run {
        call_args["dry_run"] = json!(true);
    }
    let root = match &args.workspace_root {
        Some(root) => root.clone(),
        None => std::env::current_dir()
            .map_err(|e| CliError::io(format!("cannot resolve current directory: {e}")))?,
    };
    let mut config = SessionConfig::new(root);
    if args.read_only {
        config.capabilities = Capabilities::read_only();
    }
    let mut manager =
        SessionManager::new(config).map_err(|e| CliError::validation(e.to_string()))?;
    let result = manager
        .dispatch(name, &call_args)
        .map_err(|e| CliError::validation(format!("[{}] {}", e.code, e.message)))?;
    log_event(json!({
        "event": "pack.result",
        "command": name,
        "result": result,
    }));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_snake_and_kebab_paths() {
        assert_eq!(
            resolve_pack_command(&["perf_profiles_inspect".to_string()]),
            Some("perf_profiles_inspect")
        );
        assert_eq!(
            resolve_pack_command(&["agent-plan".to_string(), "inspect".to_string()]),
            Some("agent_plan_inspect")
        );
        assert_eq!(resolve_pack_command(&["nope".to_string()]), None);
        assert_eq!(
            resolve_pack_command(&["agent-plan".to_string(), "nope".to_string()]),
            None
        );
        // Every descriptor path resolves back to its command.
        for spec in rm_session::cmdpack_index::all_specs() {
            let path: Vec<String> = spec.cli.iter().map(|s| s.to_string()).collect();
            assert_eq!(
                resolve_pack_command(&path),
                Some(spec.name),
                "{}",
                spec.name
            );
        }
    }
}
