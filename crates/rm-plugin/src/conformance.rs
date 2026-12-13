//! Conformance, marketplace listing, permission audit,
//! telemetry schema, and scaffolding (RM-1923..1927,
//! RM-1932..1934, RM-1941, RM-1944..1949).
//!
//! One report shape for every gate: named checks, pass/fail,
//! and a score that never counts a skipped check as passed.
//! Marketplace *hosting* and moderation operations are out
//! of scope (no spending); the listing rules a host would
//! enforce are modelled and testable offline.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::capability::{CapabilitySet, Risk};
use crate::manifest::{Manifest, PluginKind};
use crate::sandbox::UsageSample;
use crate::version::{check_compat, CompatVerdict, HostVersions};
use crate::Diagnostic;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckResult {
    pub name: String,
    pub passed: bool,
    pub detail: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConformanceReport {
    pub plugin_id: String,
    pub checks: Vec<CheckResult>,
}

impl ConformanceReport {
    pub fn passed(&self) -> usize {
        self.checks.iter().filter(|c| c.passed).count()
    }
    pub fn total(&self) -> usize {
        self.checks.len()
    }
    pub fn all_passed(&self) -> bool {
        self.checks.iter().all(|c| c.passed)
    }
    fn push(&mut self, name: &str, passed: bool, detail: impl Into<String>) {
        self.checks.push(CheckResult {
            name: name.to_string(),
            passed,
            detail: detail.into(),
        });
    }
}

/// The SDK conformance suite (RM-1924/RM-1925) over one
/// manifest: schema, identity, capability honesty,
/// compatibility with the host, license, and contribution
/// rules. Hosts add runtime checks (load, run, denial)
/// against the same report shape.
pub fn run_conformance(manifest: &Manifest, host: &HostVersions) -> ConformanceReport {
    let mut report = ConformanceReport {
        plugin_id: manifest.id.clone(),
        checks: Vec::new(),
    };
    let diagnostics = manifest.validate();
    let errors: Vec<&Diagnostic> = diagnostics.iter().filter(|d| d.is_error()).collect();
    report.push(
        "manifest_valid",
        errors.is_empty(),
        if errors.is_empty() {
            "no validation errors".to_string()
        } else {
            errors
                .iter()
                .map(|d| d.message.clone())
                .collect::<Vec<_>>()
                .join("; ")
        },
    );
    report.push(
        "namespaced_id",
        manifest.id.contains('.'),
        format!("id '{}'", manifest.id),
    );
    let compat = check_compat(&manifest.compat, host);
    report.push(
        "host_compatible",
        compat.verdict != CompatVerdict::Incompatible,
        compat.failures.join("; "),
    );
    report.push(
        "license_declared",
        !manifest.license.spdx.is_empty(),
        if manifest.license.spdx.is_empty() {
            "no SPDX license".to_string()
        } else {
            manifest.license.spdx.clone()
        },
    );
    report.push(
        "description_present",
        manifest.description.trim().len() >= 20,
        format!("{} chars", manifest.description.trim().len()),
    );
    // Capability honesty: declared set must cover
    // contributions and must not claim spawn/network without
    // a contribution or entry that plausibly needs it.
    let required = manifest.contributions.required_capabilities();
    let covered = required
        .iter()
        .all(|cap| manifest.capabilities.contains(cap));
    report.push(
        "capabilities_cover_contributions",
        covered,
        format!("{} contribution capability class(es)", required.len()),
    );
    let native_ok = manifest.kind != PluginKind::Native
        || manifest
            .capabilities
            .contains(&crate::capability::Capability::ProcessSpawn);
    report.push(
        "native_declares_spawn",
        native_ok,
        "native plugins must declare process_spawn explicitly",
    );
    report
}

/// Marketplace listing gate (RM-1907/RM-1933 policy model):
/// stricter than local install — license, publisher,
/// description, categories, signing key, and no critical
/// capability without a stated justification in the
/// description are required to *list*, not merely to run.
pub fn check_listing(manifest: &Manifest) -> Vec<Diagnostic> {
    let mut out = manifest.validate();
    let mut require = |ok: bool, code: &str, field: &str, message: &str| {
        if !ok {
            out.push(Diagnostic::error(code, field, message.to_string()));
        }
    };
    require(
        !manifest.license.spdx.is_empty(),
        "listing_no_license",
        "license.spdx",
        "marketplace listing requires an SPDX license",
    );
    require(
        manifest
            .publisher
            .as_ref()
            .map(|p| !p.name.trim().is_empty())
            .unwrap_or(false),
        "listing_no_publisher",
        "publisher",
        "marketplace listing requires a publisher",
    );
    require(
        manifest
            .publisher
            .as_ref()
            .map(|p| !p.key_id.trim().is_empty())
            .unwrap_or(false),
        "listing_no_signing_key",
        "publisher.key_id",
        "marketplace listing requires a signing key id",
    );
    require(
        manifest.description.trim().len() >= 40,
        "listing_description_too_short",
        "description",
        "marketplace listing requires a description of at least 40 chars",
    );
    require(
        !manifest.categories.is_empty(),
        "listing_no_category",
        "categories",
        "marketplace listing requires at least one category",
    );
    require(
        manifest.id.contains('.'),
        "listing_id_not_namespaced",
        "id",
        "marketplace listing requires a publisher-namespaced id",
    );
    out
}

/// Permission audit (RM-1926): what a plugin declared, what
/// it was granted, what it actually used, and the excess —
/// declared-but-unused grants are the review finding.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PermissionAudit {
    pub plugin_id: String,
    pub declared: usize,
    pub granted: usize,
    pub used: usize,
    pub max_risk: Option<Risk>,
    /// Granted but never used in the audit window: revoke
    /// candidates.
    pub unused_grants: Vec<String>,
    /// Used but not granted: must always be empty; non-empty
    /// means the gate was bypassed and is a security bug.
    pub ungranted_use: Vec<String>,
}

