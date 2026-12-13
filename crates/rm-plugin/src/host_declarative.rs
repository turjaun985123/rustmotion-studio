//! Declarative plugin host execution (Phase D; RM-1904/
//! RM-1905/RM-1911..1917/RM-1927 execution leg, Plan 3 H06 x
//! D14/D15/D40).
//!
//! The host that actually executes declarative plugins: no
//! plugin code runs (`exec_sandbox::EnforcementLevel::
//! DeclarativeOnly` — real confinement), the host interprets
//! the manifest's contributions itself. Commands and agent
//! tools are dispatched only after approval gating, JSON
//! argument-schema validation and the `exec_host` session
//! capability/budget gate; panels are rendered from the
//! typed widget tree against host-supplied state; template
//! payloads are read from the package root only through the
//! `exec_sandbox` mount verdict plus a canonical-path check
//! so symlinks cannot escape either.
//!
//! Capability law: the caller grants a subset of what the
//! manifest declares — granting more than declared is
//! refused at load (escalation is a re-approval event, never
//! a host decision). Every dispatch is admitted through
//! `PluginSession::admit_call` with the exact scoped grant
//! string, so budgets, faults, quarantine and audit apply
//! identically to declarative and subprocess plugins.
//! Schema/approval checks run before admission so a refused
//! dispatch does not burn call budget; capability denial is
//! recorded by the session as a denied-action fault.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::capability::{Capability, CapabilitySet};
use crate::contributions::Widget;
use crate::exec_host::{FaultKind, HostBudgets, HostError, PluginSession, SessionState};
use crate::exec_sandbox::{
    enforcement_for, evaluate, AttemptedAction, EnforcementLevel, Escalation, PluginExecutionKind,
    SandboxGrants, Verdict, ViolationTracker,
};
use crate::manifest::{EntryPoint, Manifest, PluginKind};

/// Cap on template payload bytes read through the host.
pub const MAX_TEMPLATE_BYTES: u64 = 16 * 1024 * 1024;

#[derive(Debug)]
pub enum DeclarativeError {
    Invalid(String),
    Denied(String),
    ApprovalRequired(String),
    Schema(String),
    Host(HostError),
    Io {
        path: String,
        source: std::io::Error,
    },
}

impl std::fmt::Display for DeclarativeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Invalid(m) => write!(f, "invalid declarative plugin: {m}"),
            Self::Denied(m) => write!(f, "denied: {m}"),
            Self::ApprovalRequired(id) => {
                write!(f, "approval required before dispatching {id}")
            }
            Self::Schema(m) => write!(f, "argument schema: {m}"),
            Self::Host(e) => write!(f, "plugin session: {e}"),
            Self::Io { path, source } => write!(f, "io on {path}: {source}"),
        }
    }
}
impl std::error::Error for DeclarativeError {}
impl From<HostError> for DeclarativeError {
    fn from(e: HostError) -> Self {
        Self::Host(e)
    }
}
pub type DResult<T> = Result<T, DeclarativeError>;

fn invalid(m: impl Into<String>) -> DeclarativeError {
    DeclarativeError::Invalid(m.into())
}

/// Exact scoped grant string the session gate matches on,
/// e.g. `fs_read:assets/` or `editor_command`.
pub fn capability_grant_string(cap: &Capability) -> String {
    match cap {
        Capability::FsRead { path } => format!("fs_read:{path}"),
        Capability::FsWrite { path } => format!("fs_write:{path}"),
        Capability::Network { host } => format!("network:{host}"),
        other => other.as_str().to_string(),
    }
}

/// What activation exposes: contributions whose required
/// capability was actually granted. Declared-but-ungranted
/// contributions are listed as withheld, never half-enabled.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ActivationPlan {
    pub commands: Vec<String>,
    pub panels: Vec<String>,
    pub inspectors: Vec<String>,
    pub overlays: Vec<String>,
    pub agent_tools: Vec<String>,
    pub asset_adapters: Vec<String>,
    pub render_hooks: Vec<String>,
    pub templates: Vec<String>,
    pub withheld: Vec<String>,
}

/// A validated command dispatch the caller (session/editor)
/// executes as a typed edit or UI action. The plugin itself
/// produced no code and no effects beyond this plan.
#[derive(Debug, Clone, PartialEq)]
pub struct CommandDispatch {
    pub command_id: String,
    pub title: String,
    pub menu: Vec<String>,
    pub args: Value,
}

