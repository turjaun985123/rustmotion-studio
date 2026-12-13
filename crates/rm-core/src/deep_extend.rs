//! Phase D deepening — Extend/Govern engines: D41 plugin
//! boundary, D42 interoperability/DCC, D43 asset pipeline,
//! D44 data privacy, D45 API compatibility, D46 deprecation.
//! Pure decision logic; no plugin executes, no file is read,
//! no external format is claimed round-tripped by this module
//! alone (loss is reported, never hidden).

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::deep_catalog::{fnv1a, profile_for, verdict, DeepVerdict, Workstream};
use crate::deep_runtime::Version;

// ---- D41: plugin and extension boundary ----

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PluginSpec {
    /// `publisher.name`, reserved namespaces refused.
    pub id: String,
    pub api_version: Version,
    pub host_api: Version,
    pub declared_capabilities: BTreeSet<String>,
    pub granted_capabilities: BTreeSet<String>,
    pub contributions: Vec<String>,
}

pub fn check_plugin(ws: &Workstream, spec: &PluginSpec) -> DeepVerdict {
    let mut issues = Vec::new();
    let parts: Vec<&str> = spec.id.split('.').collect();
    if parts.len() != 2 || parts.iter().any(|p| p.is_empty()) {
        issues.push("bad_plugin_id".to_string());
    } else if matches!(
        parts[0],
        "core" | "rustmotion" | "rm" | "system" | "builtin"
    ) {
        issues.push("reserved_namespace".to_string());
    }
    if spec.api_version.major != spec.host_api.major {
        issues.push("api_major_mismatch".to_string());
    }
    for g in &spec.granted_capabilities {
        if !spec.declared_capabilities.contains(g) {
            issues.push(format!("granted_undeclared:{g}"));
        }
    }
    for c in &spec.contributions {
        if !c.starts_with(&format!("{}.", spec.id)) {
            issues.push(format!("unnamespaced_contribution:{c}"));
        }
    }
    if spec.contributions.is_empty() {
        issues.push("no_contributions".to_string());
    }
    verdict(ws, 41, issues)
}

pub fn canonical_plugin(ws: &Workstream) -> PluginSpec {
    let id = format!("studio.{}-ext", ws.code().to_lowercase());
    PluginSpec {
        contributions: vec![format!("{id}.panel")],
        id,
        api_version: Version {
            major: 1,
            minor: 2,
            patch: 0,
        },
        host_api: Version {
            major: 1,
            minor: 5,
            patch: 0,
        },
        declared_capabilities: ["scene.read".to_string()].into_iter().collect(),
        granted_capabilities: ["scene.read".to_string()].into_iter().collect(),
    }
}

// ---- D42: interoperability and DCC ----

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InteropSpec {
    pub format: String,
    pub direction: String,
    /// Features the exchange cannot carry; must be explicit.
    pub losses: Vec<String>,
    pub loss_acknowledged: bool,
    pub round_trip_hash: Option<u64>,
}

pub const INTEROP_FORMATS: [&str; 8] = [
    "gltf", "glb", "usd", "usda", "obj", "fbx", "blend", "threejs",
];

pub fn check_interop(ws: &Workstream, spec: &InteropSpec) -> DeepVerdict {
    let mut issues = Vec::new();
    if !INTEROP_FORMATS.contains(&spec.format.as_str()) {
        issues.push(format!("unknown_format:{}", spec.format));
    }
    if !matches!(spec.direction.as_str(), "import" | "export" | "round_trip") {
        issues.push(format!("bad_direction:{}", spec.direction));
    }
    if !spec.losses.is_empty() && !spec.loss_acknowledged {
        issues.push("unacknowledged_loss".to_string());
    }
    if spec.direction == "round_trip" && spec.round_trip_hash.is_none() {
        issues.push("round_trip_without_hash".to_string());
    }
    if spec.format == "fbx" && spec.losses.is_empty() {
        // FBX is typed-unsupported in this engine; claiming a
        // lossless path would be a false claim.
        issues.push("fbx_lossless_claim".to_string());
    }
    verdict(ws, 42, issues)
}

pub fn canonical_interop(ws: &Workstream) -> InteropSpec {
    InteropSpec {
        format: "gltf".to_string(),
        direction: "round_trip".to_string(),
        losses: vec!["custom shader nodes".to_string()],
        loss_acknowledged: true,
        round_trip_hash: Some(fnv1a(ws.code().as_bytes())),
    }
}

// ---- D43: asset pipeline ----

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AssetSpec {
    pub asset_id: String,
    pub content_hash: u64,
    pub license: String,
    pub derivatives: Vec<String>,
    pub relink_candidates: Vec<(String, u32)>,
}