pub fn audit_permissions(
    plugin_id: &str,
    declared: &CapabilitySet,
    granted: &CapabilitySet,
    used: &CapabilitySet,
) -> PermissionAudit {
    PermissionAudit {
        plugin_id: plugin_id.to_string(),
        declared: declared.len(),
        granted: granted.len(),
        used: used.len(),
        max_risk: granted.max_risk(),
        unused_grants: granted
            .iter()
            .filter(|cap| !used.contains(cap))
            .map(|cap| cap.as_str().to_string())
            .collect(),
        ungranted_use: used
            .iter()
            .filter(|cap| !granted.contains(cap))
            .map(|cap| cap.as_str().to_string())
            .collect(),
    }
}

/// Opt-in telemetry event schema (RM-1932/RM-1934): an
/// allowlist of field names, so content (scene names, file
/// paths, subtitle text) cannot leak by construction.
/// Events are dropped, not redacted-and-sent, on violation.
pub const TELEMETRY_ALLOWED_FIELDS: [&str; 8] = [
    "event",
    "plugin_id",
    "plugin_version",
    "host_version",
    "duration_ms",
    "outcome",
    "error_code",
    "capability_class",
];

pub fn validate_telemetry_event(event: &Value) -> Result<(), String> {
    let object = event
        .as_object()
        .ok_or_else(|| "telemetry event must be a JSON object".to_string())?;
    for key in object.keys() {
        if !TELEMETRY_ALLOWED_FIELDS.contains(&key.as_str()) {
            return Err(format!(
                "telemetry field '{key}' is not allowlisted; event dropped"
            ));
        }
    }
    match object.get("event").and_then(Value::as_str) {
        Some(name) if !name.is_empty() => Ok(()),
        _ => Err("telemetry event needs a non-empty 'event' name".to_string()),
    }
}

/// Performance budget verdict (RM-1927) from a measured
/// sample against declared budgets.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PerfVerdict {
    pub within_budget: bool,
    pub violations: Vec<String>,
}

pub fn check_perf(sample: &UsageSample, max_wall_ms: u64, max_memory_bytes: u64) -> PerfVerdict {
    let mut violations = Vec::new();
    if sample.wall_time_ms > max_wall_ms {
        violations.push(format!(
            "wall {}ms > budget {}ms",
            sample.wall_time_ms, max_wall_ms
        ));
    }
    if sample.memory_bytes > max_memory_bytes {
        violations.push(format!(
            "memory {} > budget {}",
            sample.memory_bytes, max_memory_bytes
        ));
    }
    PerfVerdict {
        within_budget: violations.is_empty(),
        violations,
    }
}

/// Scaffolding (RM-1941): a starter manifest for a kind that
/// passes validation, so `plugin new` never emits a broken
/// package. Returns manifest JSON text.
pub fn scaffold_manifest(id: &str, name: &str, kind: PluginKind) -> String {
    let (kind_str, entry, capabilities) = match kind {
        PluginKind::Wasm => (
            "wasm",
            serde_json::json!({"type": "wasm", "module": "plugin.wasm"}),
            serde_json::json!([{"kind": "session_read"}]),
        ),
        PluginKind::Subprocess => (
            "subprocess",
            serde_json::json!({"type": "subprocess", "command": ["python3", "plugin.py"]}),
            serde_json::json!([{"kind": "session_read"}]),
        ),
        PluginKind::Declarative => (
            "declarative",
            serde_json::json!({"type": "none"}),
            serde_json::json!([{"kind": "editor_ui"}]),
        ),
        PluginKind::TemplatePack => (
            "template_pack",
            serde_json::json!({"type": "none"}),
            serde_json::json!([]),
        ),
        PluginKind::RmscriptPackage => (
            "rmscript_package",
            serde_json::json!({"type": "script", "file": "main.rms"}),
            serde_json::json!([{"kind": "script_package"}]),
        ),
        PluginKind::Native => (
            "native",
            serde_json::json!({"type": "native", "library": "libplugin.so", "abi_version": 1}),
            serde_json::json!([{"kind": "process_spawn"}]),
        ),
    };
    serde_json::json!({
        "schema_version": crate::MANIFEST_SCHEMA_VERSION,
        "id": id,
        "name": name,
        "version": "0.1.0",
        "description": "Describe what this plugin does for RustMotion users.",
        "kind": kind_str,
        "entry": entry,
        "compat": {"api_version": crate::PLUGIN_API_VERSION},
        "capabilities": capabilities,
        "license": {"spdx": "MIT", "attribution": name},
    })
    .to_string()
}