/// A validated agent-tool dispatch, schema-checked.
#[derive(Debug, Clone, PartialEq)]
pub struct AgentToolDispatch {
    pub tool_id: String,
    pub args: Value,
}

/// One host-rendered widget with state resolved.
#[derive(Debug, Clone, PartialEq)]
pub enum RenderedWidget {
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
        value: bool,
    },
    Slider {
        label: String,
        bind: String,
        min: f64,
        max: f64,
        value: f64,
    },
    TextInput {
        label: String,
        bind: String,
        value: String,
    },
    List {
        bind: String,
        items: Vec<String>,
    },
    Divider,
}

/// A rendered panel: title, zone and resolved widgets.
#[derive(Debug, Clone, PartialEq)]
pub struct RenderedPanel {
    pub panel_id: String,
    pub title: String,
    pub zone: String,
    pub widgets: Vec<RenderedWidget>,
}

/// The declarative host for one loaded plugin.
#[derive(Debug)]
pub struct DeclarativeHost {
    manifest: Manifest,
    granted: CapabilitySet,
    session: PluginSession,
    sandbox: SandboxGrants,
    violations: ViolationTracker,
}

impl DeclarativeHost {
    /// Load and validate. Refuses non-declarative kinds,
    /// manifests with error diagnostics, and grants beyond
    /// what the manifest declares.
    pub fn load(
        manifest: Manifest,
        granted: CapabilitySet,
        sandbox: SandboxGrants,
        budgets: HostBudgets,
    ) -> DResult<Self> {
        if !matches!(
            manifest.kind,
            PluginKind::Declarative | PluginKind::TemplatePack
        ) || manifest.entry != EntryPoint::None
        {
            return Err(invalid(format!(
                "kind '{}' is not declarative; use the subprocess/WASM host",
                manifest.kind.as_str()
            )));
        }
        debug_assert_eq!(
            enforcement_for(PluginExecutionKind::Declarative),
            EnforcementLevel::DeclarativeOnly
        );
        let errors: Vec<String> = manifest
            .validate()
            .into_iter()
            .filter(|d| d.is_error())
            .map(|d| format!("{}: {}", d.code, d.message))
            .collect();
        if !errors.is_empty() {
            return Err(invalid(errors.join("; ")));
        }
        for cap in granted.iter() {
            if !manifest
                .capabilities
                .iter()
                .any(|declared| declared.covers(cap))
            {
                return Err(DeclarativeError::Denied(format!(
                    "grant {} exceeds declared capabilities",
                    capability_grant_string(cap)
                )));
            }
        }
        let grant_strings: BTreeSet<String> = granted.iter().map(capability_grant_string).collect();
        let session = PluginSession::new(&manifest.id, grant_strings, budgets)?;
        Ok(Self {
            manifest,
            granted,
            session,
            sandbox,
            violations: ViolationTracker::new(60_000),
        })
    }

    pub fn plugin_id(&self) -> &str {
        &self.manifest.id
    }

    pub fn state(&self) -> SessionState {
        self.session.state()
    }

    pub fn session(&self) -> &PluginSession {
        &self.session
    }

    pub fn activate(&mut self, now_ms: u64) -> DResult<ActivationPlan> {
        self.session.activate(now_ms)?;
        let c = &self.manifest.contributions;
        let mut plan = ActivationPlan::default();
        let has = |cap: &Capability| self.granted.contains(cap);
        if has(&Capability::EditorCommand) {
            plan.commands = c.commands.iter().map(|x| x.id.clone()).collect();
        } else {
            plan.withheld
                .extend(c.commands.iter().map(|x| x.id.clone()));
        }
        if has(&Capability::EditorUi) {
            plan.panels = c.panels.iter().map(|x| x.id.clone()).collect();
            plan.inspectors = c.inspectors.iter().map(|x| x.id.clone()).collect();
            plan.overlays = c.overlays.iter().map(|x| x.id.clone()).collect();
        } else {
            plan.withheld.extend(c.panels.iter().map(|x| x.id.clone()));
            plan.withheld
                .extend(c.inspectors.iter().map(|x| x.id.clone()));
            plan.withheld
                .extend(c.overlays.iter().map(|x| x.id.clone()));
        }
        if has(&Capability::AgentTool) {
            plan.agent_tools = c.agent_tools.iter().map(|x| x.id.clone()).collect();
        } else {
            plan.withheld
                .extend(c.agent_tools.iter().map(|x| x.id.clone()));
        }
        if has(&Capability::AssetAdapter) {
            plan.asset_adapters = c.asset_adapters.iter().map(|x| x.id.clone()).collect();
        } else {
            plan.withheld
                .extend(c.asset_adapters.iter().map(|x| x.id.clone()));
        }
        if has(&Capability::RenderHook) {
            plan.render_hooks = c.render_hooks.iter().map(|x| x.id.clone()).collect();
        } else {
            plan.withheld
                .extend(c.render_hooks.iter().map(|x| x.id.clone()));
        }
        // Templates need no surface capability; reading one
        // still passes the sandbox mount gate at read time.
        plan.templates = c.templates.iter().map(|x| x.id.clone()).collect();
        Ok(plan)
    }

