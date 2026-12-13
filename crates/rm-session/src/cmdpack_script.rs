//! Phase C: session/MCP/CLI surface for the script pack
//! (`rm-script::pack_*`, domain B). Existing `script_run` /
//! `script_compile` / debug commands are not re-claimed; these
//! surface the pack layer: builtin capability inventory,
//! compile-without-run bytecode inspection, and sandbox grant
//! planning. Nothing here executes RMScript.

use serde_json::{json, Value};

use crate::cmdpack_common::{
    apply_envelope, arg, inspect_envelope, invalid, opt_bool, spec_for, str_array, unknown_command,
    ArgKind, PackSpec,
};
use crate::registry::{ApprovalClass, CapabilityClass, JournalExclusion};
use crate::SessionResult;
use rm_script::pack_compiler::is_pure_builtin;
use rm_script::pack_types::{is_keyword, is_valid_identifier};
use rm_script::{all_builtin_names, builtin_capability, compile, disassemble, BYTECODE_VERSION};

const READ: CapabilityClass = CapabilityClass::Read;
const RO: Option<JournalExclusion> = Some(JournalExclusion::ReadOnly);

/// Sandbox capabilities (rm-script::pack_sandbox::Capability
/// names: import, query.state, write.scene, export.render,
/// network, fs.read, process, env, ...) that mutate or leave
/// the sandbox and therefore demand confirmation to grant.
const CONFIRM_CAPABILITIES: &[&str] = &[
    "write.scene",
    "write.timeline",
    "export.render",
    "export.file",
    "network",
    "fs.write",
    "process",
];

pub const SPECS: &[PackSpec] = &[
    PackSpec {
        name: "script_pack_builtins_inspect", pack: "script", category: "script",
        mutating: false, journaled: false, capability: READ,
        approval: ApprovalClass::None, confirm_arg: None, journal_exclusion: RO,
        description: "RMScript builtin inventory with capability class and purity per builtin (pack compiler model)",
        cli: &["script-pack-builtins", "inspect"],
        args: &[arg("filter", ArgKind::Str, false, "Substring filter on builtin names")],
    },
    PackSpec {
        name: "script_pack_compile_inspect", pack: "script", category: "script",
        mutating: false, journaled: false, capability: READ,
        approval: ApprovalClass::None, confirm_arg: None, journal_exclusion: RO,
        description: "Compile RMScript to bytecode without running it; report bytecode version and disassembly size, or the parse error",
        cli: &["script-pack-compile", "inspect"],
        args: &[arg("source", ArgKind::Str, true, "RMScript source")],
    },
    PackSpec {
        name: "script_pack_names_inspect", pack: "script", category: "script",
        mutating: false, journaled: false, capability: READ,
        approval: ApprovalClass::None, confirm_arg: None, journal_exclusion: RO,
        description: "Check candidate identifiers against RMScript keyword/identifier rules (pack types model)",
        cli: &["script-pack-names", "inspect"],
        args: &[arg("names", ArgKind::Arr, true, "Candidate identifiers")],
    },
    PackSpec {
        name: "script_pack_sandbox_apply", pack: "script", category: "script",
        mutating: true, journaled: true, capability: CapabilityClass::Write,
        approval: ApprovalClass::Destructive, confirm_arg: Some("confirm_sandbox"),
        journal_exclusion: None,
        description: "Plan a sandbox capability grant for a script package (effect plan: grant_script_capabilities); write capabilities require confirm_sandbox",
        cli: &["script-pack-sandbox", "apply"],
        args: &[
            arg("package", ArgKind::Str, true, "Script package identifier"),
            arg("capabilities", ArgKind::Arr, true, "Sandbox capabilities to grant"),
            arg("confirm_sandbox", ArgKind::Bool, false, "Confirm write-capable grant"),
        ],
    },
];