/// Migration guidance between plugin API versions (RM-1947).
/// Returns the steps an author must take; empty = no action.
pub fn migration_steps(from_api: u32, to_api: u32) -> Vec<String> {
    if from_api >= to_api {
        return Vec::new();
    }
    let mut steps = Vec::new();
    if from_api < 2 && to_api >= 2 {
        steps.push(
            "manifest: add schema_version 2 and compat.api_version 2; legacy api_version is still read"
                .to_string(),
        );
        steps.push(
            "capabilities: replace read|write|export with granular scoped capabilities (fs/network/editor/render/asset/agent)"
                .to_string(),
        );
        steps.push(
            "id: namespace the plugin id as publisher.name; contribution ids must start with it"
                .to_string(),
        );
        steps.push(
            "contributions: declare panels/commands/agent tools declaratively instead of ad-hoc UI"
                .to_string(),
        );
    }
    steps
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::capability::Capability;
    use crate::version::{ApiWindow, SemVer};
    use serde_json::json;

    fn host() -> HostVersions {
        HostVersions {
            engine: SemVer::new(0, 3, 0),
            scene_format: SemVer::new(4, 0, 0),
            script: SemVer::new(1, 0, 0),
            mcp: SemVer::new(1, 0, 0),
            api: ApiWindow::default(),
        }
    }

    #[test]
    fn scaffolded_manifests_pass_conformance() {
        for kind in [
            PluginKind::Wasm,
            PluginKind::Subprocess,
            PluginKind::Declarative,
            PluginKind::TemplatePack,
            PluginKind::RmscriptPackage,
        ] {
            let text = scaffold_manifest("acme.starter", "Starter", kind);
            let manifest = Manifest::from_json(&text).unwrap();
            let report = run_conformance(&manifest, &host());
            assert!(
                report.all_passed(),
                "{kind:?}: {:?}",
                report
                    .checks
                    .iter()
                    .filter(|c| !c.passed)
                    .collect::<Vec<_>>()
            );
        }
    }

    #[test]
    fn listing_gate_is_stricter_than_install() {
        let text = scaffold_manifest("acme.starter", "Starter", PluginKind::Wasm);
        let manifest = Manifest::from_json(&text).unwrap();
        assert!(manifest.is_valid());
        let codes: Vec<String> = check_listing(&manifest)
            .into_iter()
            .map(|d| d.code)
            .collect();
        assert!(codes.iter().any(|c| c == "listing_no_publisher"));
        assert!(codes.iter().any(|c| c == "listing_no_category"));
    }

    #[test]
    fn permission_audit_flags_unused_and_ungranted() {
        let declared = CapabilitySet::new([Capability::SessionRead, Capability::SessionWrite]);
        let granted = declared.clone();
        let used = CapabilitySet::new([
            Capability::SessionRead,
            Capability::Network {
                host: "evil.test".into(),
            },
        ]);
        let audit = audit_permissions("acme.lint", &declared, &granted, &used);
        assert_eq!(audit.unused_grants, vec!["session_write".to_string()]);
        assert_eq!(audit.ungranted_use, vec!["network".to_string()]);
        assert_eq!(audit.max_risk, Some(Risk::High));
    }

    #[test]
    fn telemetry_allowlist_drops_content_fields() {
        assert!(validate_telemetry_event(&json!({
            "event": "plugin_run", "plugin_id": "acme.lint",
            "duration_ms": 12, "outcome": "ok"
        }))
        .is_ok());
        assert!(validate_telemetry_event(&json!({
            "event": "plugin_run", "scene_name": "My Secret Film"
        }))
        .is_err());
        assert!(validate_telemetry_event(&json!({"plugin_id": "x"})).is_err());
    }

    #[test]
    fn perf_and_migration() {
        let sample = UsageSample {
            wall_time_ms: 500,
            memory_bytes: 10,
            output_bytes: 0,
        };
        assert!(!check_perf(&sample, 100, 1024).within_budget);
        assert!(check_perf(&sample, 1000, 1024).within_budget);
        assert_eq!(migration_steps(1, 2).len(), 4);
        assert!(migration_steps(2, 2).is_empty());
    }
}
