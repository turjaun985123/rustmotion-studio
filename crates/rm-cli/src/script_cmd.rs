//! `rustmotion script` — RMScript run/check/fmt/lint (Wave 7)
//! plus runtime tooling (Wave 8): debug, profile, repl, lsp,
//! package, test, doc.
//!
//! With `--project`, scripts run through rm-session (same
//! capability, audit, and atomic-batch path as MCP); without a
//! project they run against a null host and only collect
//! edits. The bytecode VM is the default engine; the reference
//! interpreter stays selectable with `--engine interpreter`.

use std::collections::BTreeMap;
use std::io::{BufRead, Read, Write};
use std::path::{Path, PathBuf};

use clap::Subcommand;
use rm_session::{SessionConfig, SessionManager};

use crate::{log_event, CliError};

#[derive(Subcommand)]
pub enum ScriptCommand {
    /// Run an RMScript file. With --project, scene builtins
    /// apply as one atomic batch; add --save to persist.
    Run {
        /// RMScript source file (.rms). Omit with --package.
        file: Option<PathBuf>,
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
        /// Engine: vm (default) or interpreter.
        #[arg(long)]
        engine: Option<String>,
        /// Capability grants, comma-separated subset of
        /// read,write,export,query (narrows defaults).
        #[arg(long)]
        capabilities: Option<String>,
        /// Instruction/step budget.
        #[arg(long)]
        max_steps: Option<u64>,
        /// Wall-clock deadline in milliseconds.
        #[arg(long)]
        deadline_ms: Option<u64>,
        /// Heap allocation budget in bytes.
        #[arg(long)]
        max_heap_bytes: Option<usize>,
        /// Run a script package directory (manifest + entry),
        /// resolving dependencies from --registry.
        #[arg(long)]
        package: Option<PathBuf>,
        /// Local package registry directory.
        #[arg(long)]
        registry: Option<PathBuf>,
    },
    /// Parse-check an RMScript file (syntax + AST size +
    /// diagnostics with stable codes).
    Check { file: PathBuf },
    /// Format an RMScript file (indentation normalization;
    /// tokens, strings, and comments preserved).
    Fmt {
        file: PathBuf,
        /// Rewrite the file in place instead of printing.
        #[arg(long)]
        write: bool,
    },
    /// Lint an RMScript file (unknown function calls).
    Lint { file: PathBuf },
    /// Debug an RMScript file. Reads debugger commands from
    /// stdin, one per line: continue, step, over, out,
    /// watch <expr>, locals, stack, break <line>, state, quit.
    /// Prints one JSON state object per command.
    Debug {
        file: PathBuf,
        #[arg(long)]
        project: Option<PathBuf>,
        /// Initial breakpoint line (repeatable).
        #[arg(long = "break")]
        breakpoints: Vec<u32>,
        /// Apply collected edits when the run finishes.
        #[arg(long)]
        apply: bool,
        #[arg(long)]
        workspace_root: Option<PathBuf>,
        #[arg(long)]
        capabilities: Option<String>,
    },
    /// Run with the execution profiler; prints a markdown
    /// report (or JSON with --json).
    Profile {
        file: PathBuf,
        #[arg(long)]
        project: Option<PathBuf>,
        #[arg(long)]
        json: bool,
        #[arg(long)]
        workspace_root: Option<PathBuf>,
    },
    /// Interactive REPL inside the capability scope. Bindings
    /// persist; multi-line input continues until balanced.
    /// Meta-commands: :help, :quit, :bindings, :complete <prefix>.
    Repl {
        #[arg(long)]
        capabilities: Option<String>,
        /// Package registry for import() modules.
        #[arg(long)]
        registry: Option<PathBuf>,
    },
    /// Language server over stdio (LSP): diagnostics,
    /// completion, hover, go-to-definition, references,
    /// document symbols.
    Lsp,
    /// Script package operations: check, resolve, lock.
    Package {
        /// check | resolve | lock
        action: String,
        /// Package directory containing rmscript-package.json.
        dir: PathBuf,
        #[arg(long)]
        registry: Option<PathBuf>,
        #[arg(long)]
        capabilities: Option<String>,
    },
    /// Run RMScript test files (assert-based). Each file runs
    /// in isolation; failures report span and message.
    Test { files: Vec<PathBuf> },
    /// Generate markdown documentation from doc comments and
    /// the builtin reference.
    Doc { file: Option<PathBuf> },
    /// Debugger report summary for an RMScript file
    /// (B16, Adoption Wave 8): measured from the file
    /// text, printed as one JSON object.
    DebugReport { file: PathBuf },
}

