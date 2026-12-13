//! Phase D writer 2: grant/lifecycle actuators (security,
//! plugin, script sandbox, trust license). Grants land in
//! session state as the authority a host enforces; recording a
//! grant here never claims the sandbox/OS enforced it.

use serde_json::{json, Value};

use crate::actuator_common::{
    blocked, effect_obj, req_bool, req_str, req_str_set, EffectActuation, Inverse,
    LicenseDecisionState, PackState, PluginState, ScriptGrantState, SecurityGrantState,
};
use crate::security_paths::normalize_relative;
use crate::SessionResult;
use rm_core::trust_license::{classify, LicenseClass};

const PLUGIN_CAPABILITIES: &[&str] = &[
    "fs_read",
    "fs_write",
    "network",
    "editor",
    "render",
    "asset",
    "agent",
    "script",
    "spawn",
    "clipboard",
];

const PLUGIN_STATES: &[&str] = &[
    "installed",
    "enabled",
    "disabled",
    "quarantined",
    "revoked",
    "uninstalled",
];

/// Mirror of `cmdpack_script::CONFIRM_CAPABILITIES`: granting
/// any of these makes the package write-capable.
const SCRIPT_WRITE_CAPABILITIES: &[&str] = &[
    "write.scene",
    "write.timeline",
    "export.render",
    "export.file",
    "network",
    "fs.write",
    "process",
];

fn validate_plugin_id(id: &str) -> SessionResult<()> {
    let parts: Vec<&str> = id.split('.').collect();
    let slug = |s: &str| {
        !s.is_empty()
            && s.chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
            && !s.starts_with('-')
            && !s.ends_with('-')
    };
    if parts.len() != 2 || !parts.iter().all(|p| slug(p)) {
        return Err(blocked(format!(
            "plugin id '{id}' is not publisher-namespaced (publisher.name)"
        )));
    }
    Ok(())
}

pub fn grant_capability(effect: &Value, state: &mut PackState) -> SessionResult<EffectActuation> {
    let obj = effect_obj(effect, &["capability", "path_prefix", "applied_by"])?;
    let capability = req_str(obj, "capability")?;
    if !matches!(capability, "read" | "write" | "export") {
        return Err(blocked(format!("unknown capability '{capability}'")));
    }
    let path_prefix = req_str(obj, "path_prefix")?;
    let normalized = normalize_relative(path_prefix)
        .map_err(|p| blocked(format!("path_prefix rejected: {p:?}")))?;
    if normalized != path_prefix {
        return Err(blocked(
            "path_prefix is not in normalized workspace-relative form",
        ));
    }
    if req_str(obj, "applied_by")? != "integrator_or_server_config" {
        return Err(blocked(
            "grant_capability applied_by must be integrator_or_server_config",
        ));
    }
    let inverse = Inverse::RemoveSecurityGrant {
        capability: capability.to_string(),
        path_prefix: path_prefix.to_string(),
    };
    if state
        .security_grants
        .iter()
        .any(|g| g.capability == capability && g.path_prefix == path_prefix)
    {
        return Ok(EffectActuation::noop(
            "grant_capability",
            json!({"capability": capability, "path_prefix": path_prefix, "reason": "already granted"}),
            inverse,
        ));
    }
    state.security_grants.push(SecurityGrantState {
        capability: capability.to_string(),
        path_prefix: path_prefix.to_string(),
        // The effect names the integrator/server config as the
        // applier; until that host confirms, enforcement is
        // pending and reported as such.
        enforcement: "pending_server_config".to_string(),
    });
    Ok(EffectActuation::applied(
        "grant_capability",
        json!({
            "capability": capability,
            "path_prefix": path_prefix,
            "enforcement": "pending_server_config",
        }),
        inverse,
    ))
}

/// The lifecycle transition table, mirrored from
/// `cmdpack_plugin` so actuation re-derives `to_state` instead
/// of trusting the record.
fn lifecycle_transition(from: &str, action: &str) -> Option<&'static str> {
    match (from, action) {
        ("installed" | "disabled", "enable") => Some("enabled"),
        ("enabled", "disable") => Some("disabled"),
        ("enabled" | "disabled" | "installed", "quarantine") => Some("quarantined"),
        ("quarantined", "disable") => Some("disabled"),
        (_, "revoke") if from != "revoked" && from != "uninstalled" => Some("revoked"),
        (_, "uninstall") if from != "uninstalled" => Some("uninstalled"),
        _ => None,
    }
}