    pub fn suspend(&mut self, now_ms: u64, reason: &str) {
        self.session.suspend(now_ms, reason);
    }

    pub fn revoke(&mut self, now_ms: u64, reason: &str) {
        self.session.revoke(now_ms, reason);
    }

    /// Dispatch a contributed command. `locale` picks a
    /// localized title when the contribution carries one
    /// (Bangla is first-class; fallback is the base title).
    pub fn invoke_command(
        &mut self,
        command_id: &str,
        args: Value,
        approved: bool,
        locale: Option<&str>,
        now_ms: u64,
        elapsed_ms: u64,
    ) -> DResult<CommandDispatch> {
        let command = self
            .manifest
            .contributions
            .commands
            .iter()
            .find(|c| c.id == command_id)
            .ok_or_else(|| invalid(format!("unknown command {command_id}")))?
            .clone();
        if command.requires_approval && !approved {
            return Err(DeclarativeError::ApprovalRequired(command_id.to_string()));
        }
        if let Some(schema) = &command.args_schema {
            validate_args(schema, &args)?;
        }
        self.session.admit_call("editor_command", now_ms)?;
        let title = locale
            .and_then(|tag| command.title_i18n.get(tag))
            .cloned()
            .unwrap_or_else(|| command.title.clone());
        let dispatch = CommandDispatch {
            command_id: command.id.clone(),
            title,
            menu: command.menu.clone(),
            args,
        };
        let output = serde_json::to_vec(&dispatch.args).map_or(0, |v| v.len());
        self.session.finish_call(elapsed_ms, output as u64, now_ms);
        Ok(dispatch)
    }

    /// Dispatch a contributed agent tool (schema-validated,
    /// approval-gated like commands).
    pub fn invoke_agent_tool(
        &mut self,
        tool_id: &str,
        args: Value,
        approved: bool,
        now_ms: u64,
        elapsed_ms: u64,
    ) -> DResult<AgentToolDispatch> {
        let tool = self
            .manifest
            .contributions
            .agent_tools
            .iter()
            .find(|t| t.id == tool_id)
            .ok_or_else(|| invalid(format!("unknown agent tool {tool_id}")))?
            .clone();
        if tool.requires_approval && !approved {
            return Err(DeclarativeError::ApprovalRequired(tool_id.to_string()));
        }
        validate_args(&tool.input_schema, &args)?;
        self.session.admit_call("agent_tool", now_ms)?;
        let output = serde_json::to_vec(&args).map_or(0, |v| v.len());
        self.session.finish_call(elapsed_ms, output as u64, now_ms);
        Ok(AgentToolDispatch {
            tool_id: tool.id.clone(),
            args,
        })
    }

