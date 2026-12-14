//! H06 Plugin SDK remainder + WS19 (RM-1901..=1950):
//! extension-point catalog, example-plugin registry,
//! conformance-suite runner model, scaffold planning and
//! the acceptance-plugin checklist. Complements the
//! existing `rm-plugin` modules (manifest/capability/
//! lifecycle/registry/trust/sandbox/conformance) — this
//! file writes the catalogues and gates those modules
//! left as partial/blocked, without claiming a WASM
//! runtime, native loader or editor wiring exists.
//! Self-contained: std + serde only, no crate-internal
//! imports, so wiring is one `pub mod` line later.

use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ExtensionPoint {
    Command,
    Event,
    AssetAdapter,
    RenderHook,
    EditorPanel,
    Inspector,
    Overlay,
    AgentTool,
    TemplatePack,
    ScriptPackage,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExtensionContract {
    pub point: ExtensionPoint,
    pub capability_required: String,
    pub schema_version: u32,
    pub host_wired: bool,
    pub approval_required: bool,
}

/// The standing extension-point catalog. `host_wired`
/// records reality today: declarative validation exists,
/// editor/renderer dispatch is integrator work.
pub fn extension_catalog() -> Vec<ExtensionContract> {
    let c = |point, cap: &str, wired: bool, approval: bool| ExtensionContract {
        point,
        capability_required: cap.into(),
        schema_version: 2,
        host_wired: wired,
        approval_required: approval,
    };
    use ExtensionPoint as E;
    vec![
        c(E::Command, "editor.command", false, false),
        c(E::Event, "editor.event", false, false),
        c(E::AssetAdapter, "asset.import", false, false),
        c(E::RenderHook, "render.pass", false, true),
        c(E::EditorPanel, "editor.panel", false, false),
        c(E::Inspector, "editor.inspector", false, false),
        c(E::Overlay, "editor.overlay", false, false),
        c(E::AgentTool, "agent.tool", false, true),
        c(E::TemplatePack, "template.provide", true, false),
        c(E::ScriptPackage, "script.package", false, true),
    ]
}

pub fn catalog_problems(catalog: &[ExtensionContract]) -> Vec<String> {
    let mut p = Vec::new();
    let mut seen = BTreeSet::new();
    for contract in catalog {
        if !seen.insert(contract.point) {
            p.push(format!("duplicate extension point {:?}", contract.point));
        }
        if contract.capability_required.trim().is_empty() {
            p.push(format!("{:?} has no capability gate", contract.point));
        }
        if contract.schema_version == 0 {
            p.push(format!("{:?} has no schema version", contract.point));
        }
    }
    p
}

// ---------- Example plugins (RM-1923, 1936..1940) ----------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ExampleKind {
    Importer,
    Panel,
    RenderPass,
    AgentTool,
    TemplatePack,
    DccBridge,
    ThreeJsMigration,
    WebEmbedding,
    RenderBackend,
    AssetProvider,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExamplePlugin {
    pub id: String,
    pub kind: ExampleKind,
    pub manifest_valid: bool,
    pub runnable: bool,
    pub blocked_on: Option<String>,
}

pub fn example_problems(examples: &[ExamplePlugin]) -> Vec<String> {
    let mut p = Vec::new();
    for kind in [
        ExampleKind::Importer,
        ExampleKind::Panel,
        ExampleKind::RenderPass,
        ExampleKind::AgentTool,
    ] {
        if !examples.iter().any(|e| e.kind == kind) {
            p.push(format!("missing {kind:?} example"));
        }
    }
    for e in examples {
        if !e.manifest_valid {
            p.push(format!("{}: example manifest invalid", e.id));
        }
        if !e.runnable && e.blocked_on.is_none() {
            p.push(format!("{}: not runnable and blocker unnamed", e.id));
        }
        if e.runnable && e.blocked_on.is_some() {
            p.push(format!("{}: runnable but lists a blocker", e.id));
        }
    }
    p
}

// ---------- Conformance runner model (RM-1924/1925) ----------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ConformanceArea {
    Manifest,
    Capabilities,
    Lifecycle,
    Trust,
    Compatibility,
    Performance,
    Privacy,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConformanceResult {
    pub area: ConformanceArea,
    pub passed: Option<bool>,
    pub detail: String,
}

/// Unknown (`None`) fails the suite exactly like a
/// failure: a conformance claim needs recorded results
/// in every area.
pub fn conformance_problems(results: &[ConformanceResult]) -> Vec<String> {
    let mut p = Vec::new();
    for area in [
        ConformanceArea::Manifest,
        ConformanceArea::Capabilities,
        ConformanceArea::Lifecycle,
        ConformanceArea::Trust,
        ConformanceArea::Compatibility,
        ConformanceArea::Performance,
        ConformanceArea::Privacy,
    ] {
        match results.iter().find(|r| r.area == area) {
            Some(r) if r.passed == Some(true) => {}
            Some(r) if r.passed == Some(false) => {
                p.push(format!("{area:?} conformance failed: {}", r.detail))
            }
            _ => p.push(format!("{area:?} conformance not run")),
        }
    }
    p
}

// ---------- Scaffold / tooling plan (RM-1941) ----------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScaffoldPlan {
    pub plugin_id: String,
    pub kind: String,
    pub files: Vec<String>,
    pub includes_tests: bool,
    pub includes_readme: bool,
    pub signing_step: bool,
}

