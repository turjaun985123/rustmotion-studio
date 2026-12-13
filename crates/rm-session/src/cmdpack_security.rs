//! Phase C: session/MCP/CLI surface for the security pack
//! (`security_*` models in this crate; domain H security slice).
//! Inspect pairs classify actions, check path confinement, scan
//! untrusted content and redact secrets. The one apply command
//! records a capability-grant *plan*; granting itself stays with
//! the integrator/server config, never with a session command
//! silently widening its own scope.

use serde_json::{json, Value};

use crate::cmdpack_common::{
    apply_envelope, arg, inspect_envelope, invalid, opt_str, req_str, spec_for, str_array,
    unknown_command, ArgKind, PackSpec,
};
use crate::registry::{ApprovalClass, CapabilityClass, JournalExclusion};
use crate::security_audit::classify;
use crate::security_capability::path_is_within;
use crate::security_injection::{disposition, scan_untrusted, ContentOrigin};
use crate::security_paths::{is_within_allowlist, normalize_relative};
use crate::security_redact::{contains_secret, redact_json, redact_text, scan_text};
use crate::SessionResult;

const READ: CapabilityClass = CapabilityClass::Read;
const RO: Option<JournalExclusion> = Some(JournalExclusion::ReadOnly);

pub const SPECS: &[PackSpec] = &[
    PackSpec {
        name: "security_action_inspect", pack: "security", category: "security",
        mutating: false, journaled: false, capability: READ,
        approval: ApprovalClass::None, confirm_arg: None, journal_exclusion: RO,
        description: "Classify command/action names by audit sensitivity (routine|sensitive|critical); unknown destructive-looking actions fail safe to sensitive",
        cli: &["security-action", "inspect"],
        args: &[arg("actions", ArgKind::Arr, true, "Action/command names")],
    },
    PackSpec {
        name: "security_path_inspect", pack: "security", category: "security",
        mutating: false, journaled: false, capability: READ,
        approval: ApprovalClass::None, confirm_arg: None, journal_exclusion: RO,
        description: "Normalize a workspace-relative path and check it against an allowlist of prefixes; reports the exact path problem when rejected",
        cli: &["security-path", "inspect"],
        args: &[
            arg("path", ArgKind::Str, true, "Workspace-relative path"),
            arg("allowlist", ArgKind::Arr, false, "Allowed normalized prefixes"),
        ],
    },
    PackSpec {
        name: "security_content_inspect", pack: "security", category: "security",
        mutating: false, journaled: false, capability: READ,
        approval: ApprovalClass::None, confirm_arg: None, journal_exclusion: RO,
        description: "Scan untrusted content by origin (human|project_file|asset|script|network) for injection signals and return its disposition",
        cli: &["security-content", "inspect"],
        args: &[
            arg("text", ArgKind::Str, true, "Content to scan"),
            arg("origin", ArgKind::Str, false, "human|project_file|asset|script|network (default network)"),
        ],
    },
    PackSpec {
        name: "security_redact_inspect", pack: "security", category: "security",
        mutating: false, journaled: false, capability: READ,
        approval: ApprovalClass::None, confirm_arg: None, journal_exclusion: RO,
        description: "Redact secret shapes from text or a JSON value and report finding kinds (never the secret values)",
        cli: &["security-redact", "inspect"],
        args: &[
            arg("text", ArgKind::Str, false, "Text to redact"),
            arg("value", ArgKind::Obj, false, "JSON object to redact"),
        ],
    },
    PackSpec {
        name: "security_grant_apply", pack: "security", category: "security",
        mutating: true, journaled: true, capability: CapabilityClass::Write,
        approval: ApprovalClass::Destructive, confirm_arg: Some("confirm_grant"),
        journal_exclusion: None,
        description: "Plan a scoped capability grant (capability + path prefix) for integrator/server application; confirm_grant required, prefix must normalize inside the workspace",
        cli: &["security-grant", "apply"],
        args: &[
            arg("capability", ArgKind::Str, true, "read|write|export"),
            arg("path_prefix", ArgKind::Str, true, "Workspace-relative prefix the grant covers"),
            arg("confirm_grant", ArgKind::Bool, false, "Confirm the grant plan"),
        ],
    },
];

fn parse_origin(text: Option<&str>) -> SessionResult<ContentOrigin> {
    match text.unwrap_or("network") {
        "human" => Ok(ContentOrigin::Human),
        "project_file" => Ok(ContentOrigin::ProjectFile),
        "asset" => Ok(ContentOrigin::Asset),
        "script" => Ok(ContentOrigin::Script),
        "network" => Ok(ContentOrigin::Network),
        other => Err(invalid(format!("unknown origin '{other}'"))
            .hint("human|project_file|asset|script|network")),
    }
}

