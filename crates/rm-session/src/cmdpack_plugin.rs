//! Phase C: session/MCP/CLI surface for the plugin pack
//! (`rm-plugin`, domain H06/H07 + WS19). The Wave 5 subprocess
//! host commands (`plugins_list`, `plugin_enable/disable/run`)
//! already exist and are not re-claimed; these are the typed
//! SDK-layer commands above it: manifest inspection, lifecycle
//! transitions, capability grants. `rm-session` does not
//! depend on `rm-plugin`, so validation mirrors the manifest /
//! capability / lifecycle vocabulary in JSON; the integrator
//! may add the dependency and swap in the model calls.
//! Deny-by-default and declared ≠ granted ≠ used are enforced
//! here: a grant plan only ever covers declared capabilities,
//! and widening a grant is escalation needing confirmation.

use serde_json::{json, Value};

use crate::cmdpack_common::{
    apply_envelope, arg, inspect_envelope, invalid, opt_bool, req_str, spec_for, str_array,
    unknown_command, ArgKind, PackSpec,
};
use crate::registry::{ApprovalClass, CapabilityClass, JournalExclusion};
use crate::SessionResult;

const READ: CapabilityClass = CapabilityClass::Read;
const RO: Option<JournalExclusion> = Some(JournalExclusion::ReadOnly);

/// Capability vocabulary mirrored from `rm-plugin::capability`
/// with a coarse risk class for grant decisions.
const CAPABILITIES: &[(&str, &str)] = &[
    ("fs_read", "medium"),
    ("fs_write", "high"),
    ("network", "high"),
    ("editor", "medium"),
    ("render", "medium"),
    ("asset", "low"),
    ("agent", "high"),
    ("script", "high"),
    ("spawn", "critical"),
    ("clipboard", "medium"),
];

/// Lifecycle states mirrored from `rm-plugin::lifecycle`.
const STATES: &[&str] = &[
    "installed",
    "enabled",
    "disabled",
    "quarantined",
    "revoked",
    "uninstalled",
];

pub const SPECS: &[PackSpec] = &[
    PackSpec {
        name: "plugin_manifest_inspect", pack: "plugin", category: "plugin",
        mutating: false, journaled: false, capability: READ,
        approval: ApprovalClass::None, confirm_arg: None, journal_exclusion: RO,
        description: "Validate a plugin manifest v2 shape (publisher-namespaced id, kind, declared capabilities with risk) without installing anything",
        cli: &["plugin-manifest", "inspect"],
        args: &[
            arg("id", ArgKind::Str, true, "Publisher-namespaced id, e.g. acme.subtitle-lint"),
            arg("kind", ArgKind::Str, true, "declarative|asset_importer|agent_tool|render_pass|template_pack|subprocess"),
            arg("capabilities", ArgKind::Arr, false, "Declared capabilities"),
            arg("version", ArgKind::Str, false, "SemVer version"),
        ],
    },
    PackSpec {
        name: "plugin_lifecycle_apply", pack: "plugin", category: "plugin",
        mutating: true, journaled: true, capability: CapabilityClass::Write,
        approval: ApprovalClass::Destructive, confirm_arg: Some("confirm_lifecycle"),
        journal_exclusion: None,
        description: "Plan a plugin lifecycle transition (enable|disable|quarantine|revoke|uninstall); revoke/uninstall require confirm_lifecycle, revoked is terminal except uninstall",
        cli: &["plugin-lifecycle", "apply"],
        args: &[
            arg("id", ArgKind::Str, true, "Plugin id"),
            arg("from_state", ArgKind::Str, true, "installed|enabled|disabled|quarantined|revoked|uninstalled"),
            arg("action", ArgKind::Str, true, "enable|disable|quarantine|revoke|uninstall"),
            arg("confirm_lifecycle", ArgKind::Bool, false, "Confirm revoke/uninstall"),
        ],
    },
    PackSpec {
        name: "plugin_grant_apply", pack: "plugin", category: "plugin",
        mutating: true, journaled: true, capability: CapabilityClass::Write,
        approval: ApprovalClass::Destructive, confirm_arg: Some("confirm_grant"),
        journal_exclusion: None,
        description: "Plan a capability grant for a plugin; only declared capabilities may be granted, high/critical risk or escalation beyond current grants requires confirm_grant",
        cli: &["plugin-grant", "apply"],
        args: &[
            arg("id", ArgKind::Str, true, "Plugin id"),
            arg("declared", ArgKind::Arr, true, "Capabilities the manifest declares"),
            arg("grant", ArgKind::Arr, true, "Capabilities to grant"),
            arg("current_grants", ArgKind::Arr, false, "Capabilities already granted"),
            arg("confirm_grant", ArgKind::Bool, false, "Confirm high-risk/escalating grant"),
        ],
    },
];

