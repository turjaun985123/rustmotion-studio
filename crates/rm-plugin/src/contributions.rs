//! Declarative contribution points (RM-1901, RM-1911..1917,
//! RM-1936..1940).
//!
//! A plugin contributes *declarations*, not arbitrary UI code:
//! panels are typed widget trees, commands are named actions
//! with argument schemas, render hooks name a pass slot, and
//! agent tools carry a JSON schema the host validates before
//! every call. Every contributed id must be namespaced under
//! the plugin id (`<plugin-id>.<name>`), which makes
//! collisions with core or other plugins structurally
//! impossible and ownership obvious in audit logs.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::capability::Capability;
use crate::{Diagnostic, Severity};

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Contributions {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub commands: Vec<CommandContribution>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub panels: Vec<PanelContribution>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub inspectors: Vec<InspectorContribution>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub overlays: Vec<OverlayContribution>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub agent_tools: Vec<AgentToolContribution>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub asset_adapters: Vec<AssetAdapterContribution>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub render_hooks: Vec<RenderHookContribution>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub templates: Vec<TemplateContribution>,
    /// Events that activate the plugin lazily (e.g.
    /// `on_command:<id>`, `on_asset_kind:gltf`,
    /// `on_scene_open`). Empty = activate on enable.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub activation_events: Vec<String>,
}

impl Contributions {
    pub fn is_empty(&self) -> bool {
        self.commands.is_empty()
            && self.panels.is_empty()
            && self.inspectors.is_empty()
            && self.overlays.is_empty()
            && self.agent_tools.is_empty()
            && self.asset_adapters.is_empty()
            && self.render_hooks.is_empty()
            && self.templates.is_empty()
    }

    /// Every contributed id, for collision checks.
    pub fn all_ids(&self) -> Vec<&str> {
        let mut ids: Vec<&str> = Vec::new();
        ids.extend(self.commands.iter().map(|c| c.id.as_str()));
        ids.extend(self.panels.iter().map(|c| c.id.as_str()));
        ids.extend(self.inspectors.iter().map(|c| c.id.as_str()));
        ids.extend(self.overlays.iter().map(|c| c.id.as_str()));
        ids.extend(self.agent_tools.iter().map(|c| c.id.as_str()));
        ids.extend(self.asset_adapters.iter().map(|c| c.id.as_str()));
        ids.extend(self.render_hooks.iter().map(|c| c.id.as_str()));
        ids.extend(self.templates.iter().map(|c| c.id.as_str()));
        ids
    }