pub fn check_asset(ws: &Workstream, spec: &AssetSpec) -> DeepVerdict {
    let mut issues = Vec::new();
    if spec.asset_id.trim().is_empty() || spec.asset_id.contains("..") {
        issues.push("bad_asset_id".to_string());
    }
    if spec.content_hash == 0 {
        issues.push("no_content_hash".to_string());
    }
    if spec.license.trim().is_empty() || spec.license == "unknown" {
        issues.push("unknown_license".to_string());
    }
    let mut seen = BTreeSet::new();
    for d in &spec.derivatives {
        if !seen.insert(d.clone()) {
            issues.push(format!("duplicate_derivative:{d}"));
        }
    }
    // Relink must be unambiguous: a unique best score >= 80.
    if !spec.relink_candidates.is_empty() {
        let best = spec
            .relink_candidates
            .iter()
            .map(|(_, s)| *s)
            .max()
            .unwrap_or(0);
        let winners = spec
            .relink_candidates
            .iter()
            .filter(|(_, s)| *s == best)
            .count();
        if best < 80 {
            issues.push("relink_below_threshold".to_string());
        }
        if winners > 1 {
            issues.push("relink_ambiguous".to_string());
        }
    }
    verdict(ws, 43, issues)
}

pub fn canonical_asset(ws: &Workstream) -> AssetSpec {
    AssetSpec {
        asset_id: format!("{}-asset", ws.code().to_lowercase()),
        content_hash: fnv1a(ws.code().as_bytes()),
        license: "CC0-1.0".to_string(),
        derivatives: vec!["proxy".into(), "thumbnail".into()],
        relink_candidates: vec![
            ("assets/hero.glb".into(), 100),
            ("assets/hero2.glb".into(), 40),
        ],
    }
}

// ---- D44: data privacy ----

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PrivacySpec {
    pub collected_fields: BTreeSet<String>,
    pub purpose: String,
    pub retention_days: u32,
    pub deletion_supported: bool,
    pub export_supported: bool,
    pub consent: bool,
}

/// Content fields that must never be collected regardless of consent.
pub const NEVER_COLLECT: [&str; 5] = [
    "scene_content",
    "script_source",
    "file_path",
    "user_name",
    "prompt_text",
];

pub fn check_privacy(ws: &Workstream, spec: &PrivacySpec) -> DeepVerdict {
    let p = profile_for(ws);
    let mut issues = Vec::new();
    for f in &spec.collected_fields {
        if NEVER_COLLECT.contains(&f.as_str()) {
            issues.push(format!("never_collect:{f}"));
        }
    }
    if !spec.collected_fields.is_empty() && !spec.consent {
        issues.push("collection_without_consent".to_string());
    }
    if spec.purpose.trim().is_empty() {
        issues.push("missing_purpose".to_string());
    }
    if spec.retention_days > p.retention_days {
        issues.push("retention_over_policy".to_string());
    }
    if !spec.deletion_supported {
        issues.push("no_deletion_path".to_string());
    }
    if !spec.export_supported {
        issues.push("no_export_path".to_string());
    }
    verdict(ws, 44, issues)
}

pub fn canonical_privacy(ws: &Workstream) -> PrivacySpec {
    let _ = ws;
    PrivacySpec {
        collected_fields: ["feature_used".to_string()].into_iter().collect(),
        purpose: "product health".to_string(),
        retention_days: 90,
        deletion_supported: true,
        export_supported: true,
        consent: true,
    }
}

/// Redact secret-shaped values from a log line (D44 floor;
/// the real boundary is never collecting them).
pub fn redact(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    for token in line.split_whitespace() {
        if !out.is_empty() {
            out.push(' ');
        }
        let lower = token.to_lowercase();
        if lower.contains("token=")
            || lower.contains("password=")
            || lower.contains("secret=")
            || token.starts_with("ghp_")
            || token.starts_with("gho_")
            || token.starts_with("sk-")
        {
            out.push_str("[redacted]");
        } else {
            out.push_str(token);
        }
    }
    out
}

// ---- D45: API compatibility ----

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompatSpec {
    pub api: Version,
    pub min_supported: Version,
    pub breaking_changes: Vec<String>,
    pub changelog_entry: String,
}

pub fn check_compat(ws: &Workstream, spec: &CompatSpec) -> DeepVerdict {
    let mut issues = Vec::new();
    if spec.min_supported > spec.api {
        issues.push("min_supported_above_api".to_string());
    }
    if !spec.breaking_changes.is_empty() && spec.api.minor != 0 {
        // Breaking changes only at a major boundary (x.0.0).
        issues.push("breaking_change_off_major".to_string());
    }
    if spec.changelog_entry.trim().is_empty() {
        issues.push("missing_changelog".to_string());
    }
    verdict(ws, 45, issues)
}