fn validate_plugin_id(id: &str) -> SessionResult<()> {
    // Publisher-namespaced: `publisher.name`, lowercase slug parts.
    let parts: Vec<&str> = id.split('.').collect();
    let slug = |s: &str| {
        !s.is_empty()
            && s.chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
            && !s.starts_with('-')
            && !s.ends_with('-')
    };
    if parts.len() != 2 || !parts.iter().all(|p| slug(p)) {
        return Err(invalid(format!(
            "plugin id '{id}' is not publisher-namespaced (publisher.name)"
        )));
    }
    Ok(())
}

fn capability_risk(capability: &str) -> Option<&'static str> {
    CAPABILITIES
        .iter()
        .find(|(name, _)| *name == capability)
        .map(|(_, risk)| *risk)
}

pub fn handle(name: &str, args: &Value) -> SessionResult<Value> {
    let spec = spec_for(SPECS, name).ok_or_else(|| unknown_command("plugin", SPECS, name))?;
    match name {
        "plugin_manifest_inspect" => {
            spec.check_args(args)?;
            let id = req_str(args, "id")?;
            validate_plugin_id(id)?;
            let kind = req_str(args, "kind")?;
            if !matches!(
                kind,
                "declarative"
                    | "asset_importer"
                    | "agent_tool"
                    | "render_pass"
                    | "template_pack"
                    | "subprocess"
            ) {
                return Err(invalid(format!("unknown plugin kind '{kind}'")));
            }
            let declared = str_array(args, "capabilities")?;
            let mut caps = Vec::new();
            for cap in &declared {
                let risk = capability_risk(cap)
                    .ok_or_else(|| invalid(format!("unknown capability '{cap}'")))?;
                caps.push(json!({"capability": cap, "risk": risk}));
            }
            Ok(inspect_envelope(
                spec,
                json!({
                    "id": id, "kind": kind,
                    "version": args.get("version").and_then(Value::as_str),
                    "declared_capabilities": caps,
                    "granted": [],
                    "note": "declared is not granted; grant via plugin_grant_apply",
                }),
            ))
        }
        "plugin_lifecycle_apply" => {
            spec.check_args(args)?;
            let dry_run = opt_bool(args, "dry_run", false);
            let id = req_str(args, "id")?;
            validate_plugin_id(id)?;
            let from = req_str(args, "from_state")?;
            if !STATES.contains(&from) {
                return Err(invalid(format!("unknown lifecycle state '{from}'")));
            }
            let action = req_str(args, "action")?;
            let to = match (from, action) {
                ("installed" | "disabled", "enable") => "enabled",
                ("enabled", "disable") => "disabled",
                ("enabled" | "disabled" | "installed", "quarantine") => "quarantined",
                ("quarantined", "disable") => "disabled",
                (_, "revoke") if from != "revoked" && from != "uninstalled" => "revoked",
                (_, "uninstall") if from != "uninstalled" => "uninstalled",
                _ => {
                    return Err(
                        invalid(format!("transition {from} --{action}--> is not allowed"))
                            .hint("revoked is terminal except uninstall; uninstalled is terminal"),
                    );
                }
            };
            if matches!(action, "revoke" | "uninstall")
                && !opt_bool(args, "confirm_lifecycle", false)
            {
                return Err(crate::StructuredError::new(
                    "confirmation_required",
                    format!("plugin {action} requires confirm_lifecycle=true"),
                ));
            }
            Ok(apply_envelope(
                spec,
                dry_run,
                vec![json!({
                    "op": "plugin_lifecycle", "id": id,
                    "from_state": from, "to_state": to, "action": action,
                    "auto_enable": false,
                })],
                json!({}),
            ))
        }
        "plugin_grant_apply" => {
            spec.check_args(args)?;
            let dry_run = opt_bool(args, "dry_run", false);
            let id = req_str(args, "id")?;
            validate_plugin_id(id)?;
            let declared = str_array(args, "declared")?;
            let grant = str_array(args, "grant")?;
            let current = str_array(args, "current_grants")?;
            if grant.is_empty() {
                return Err(invalid("grant must name at least one capability"));
            }
            let mut risky = false;
            let mut escalation = false;
            for cap in &grant {
                let risk = capability_risk(cap)
                    .ok_or_else(|| invalid(format!("unknown capability '{cap}'")))?;
                if !declared.iter().any(|d| d == cap) {
                    return Err(invalid(format!(
                        "capability '{cap}' is not declared by the manifest (deny by default)"
                    )));
                }
                if matches!(risk, "high" | "critical") {
                    risky = true;
                }
                if !current.iter().any(|c| c == cap) {
                    escalation = true;
                }
            }
            if (risky || escalation) && !opt_bool(args, "confirm_grant", false) {
                return Err(crate::StructuredError::new(
                    "confirmation_required",
                    "high-risk or escalating grant requires confirm_grant=true",
                )
                .hint("declared is not granted; widening grants is re-approved"));
            }
            Ok(apply_envelope(
                spec,
                dry_run,
                vec![json!({
                    "op": "grant_plugin_capabilities", "id": id,
                    "grant": grant, "escalation": escalation,
                })],
                json!({"risky": risky}),
            ))
        }
        _ => Err(unknown_command("plugin", SPECS, name)),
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
    fn manifest_inspect_and_id_rules() {
        let out = handle(
            "plugin_manifest_inspect",
            &json!({"id": "acme.subtitle-lint", "kind": "declarative",
                    "capabilities": ["asset", "editor"]}),
        )
        .unwrap();
        assert_eq!(out["report"]["declared_capabilities"][0]["risk"], "low");
        assert!(handle(
            "plugin_manifest_inspect",
            &json!({"id": "NoNamespace", "kind": "declarative"})
        )
        .is_err());
    }

    #[test]
    fn lifecycle_and_grant_gates() {
        let out = handle(
            "plugin_lifecycle_apply",
            &json!({"id": "acme.x", "from_state": "installed",
                    "action": "enable", "dry_run": true}),
        )
        .unwrap();
        assert_eq!(out["effects"][0]["to_state"], "enabled");
        assert!(handle(
            "plugin_lifecycle_apply",
            &json!({"id": "acme.x", "from_state": "revoked", "action": "enable"})
        )
        .is_err());
        // Undeclared capability: deny by default even with confirm.
        assert!(handle(
            "plugin_grant_apply",
            &json!({"id": "acme.x", "declared": ["asset"], "grant": ["spawn"],
                    "confirm_grant": true})
        )
        .is_err());
        // Declared low-risk already-granted: no confirm needed.
        let ok = handle(
            "plugin_grant_apply",
            &json!({"id": "acme.x", "declared": ["asset"], "grant": ["asset"],
                    "current_grants": ["asset"], "dry_run": true}),
        )
        .unwrap();
        assert_eq!(ok["effects"][0]["escalation"], false);
    }
}