pub fn scaffold_problems(plan: &ScaffoldPlan) -> Vec<String> {
    let mut p = Vec::new();
    // Publisher-namespaced id: publisher.name, lowercase.
    let parts: Vec<&str> = plan.plugin_id.split('.').collect();
    let id_ok = parts.len() == 2
        && parts.iter().all(|part| {
            !part.is_empty()
                && part
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        })
        && !matches!(
            parts[0],
            "core" | "rustmotion" | "rm" | "system" | "builtin"
        );
    if !id_ok {
        p.push(format!(
            "{}: id is not publisher.name or uses a reserved namespace",
            plan.plugin_id
        ));
    }
    if !plan
        .files
        .iter()
        .any(|f| f.ends_with("manifest.json") || f.ends_with("manifest.ron"))
    {
        p.push("scaffold has no manifest".into());
    }
    if !plan.includes_tests {
        p.push("scaffold has no tests".into());
    }
    if !plan.includes_readme {
        p.push("scaffold has no README".into());
    }
    if !plan.signing_step {
        p.push("scaffold publish path has no signing step".into());
    }
    p
}

// ---------- Acceptance plugin (RM-1946) ----------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AcceptancePlugin {
    pub extends_editor: bool,
    pub extends_renderer: bool,
    pub capability_scoped: bool,
    pub conformance_passed: Option<bool>,
    pub fault_isolated: Option<bool>,
}

pub fn acceptance_problems(a: &AcceptancePlugin) -> Vec<String> {
    let mut p = Vec::new();
    if !a.extends_editor {
        p.push("acceptance plugin does not extend the editor".into());
    }
    if !a.extends_renderer {
        p.push("acceptance plugin does not extend the renderer".into());
    }
    if !a.capability_scoped {
        p.push("acceptance plugin is not capability-scoped".into());
    }
    if a.conformance_passed != Some(true) {
        p.push("acceptance plugin conformance not passed".into());
    }
    if a.fault_isolated != Some(true) {
        p.push("acceptance plugin fault isolation unproven".into());
    }
    p
}

// ---------- API deprecation guidance (RM-1921/1947) ----------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApiDeprecation {
    pub api: String,
    pub deprecated_in: u32,
    pub removed_in: u32,
    pub replacement: Option<String>,
    pub migration_steps: Vec<String>,
}

pub fn deprecation_problems(d: &ApiDeprecation) -> Vec<String> {
    let mut p = Vec::new();
    if d.removed_in <= d.deprecated_in {
        p.push(format!("{}: removal must follow deprecation window", d.api));
    }
    if d.replacement.is_none() && d.migration_steps.is_empty() {
        p.push(format!(
            "{}: deprecated without replacement or migration steps",
            d.api
        ));
    }
    p
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_is_gated_and_versioned() {
        assert!(catalog_problems(&extension_catalog()).is_empty());
        assert_eq!(extension_catalog().len(), 10);
    }

    #[test]
    fn examples_name_their_blockers() {
        let examples = vec![ExamplePlugin {
            id: "ex.panel".into(),
            kind: ExampleKind::Panel,
            manifest_valid: true,
            runnable: false,
            blocked_on: None,
        }];
        let p = example_problems(&examples);
        assert!(p.iter().any(|x| x.contains("blocker unnamed")));
        assert!(p.iter().any(|x| x.contains("missing")));
    }

    #[test]
    fn conformance_unknown_fails() {
        assert_eq!(conformance_problems(&[]).len(), 7);
    }

    #[test]
    fn scaffold_and_acceptance_rules() {
        let plan = ScaffoldPlan {
            plugin_id: "core.evil".into(),
            kind: "panel".into(),
            files: vec!["src/lib.rs".into()],
            includes_tests: false,
            includes_readme: false,
            signing_step: false,
        };
        assert_eq!(scaffold_problems(&plan).len(), 5);
        let a = AcceptancePlugin {
            extends_editor: true,
            extends_renderer: false,
            capability_scoped: true,
            conformance_passed: None,
            fault_isolated: None,
        };
        assert_eq!(acceptance_problems(&a).len(), 3);
    }
}
