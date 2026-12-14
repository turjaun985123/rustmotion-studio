//! Plugin manifest schema v2 (RM-1902, RM-1908, RM-1916,
//! RM-1917, RM-1919).
//!
//! Manifest v1 (Wave 5, `rm-collab::plugins`) is
//! `{id, name, version, api_version, capabilities: [read|…],
//! entry: [cmd…]}`. V2 keeps those fields readable, adds
//! publisher-namespaced ids, kind/entry-point typing,
//! granular capabilities, declarative contributions,
//! dependencies, license/attribution, and compatibility
//! declarations. Unknown fields are preserved in `extra`
//! (forward compatibility) but warned about, so typos in
//! known-field names do not pass silently.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::capability::{from_legacy, CapabilitySet};
use crate::contributions::{validate_contributions, Contributions};
use crate::version::{CompatDecl, SemVer, VersionReq};
use crate::{Diagnostic, PluginError, PluginResult};

/// What sort of extension this is. `Wasm` is the default
/// portable format (RM-1909); `Native` is gated to cases WASM
/// cannot serve and always requires explicit approval
/// (RM-1910). Declarative/template/script packages carry no
/// executable code of their own.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PluginKind {
    Subprocess,
    Wasm,
    Native,
    Declarative,
    RmscriptPackage,
    TemplatePack,
}

impl Default for PluginKind {
    /// WASM is the default portable extension format
    /// (RM-1909): a manifest that omits `kind` is a WASM
    /// plugin, never a native or subprocess one.
    fn default() -> PluginKind {
        PluginKind::Wasm
    }
}

impl PluginKind {
    pub fn executes_code(&self) -> bool {
        matches!(
            self,
            PluginKind::Subprocess | PluginKind::Wasm | PluginKind::Native
        )
    }
    pub fn as_str(&self) -> &'static str {
        match self {
            PluginKind::Subprocess => "subprocess",
            PluginKind::Wasm => "wasm",
            PluginKind::Native => "native",
            PluginKind::Declarative => "declarative",
            PluginKind::RmscriptPackage => "rmscript_package",
            PluginKind::TemplatePack => "template_pack",
        }
    }
}

/// Entry module assumed when a manifest omits `entry`
/// (the default portable WASM format, RM-1909).
pub const DEFAULT_WASM_MODULE: &str = "plugin.wasm";

impl Default for EntryPoint {
    fn default() -> EntryPoint {
        EntryPoint::Wasm {
            module: DEFAULT_WASM_MODULE.to_string(),
        }
    }
}