pub fn plugin_lifecycle(effect: &Value, state: &mut PackState) -> SessionResult<EffectActuation> {
    let obj = effect_obj(
        effect,
        &["id", "from_state", "action", "to_state", "auto_enable"],
    )?;
    let id = req_str(obj, "id")?.to_string();
    validate_plugin_id(&id)?;
    let from = req_str(obj, "from_state")?;
    let action = req_str(obj, "action")?;
    let to = req_str(obj, "to_state")?;
    if !PLUGIN_STATES.contains(&from) || !PLUGIN_STATES.contains(&to) {
        return Err(blocked(format!(
            "unknown plugin lifecycle state in {from} -> {to}"
        )));
    }
    if lifecycle_transition(from, action) != Some(to) {
        return Err(blocked(format!(
            "transition {from} --{action}--> {to} is not allowed"
        )));
    }
    if req_bool(obj, "auto_enable")? {
        return Err(blocked(
            "plugin lifecycle plans never auto-enable (auto_enable must be false)",
        ));
    }
    let prior = state.plugins.get(&id).cloned();
    if let Some(current) = prior.as_ref().and_then(|p| p.lifecycle.as_deref()) {
        if current != from {
            return Err(blocked(format!(
                "stale lifecycle plan for '{id}': state is '{current}', plan expects '{from}'"
            )));
        }
    }
    let entry = state.plugins.entry(id.clone()).or_insert(PluginState {
        lifecycle: None,
        grants: Default::default(),
    });
    entry.lifecycle = Some(to.to_string());
    Ok(EffectActuation::applied(
        "plugin_lifecycle",
        json!({"id": id, "from_state": from, "to_state": to, "action": action}),
        Inverse::RestorePlugin { id, prior },
    ))
}

pub fn grant_plugin_capabilities(
    effect: &Value,
    state: &mut PackState,
) -> SessionResult<EffectActuation> {
    let obj = effect_obj(effect, &["id", "grant", "escalation"])?;
    let id = req_str(obj, "id")?.to_string();
    validate_plugin_id(&id)?;
    let grant = req_str_set(obj, "grant")?;
    if grant.is_empty() {
        return Err(blocked("plugin grant must name at least one capability"));
    }
    for cap in &grant {
        if !PLUGIN_CAPABILITIES.contains(&cap.as_str()) {
            return Err(blocked(format!("unknown plugin capability '{cap}'")));
        }
    }
    // The handler's escalation flag was computed against the
    // caller's claimed current grants; actuation recomputes it
    // against real state and reports both. A revoked or
    // uninstalled plugin cannot receive grants.
    let _claimed_escalation = req_bool(obj, "escalation")?;
    let prior = state.plugins.get(&id).cloned();
    if let Some(lifecycle) = prior.as_ref().and_then(|p| p.lifecycle.as_deref()) {
        if matches!(lifecycle, "revoked" | "uninstalled") {
            return Err(blocked(format!(
                "cannot grant capabilities to {lifecycle} plugin '{id}'"
            )));
        }
    }
    let entry = state.plugins.entry(id.clone()).or_insert(PluginState {
        lifecycle: None,
        grants: Default::default(),
    });
    let escalation = grant.iter().any(|cap| !entry.grants.contains(cap));
    let before = entry.grants.clone();
    entry.grants.extend(grant.iter().cloned());
    let detail = json!({
        "id": id,
        "grants": entry.grants,
        "escalation": escalation,
    });
    let inverse = Inverse::RestorePlugin { id, prior };
    if entry.grants == before {
        Ok(EffectActuation::noop(
            "grant_plugin_capabilities",
            detail,
            inverse,
        ))
    } else {
        Ok(EffectActuation::applied(
            "grant_plugin_capabilities",
            detail,
            inverse,
        ))
    }
}

pub fn grant_script_capabilities(
    effect: &Value,
    state: &mut PackState,
) -> SessionResult<EffectActuation> {
    let obj = effect_obj(effect, &["package", "capabilities", "write_capable"])?;
    let package = req_str(obj, "package")?.to_string();
    let capabilities = req_str_set(obj, "capabilities")?;
    if capabilities.is_empty() {
        return Err(blocked("script grant capabilities must not be empty"));
    }
    for cap in &capabilities {
        if rm_script::pack_sandbox::Capability::from_name(cap).is_none() {
            return Err(blocked(format!("unknown sandbox capability '{cap}'")));
        }
    }
    let write_capable = capabilities
        .iter()
        .any(|cap| SCRIPT_WRITE_CAPABILITIES.contains(&cap.as_str()));
    if req_bool(obj, "write_capable")? != write_capable {
        return Err(blocked(
            "script grant write_capable flag does not match its capabilities",
        ));
    }
    let prior = state.script_grants.get(&package).cloned();
    let entry = state
        .script_grants
        .entry(package.clone())
        .or_insert(ScriptGrantState {
            capabilities: Default::default(),
            write_capable: false,
        });
    let before = entry.clone();
    entry.capabilities.extend(capabilities.iter().cloned());
    entry.write_capable = entry
        .capabilities
        .iter()
        .any(|cap| SCRIPT_WRITE_CAPABILITIES.contains(&cap.as_str()));
    let detail = json!({
        "package": package,
        "capabilities": entry.capabilities,
        "write_capable": entry.write_capable,
    });
    let inverse = Inverse::RestoreScriptGrant { package, prior };
    if *entry == before {
        Ok(EffectActuation::noop(
            "grant_script_capabilities",
            detail,
            inverse,
        ))
    } else {
        Ok(EffectActuation::applied(
            "grant_script_capabilities",
            detail,
            inverse,
        ))
    }
}