fn read_source(file: &Path) -> Result<String, CliError> {
    std::fs::read_to_string(file)
        .map_err(|e| CliError::io(format!("cannot read {}: {e}", file.display())))
}

fn parse_capabilities(text: &Option<String>) -> Result<Option<Vec<String>>, CliError> {
    match text {
        None => Ok(None),
        Some(text) => {
            let names: Vec<String> = text
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();
            rm_script::Capabilities::from_names(&names).map_err(CliError::validation)?;
            Ok(Some(names))
        }
    }
}

fn options_from(
    engine: &Option<String>,
    capabilities: &Option<String>,
    max_steps: Option<u64>,
    deadline_ms: Option<u64>,
    max_heap_bytes: Option<usize>,
) -> Result<rm_script::Options, CliError> {
    let mut options = rm_script::Options::default();
    if let Some(engine) = engine {
        options.engine = rm_script::Engine::parse(engine).ok_or_else(|| {
            CliError::validation(format!(
                "unknown engine '{engine}' (expected vm or interpreter)"
            ))
        })?;
    }
    if let Some(names) = parse_capabilities(capabilities)? {
        let declared = rm_script::Capabilities::from_names(&names).map_err(CliError::validation)?;
        options.capabilities = options.capabilities.intersect(&declared);
    }
    if let Some(steps) = max_steps {
        options.limits.max_steps = steps;
    }
    if let Some(deadline) = deadline_ms {
        options.limits.deadline_ms = deadline;
    }
    if let Some(memory) = max_heap_bytes {
        options.limits.max_heap_bytes = memory;
    }
    Ok(options)
}

fn open_manager(
    project: &Path,
    workspace_root: &Option<PathBuf>,
) -> Result<SessionManager, CliError> {
    let root = match workspace_root {
        Some(root) => root.clone(),
        None => {
            std::env::current_dir().map_err(|e| CliError::io(format!("cannot resolve cwd: {e}")))?
        }
    };
    let mut config = SessionConfig::new(root.clone());
    config.audit_log = Some(root.join(".rustmotion/audit.jsonl"));
    let mut manager =
        SessionManager::new(config).map_err(|e| CliError::validation(e.to_string()))?;
    manager
        .dispatch(
            "project_open",
            &serde_json::json!({"path": project.display().to_string()}),
        )
        .map_err(|e| CliError::validation(e.to_string()))?;
    Ok(manager)
}

fn script_args(
    source: &str,
    dry_run: bool,
    options: &rm_script::Options,
    profile: bool,
) -> serde_json::Value {
    let mut args = serde_json::json!({
        "source": source,
        "dry_run": dry_run,
        "engine": options.engine.name(),
        "capabilities": options.capabilities.granted(),
        "max_steps": options.limits.max_steps,
        "deadline_ms": options.limits.deadline_ms,
        "max_heap_bytes": options.limits.max_heap_bytes,
        "max_stack": options.limits.max_stack,
        "profile": profile,
    });
    if !options.modules.is_empty() {
        let modules: serde_json::Map<String, serde_json::Value> = options
            .modules
            .iter()
            .map(|(name, module)| {
                (
                    name.clone(),
                    serde_json::json!({
                        "source": module.source,
                        "capabilities": module.capabilities,
                    }),
                )
            })
            .collect();
        args["modules"] = serde_json::Value::Object(modules);
    }
    args
}

/// Resolve a package directory into (entry source, modules,
/// manifest). Dependencies come from the local registry;
/// capability declarations must fit the granted set.
fn load_package(
    dir: &Path,
    registry: &Option<PathBuf>,
    granted: &[String],
) -> Result<
    (
        String,
        BTreeMap<String, rm_script::ModuleSource>,
        rm_script::PackageManifest,
    ),
    CliError,
> {
    let manifest_text = read_source(&dir.join("rmscript-package.json"))?;
    let manifest = rm_script::parse_manifest(&manifest_text).map_err(CliError::validation)?;
    let registry_dir = registry
        .clone()
        .unwrap_or_else(|| PathBuf::from("registry"));
    let resolved = rm_script::resolve(&manifest, &registry_dir, env!("CARGO_PKG_VERSION"), granted)
        .map_err(CliError::validation)?;
    let mut modules = BTreeMap::new();
    for package in &resolved {
        modules.insert(
            package.manifest.name.clone(),
            rm_script::ModuleSource {
                source: package.entry_source.clone(),
                capabilities: package.manifest.capabilities.clone(),
            },
        );
    }
    let entry = read_source(&dir.join(&manifest.entry))?;
    Ok((entry, modules, manifest))
}