/// How the host reaches the plugin's code, if any.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum EntryPoint {
    /// Command array spawned directly, no shell (Wave 5).
    Subprocess { command: Vec<String> },
    /// Package-relative `.wasm` module.
    Wasm { module: String },
    /// Package-relative native library + ABI version.
    Native { library: String, abi_version: u32 },
    /// RMScript package entry file.
    Script { file: String },
    /// No code: contributions/templates only.
    None,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Dependency {
    pub id: String,
    pub version_req: VersionReq,
    /// Optional dependencies enhance, never block enable.
    #[serde(default)]
    pub optional: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LicenseInfo {
    /// SPDX expression, e.g. `MIT` or `Apache-2.0`.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub spdx: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub attribution: String,
    /// Package-relative license text file.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub file: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Publisher {
    pub name: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub homepage: String,
    /// Signing key id the publisher releases with (see trust).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub key_id: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Manifest {
    pub schema_version: u32,
    /// Publisher-namespaced id: `publisher.name`, lowercase
    /// kebab segments. Legacy single-segment ids still parse
    /// (warning) so Wave 5 plugins keep loading.
    pub id: String,
    pub name: String,
    pub version: SemVer,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub description: String,
    #[serde(default)]
    pub kind: PluginKind,
    #[serde(default)]
    pub entry: EntryPoint,
    pub compat: CompatDecl,
    #[serde(default)]
    pub capabilities: CapabilitySet,
    #[serde(default, skip_serializing_if = "Contributions::is_empty")]
    pub contributions: Contributions,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub dependencies: Vec<Dependency>,
    #[serde(default)]
    pub license: LicenseInfo,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub publisher: Option<Publisher>,
    /// Marketplace/listing metadata (RM-1907): categories,
    /// keywords. Presentation only; never grants anything.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub categories: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub keywords: Vec<String>,
    /// Unknown fields, preserved for round-trip. Validation
    /// warns on each so misspelled known fields surface.
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

const KNOWN_FIELDS: [&str; 16] = [
    "schema_version",
    "id",
    "name",
    "version",
    "description",
    "kind",
    "entry",
    "compat",
    "capabilities",
    "contributions",
    "dependencies",
    "license",
    "publisher",
    "categories",
    "keywords",
    "api_version", // legacy, consumed by from_json
];

/// Id rules (Plan 3 D03): 1+ dot-separated segments, each
/// `[a-z0-9]` start/end with interior `-`, 2..=64 chars per
/// segment, total <= 128. Reserved first segments protect
/// core namespaces.
pub fn validate_plugin_id(id: &str) -> PluginResult<()> {
    const RESERVED: [&str; 5] = ["core", "rustmotion", "rm", "system", "builtin"];
    if id.is_empty() || id.len() > 128 {
        return Err(PluginError::InvalidId(format!(
            "'{id}' must be 1..=128 chars"
        )));
    }
    let segments: Vec<&str> = id.split('.').collect();
    for segment in &segments {
        let ok = (2..=64).contains(&segment.len())
            && segment
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
            && !segment.starts_with('-')
            && !segment.ends_with('-');
        if !ok {
            return Err(PluginError::InvalidId(format!(
                "segment '{segment}' of '{id}' must be lowercase kebab, 2..=64 chars"
            )));
        }
    }
    if RESERVED.contains(&segments[0]) {
        return Err(PluginError::InvalidId(format!(
            "'{id}' uses reserved namespace '{}'",
            segments[0]
        )));
    }
    Ok(())
}

fn path_escapes(path: &str) -> bool {
    path.starts_with('/') || path.split('/').any(|s| s == "..") || path.contains('\\')
}

impl Manifest {
    /// Parse manifest JSON, migrating a Wave 5 v1 manifest
    /// (detected by a top-level `api_version` + string
    /// capability list + command-array `entry`) into v2.
    pub fn from_json(text: &str) -> PluginResult<Manifest> {
        let value: Value = serde_json::from_str(text)
            .map_err(|e| PluginError::InvalidManifest(format!("JSON parse: {e}")))?;
        Self::from_value(value)
    }

    pub fn from_value(value: Value) -> PluginResult<Manifest> {
        let is_legacy = value.get("schema_version").is_none() && value.get("api_version").is_some();
        if is_legacy {
            return Self::from_legacy(&value);
        }
        // `version` is a string in JSON but SemVer in the
        // model; normalize before deserializing.
        let mut value = value;
        if let Some(v) = value
            .get("version")
            .and_then(Value::as_str)
            .map(str::to_string)
        {
            let parsed = SemVer::parse(&v)?;
            value["version"] = serde_json::to_value(&parsed)
                .map_err(|e| PluginError::InvalidManifest(e.to_string()))?;
        }
        serde_json::from_value(value)
            .map_err(|e| PluginError::InvalidManifest(format!("schema: {e}")))
    }

    fn from_legacy(value: &Value) -> PluginResult<Manifest> {
        let get_str = |key: &str| -> PluginResult<String> {
            value
                .get(key)
                .and_then(Value::as_str)
                .map(str::to_string)
                .ok_or_else(|| {
                    PluginError::InvalidManifest(format!("legacy manifest missing '{key}'"))
                })
        };
        let mut caps = Vec::new();
        if let Some(list) = value.get("capabilities").and_then(Value::as_array) {
            for item in list {
                let name = item.as_str().unwrap_or("");
                match from_legacy(name) {
                    Some(mapped) => caps.extend(mapped),
                    None => {
                        return Err(PluginError::InvalidManifest(format!(
                            "unknown legacy capability '{name}'"
                        )))
                    }
                }
            }
        }
        let command: Vec<String> = value
            .get("entry")
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(|v| v.as_str().map(str::to_string))
                    .collect()
            })
            .unwrap_or_default();
        Ok(Manifest {
            schema_version: crate::MANIFEST_SCHEMA_VERSION,
            id: get_str("id")?,
            name: get_str("name")?,
            version: SemVer::parse(&get_str("version")?)?,
            description: value
                .get("description")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string(),
            kind: PluginKind::Subprocess,
            entry: EntryPoint::Subprocess { command },
            compat: CompatDecl {
                api_version: value
                    .get("api_version")
                    .and_then(Value::as_u64)
                    .unwrap_or(1) as u32,
                ..Default::default()
            },
            capabilities: CapabilitySet::new(caps),
            contributions: Contributions::default(),
            dependencies: Vec::new(),
            license: LicenseInfo::default(),
            publisher: None,
            categories: Vec::new(),
            keywords: Vec::new(),
            extra: BTreeMap::new(),
        })
    }

    pub fn to_json(&self) -> PluginResult<String> {
        // Serialize version back to its string spelling so the
        // on-disk format stays human-diffable.
        let mut value =
            serde_json::to_value(self).map_err(|e| PluginError::InvalidManifest(e.to_string()))?;
        value["version"] = Value::String(self.version.to_string());
        serde_json::to_string_pretty(&value)
            .map_err(|e| PluginError::InvalidManifest(e.to_string()))
    }

    /// Full structural + semantic validation. Accumulates
    /// diagnostics; callers refuse on any error, surface
    /// warnings in install UI / audit.
    pub fn validate(&self) -> Vec<Diagnostic> {
        let mut out = Vec::new();
        if self.schema_version > crate::MANIFEST_SCHEMA_VERSION {
            out.push(Diagnostic::error(
                "manifest_schema_too_new",
                "schema_version",
                format!(
                    "schema_version {} needs a newer RustMotion (this SDK writes {})",
                    self.schema_version,
                    crate::MANIFEST_SCHEMA_VERSION
                ),
            ));
        }
        if let Err(e) = validate_plugin_id(&self.id) {
            out.push(Diagnostic::error("manifest_bad_id", "id", e.to_string()));
        } else if !self.id.contains('.') {
            out.push(Diagnostic::warning(
                "manifest_id_not_namespaced",
                "id",
                format!(
                    "id '{}' has no publisher namespace; new plugins should use publisher.name",
                    self.id
                ),
            ));
        }
        if self.name.trim().is_empty() {
            out.push(Diagnostic::error(
                "manifest_empty_name",
                "name",
                "name must not be empty",
            ));
        }
        // Kind and entry point must agree.
        let entry_ok = matches!(
            (&self.kind, &self.entry),
            (PluginKind::Subprocess, EntryPoint::Subprocess { .. })
                | (PluginKind::Wasm, EntryPoint::Wasm { .. })
                | (PluginKind::Native, EntryPoint::Native { .. })
                | (PluginKind::RmscriptPackage, EntryPoint::Script { .. })
                | (PluginKind::Declarative, EntryPoint::None)
                | (PluginKind::TemplatePack, EntryPoint::None)
        );
        if !entry_ok {
            out.push(Diagnostic::error(
                "manifest_kind_entry_mismatch",
                "entry",
                format!(
                    "kind '{}' does not match its entry point",
                    self.kind.as_str()
                ),
            ));
        }
        match &self.entry {
            EntryPoint::Subprocess { command } => {
                if command.is_empty() || command[0].trim().is_empty() {
                    out.push(Diagnostic::error(
                        "manifest_empty_entry",
                        "entry",
                        "subprocess command must not be empty",
                    ));
                }
                if command.iter().any(|a| a.contains('\0')) {
                    out.push(Diagnostic::error(
                        "manifest_entry_nul",
                        "entry",
                        "subprocess command contains a NUL byte",
                    ));
                }
            }
            EntryPoint::Wasm { module } => {
                if !module.ends_with(".wasm") || path_escapes(module) {
                    out.push(Diagnostic::error(
                        "manifest_bad_wasm_module",
                        "entry",
                        format!("wasm module '{module}' must be a package-relative .wasm path"),
                    ));
                }
            }
            EntryPoint::Native {
                library,
                abi_version,
            } => {
                if path_escapes(library) || *abi_version == 0 {
                    out.push(Diagnostic::error(
                        "manifest_bad_native_entry",
                        "entry",
                        "native library must be package-relative with abi_version >= 1",
                    ));
                }
                out.push(Diagnostic::warning(
                    "manifest_native_plugin",
                    "kind",
                    "native plugins bypass the WASM sandbox; install requires explicit approval",
                ));
            }
            EntryPoint::Script { file } => {
                if path_escapes(file) {
                    out.push(Diagnostic::error(
                        "manifest_bad_script_entry",
                        "entry",
                        format!("script entry '{file}' must stay inside the package"),
                    ));
                }
            }
            EntryPoint::None => {}
        }
        if self.compat.api_version == 0 {
            out.push(Diagnostic::error(
                "manifest_api_version_zero",
                "compat.api_version",
                "compat.api_version must be >= 1",
            ));
        }
        for (surface, req) in [
            ("engine", &self.compat.engine),
            ("scene_format", &self.compat.scene_format),
            ("script", &self.compat.script),
            ("mcp", &self.compat.mcp),
        ] {
            if let Some(req) = req {
                if VersionReq::parse(&req.0).is_err() {
                    out.push(Diagnostic::error(
                        "manifest_bad_version_req",
                        "compat",
                        format!("compat.{surface} requirement '{}' does not parse", req.0),
                    ));
                }
            }
        }
        // Contributions must be covered by declared capabilities.
        for required in self.contributions.required_capabilities() {
            if !self.capabilities.contains(&required) {
                out.push(Diagnostic::error(
                    "manifest_contribution_without_capability",
                    "capabilities",
                    format!(
                        "contributions require capability '{}' which is not declared",
                        required.as_str()
                    ),
                ));
            }
        }
        out.extend(validate_contributions(&self.id, &self.contributions));
        // Dependencies: valid ids, no self-dependency, no dupes.
        let mut dep_ids = std::collections::BTreeSet::new();
        for dep in &self.dependencies {
            if dep.id == self.id {
                out.push(Diagnostic::error(
                    "manifest_self_dependency",
                    "dependencies",
                    format!("plugin '{}' depends on itself", self.id),
                ));
            }
            if !dep_ids.insert(dep.id.clone()) {
                out.push(Diagnostic::error(
                    "manifest_duplicate_dependency",
                    "dependencies",
                    format!("duplicate dependency '{}'", dep.id),
                ));
            }
            if validate_plugin_id(&dep.id).is_err() {
                out.push(Diagnostic::error(
                    "manifest_bad_dependency_id",
                    "dependencies",
                    format!("dependency id '{}' is invalid", dep.id),
                ));
            }
            if VersionReq::parse(&dep.version_req.0).is_err() {
                out.push(Diagnostic::error(
                    "manifest_bad_dependency_req",
                    "dependencies",
                    format!(
                        "dependency '{}' requirement '{}' does not parse",
                        dep.id, dep.version_req.0
                    ),
                ));
            }
        }
        if self.license.spdx.is_empty() {
            out.push(Diagnostic::warning(
                "manifest_no_license",
                "license.spdx",
                "no SPDX license declared; marketplace listing will be refused",
            ));
        }
        for field in self.extra.keys() {
            if !KNOWN_FIELDS.contains(&field.as_str()) {
                out.push(Diagnostic::warning(
                    "manifest_unknown_field",
                    field,
                    format!("unknown field '{field}' preserved but ignored; typo?"),
                ));
            }
        }
        out
    }

    pub fn is_valid(&self) -> bool {
        crate::diagnostics_ok(&self.validate())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::capability::Capability;

    const V2: &str = r#"{
        "schema_version": 2,
        "id": "acme.lint",
        "name": "Lint",
        "version": "1.2.0",
        "kind": "wasm",
        "entry": {"type": "wasm", "module": "lint.wasm"},
        "compat": {"api_version": 2, "engine": "^0.3"},
        "capabilities": [{"kind": "session_read"}, {"kind": "editor_ui"}],
        "contributions": {"panels": [{
            "id": "acme.lint.panel", "title": "Lint", "zone": "right",
            "widgets": [{"widget": "label", "text": "hi"}]
        }]},
        "license": {"spdx": "MIT", "attribution": "Acme"}
    }"#;

    #[test]
    fn v2_manifest_parses_validates_and_round_trips() {
        let m = Manifest::from_json(V2).unwrap();
        assert_eq!(m.version.to_string(), "1.2.0");
        assert!(m.is_valid(), "{:?}", m.validate());
        let again = Manifest::from_json(&m.to_json().unwrap()).unwrap();
        assert_eq!(m, again);
    }

    #[test]
    fn legacy_wave5_manifest_migrates() {
        let legacy = r#"{"id":"subtitle-lint","name":"Subtitle Lint",
            "version":"0.1.0","api_version":1,"capabilities":["read"],
            "entry":["python3","subtitle_lint.py"]}"#;
        let m = Manifest::from_json(legacy).unwrap();
        assert_eq!(m.kind, PluginKind::Subprocess);
        assert_eq!(m.compat.api_version, 1);
        assert!(m.capabilities.contains(&Capability::SessionRead));
        // Valid, with the not-namespaced + no-license warnings.
        let diags = m.validate();
        assert!(crate::diagnostics_ok(&diags), "{diags:?}");
        assert!(diags.iter().any(|d| d.code == "manifest_id_not_namespaced"));
    }

    #[test]
    fn example_manifests_in_repo_are_valid() {
        for text in [
            include_str!("../../../examples/plugins/panel-declarative/plugin.json"),
            include_str!("../../../examples/plugins/asset-importer/plugin.json"),
            include_str!("../../../examples/plugins/agent-tool/plugin.json"),
            include_str!("../../../examples/plugins/render-pass/plugin.json"),
            include_str!("../../../examples/plugins/template-pack/plugin.json"),
        ] {
            let m = Manifest::from_json(text).unwrap();
            assert!(m.is_valid(), "{}: {:?}", m.id, m.validate());
        }
    }

    #[test]
    fn invalid_manifests_accumulate_diagnostics() {
        let bad = r#"{"schema_version":2,"id":"Core.Bad","name":"",
            "version":"1.0.0","kind":"wasm",
            "entry":{"type":"subprocess","command":[]},
            "compat":{"api_version":0},
            "dependencies":[{"id":"Core.Bad","version_req":"^1"}],
            "capabilites":[]}"#;
        let m = Manifest::from_json(bad).unwrap();
        let codes: Vec<String> = m.validate().into_iter().map(|d| d.code).collect();
        for want in [
            "manifest_bad_id",
            "manifest_empty_name",
            "manifest_kind_entry_mismatch",
            "manifest_api_version_zero",
            "manifest_self_dependency",
            "manifest_unknown_field",
        ] {
            assert!(codes.iter().any(|c| c == want), "missing {want}: {codes:?}");
        }
        assert!(!m.is_valid());
    }

    #[test]
    fn contribution_without_capability_is_an_error() {
        let mut m = Manifest::from_json(V2).unwrap();
        m.capabilities = CapabilitySet::new([Capability::SessionRead]);
        assert!(m
            .validate()
            .iter()
            .any(|d| d.code == "manifest_contribution_without_capability"));
    }

    #[test]
    fn plugin_id_rules() {
        assert!(validate_plugin_id("acme.subtitle-lint").is_ok());
        assert!(validate_plugin_id("subtitle-lint").is_ok()); // legacy
        for bad in [
            "Acme.lint",
            "core.lint",
            "-acme.lint",
            "a.lint",
            "acme..lint",
            "",
        ] {
            assert!(validate_plugin_id(bad).is_err(), "{bad}");
        }
    }
}
