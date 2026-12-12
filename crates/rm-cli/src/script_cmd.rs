//! `rustmotion script` — RMScript run/check/fmt/lint (Wave 7).
//! With `--project`, the script runs through rm-session (same
//! capability, audit, and atomic-batch path as MCP); without a
//! project it runs against a null host and only collects edits.

use std::path::{Path, PathBuf};

use clap::Subcommand;
use rm_session::{SessionConfig, SessionManager};

use crate::{log_event, CliError};

#[derive(Subcommand)]
pub enum ScriptCommand {
    /// Run an RMScript file. With --project, scene builtins
    /// apply as one atomic batch; add --save to persist.
    Run {
        /// RMScript source file (.rms).
        file: PathBuf,
        /// Project directory to open and edit.
        #[arg(long)]
        project: Option<PathBuf>,
        /// Collect edits without applying them.
        #[arg(long)]
        dry_run: bool,
        /// Save the project after a successful applying run.
        #[arg(long)]
        save: bool,
        /// Workspace root for capability scoping (default: cwd).
        #[arg(long)]
        workspace_root: Option<PathBuf>,
    },
    /// Parse-check an RMScript file (syntax + AST size).
    Check {
        /// RMScript source file (.rms).
        file: PathBuf,
    },
    /// Format an RMScript file (indentation normalization;
    /// tokens, strings, and comments preserved).
    Fmt {
        /// RMScript source file (.rms).
        file: PathBuf,
        /// Rewrite the file in place instead of printing.
        #[arg(long)]
        write: bool,
    },
    /// Lint an RMScript file (unknown function calls).
    Lint {
        /// RMScript source file (.rms).
        file: PathBuf,
    },
}

fn read_source(file: &Path) -> Result<String, CliError> {
    std::fs::read_to_string(file)
        .map_err(|e| CliError::io(format!("cannot read {}: {e}", file.display())))
}

pub fn cmd_script(command: ScriptCommand) -> Result<(), CliError> {
    match command {
        ScriptCommand::Run {
            file,
            project,
            dry_run,
            save,
            workspace_root,
        } => {
            let source = read_source(&file)?;
            match project {
                Some(project) => {
                    let root = match workspace_root {
                        Some(root) => root,
                        None => std::env::current_dir()
                            .map_err(|e| CliError::io(format!("cannot resolve cwd: {e}")))?,
                    };
                    let mut config = SessionConfig::new(root.clone());
                    config.audit_log = Some(root.join(".rustmotion/audit.jsonl"));
                    let mut manager = SessionManager::new(config)
                        .map_err(|e| CliError::validation(e.to_string()))?;
                    manager
                        .dispatch(
                            "project_open",
                            &serde_json::json!({"path": project.display().to_string()}),
                        )
                        .map_err(|e| CliError::validation(e.to_string()))?;
                    let outcome = manager
                        .dispatch(
                            "script_run",
                            &serde_json::json!({"source": source, "dry_run": dry_run}),
                        )
                        .map_err(|e| CliError::validation(e.to_string()))?;
                    let mut saved = false;
                    if save && !dry_run {
                        manager
                            .dispatch("project_save", &serde_json::json!({}))
                            .map_err(|e| CliError::io(e.to_string()))?;
                        saved = true;
                    }
                    log_event(serde_json::json!({
                        "event": "script.run",
                        "file": file.display().to_string(),
                        "project": project.display().to_string(),
                        "output": outcome["output"],
                        "logs": outcome["logs"],
                        "edits_applied": outcome["edits_applied"],
                        "edits_collected": outcome["edits_collected"],
                        "dry_run": dry_run,
                        "saved": saved,
                    }));
                    Ok(())
                }
                None => {
                    let run = rm_script::run(
                        &source,
                        &mut rm_script::NullHost,
                        &rm_script::Limits::default(),
                    )
                    .map_err(|e| CliError::validation(format!("RMScript: {e}")))?;
                    log_event(serde_json::json!({
                        "event": "script.run",
                        "file": file.display().to_string(),
                        "output": run.output,
                        "logs": run.logs,
                        "edits_collected": run.edits.len(),
                        "edits_applied": 0,
                        "dry_run": true,
                        "note": "no --project given; edits collected, not applied",
                        "steps": run.steps,
                    }));
                    Ok(())
                }
            }
        }
        ScriptCommand::Check { file } => {
            let source = read_source(&file)?;
            let nodes = rm_script::check(&source)
                .map_err(|e| CliError::validation(format!("RMScript: {e}")))?;
            log_event(serde_json::json!({
                "event": "script.check",
                "file": file.display().to_string(),
                "ok": true,
                "ast_nodes": nodes,
            }));
            Ok(())
        }
        ScriptCommand::Fmt { file, write } => {
            let source = read_source(&file)?;
            // Refuse to format a file that does not parse.
            rm_script::check(&source)
                .map_err(|e| CliError::validation(format!("RMScript: {e}")))?;
            let formatted = rm_script::format_source(&source);
            if write {
                std::fs::write(&file, &formatted)
                    .map_err(|e| CliError::io(format!("cannot write {}: {e}", file.display())))?;
                log_event(serde_json::json!({
                    "event": "script.fmt",
                    "file": file.display().to_string(),
                    "written": true,
                    "changed": formatted != source,
                }));
            } else {
                print!("{formatted}");
            }
            Ok(())
        }
        ScriptCommand::Lint { file } => {
            let source = read_source(&file)?;
            let warnings = rm_script::lint(&source);
            log_event(serde_json::json!({
                "event": "script.lint",
                "file": file.display().to_string(),
                "warnings": warnings,
            }));
            if warnings.is_empty() {
                Ok(())
            } else {
                Err(CliError::validation(format!(
                    "{} lint warning(s)",
                    warnings.len()
                )))
            }
        }
    }
}