    /// Capabilities these contributions require. A manifest
    /// that contributes a panel without declaring `editor_ui`
    /// (etc.) is invalid — declaration and contribution must
    /// agree, so the install-time permission list is honest.
    pub fn required_capabilities(&self) -> Vec<Capability> {
        let mut caps = Vec::new();
        if !self.panels.is_empty() || !self.inspectors.is_empty() || !self.overlays.is_empty() {
            caps.push(Capability::EditorUi);
        }
        if !self.commands.is_empty() {
            caps.push(Capability::EditorCommand);
        }
        if !self.agent_tools.is_empty() {
            caps.push(Capability::AgentTool);
        }
        if !self.asset_adapters.is_empty() {
            caps.push(Capability::AssetAdapter);
        }
        if !self.render_hooks.is_empty() {
            caps.push(Capability::RenderHook);
        }
        caps
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CommandContribution {
    pub id: String,
    pub title: String,
    /// Localized titles by BCP-47 tag (e.g. `bn`). The host
    /// falls back to `title`; Bangla is a first-class locale
    /// for this studio (Plan 3 D17).
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub title_i18n: std::collections::BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub keybinding: Option<String>,
    /// Menu path segments, e.g. `["Tools", "Lint"]`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub menu: Vec<String>,
    /// JSON schema for command arguments.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub args_schema: Option<Value>,
    /// Destructive/expensive commands need an approval gate
    /// (Plan 3 D38) even when the capability is granted.
    #[serde(default)]
    pub requires_approval: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PanelContribution {
    pub id: String,
    pub title: String,
    /// Dock zone: left | right | bottom | floating.
    pub zone: String,
    /// Declarative widget tree (host-rendered; no plugin JS
    /// in the editor process for declarative panels).
    pub widgets: Vec<Widget>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "widget", rename_all = "snake_case")]
pub enum Widget {
    Label {
        text: String,
    },
    Button {
        label: String,
        command: String,
    },
    Toggle {
        label: String,
        bind: String,
    },
    Slider {
        label: String,
        bind: String,
        min: f64,
        max: f64,
    },
    TextInput {
        label: String,
        bind: String,
    },
    List {
        bind: String,
    },
    Divider,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InspectorContribution {
    pub id: String,
    /// Node kinds this inspector extends (e.g. `character`).
    pub node_kinds: Vec<String>,
    pub widgets: Vec<Widget>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OverlayContribution {
    pub id: String,
    pub title: String,
    /// Viewport overlay kind: guides | heatmap | annotations.
    pub kind: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AgentToolContribution {
    pub id: String,
    pub description: String,
    /// JSON schema; host validates arguments before dispatch
    /// and rejects schema-less tools (RM-1915).
    pub input_schema: Value,
    #[serde(default)]
    pub requires_approval: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AssetAdapterContribution {
    pub id: String,
    /// File extensions handled, lowercase without dot.
    pub extensions: Vec<String>,
    /// import | derivative | both
    pub mode: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RenderHookContribution {
    pub id: String,
    /// Pass slot: pre_pass | material | post_effect | composite
    pub slot: String,
    /// Declared cost class so the renderer can budget
    /// (RM-1927): cheap | medium | expensive.
    pub cost: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TemplateContribution {
    pub id: String,
    pub title: String,
    /// scene | material | rig | camera | production_preset
    pub kind: String,
    /// Package-relative path to the template payload.
    pub path: String,
}

const PANEL_ZONES: [&str; 4] = ["left", "right", "bottom", "floating"];
const OVERLAY_KINDS: [&str; 3] = ["guides", "heatmap", "annotations"];
const ADAPTER_MODES: [&str; 3] = ["import", "derivative", "both"];
const RENDER_SLOTS: [&str; 4] = ["pre_pass", "material", "post_effect", "composite"];
const COST_CLASSES: [&str; 3] = ["cheap", "medium", "expensive"];
const TEMPLATE_KINDS: [&str; 5] = ["scene", "material", "rig", "camera", "production_preset"];
const ACTIVATION_PREFIXES: [&str; 6] = [
    "on_command:",
    "on_panel:",
    "on_asset_kind:",
    "on_scene_open",
    "on_project_open",
    "on_render_start",
];

fn check_namespaced(plugin_id: &str, id: &str, field: &str, out: &mut Vec<Diagnostic>) {
    let prefix = format!("{plugin_id}.");
    if !id.starts_with(&prefix) || id.len() == prefix.len() {
        out.push(Diagnostic::error(
            "contribution_not_namespaced",
            field,
            format!("contribution id '{id}' must start with '{prefix}'"),
        ));
    }
}

fn check_enum(value: &str, allowed: &[&str], field: &str, what: &str, out: &mut Vec<Diagnostic>) {
    if !allowed.contains(&value) {
        out.push(Diagnostic::error(
            "contribution_bad_value",
            field,
            format!("{what} '{value}' is not one of {}", allowed.join("|")),
        ));
    }
}

fn check_widgets(widgets: &[Widget], field: &str, out: &mut Vec<Diagnostic>) {
    for widget in widgets {
        if let Widget::Slider { min, max, .. } = widget {
            if !min.is_finite() || !max.is_finite() || min >= max {
                out.push(Diagnostic::error(
                    "widget_bad_range",
                    field,
                    format!("slider range [{min}, {max}] is empty or non-finite"),
                ));
            }
        }
    }
}

/// Validate contributions against the owning plugin id.
/// Also rejects duplicate ids inside one plugin; cross-plugin
/// collisions are checked by the registry.
pub fn validate_contributions(plugin_id: &str, c: &Contributions) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    let mut seen = std::collections::BTreeSet::new();
    for id in c.all_ids() {
        if !seen.insert(id.to_string()) {
            out.push(Diagnostic::error(
                "contribution_duplicate_id",
                "contributions",
                format!("duplicate contribution id '{id}'"),
            ));
        }
    }
    for cmd in &c.commands {
        check_namespaced(plugin_id, &cmd.id, "contributions.commands", &mut out);
        if cmd.title.trim().is_empty() {
            out.push(Diagnostic::error(
                "contribution_empty_title",
                "contributions.commands",
                format!("command '{}' has an empty title", cmd.id),
            ));
        }
    }
    for panel in &c.panels {
        check_namespaced(plugin_id, &panel.id, "contributions.panels", &mut out);
        check_enum(
            &panel.zone,
            &PANEL_ZONES,
            "contributions.panels",
            "panel zone",
            &mut out,
        );
        check_widgets(&panel.widgets, "contributions.panels", &mut out);
    }
    for insp in &c.inspectors {
        check_namespaced(plugin_id, &insp.id, "contributions.inspectors", &mut out);
        if insp.node_kinds.is_empty() {
            out.push(Diagnostic::error(
                "inspector_no_node_kinds",
                "contributions.inspectors",
                format!("inspector '{}' extends no node kinds", insp.id),
            ));
        }
        check_widgets(&insp.widgets, "contributions.inspectors", &mut out);
    }
    for overlay in &c.overlays {
        check_namespaced(plugin_id, &overlay.id, "contributions.overlays", &mut out);
        check_enum(
            &overlay.kind,
            &OVERLAY_KINDS,
            "contributions.overlays",
            "overlay kind",
            &mut out,
        );
    }
    for tool in &c.agent_tools {
        check_namespaced(plugin_id, &tool.id, "contributions.agent_tools", &mut out);
        if tool.description.trim().is_empty() {
            out.push(Diagnostic::error(
                "agent_tool_empty_description",
                "contributions.agent_tools",
                format!(
                    "agent tool '{}' needs a description agents can route on",
                    tool.id
                ),
            ));
        }
        let schema_ok = tool
            .input_schema
            .get("type")
            .and_then(Value::as_str)
            .map(|t| t == "object")
            .unwrap_or(false);
        if !schema_ok {
            out.push(Diagnostic::error(
                "agent_tool_schema_not_object",
                "contributions.agent_tools",
                format!(
                    "agent tool '{}' input_schema must be a JSON object schema",
                    tool.id
                ),
            ));
        }
    }
    for adapter in &c.asset_adapters {
        check_namespaced(
            plugin_id,
            &adapter.id,
            "contributions.asset_adapters",
            &mut out,
        );
        check_enum(
            &adapter.mode,
            &ADAPTER_MODES,
            "contributions.asset_adapters",
            "adapter mode",
            &mut out,
        );
        if adapter.extensions.is_empty()
            || adapter
                .extensions
                .iter()
                .any(|e| e.is_empty() || e.starts_with('.') || e != &e.to_ascii_lowercase())
        {
            out.push(Diagnostic::error(
                "adapter_bad_extensions",
                "contributions.asset_adapters",
                format!(
                    "adapter '{}' extensions must be lowercase without dots",
                    adapter.id
                ),
            ));
        }
    }
    for hook in &c.render_hooks {
        check_namespaced(plugin_id, &hook.id, "contributions.render_hooks", &mut out);
        check_enum(
            &hook.slot,
            &RENDER_SLOTS,
            "contributions.render_hooks",
            "render slot",
            &mut out,
        );
        check_enum(
            &hook.cost,
            &COST_CLASSES,
            "contributions.render_hooks",
            "cost class",
            &mut out,
        );
    }
    for tpl in &c.templates {
        check_namespaced(plugin_id, &tpl.id, "contributions.templates", &mut out);
        check_enum(
            &tpl.kind,
            &TEMPLATE_KINDS,
            "contributions.templates",
            "template kind",
            &mut out,
        );
        if tpl.path.starts_with('/') || tpl.path.split('/').any(|s| s == "..") {
            out.push(Diagnostic::error(
                "template_path_escapes_package",
                "contributions.templates",
                format!(
                    "template '{}' path '{}' must stay inside the package",
                    tpl.id, tpl.path
                ),
            ));
        }
    }
    for event in &c.activation_events {
        if !ACTIVATION_PREFIXES.iter().any(|p| event.starts_with(p)) {
            out.push(Diagnostic {
                code: "activation_event_unknown".to_string(),
                severity: Severity::Warning,
                field: "contributions.activation_events".to_string(),
                message: format!("unknown activation event '{event}'; plugin activates on enable"),
            });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diagnostics_ok;
    use serde_json::json;

    fn sample() -> Contributions {
        Contributions {
            commands: vec![CommandContribution {
                id: "acme.lint.run".into(),
                title: "Run Lint".into(),
                title_i18n: [("bn".to_string(), "লিন্ট চালান".to_string())].into(),
                keybinding: Some("ctrl+alt+l".into()),
                menu: vec!["Tools".into()],
                args_schema: None,
                requires_approval: false,
            }],
            panels: vec![PanelContribution {
                id: "acme.lint.panel".into(),
                title: "Lint".into(),
                zone: "right".into(),
                widgets: vec![Widget::Button {
                    label: "Run".into(),
                    command: "acme.lint.run".into(),
                }],
            }],
            agent_tools: vec![AgentToolContribution {
                id: "acme.lint.check".into(),
                description: "Check subtitles".into(),
                input_schema: json!({"type": "object", "properties": {}}),
                requires_approval: false,
            }],
            activation_events: vec!["on_command:acme.lint.run".into()],
            ..Default::default()
        }
    }

    #[test]
    fn valid_contributions_pass_and_imply_capabilities() {
        let c = sample();
        assert!(diagnostics_ok(&validate_contributions("acme.lint", &c)));
        let caps = c.required_capabilities();
        assert!(caps.contains(&Capability::EditorUi));
        assert!(caps.contains(&Capability::EditorCommand));
        assert!(caps.contains(&Capability::AgentTool));
    }

    #[test]
    fn unnamespaced_and_duplicate_ids_are_errors() {
        let mut c = sample();
        c.commands[0].id = "core.render".into(); // shadowing core
        c.panels[0].id = "acme.lint.check".into(); // duplicates agent tool
        let diags = validate_contributions("acme.lint", &c);
        assert!(diags
            .iter()
            .any(|d| d.code == "contribution_not_namespaced"));
        assert!(diags.iter().any(|d| d.code == "contribution_duplicate_id"));
    }

    #[test]
    fn bad_enums_schemas_and_paths_are_errors() {
        let c = Contributions {
            panels: vec![PanelContribution {
                id: "a.b.p".into(),
                title: "P".into(),
                zone: "ceiling".into(),
                widgets: vec![Widget::Slider {
                    label: "x".into(),
                    bind: "x".into(),
                    min: 2.0,
                    max: 1.0,
                }],
            }],
            agent_tools: vec![AgentToolContribution {
                id: "a.b.t".into(),
                description: "t".into(),
                input_schema: json!({"type": "array"}),
                requires_approval: false,
            }],
            templates: vec![TemplateContribution {
                id: "a.b.tpl".into(),
                title: "T".into(),
                kind: "scene".into(),
                path: "../escape.ron".into(),
            }],
            ..Default::default()
        };
        let codes: Vec<String> = validate_contributions("a.b", &c)
            .into_iter()
            .map(|d| d.code)
            .collect();
        for want in [
            "contribution_bad_value",
            "widget_bad_range",
            "agent_tool_schema_not_object",
            "template_path_escapes_package",
        ] {
            assert!(codes.iter().any(|c| c == want), "missing {want}: {codes:?}");
        }
    }
}