fn license_class_name(class: LicenseClass) -> &'static str {
    match class {
        LicenseClass::Permissive => "permissive",
        LicenseClass::WeakCopyleft => "weak_copyleft",
        LicenseClass::StrongCopyleft => "strong_copyleft",
        LicenseClass::Proprietary => "proprietary",
        LicenseClass::Unknown => "unknown",
    }
}

pub fn record_license_decision(
    effect: &Value,
    state: &mut PackState,
) -> SessionResult<EffectActuation> {
    let obj = effect_obj(effect, &["asset", "spdx_id", "class"])?;
    let asset = req_str(obj, "asset")?.to_string();
    let spdx_id = req_str(obj, "spdx_id")?.to_string();
    let class = req_str(obj, "class")?;
    let expected = license_class_name(classify(&spdx_id));
    if class != expected {
        return Err(blocked(format!(
            "license class '{class}' does not match classification '{expected}' for {spdx_id}"
        )));
    }
    let prior = state.license_decisions.get(&asset).cloned();
    let decision = LicenseDecisionState {
        spdx_id: spdx_id.clone(),
        class: class.to_string(),
    };
    let inverse = Inverse::RestoreLicenseDecision {
        asset: asset.clone(),
        prior: prior.clone(),
    };
    if prior.as_ref() == Some(&decision) {
        return Ok(EffectActuation::noop(
            "record_license_decision",
            json!({"asset": asset, "spdx_id": spdx_id, "class": class}),
            inverse,
        ));
    }
    state.license_decisions.insert(asset.clone(), decision);
    Ok(EffectActuation::applied(
        "record_license_decision",
        json!({"asset": asset, "spdx_id": spdx_id, "class": class}),
        inverse,
    ))
}

#[cfg(test)]
mod tests {
    use crate::actuator_common::test_support::record_for;
    use crate::actuator_common::{apply_record, commit_undo, PackState};
    use serde_json::json;

    #[test]
    fn security_grant_pending_enforcement_and_undo() {
        let record = record_for(
            "security_grant_apply",
            json!({"capability": "write", "path_prefix": "assets/hero", "confirm_grant": true}),
        );
        let mut state = PackState::default();
        let out = apply_record(&mut state, &record, None).unwrap();
        assert_eq!(
            out.outcomes[0].detail["enforcement"],
            "pending_server_config"
        );
        assert_eq!(state.security_grants.len(), 1);
        commit_undo(&mut state).unwrap();
        assert!(state.security_grants.is_empty());
    }

    #[test]
    fn plugin_lifecycle_stale_plan_blocks() {
        let enable = record_for(
            "plugin_lifecycle_apply",
            json!({"id": "acme.lint", "from_state": "installed", "action": "enable"}),
        );
        let mut state = PackState::default();
        apply_record(&mut state, &enable, None).unwrap();
        assert_eq!(
            state.plugins["acme.lint"].lifecycle.as_deref(),
            Some("enabled")
        );
        // A second, different plan also claiming from=installed
        // (quarantine) is stale against real state.
        let stale = record_for(
            "plugin_lifecycle_apply",
            json!({"id": "acme.lint", "from_state": "installed", "action": "quarantine"}),
        );
        let err = apply_record(&mut state, &stale, None).unwrap_err();
        assert_eq!(err.code, "actuation_blocked");
        assert_eq!(
            state.plugins["acme.lint"].lifecycle.as_deref(),
            Some("enabled")
        );
    }

    #[test]
    fn plugin_and_script_grants_merge() {
        let mut state = PackState::default();
        let grant = record_for(
            "plugin_grant_apply",
            json!({"id": "acme.lint", "declared": ["asset", "editor"], "grant": ["asset"], "confirm_grant": true}),
        );
        apply_record(&mut state, &grant, None).unwrap();
        assert!(state.plugins["acme.lint"].grants.contains("asset"));
        assert!(state.plugins["acme.lint"].lifecycle.is_none());

        let script = record_for(
            "script_pack_sandbox_apply",
            json!({"package": "hero-tools", "capabilities": ["query.scene"]}),
        );
        let out = apply_record(&mut state, &script, None).unwrap();
        assert_eq!(out.outcomes[0].detail["write_capable"], json!(false));
        assert!(!state.script_grants["hero-tools"].write_capable);
    }

    #[test]
    fn license_decision_reclassified() {
        let record = record_for(
            "trust_license_decision_apply",
            json!({"asset": "hero.glb", "spdx_id": "MIT"}),
        );
        let mut state = PackState::default();
        apply_record(&mut state, &record, None).unwrap();
        assert_eq!(state.license_decisions["hero.glb"].class, "permissive");
    }
}