    /// Render a contributed panel against host state. Slider
    /// values are clamped into their declared range; a
    /// button naming a command this plugin does not
    /// contribute is refused (no cross-plugin dispatch).
    pub fn render_panel(
        &mut self,
        panel_id: &str,
        state: &BTreeMap<String, Value>,
        now_ms: u64,
        elapsed_ms: u64,
    ) -> DResult<RenderedPanel> {
        let panel = self
            .manifest
            .contributions
            .panels
            .iter()
            .find(|p| p.id == panel_id)
            .ok_or_else(|| invalid(format!("unknown panel {panel_id}")))?
            .clone();
        self.session.admit_call("editor_ui", now_ms)?;
        let mut widgets = Vec::with_capacity(panel.widgets.len());
        for widget in &panel.widgets {
            widgets.push(match widget {
                Widget::Label { text } => RenderedWidget::Label { text: text.clone() },
                Widget::Button { label, command } => {
                    if !self
                        .manifest
                        .contributions
                        .commands
                        .iter()
                        .any(|c| &c.id == command)
                    {
                        self.session.record_fault(
                            FaultKind::DeniedAction,
                            now_ms,
                            "panel button names foreign command",
                        );
                        return Err(DeclarativeError::Denied(format!(
                            "panel button command {command} is not contributed by {}",
                            self.manifest.id
                        )));
                    }
                    RenderedWidget::Button {
                        label: label.clone(),
                        command: command.clone(),
                    }
                }
                Widget::Toggle { label, bind } => RenderedWidget::Toggle {
                    label: label.clone(),
                    bind: bind.clone(),
                    value: state.get(bind).and_then(Value::as_bool).unwrap_or(false),
                },
                Widget::Slider {
                    label,
                    bind,
                    min,
                    max,
                } => {
                    let raw = state.get(bind).and_then(Value::as_f64).unwrap_or(*min);
                    RenderedWidget::Slider {
                        label: label.clone(),
                        bind: bind.clone(),
                        min: *min,
                        max: *max,
                        value: raw.clamp(*min, *max),
                    }
                }
                Widget::TextInput { label, bind } => RenderedWidget::TextInput {
                    label: label.clone(),
                    bind: bind.clone(),
                    value: state
                        .get(bind)
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_string(),
                },
                Widget::List { bind } => RenderedWidget::List {
                    bind: bind.clone(),
                    items: state
                        .get(bind)
                        .and_then(Value::as_array)
                        .map(|items| {
                            items
                                .iter()
                                .map(|v| match v {
                                    Value::String(s) => s.clone(),
                                    other => other.to_string(),
                                })
                                .collect()
                        })
                        .unwrap_or_default(),
                },
                Widget::Divider => RenderedWidget::Divider,
            });
        }
        self.session.finish_call(elapsed_ms, 0, now_ms);
        Ok(RenderedPanel {
            panel_id: panel.id.clone(),
            title: panel.title.clone(),
            zone: panel.zone.clone(),
            widgets,
        })
    }

    /// Read a contributed template payload from the package
    /// root. The sandbox mount verdict runs on the declared
    /// path, the canonical path must stay inside the
    /// canonical root (symlink escape refused), and the read
    /// is size-capped. Denials escalate through the violation
    /// tracker (warn → suspend → quarantine).
    pub fn read_template(
        &mut self,
        template_id: &str,
        package_root: &Path,
        now_ms: u64,
        elapsed_ms: u64,
    ) -> DResult<Vec<u8>> {
        let template = self
            .manifest
            .contributions
            .templates
            .iter()
            .find(|t| t.id == template_id)
            .ok_or_else(|| invalid(format!("unknown template {template_id}")))?
            .clone();
        let verdict = evaluate(
            &self.sandbox,
            &AttemptedAction::ReadFile {
                path: template.path.clone(),
            },
        );
        if let Verdict::Deny { code, reason } = verdict {
            self.note_violation(now_ms, code);
            return Err(DeclarativeError::Denied(reason));
        }
        // Admit under the exact covering fs_read grant.
        let grant = self
            .granted
            .iter()
            .find(|cap| {
                matches!(cap, Capability::FsRead { .. })
                    && cap.covers(&Capability::FsRead {
                        path: template.path.clone(),
                    })
            })
            .map(capability_grant_string);
        let Some(grant) = grant else {
            self.note_violation(now_ms, "sandbox_path_not_granted");
            return Err(DeclarativeError::Denied(format!(
                "no fs_read grant covers {}",
                template.path
            )));
        };
        self.session.admit_call(&grant, now_ms)?;
        let root = package_root
            .canonicalize()
            .map_err(|e| DeclarativeError::Io {
                path: package_root.display().to_string(),
                source: e,
            })?;
        let joined: PathBuf = root.join(&template.path);
        let canonical = joined.canonicalize().map_err(|e| DeclarativeError::Io {
            path: joined.display().to_string(),
            source: e,
        })?;
        if !canonical.starts_with(&root) {
            self.note_violation(now_ms, "sandbox_path_escape");
            return Err(DeclarativeError::Denied(format!(
                "template {} escapes the package root",
                template.path
            )));
        }
        let metadata = std::fs::metadata(&canonical).map_err(|e| DeclarativeError::Io {
            path: canonical.display().to_string(),
            source: e,
        })?;
        if metadata.len() > MAX_TEMPLATE_BYTES {
            return Err(invalid(format!(
                "template {} is {} bytes, over cap {MAX_TEMPLATE_BYTES}",
                template.path,
                metadata.len()
            )));
        }
        let bytes = std::fs::read(&canonical).map_err(|e| DeclarativeError::Io {
            path: canonical.display().to_string(),
            source: e,
        })?;
        self.session
            .finish_call(elapsed_ms, bytes.len() as u64, now_ms);
        Ok(bytes)
    }