pub fn canonical_compat(ws: &Workstream) -> CompatSpec {
    CompatSpec {
        api: Version {
            major: 2,
            minor: 1,
            patch: 0,
        },
        min_supported: Version {
            major: 1,
            minor: 0,
            patch: 0,
        },
        breaking_changes: Vec::new(),
        changelog_entry: format!("{} api 2.1 additive", ws.code()),
    }
}

/// Whether a client built against `client` runs on `host`:
/// same major, host minor at least client's.
pub fn api_runs_on(client: Version, host: Version) -> bool {
    client.major == host.major && host.minor >= client.minor
}

// ---- D46: deprecation ----

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeprecationSpec {
    pub surface: String,
    pub deprecated_in: Version,
    pub removal_in: Version,
    pub replacement: String,
    pub warning_emitted: bool,
}

pub fn check_deprecation(ws: &Workstream, spec: &DeprecationSpec) -> DeepVerdict {
    let mut issues = Vec::new();
    if spec.surface.trim().is_empty() {
        issues.push("missing_surface".to_string());
    }
    if spec.removal_in <= spec.deprecated_in {
        issues.push("removal_not_after_deprecation".to_string());
    }
    // Removal only at a major boundary, at least one major later
    // or a full minor window later within the same major.
    let window_ok = spec.removal_in.major > spec.deprecated_in.major
        || spec.removal_in.minor >= spec.deprecated_in.minor + 2;
    if !window_ok {
        issues.push("deprecation_window_too_short".to_string());
    }
    if spec.replacement.trim().is_empty() {
        issues.push("no_replacement_guidance".to_string());
    }
    if !spec.warning_emitted {
        issues.push("no_deprecation_warning".to_string());
    }
    verdict(ws, 46, issues)
}

pub fn canonical_deprecation(ws: &Workstream) -> DeprecationSpec {
    DeprecationSpec {
        surface: format!("{}_legacy_op", ws.code().to_lowercase()),
        deprecated_in: Version {
            major: 2,
            minor: 1,
            patch: 0,
        },
        removal_in: Version {
            major: 3,
            minor: 0,
            patch: 0,
        },
        replacement: format!("{}_op", ws.code().to_lowercase()),
        warning_emitted: true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::deep_catalog::WORKSTREAMS;

    #[test]
    fn canonical_inputs_pass_for_all_workstreams() {
        for ws in WORKSTREAMS.iter() {
            assert!(check_plugin(ws, &canonical_plugin(ws)).ok, "{}", ws.code());
            assert!(
                check_interop(ws, &canonical_interop(ws)).ok,
                "{}",
                ws.code()
            );
            assert!(check_asset(ws, &canonical_asset(ws)).ok, "{}", ws.code());
            assert!(
                check_privacy(ws, &canonical_privacy(ws)).ok,
                "{}",
                ws.code()
            );
            assert!(check_compat(ws, &canonical_compat(ws)).ok, "{}", ws.code());
            assert!(
                check_deprecation(ws, &canonical_deprecation(ws)).ok,
                "{}",
                ws.code()
            );
        }
    }

    #[test]
    fn negative_cases_are_rejected() {
        let ws = &WORKSTREAMS[0];
        let mut plugin = canonical_plugin(ws);
        plugin.id = "core.evil".into();
        assert!(!check_plugin(ws, &plugin).ok);
        let mut interop = canonical_interop(ws);
        interop.format = "fbx".into();
        interop.losses.clear();
        assert!(!check_interop(ws, &interop).ok);
        let mut asset = canonical_asset(ws);
        asset.relink_candidates = vec![("a".into(), 90), ("b".into(), 90)];
        assert!(!check_asset(ws, &asset).ok);
        let mut privacy = canonical_privacy(ws);
        privacy.collected_fields.insert("scene_content".into());
        assert!(!check_privacy(ws, &privacy).ok);
        assert_eq!(redact("ok token=abc123 done"), "ok [redacted] done");
        let mut compat = canonical_compat(ws);
        compat.breaking_changes.push("removed op".into());
        assert!(!check_compat(ws, &compat).ok);
        assert!(api_runs_on(
            Version {
                major: 1,
                minor: 2,
                patch: 0
            },
            Version {
                major: 1,
                minor: 5,
                patch: 0
            }
        ));
        assert!(!api_runs_on(
            Version {
                major: 2,
                minor: 0,
                patch: 0
            },
            Version {
                major: 1,
                minor: 5,
                patch: 0
            }
        ));
        let mut dep = canonical_deprecation(ws);
        dep.removal_in = Version {
            major: 2,
            minor: 2,
            patch: 0,
        };
        assert!(!check_deprecation(ws, &dep).ok);
    }
}