pub fn cmd_script(command: ScriptCommand) -> Result<(), CliError> {
    match command {
        ScriptCommand::Run {
            file,
            project,
            dry_run,
            save,
            workspace_root,
            engine,
            capabilities,
            max_steps,
            deadline_ms,
            max_heap_bytes,
            package,
            registry,
        } => {
            let mut options = options_from(
                &engine,
                &capabilities,
                max_steps,
                deadline_ms,
                max_heap_bytes,
            )?;
            let (source, label) = match (&package, &file) {
                (Some(dir), _) => {
                    let granted: Vec<String> = options
                        .capabilities
                        .granted()
                        .iter()
                        .map(|s| s.to_string())
                        .collect();
                    let (entry, modules, manifest) = load_package(dir, &registry, &granted)?;
                    options.modules = modules;
                    (
                        entry,
                        format!("package {}@{}", manifest.name, manifest.version),
                    )
                }
                (None, Some(file)) => (read_source(file)?, file.display().to_string()),
                (None, None) => {
                    return Err(CliError::validation(
                        "script run needs a .rms file or --package <dir>",
                    ))
                }
            };
            match project {
                Some(project) => {
                    let mut manager = open_manager(&project, &workspace_root)?;
                    let outcome = manager
                        .dispatch(
                            "script_run",
                            &script_args(&source, dry_run, &options, false),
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
                        "file": label,
                        "project": project.display().to_string(),
                        "output": outcome["output"],
                        "logs": outcome["logs"],
                        "edits_applied": outcome["edits_applied"],
                        "edits_collected": outcome["edits_collected"],
                        "dry_run": dry_run,
                        "saved": saved,
                        "engine": outcome["engine"],
                        "usage": outcome["usage"],
                    }));
                    Ok(())
                }
                None => {
                    let run =
                        rm_script::run_with_options(&source, &mut rm_script::NullHost, &options)
                            .map_err(|e| CliError::validation(format!("RMScript: {e}")))?;
                    log_event(serde_json::json!({
                        "event": "script.run",
                        "file": label,
                        "output": run.output,
                        "logs": run.logs,
                        "edits_collected": run.edits.len(),
                        "edits_applied": 0,
                        "dry_run": true,
                        "note": "no --project given; edits collected, not applied",
                        "steps": run.steps,
                        "engine": run.engine,
                        "usage": {
                            "instructions": run.instructions,
                            "peak_stack": run.peak_stack,
                            "heap_bytes": run.heap_bytes,
                        },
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
                "diagnostics": rm_script::diagnostics(&source),
                "language_version": rm_script::LANGUAGE_VERSION,
                "bytecode_version": rm_script::BYTECODE_VERSION,
            }));
            Ok(())
        }
        ScriptCommand::Fmt { file, write } => {
            let source = read_source(&file)?;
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
        ScriptCommand::Debug {
            file,
            project,
            breakpoints,
            apply,
            workspace_root,
            capabilities,
        } => cmd_debug(
            &file,
            project,
            breakpoints,
            apply,
            &workspace_root,
            &capabilities,
        ),
        ScriptCommand::Profile {
            file,
            project,
            json,
            workspace_root,
        } => {
            let source = read_source(&file)?;
            let options = rm_script::Options {
                profile: true,
                ..rm_script::Options::default()
            };
            let profile = match project {
                Some(project) => {
                    let mut manager = open_manager(&project, &workspace_root)?;
                    let outcome = manager
                        .dispatch("script_run", &script_args(&source, true, &options, true))
                        .map_err(|e| CliError::validation(e.to_string()))?;
                    serde_json::from_value::<rm_script::Profile>(outcome["profile"].clone())
                        .map_err(|e| CliError::validation(format!("profile decode: {e}")))?
                }
                None => {
                    let run =
                        rm_script::run_with_options(&source, &mut rm_script::NullHost, &options)
                            .map_err(|e| CliError::validation(format!("RMScript: {e}")))?;
                    run.profile.expect("profile requested")
                }
            };
            if json {
                log_event(serde_json::json!({
                    "event": "script.profile",
                    "file": file.display().to_string(),
                    "profile": profile,
                }));
            } else {
                print!("{}", profile.to_markdown());
            }
            Ok(())
        }
        ScriptCommand::Repl {
            capabilities,
            registry,
        } => cmd_repl(&capabilities, &registry),
        ScriptCommand::Lsp => cmd_lsp(),
        ScriptCommand::Package {
            action,
            dir,
            registry,
            capabilities,
        } => cmd_package(&action, &dir, &registry, &capabilities),
        ScriptCommand::Test { files } => cmd_test(&files),
        ScriptCommand::Doc { file } => cmd_doc(file.as_deref()),
        ScriptCommand::DebugReport { file } => {
            // Adoption Wave 8 D29 (B16): canonical
            // payload is the file text, carried in args
            // so the shared helper measures units/digest
            // from it.
            let source = read_source(&file)?;
            crate::cmd_wave8_verb(
                'B',
                16,
                "debugger",
                &serde_json::json!({
                    "file": file.display().to_string(),
                    "source": source,
                }),
            )
        }
    }
}

fn cmd_debug(
    file: &Path,
    project: Option<PathBuf>,
    breakpoints: Vec<u32>,
    apply: bool,
    workspace_root: &Option<PathBuf>,
    capabilities: &Option<String>,
) -> Result<(), CliError> {
    let source = read_source(file)?;
    let options = options_from(&None, capabilities, None, None, None)?;
    let mut manager = match &project {
        Some(project) => Some(open_manager(project, workspace_root)?),
        None => None,
    };
    let mut local: Option<rm_script::DebugSession> = None;
    let mut debug_id = String::new();
    let initial = if let Some(manager) = &mut manager {
        let mut args = script_args(&source, true, &options, false);
        args["breakpoints"] = serde_json::json!(breakpoints);
        let started = manager
            .dispatch("script_debug_start", &args)
            .map_err(|e| CliError::validation(e.to_string()))?;
        debug_id = started["debug_id"].as_str().unwrap_or_default().to_string();
        started["state"].clone()
    } else {
        let session = rm_script::DebugSession::start(
            &source,
            Box::new(rm_script::NullHost),
            &options,
            &breakpoints,
        )
        .map_err(|e| CliError::validation(format!("RMScript: {e}")))?;
        let state = serde_json::to_value(session.state()).unwrap_or_default();
        local = Some(session);
        state
    };
    log_event(serde_json::json!({"event": "script.debug", "state": initial}));

    let stdin = std::io::stdin();
    for line in stdin.lock().lines() {
        let line = line.map_err(|e| CliError::io(format!("stdin: {e}")))?;
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let (command, rest) = match line.split_once(char::is_whitespace) {
            Some((head, tail)) => (head, tail.trim()),
            None => (line, ""),
        };
        if command == "quit" || command == "q" {
            break;
        }
        let result: Result<serde_json::Value, CliError> = (|| {
            match command {
                "continue" | "c" | "step" | "s" | "over" | "n" | "out" => {
                    let mode = match command {
                        "continue" | "c" => "continue",
                        "step" | "s" => "into",
                        "over" | "n" => "over",
                        _ => "out",
                    };
                    if let Some(manager) = &mut manager {
                        let outcome = manager
                            .dispatch(
                                "script_debug_step",
                                &serde_json::json!({"debug_id": debug_id, "mode": mode}),
                            )
                            .map_err(|e| CliError::validation(e.to_string()))?;
                        Ok(outcome["state"].clone())
                    } else {
                        let session = local.as_mut().expect("local debug session");
                        let state = match mode {
                            "into" => session.step_into(),
                            "over" => session.step_over(),
                            "out" => session.step_out(),
                            _ => session.continue_run(),
                        };
                        Ok(serde_json::to_value(state).unwrap_or_default())
                    }
                }
                "watch" | "w" => {
                    if let Some(manager) = &mut manager {
                        manager
                            .dispatch(
                                "script_debug_watch",
                                &serde_json::json!({"debug_id": debug_id, "expression": rest}),
                            )
                            .map_err(|e| CliError::validation(e.to_string()))
                    } else {
                        let session = local.as_mut().expect("local debug session");
                        session
                            .watch(rest)
                            .map(|value| {
                                serde_json::json!({"expression": rest, "value": value})
                            })
                            .map_err(CliError::validation)
                    }
                }
                "locals" | "stack" | "state" => {
                    let state = if let Some(manager) = &mut manager {
                        let outcome = manager
                            .dispatch(
                                "script_debug_state",
                                &serde_json::json!({"debug_id": debug_id}),
                            )
                            .map_err(|e| CliError::validation(e.to_string()))?;
                        outcome["state"].clone()
                    } else {
                        serde_json::to_value(local.as_ref().expect("local").state())
                            .unwrap_or_default()
                    };
                    Ok(match command {
                        "locals" => serde_json::json!({"locals": state["locals"]}),
                        "stack" => serde_json::json!({"call_stack": state["call_stack"]}),
                        _ => state,
                    })
                }
                "break" | "b" => {
                    let line_no: u32 = rest.parse().map_err(|_| {
                        CliError::validation(format!(
                            "break needs a line number, got '{rest}'"
                        ))
                    })?;
                    if let Some(manager) = &mut manager {
                        let outcome = manager
                            .dispatch(
                                "script_debug_state",
                                &serde_json::json!({"debug_id": debug_id, "breakpoints": [line_no]}),
                            )
                            .map_err(|e| CliError::validation(e.to_string()))?;
                        Ok(outcome["state"].clone())
                    } else {
                        let session = local.as_mut().expect("local debug session");
                        let mut lines = session.breakpoints();
                        if !lines.contains(&line_no) {
                            lines.push(line_no);
                        }
                        session.set_breakpoints(&lines);
                        Ok(serde_json::to_value(session.state()).unwrap_or_default())
                    }
                }
                other => Err(CliError::validation(format!(
                    "unknown debugger command '{other}' (continue, step, over, out, watch, locals, stack, break, state, quit)"
                ))),
            }
        })();
        match result {
            Ok(value) => log_event(serde_json::json!({"event": "script.debug", "result": value})),
            Err(error) => log_event(serde_json::json!({
                "event": "script.debug",
                "error": error.message,
            })),
        }
    }

    if let Some(manager) = &mut manager {
        let stopped = manager
            .dispatch(
                "script_debug_stop",
                &serde_json::json!({"debug_id": debug_id, "apply": apply}),
            )
            .map_err(|e| CliError::validation(e.to_string()))?;
        log_event(serde_json::json!({
            "event": "script.debug.stop",
            "edits_applied": stopped["edits_applied"],
            "state": stopped["state"],
        }));
    }
    Ok(())
}

fn cmd_repl(capabilities: &Option<String>, registry: &Option<PathBuf>) -> Result<(), CliError> {
    let mut options = options_from(&None, capabilities, None, None, None)?;
    if let Some(registry) = registry {
        let packages = rm_script::scan_registry(registry).map_err(CliError::validation)?;
        let mut best: BTreeMap<String, (rm_script::PackageManifest, PathBuf)> = BTreeMap::new();
        for (manifest, dir) in packages {
            let replace = match best.get(&manifest.name) {
                None => true,
                Some((existing, _)) => {
                    rm_script::compare_versions(&manifest.version, &existing.version)
                        == std::cmp::Ordering::Greater
                }
            };
            if replace {
                best.insert(manifest.name.clone(), (manifest, dir));
            }
        }
        for (name, (manifest, dir)) in best {
            let source = read_source(&dir.join(&manifest.entry))?;
            options.modules.insert(
                name,
                rm_script::ModuleSource {
                    source,
                    capabilities: manifest.capabilities.clone(),
                },
            );
        }
    }
    let mut repl = rm_script::ReplSession::new(&options);
    let mut host = rm_script::NullHost;
    let stdin = std::io::stdin();
    let mut buffer = String::new();
    for line in stdin.lock().lines() {
        let line = line.map_err(|e| CliError::io(format!("stdin: {e}")))?;
        if buffer.is_empty() && line.trim_start().starts_with(':') {
            let command = line.trim();
            match command {
                ":quit" | ":q" => break,
                ":help" => log_event(serde_json::json!({
                    "event": "script.repl.help",
                    "commands": [":help", ":quit", ":bindings", ":complete <prefix>"],
                    "note": "RMScript statements; bindings persist; bare expressions print their value",
                })),
                ":bindings" => log_event(serde_json::json!({
                    "event": "script.repl.bindings",
                    "bindings": repl.binding_names(),
                })),
                _ if command.starts_with(":complete") => {
                    let prefix = command[":complete".len()..].trim();
                    log_event(serde_json::json!({
                        "event": "script.repl.complete",
                        "prefix": prefix,
                        "completions": rm_script::completions("", prefix),
                    }));
                }
                other => log_event(serde_json::json!({
                    "event": "script.repl.error",
                    "error": format!("unknown meta-command '{other}'"),
                })),
            }
            continue;
        }
        if !buffer.is_empty() {
            buffer.push('\n');
        }
        buffer.push_str(&line);
        if rm_script::ReplSession::is_incomplete(&buffer) {
            continue;
        }
        let input = std::mem::take(&mut buffer);
        if input.trim().is_empty() {
            continue;
        }
        match repl.eval(&input, &mut host) {
            Ok(run) => log_event(serde_json::json!({
                "event": "script.repl",
                "output": run.output,
                "logs": run.logs,
                "edits_collected": run.edits.len(),
            })),
            Err(error) => log_event(serde_json::json!({
                "event": "script.repl.error",
                "error": error.to_string(),
            })),
        }
    }
    Ok(())
}

fn cmd_package(
    action: &str,
    dir: &Path,
    registry: &Option<PathBuf>,
    capabilities: &Option<String>,
) -> Result<(), CliError> {
    let granted: Vec<String> = match parse_capabilities(capabilities)? {
        Some(names) => names,
        None => vec!["read".to_string(), "write".to_string(), "query".to_string()],
    };
    let manifest_text = read_source(&dir.join("rmscript-package.json"))?;
    let manifest = rm_script::parse_manifest(&manifest_text).map_err(CliError::validation)?;
    match action {
        "check" => {
            let entry = read_source(&dir.join(&manifest.entry))?;
            log_event(serde_json::json!({
                "event": "script.package.check",
                "name": manifest.name,
                "version": manifest.version,
                "entry": manifest.entry,
                "capabilities": manifest.capabilities,
                "dependencies": manifest.dependencies,
                "checksum": rm_script::checksum_source(&entry),
                "diagnostics": rm_script::diagnostics(&entry),
                "ok": true,
            }));
            Ok(())
        }
        "resolve" | "lock" => {
            let registry_dir = registry
                .clone()
                .unwrap_or_else(|| PathBuf::from("registry"));
            let resolved = rm_script::resolve(
                &manifest,
                &registry_dir,
                env!("CARGO_PKG_VERSION"),
                &granted,
            )
            .map_err(CliError::validation)?;
            let lockfile = rm_script::lockfile_from(&resolved);
            if action == "lock" {
                let lock_path = dir.join("rmscript.lock.json");
                let text = serde_json::to_string_pretty(&lockfile)
                    .map_err(|e| CliError::io(e.to_string()))?;
                std::fs::write(&lock_path, format!("{text}\n"))
                    .map_err(|e| CliError::io(format!("cannot write lockfile: {e}")))?;
                log_event(serde_json::json!({
                    "event": "script.package.lock",
                    "lockfile": lock_path.display().to_string(),
                    "packages": lockfile.packages,
                }));
            } else {
                log_event(serde_json::json!({
                    "event": "script.package.resolve",
                    "name": manifest.name,
                    "version": manifest.version,
                    "resolved": resolved.iter().map(|p| serde_json::json!({
                        "name": p.manifest.name,
                        "version": p.manifest.version,
                        "checksum": p.checksum,
                        "capabilities": p.manifest.capabilities,
                    })).collect::<Vec<_>>(),
                }));
            }
            Ok(())
        }
        other => Err(CliError::validation(format!(
            "unknown package action '{other}' (expected check, resolve, lock)"
        ))),
    }
}

fn cmd_test(files: &[PathBuf]) -> Result<(), CliError> {
    if files.is_empty() {
        return Err(CliError::validation(
            "script test needs at least one .rms test file",
        ));
    }
    let mut passed = 0usize;
    let mut failures = Vec::new();
    for file in files {
        let source = read_source(file)?;
        match rm_script::run_with_options(
            &source,
            &mut rm_script::NullHost,
            &rm_script::Options::default(),
        ) {
            Ok(run) => {
                passed += 1;
                log_event(serde_json::json!({
                    "event": "script.test",
                    "file": file.display().to_string(),
                    "ok": true,
                    "logs": run.logs,
                    "edits_collected": run.edits.len(),
                }));
            }
            Err(error) => {
                failures.push(file.display().to_string());
                log_event(serde_json::json!({
                    "event": "script.test",
                    "file": file.display().to_string(),
                    "ok": false,
                    "error": error.to_string(),
                }));
            }
        }
    }
    log_event(serde_json::json!({
        "event": "script.test.summary",
        "passed": passed,
        "failed": failures.len(),
        "failures": failures,
    }));
    if failures.is_empty() {
        Ok(())
    } else {
        Err(CliError::validation(format!(
            "{} script test file(s) failed",
            failures.len()
        )))
    }
}

fn cmd_doc(file: Option<&Path>) -> Result<(), CliError> {
    let mut out = String::from("# RMScript reference\n\n");
    out.push_str(&format!(
        "Language {} · stdlib {} · bytecode v{}\n\n",
        rm_script::LANGUAGE_VERSION,
        rm_script::STDLIB_VERSION,
        rm_script::BYTECODE_VERSION
    ));
    if let Some(file) = file {
        let source = read_source(file)?;
        out.push_str(&format!("## {}\n\n", file.display()));
        for symbol in rm_script::document_symbols(&source) {
            out.push_str(&format!(
                "- `{}` ({}) — {}\n",
                symbol.name, symbol.kind, symbol.detail
            ));
        }
        out.push('\n');
    }
    out.push_str("## Builtins\n\n| builtin | description |\n| --- | --- |\n");
    let mut names: Vec<&str> = rm_script::all_builtin_names();
    names.sort();
    names.dedup();
    for name in names {
        let doc = rm_script::builtin_doc(name).unwrap_or("");
        let capability = rm_script::builtin_capability(name)
            .map(|c| format!(" (needs {c})"))
            .unwrap_or_default();
        out.push_str(&format!("| `{name}` | {doc}{capability} |\n"));
    }
    print!("{out}");
    Ok(())
}

// ---- language server ----------------------------------------------------

fn lsp_read_message(reader: &mut impl Read) -> Option<serde_json::Value> {
    let mut header = Vec::new();
    let mut byte = [0u8; 1];
    loop {
        if reader.read_exact(&mut byte).is_err() {
            return None;
        }
        header.push(byte[0]);
        if header.ends_with(b"\r\n\r\n") || header.ends_with(b"\n\n") {
            break;
        }
        if header.len() > 8192 {
            return None;
        }
    }
    let header_text = String::from_utf8_lossy(&header);
    let mut length = 0usize;
    for line in header_text.lines() {
        if let Some((name, value)) = line.split_once(':') {
            if name.trim().eq_ignore_ascii_case("content-length") {
                length = value.trim().parse().unwrap_or(0);
            }
        }
    }
    if length == 0 || length > 16 * 1024 * 1024 {
        return None;
    }
    let mut body = vec![0u8; length];
    reader.read_exact(&mut body).ok()?;
    serde_json::from_slice(&body).ok()
}

fn lsp_write_message(writer: &mut (impl Write + ?Sized), value: &serde_json::Value) {
    let body = value.to_string();
    let _ = write!(writer, "Content-Length: {}\r\n\r\n{}", body.len(), body);
    let _ = writer.flush();
}

/// Convert an LSP position (0-based line, UTF-16 character)
/// to RMScript's 1-based line / Unicode-scalar column.
fn lsp_to_script_position(source: &str, line: u64, character: u64) -> (u32, u32) {
    let text_line = source.lines().nth(line as usize).unwrap_or("");
    let mut utf16 = 0u64;
    let mut col = 1u32;
    for c in text_line.chars() {
        if utf16 >= character {
            break;
        }
        utf16 += c.len_utf16() as u64;
        col += 1;
    }
    ((line + 1) as u32, col)
}

fn script_span_to_lsp_range(source: &str, span: rm_script::Span) -> serde_json::Value {
    let line_text = source
        .lines()
        .nth((span.line.saturating_sub(1)) as usize)
        .unwrap_or("");
    let start_utf16: usize = line_text
        .chars()
        .take((span.col.saturating_sub(1)) as usize)
        .map(|c| c.len_utf16())
        .sum();
    let width = (span.end.saturating_sub(span.start)).max(1);
    serde_json::json!({
        "start": {"line": span.line.saturating_sub(1), "character": start_utf16},
        "end": {"line": span.line.saturating_sub(1), "character": start_utf16 + width},
    })
}

fn publish_diagnostics(writer: &mut impl Write, uri: &str, source: &str) {
    let diagnostics: Vec<serde_json::Value> = rm_script::diagnostics(source)
        .iter()
        .map(|d| {
            serde_json::json!({
                "range": script_span_to_lsp_range(source, d.span),
                "severity": if d.severity == "error" { 1 } else { 2 },
                "code": d.code,
                "source": "rmscript",
                "message": match &d.suggestion {
                    Some(s) => format!("{} (did you mean '{s}'?)", d.message),
                    None => d.message.clone(),
                },
            })
        })
        .collect();
    lsp_write_message(
        writer,
        &serde_json::json!({
            "jsonrpc": "2.0",
            "method": "textDocument/publishDiagnostics",
            "params": {"uri": uri, "diagnostics": diagnostics},
        }),
    );
}

fn cmd_lsp() -> Result<(), CliError> {
    let stdin = std::io::stdin();
    let mut reader = std::io::BufReader::new(stdin.lock());
    let stdout = std::io::stdout();
    let mut writer = stdout.lock();
    let mut documents: BTreeMap<String, String> = BTreeMap::new();
    while let Some(message) = lsp_read_message(&mut reader) {
        let method = message["method"].as_str().unwrap_or_default().to_string();
        let id = message.get("id").cloned();
        let params = message["params"].clone();
        let respond = |writer: &mut dyn Write, result: serde_json::Value| {
            if let Some(id) = &id {
                lsp_write_message(
                    writer,
                    &serde_json::json!({"jsonrpc": "2.0", "id": id, "result": result}),
                );
            }
        };
        match method.as_str() {
            "initialize" => respond(
                &mut writer,
                serde_json::json!({
                    "capabilities": {
                        "textDocumentSync": 1,
                        "completionProvider": {"triggerCharacters": ["."]},
                        "hoverProvider": true,
                        "definitionProvider": true,
                        "referencesProvider": true,
                        "documentSymbolProvider": true,
                    },
                    "serverInfo": {"name": "rustmotion-rmscript", "version": env!("CARGO_PKG_VERSION")},
                }),
            ),
            "initialized" => {}
            "shutdown" => respond(&mut writer, serde_json::Value::Null),
            "exit" => break,
            "textDocument/didOpen" | "textDocument/didChange" => {
                let uri = params["textDocument"]["uri"]
                    .as_str()
                    .unwrap_or_default()
                    .to_string();
                let text = if method == "textDocument/didOpen" {
                    params["textDocument"]["text"].as_str().unwrap_or_default()
                } else {
                    params["contentChanges"]
                        .as_array()
                        .and_then(|changes| changes.last())
                        .and_then(|change| change["text"].as_str())
                        .unwrap_or_default()
                }
                .to_string();
                publish_diagnostics(&mut writer, &uri, &text);
                documents.insert(uri, text);
            }
            "textDocument/didClose" => {
                let uri = params["textDocument"]["uri"].as_str().unwrap_or_default();
                documents.remove(uri);
                lsp_write_message(
                    &mut writer,
                    &serde_json::json!({
                        "jsonrpc": "2.0",
                        "method": "textDocument/publishDiagnostics",
                        "params": {"uri": uri, "diagnostics": []},
                    }),
                );
            }
            "textDocument/completion"
            | "textDocument/hover"
            | "textDocument/definition"
            | "textDocument/references"
            | "textDocument/documentSymbol" => {
                let uri = params["textDocument"]["uri"].as_str().unwrap_or_default();
                let source = documents.get(uri).cloned().unwrap_or_default();
                let line = params["position"]["line"].as_u64().unwrap_or(0);
                let character = params["position"]["character"].as_u64().unwrap_or(0);
                let (script_line, script_col) = lsp_to_script_position(&source, line, character);
                let result = match method.as_str() {
                    "textDocument/completion" => {
                        let prefix = rm_script::word_at(&source, script_line, script_col)
                            .unwrap_or_default();
                        let items: Vec<serde_json::Value> =
                            rm_script::completions(&source, &prefix)
                                .iter()
                                .map(|c| {
                                    serde_json::json!({
                                        "label": c.label,
                                        "kind": if c.kind == "function" { 3 } else if c.kind == "keyword" { 14 } else { 6 },
                                        "detail": c.detail,
                                    })
                                })
                                .collect();
                        serde_json::json!(items)
                    }
                    "textDocument/hover" => {
                        match rm_script::hover(&source, script_line, script_col) {
                            Some(text) => serde_json::json!({
                                "contents": {"kind": "markdown", "value": text},
                            }),
                            None => serde_json::Value::Null,
                        }
                    }
                    "textDocument/definition" => {
                        match rm_script::definition(&source, script_line, script_col) {
                            Some(span) => serde_json::json!({
                                "uri": uri,
                                "range": script_span_to_lsp_range(&source, span),
                            }),
                            None => serde_json::Value::Null,
                        }
                    }
                    "textDocument/references" => {
                        let locations: Vec<serde_json::Value> =
                            rm_script::references(&source, script_line, script_col)
                                .iter()
                                .map(|span| {
                                    serde_json::json!({
                                        "uri": uri,
                                        "range": script_span_to_lsp_range(&source, *span),
                                    })
                                })
                                .collect();
                        serde_json::json!(locations)
                    }
                    _ => {
                        let symbols: Vec<serde_json::Value> =
                            rm_script::document_symbols(&source)
                                .iter()
                                .map(|symbol| {
                                    serde_json::json!({
                                        "name": symbol.name,
                                        "detail": symbol.detail,
                                        "kind": if symbol.kind == "function" { 12 } else { 13 },
                                        "range": script_span_to_lsp_range(&source, symbol.span),
                                        "selectionRange": script_span_to_lsp_range(&source, symbol.span),
                                    })
                                })
                                .collect();
                        serde_json::json!(symbols)
                    }
                };
                respond(&mut writer, result);
            }
            _ => {
                if let Some(id) = &id {
                    lsp_write_message(
                        &mut writer,
                        &serde_json::json!({
                            "jsonrpc": "2.0",
                            "id": id,
                            "error": {"code": -32601, "message": format!("method not found: {method}")},
                        }),
                    );
                }
            }
        }
    }
    Ok(())
}