    fn note_violation(&mut self, now_ms: u64, code: &str) {
        match self.violations.record_violation(now_ms) {
            Escalation::Warn => {}
            Escalation::Suspend => self.session.suspend(now_ms, code),
            Escalation::Quarantine => {
                self.session
                    .record_fault(FaultKind::DeniedAction, now_ms, code);
                self.session
                    .record_fault(FaultKind::DeniedAction, now_ms, code);
            }
        }
    }
}

/// Minimal JSON-schema validation for command/tool args:
/// `type` (object/array/string/number/integer/boolean/null),
/// `required`, `properties` (recursive), `items`,
/// `additionalProperties: false`, `enum`, `minimum`/
/// `maximum`, `minLength`/`maxLength`. Unknown keywords are
/// ignored, matching JSON-schema's annotation default; the
/// host never executes schema content.
pub fn validate_args(schema: &Value, args: &Value) -> DResult<()> {
    validate_at(schema, args, "$")
}

fn schema_err(path: &str, message: impl Into<String>) -> DeclarativeError {
    DeclarativeError::Schema(format!("{path}: {}", message.into()))
}

fn validate_at(schema: &Value, value: &Value, path: &str) -> DResult<()> {
    let Some(schema) = schema.as_object() else {
        return Ok(()); // non-object schema: no constraints
    };
    if let Some(allowed) = schema.get("enum").and_then(Value::as_array) {
        if !allowed.contains(value) {
            return Err(schema_err(path, "value not in enum"));
        }
    }
    if let Some(kind) = schema.get("type").and_then(Value::as_str) {
        let ok = match kind {
            "object" => value.is_object(),
            "array" => value.is_array(),
            "string" => value.is_string(),
            "number" => value.is_number(),
            "integer" => value.as_i64().is_some() || value.as_u64().is_some(),
            "boolean" => value.is_boolean(),
            "null" => value.is_null(),
            _ => true,
        };
        if !ok {
            return Err(schema_err(path, format!("expected {kind}")));
        }
    }
    if let Some(object) = value.as_object() {
        if let Some(required) = schema.get("required").and_then(Value::as_array) {
            for key in required.iter().filter_map(Value::as_str) {
                if !object.contains_key(key) {
                    return Err(schema_err(path, format!("missing required '{key}'")));
                }
            }
        }
        let properties = schema.get("properties").and_then(Value::as_object);
        if let Some(properties) = properties {
            for (key, prop_schema) in properties {
                if let Some(prop_value) = object.get(key) {
                    validate_at(prop_schema, prop_value, &format!("{path}.{key}"))?;
                }
            }
        }
        if schema.get("additionalProperties") == Some(&Value::Bool(false)) {
            for key in object.keys() {
                if properties.is_none_or(|p| !p.contains_key(key)) {
                    return Err(schema_err(path, format!("unexpected property '{key}'")));
                }
            }
        }
    }
    if let (Some(items), Some(array)) = (schema.get("items"), value.as_array()) {
        for (i, item) in array.iter().enumerate() {
            validate_at(items, item, &format!("{path}[{i}]"))?;
        }
    }
    if let Some(n) = value.as_f64() {
        if let Some(min) = schema.get("minimum").and_then(Value::as_f64) {
            if n < min {
                return Err(schema_err(path, format!("{n} below minimum {min}")));
            }
        }
        if let Some(max) = schema.get("maximum").and_then(Value::as_f64) {
            if n > max {
                return Err(schema_err(path, format!("{n} above maximum {max}")));
            }
        }
    }
    if let Some(s) = value.as_str() {
        let len = s.chars().count() as u64;
        if let Some(min) = schema.get("minLength").and_then(Value::as_u64) {
            if len < min {
                return Err(schema_err(path, "string below minLength"));
            }
        }
        if let Some(max) = schema.get("maxLength").and_then(Value::as_u64) {
            if len > max {
                return Err(schema_err(path, "string above maxLength"));
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::exec_sandbox::MountGrant;
    use serde_json::json;

    const MANIFEST: &str = r#"{
        "schema_version": 2,
        "id": "acme.decl",
        "name": "Decl",
        "version": "1.0.0",
        "kind": "declarative",
        "entry": {"type": "none"},
        "compat": {"api_version": 2},
        "capabilities": [
            {"kind": "editor_command"},
            {"kind": "editor_ui"},
            {"kind": "agent_tool"},
            {"kind": "fs_read", "path": "templates"}
        ],
        "contributions": {
            "commands": [{
                "id": "acme.decl.greet",
                "title": "Greet",
                "title_i18n": {"bn": "শুভেচ্ছা"},
                "menu": ["Tools"],
                "args_schema": {
                    "type": "object",
                    "required": ["name"],
                    "properties": {"name": {"type": "string", "minLength": 1}},
                    "additionalProperties": false
                },
                "requires_approval": true
            }],
            "panels": [{
                "id": "acme.decl.panel",
                "title": "Decl Panel",
                "zone": "right",
                "widgets": [
                    {"widget": "label", "text": "hi"},
                    {"widget": "slider", "label": "Gain", "bind": "gain", "min": 0.0, "max": 1.0},
                    {"widget": "button", "label": "Greet", "command": "acme.decl.greet"}
                ]
            }],
            "agent_tools": [{
                "id": "acme.decl.lookup",
                "description": "look up",
                "input_schema": {
                    "type": "object",
                    "required": ["q"],
                    "properties": {"q": {"type": "string"}}
                }
            }],
            "templates": [{
                "id": "acme.decl.scene",
                "title": "Scene",
                "kind": "scene",
                "path": "templates/scene.json"
            }]
        },
        "license": {"spdx": "MIT"}
    }"#;

    fn grants() -> CapabilitySet {
        CapabilitySet::new([
            Capability::EditorCommand,
            Capability::EditorUi,
            Capability::AgentTool,
            Capability::FsRead {
                path: "templates".to_string(),
            },
        ])
    }

    fn sandbox() -> SandboxGrants {
        SandboxGrants {
            mounts: vec![MountGrant {
                prefix: "templates/".to_string(),
                writable: false,
            }],
            ..SandboxGrants::default()
        }
    }

    fn host() -> DeclarativeHost {
        let manifest = Manifest::from_json(MANIFEST).unwrap();
        let mut h =
            DeclarativeHost::load(manifest, grants(), sandbox(), HostBudgets::default()).unwrap();
        let plan = h.activate(0).unwrap();
        assert_eq!(plan.commands, vec!["acme.decl.greet".to_string()]);
        assert!(plan.withheld.is_empty());
        h
    }

    #[test]
    fn command_dispatch_approval_schema_and_locale() {
        let mut h = host();
        // Approval gate first: no budget burned.
        let err = h.invoke_command(
            "acme.decl.greet",
            json!({"name": "Rahim"}),
            false,
            Some("bn"),
            1,
            1,
        );
        assert!(matches!(err, Err(DeclarativeError::ApprovalRequired(_))));
        assert_eq!(h.session().calls(), 0);
        // Schema violations refused before admission.
        assert!(matches!(
            h.invoke_command("acme.decl.greet", json!({}), true, None, 2, 1),
            Err(DeclarativeError::Schema(_))
        ));
        assert!(matches!(
            h.invoke_command(
                "acme.decl.greet",
                json!({"name": "x", "extra": 1}),
                true,
                None,
                2,
                1
            ),
            Err(DeclarativeError::Schema(_))
        ));
        assert_eq!(h.session().calls(), 0);
        let dispatch = h
            .invoke_command(
                "acme.decl.greet",
                json!({"name": "Rahim"}),
                true,
                Some("bn"),
                3,
                1,
            )
            .unwrap();
        assert_eq!(dispatch.title, "শুভেচ্ছা");
        assert_eq!(dispatch.menu, vec!["Tools".to_string()]);
        assert_eq!(h.session().calls(), 1);
    }

    #[test]
    fn ungranted_capability_is_denied_and_counted_as_fault() {
        let manifest = Manifest::from_json(MANIFEST).unwrap();
        let mut h = DeclarativeHost::load(
            manifest,
            CapabilitySet::new([Capability::EditorUi]),
            sandbox(),
            HostBudgets::default(),
        )
        .unwrap();
        let plan = h.activate(0).unwrap();
        assert!(plan.withheld.contains(&"acme.decl.greet".to_string()));
        let err = h.invoke_command("acme.decl.greet", json!({"name": "x"}), true, None, 1, 1);
        assert!(matches!(err, Err(DeclarativeError::Host(_))));
        assert_eq!(h.session().faults(), 2, "denied probe counts double");
    }

    #[test]
    fn grant_beyond_declared_is_refused_at_load() {
        let manifest = Manifest::from_json(MANIFEST).unwrap();
        let mut caps: Vec<Capability> = grants().iter().cloned().collect();
        caps.push(Capability::ProcessSpawn);
        let result = DeclarativeHost::load(
            manifest,
            CapabilitySet::new(caps),
            sandbox(),
            HostBudgets::default(),
        );
        assert!(matches!(result, Err(DeclarativeError::Denied(_))));
    }

    #[test]
    fn panel_render_resolves_state_and_clamps_slider() {
        let mut h = host();
        let mut state = BTreeMap::new();
        state.insert("gain".to_string(), json!(7.5));
        let panel = h.render_panel("acme.decl.panel", &state, 1, 1).unwrap();
        assert_eq!(panel.zone, "right");
        assert!(matches!(
            panel.widgets[1],
            RenderedWidget::Slider { value, .. } if value == 1.0
        ));
        assert!(matches!(
            &panel.widgets[2],
            RenderedWidget::Button { command, .. } if command == "acme.decl.greet"
        ));
    }

    #[test]
    fn agent_tool_dispatch_and_suspended_refusal() {
        let mut h = host();
        let dispatch = h
            .invoke_agent_tool("acme.decl.lookup", json!({"q": "fox"}), false, 1, 1)
            .unwrap();
        assert_eq!(dispatch.args["q"], json!("fox"));
        h.suspend(2, "operator");
        assert!(h
            .invoke_agent_tool("acme.decl.lookup", json!({"q": "fox"}), false, 3, 1)
            .is_err());
    }

    #[test]
    fn template_read_through_mount_and_escape_denied() {
        let dir = std::env::temp_dir().join(format!(
            "rm-host-decl-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        std::fs::create_dir_all(dir.join("templates")).unwrap();
        std::fs::write(dir.join("templates/scene.json"), b"{\"scene\":1}").unwrap();
        let mut h = host();
        let bytes = h.read_template("acme.decl.scene", &dir, 1, 1).unwrap();
        assert_eq!(bytes, b"{\"scene\":1}");
        // Same plugin, sandbox without the mount: denied.
        let manifest = Manifest::from_json(MANIFEST).unwrap();
        let mut h2 = DeclarativeHost::load(
            manifest,
            grants(),
            SandboxGrants::default(),
            HostBudgets::default(),
        )
        .unwrap();
        h2.activate(0).unwrap();
        assert!(matches!(
            h2.read_template("acme.decl.scene", &dir, 1, 1),
            Err(DeclarativeError::Denied(_))
        ));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn schema_validator_covers_core_keywords() {
        let schema = json!({
            "type": "object",
            "properties": {
                "n": {"type": "integer", "minimum": 1, "maximum": 10},
                "tags": {"type": "array", "items": {"type": "string"}},
                "mode": {"enum": ["a", "b"]}
            }
        });
        assert!(validate_args(&schema, &json!({"n": 5, "tags": ["x"], "mode": "a"})).is_ok());
        assert!(validate_args(&schema, &json!({"n": 0})).is_err());
        assert!(validate_args(&schema, &json!({"n": 1.5})).is_err());
        assert!(validate_args(&schema, &json!({"tags": [1]})).is_err());
        assert!(validate_args(&schema, &json!({"mode": "c"})).is_err());
    }
}