pub fn handle(name: &str, args: &Value) -> SessionResult<Value> {
    let spec = spec_for(SPECS, name).ok_or_else(|| unknown_command("security", SPECS, name))?;
    match name {
        "security_action_inspect" => {
            spec.check_args(args)?;
            let actions = str_array(args, "actions")?;
            if actions.is_empty() {
                return Err(invalid("actions must not be empty"));
            }
            Ok(inspect_envelope(
                spec,
                json!({"actions": actions.iter().map(|a| json!({
                    "action": a,
                    "sensitivity": format!("{:?}", classify(a)).to_ascii_lowercase(),
                })).collect::<Vec<_>>()}),
            ))
        }
        "security_path_inspect" => {
            spec.check_args(args)?;
            let path = req_str(args, "path")?;
            let allowlist = str_array(args, "allowlist")?;
            let allow_refs: Vec<&str> = allowlist.iter().map(String::as_str).collect();
            let report = match normalize_relative(path) {
                Ok(normalized) => json!({
                    "ok": true,
                    "normalized": normalized,
                    "within_allowlist": allow_refs.is_empty()
                        || is_within_allowlist(&normalized, &allow_refs),
                    "within_prefix": allow_refs.first()
                        .map(|p| path_is_within(p, &normalized)),
                }),
                Err(problem) => json!({"ok": false, "problem": format!("{problem:?}")}),
            };
            Ok(inspect_envelope(spec, report))
        }
        "security_content_inspect" => {
            spec.check_args(args)?;
            let text = req_str(args, "text")?;
            let origin = parse_origin(opt_str(args, "origin"))?;
            let signals = scan_untrusted(text);
            Ok(inspect_envelope(
                spec,
                json!({
                    "origin": format!("{origin:?}"),
                    "signal_count": signals.len(),
                    "signals": signals.iter().map(|s| format!("{s:?}")).collect::<Vec<_>>(),
                    "disposition": format!("{:?}", disposition(origin, text)),
                }),
            ))
        }
        "security_redact_inspect" => {
            spec.check_args(args)?;
            let text = opt_str(args, "text");
            let value = args.get("value");
            if text.is_none() && value.is_none() {
                return Err(invalid("provide text and/or value to redact"));
            }
            Ok(inspect_envelope(
                spec,
                json!({
                    "redacted_text": text.map(redact_text),
                    "contains_secret": text.map(contains_secret),
                    "finding_count": text.map(|t| scan_text(t).len()),
                    "redacted_value": value.map(redact_json),
                }),
            ))
        }
        "security_grant_apply" => {
            let dry_run = spec.check_apply(args)?;
            let capability = req_str(args, "capability")?;
            if !matches!(capability, "read" | "write" | "export") {
                return Err(
                    invalid(format!("unknown capability '{capability}'")).hint("read|write|export")
                );
            }
            let prefix = req_str(args, "path_prefix")?;
            let normalized = normalize_relative(prefix).map_err(|p| {
                invalid(format!("path_prefix rejected: {p:?}"))
                    .hint("grants cover workspace-relative prefixes only")
            })?;
            Ok(apply_envelope(
                spec,
                dry_run,
                vec![json!({
                    "op": "grant_capability",
                    "capability": capability,
                    "path_prefix": normalized,
                    "applied_by": "integrator_or_server_config",
                })],
                json!({"sensitivity": format!("{:?}", classify("security_grant_apply"))
                    .to_ascii_lowercase()}),
            ))
        }
        _ => Err(unknown_command("security", SPECS, name)),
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
    fn classify_and_path_inspect() {
        let out = handle(
            "security_action_inspect",
            &json!({"actions": ["project_state", "plugin_run"]}),
        )
        .unwrap();
        assert_eq!(out["report"]["actions"][0]["action"], "project_state");
        let ok = handle(
            "security_path_inspect",
            &json!({"path": "assets/hero.glb", "allowlist": ["assets"]}),
        )
        .unwrap();
        assert_eq!(ok["report"]["ok"], true);
        assert_eq!(ok["report"]["within_allowlist"], true);
        let escape = handle("security_path_inspect", &json!({"path": "../secret"})).unwrap();
        assert_eq!(escape["report"]["ok"], false);
    }

    #[test]
    fn grant_requires_confirm_and_confined_prefix() {
        assert!(handle(
            "security_grant_apply",
            &json!({"capability": "write", "path_prefix": "assets"})
        )
        .is_err());
        let out = handle(
            "security_grant_apply",
            &json!({"capability": "write", "path_prefix": "assets",
                    "confirm_grant": true, "dry_run": true}),
        )
        .unwrap();
        assert_eq!(out["effects"][0]["op"], "grant_capability");
        assert!(handle(
            "security_grant_apply",
            &json!({"capability": "write", "path_prefix": "../etc",
                    "confirm_grant": true})
        )
        .is_err());
    }
}