pub fn handle(name: &str, args: &Value) -> SessionResult<Value> {
    let spec = spec_for(SPECS, name).ok_or_else(|| unknown_command("script", SPECS, name))?;
    match name {
        "script_pack_builtins_inspect" => {
            spec.check_args(args)?;
            let filter = args.get("filter").and_then(Value::as_str).unwrap_or("");
            let builtins: Vec<Value> = all_builtin_names()
                .iter()
                .filter(|n| filter.is_empty() || n.contains(filter))
                .map(|n| {
                    json!({
                        "name": n,
                        "capability": builtin_capability(n),
                        "pure": is_pure_builtin(n),
                    })
                })
                .collect();
            Ok(inspect_envelope(
                spec,
                json!({"count": builtins.len(), "builtins": builtins}),
            ))
        }
        "script_pack_compile_inspect" => {
            spec.check_args(args)?;
            let source = crate::cmdpack_common::req_str(args, "source")?;
            match compile(source) {
                Ok(chunk) => {
                    let listing = disassemble(&chunk);
                    Ok(inspect_envelope(
                        spec,
                        json!({
                            "ok": true,
                            "bytecode_version": BYTECODE_VERSION,
                            "disassembly_lines": listing.lines().count(),
                            "executed": false,
                        }),
                    ))
                }
                Err(e) => Ok(inspect_envelope(
                    spec,
                    json!({"ok": false, "error": e.to_string(), "executed": false}),
                )),
            }
        }
        "script_pack_names_inspect" => {
            spec.check_args(args)?;
            let names = str_array(args, "names")?;
            Ok(inspect_envelope(
                spec,
                json!({"names": names.iter().map(|n| json!({
                    "name": n,
                    "valid_identifier": is_valid_identifier(n),
                    "keyword": is_keyword(n),
                    "usable": is_valid_identifier(n) && !is_keyword(n),
                })).collect::<Vec<_>>()}),
            ))
        }
        "script_pack_sandbox_apply" => {
            spec.check_args(args)?;
            let dry_run = opt_bool(args, "dry_run", false);
            let package = crate::cmdpack_common::req_str(args, "package")?;
            let capabilities = str_array(args, "capabilities")?;
            if capabilities.is_empty() {
                return Err(invalid("capabilities must not be empty"));
            }
            let mut write_capable = false;
            for cap in &capabilities {
                match rm_script::pack_sandbox::Capability::from_name(cap) {
                    Some(parsed) => {
                        write_capable |= CONFIRM_CAPABILITIES.contains(&parsed.name());
                    }
                    None => {
                        return Err(invalid(format!("unknown sandbox capability '{cap}'"))
                            .hint("import|query.state|query.scene|query.timeline|write.scene|write.timeline|export.render|export.file|network|fs.read|fs.write|process|env"));
                    }
                }
            }
            if write_capable && !opt_bool(args, "confirm_sandbox", false) {
                return Err(crate::StructuredError::new(
                    "confirmation_required",
                    "write-capable sandbox grant requires confirm_sandbox=true",
                ));
            }
            Ok(apply_envelope(
                spec,
                dry_run,
                vec![json!({
                    "op": "grant_script_capabilities",
                    "package": package,
                    "capabilities": capabilities,
                    "write_capable": write_capable,
                })],
                json!({}),
            ))
        }
        _ => Err(unknown_command("script", SPECS, name)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn specs_are_wireable() {
        for spec in SPECS {
            assert!(
                spec.validate().is_empty(),
                "{}: {:?}",
                spec.name,
                spec.validate()
            );
        }
    }

    #[test]
    fn builtins_compile_and_names() {
        let out = handle("script_pack_builtins_inspect", &json!({})).unwrap();
        assert!(out["report"]["count"].as_u64().unwrap() > 0);
        let compiled = handle(
            "script_pack_compile_inspect",
            &json!({"source": "let x = 1;"}),
        )
        .unwrap();
        assert_eq!(compiled["report"]["executed"], false);
        let names = handle(
            "script_pack_names_inspect",
            &json!({"names": ["hero", "9bad"]}),
        )
        .unwrap();
        assert_eq!(names["report"]["names"][1]["usable"], false);
    }

    #[test]
    fn sandbox_write_grant_needs_confirm() {
        assert!(handle(
            "script_pack_sandbox_apply",
            &json!({"package": "pkg", "capabilities": ["write.scene"]})
        )
        .is_err());
        let out = handle(
            "script_pack_sandbox_apply",
            &json!({"package": "pkg", "capabilities": ["query.scene"], "dry_run": true}),
        )
        .unwrap();
        assert_eq!(out["effects"][0]["write_capable"], false);
    }
}
