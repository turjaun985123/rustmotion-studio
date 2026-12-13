//! Dimension-surfaces pack: D05 RMScript API and D06 editor
//! surface descriptor models.
//!
//! Phase A write-all: not yet wired into `lib.rs`. Self-contained
//! (std + serde), no I/O.
//!
//! Contracts modelled:
//! - D05: a typed RMScript surface per workstream — module path,
//!   function signatures with unit/handle-aware types, the
//!   capability each function needs (never above the session
//!   command it lowers to), and a runnable example snippet that
//!   is lint-checked here (balanced delimiters, calls the
//!   declared function, no forbidden host access). RMScript is
//!   sandboxed: filesystem/network/process access from a script
//!   surface is a contract violation, not a feature.
//! - D06: an editor surface per workstream — panel / inspector /
//!   overlay / timeline-lane contract with keyboard path,
//!   accessibility label, empty/error/loading states, and the
//!   hard rule from the registry audit (RM-1600): no UI-only
//!   mutations. Every mutating editor affordance names the
//!   session command it dispatches, so undo/journal/MCP parity
//!   cannot be bypassed by a panel.
#![allow(dead_code)]

use serde::{Deserialize, Serialize};

pub const SCRIPT_EDITOR_SCHEMA_VERSION: u32 = 1;
pub const MAX_SCRIPT_FUNCTIONS: usize = 64;
pub const MAX_EXAMPLE_BYTES: usize = 4096;

/// Capability a script function may require. Ordered: a script
/// surface must never exceed the capability of the session
/// command it lowers to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ScriptCapability {
    Pure,
    ReadScene,
    WriteScene,
    ExportFiles,
}

impl ScriptCapability {
    pub const fn as_str(&self) -> &'static str {
        match self {
            ScriptCapability::Pure => "pure",
            ScriptCapability::ReadScene => "read_scene",
            ScriptCapability::WriteScene => "write_scene",
            ScriptCapability::ExportFiles => "export_files",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScriptFunction {
    /// snake_case RMScript function name.
    pub name: String,
    /// Typed signature, e.g.
    /// `fn set_roughness(material: Handle<Material>, value: f32) -> Result<()>`.
    pub signature: String,
    pub capability: ScriptCapability,
    /// Session command this function lowers to, if it mutates
    /// or reads session state. Pure functions have none.
    pub lowers_to_command: Option<String>,
    pub description: String,
}

/// D05 descriptor for one workstream.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScriptSurfaceDescriptor {
    pub schema_version: u32,
    pub workstream: String,
    /// RMScript module path, e.g. `studio.materials_pbr`.
    pub module_path: String,
    pub functions: Vec<ScriptFunction>,
    /// Runnable example; linted by `validate`.
    pub example: String,
}

/// Tokens that must never appear in a script example/surface:
/// host access belongs to capability-gated commands, not scripts.
pub const FORBIDDEN_SCRIPT_TOKENS: [&str; 8] = [
    "std::fs",
    "std::process",
    "std::net",
    "env::var",
    "shell(",
    "exec(",
    "http://",
    "https://",
];

fn is_snake_case(name: &str) -> bool {
    !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
        && !name.starts_with('_')
        && !name.ends_with('_')
}

fn delimiters_balanced(text: &str) -> bool {
    let mut stack: Vec<char> = Vec::new();
    for c in text.chars() {
        match c {
            '(' | '[' | '{' => stack.push(c),
            ')' | ']' | '}' => {
                let expected = match c {
                    ')' => '(',
                    ']' => '[',
                    _ => '{',
                };
                if stack.pop() != Some(expected) {
                    return false;
                }
            }
            _ => {}
        }
    }
    stack.is_empty()
}

impl ScriptSurfaceDescriptor {
    pub fn validate(&self) -> Vec<String> {
        let mut problems = Vec::new();
        if self.schema_version != SCRIPT_EDITOR_SCHEMA_VERSION {
            problems.push(format!(
                "schema_version {} unsupported",
                self.schema_version
            ));
        }
        if !is_snake_case(&self.workstream) {
            problems.push(format!("workstream {:?} is not a slug", self.workstream));
        }
        let expected_module = format!("studio.{}", self.workstream);
        if self.module_path != expected_module {
            problems.push(format!(
                "module_path {:?} should be {expected_module:?}",
                self.module_path
            ));
        }
        if self.functions.is_empty() {
            problems.push("script surface declares no functions".into());
        }
        if self.functions.len() > MAX_SCRIPT_FUNCTIONS {
            problems.push(format!("more than {MAX_SCRIPT_FUNCTIONS} functions"));
        }
        let mut seen: Vec<&str> = Vec::new();
        for function in &self.functions {
            if !is_snake_case(&function.name) {
                problems.push(format!("function {:?} is not snake_case", function.name));
            }
            if seen.contains(&function.name.as_str()) {
                problems.push(format!("duplicate function {}", function.name));
            }
            seen.push(&function.name);
            if !function.signature.contains(&function.name) || !function.signature.contains("->") {
                problems.push(format!(
                    "signature for {} must name the function and its return type",
                    function.name
                ));
            }
            if function.description.trim().len() < 12 {
                problems.push(format!("function {} description too short", function.name));
            }
            match function.capability {
                ScriptCapability::Pure => {
                    if function.lowers_to_command.is_some() {
                        problems.push(format!(
                            "pure function {} must not lower to a command",
                            function.name
                        ));
                    }
                }
                _ => {
                    if function.lowers_to_command.is_none() {
                        problems.push(format!(
                            "function {} needs {} but names no session command",
                            function.name,
                            function.capability.as_str()
                        ));
                    }
                }
            }
        }
        if self.example.len() > MAX_EXAMPLE_BYTES {
            problems.push("example exceeds size bound".into());
        }
        if self.example.trim().is_empty() {
            problems.push("example is required (D05 proof)".into());
        } else {
            if !delimiters_balanced(&self.example) {
                problems.push("example has unbalanced delimiters".into());
            }
            if !self
                .functions
                .iter()
                .any(|f| self.example.contains(&format!("{}(", f.name)))
            {
                problems.push("example calls none of the declared functions".into());
            }
            for token in FORBIDDEN_SCRIPT_TOKENS {
                if self.example.contains(token) {
                    problems.push(format!("example contains forbidden host access {token:?}"));
                }
            }
        }
        problems
    }

    pub fn is_valid(&self) -> bool {
        self.validate().is_empty()
    }

    pub fn max_capability(&self) -> ScriptCapability {
        self.functions
            .iter()
            .map(|f| f.capability)
            .max()
            .unwrap_or(ScriptCapability::Pure)
    }
}

/// Honest minimum D05 surface: `inspect` (read) + `apply`
/// (write) lowering to the default command pair names from
/// `surface_command::default_pair`.
pub fn default_script_surface(workstream_slug: &str, title: &str) -> ScriptSurfaceDescriptor {
    ScriptSurfaceDescriptor {
        schema_version: SCRIPT_EDITOR_SCHEMA_VERSION,
        workstream: workstream_slug.to_string(),
        module_path: format!("studio.{workstream_slug}"),
        functions: vec![
            ScriptFunction {
                name: "inspect".into(),
                signature: "fn inspect(target: Option<Handle>) -> Result<Summary>".into(),
                capability: ScriptCapability::ReadScene,
                lowers_to_command: Some(format!("{workstream_slug}_inspect")),
                description: format!("Read {title} state as a typed summary"),
            },
            ScriptFunction {
                name: "apply".into(),
                signature: "fn apply(change: Change) -> Result<Diff>".into(),
                capability: ScriptCapability::WriteScene,
                lowers_to_command: Some(format!("{workstream_slug}_apply")),
                description: format!("Apply one validated {title} change, undoable"),
            },
        ],
        example: format!(
            "let before = studio.{workstream_slug}.inspect(None)?;\n\
             let diff = studio.{workstream_slug}.apply(change)?;\n"
        ),
    }
}

/// Where a workstream lives in the editor (D06).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EditorPlacement {
    Panel,
    InspectorSection,
    ViewportOverlay,
    TimelineLane,
    Dialog,
    CommandPaletteOnly,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EditorAffordance {
    pub label: String,
    /// Session command dispatched; `None` only for pure
    /// view-state affordances (expand, filter, zoom).
    pub command: Option<String>,
    pub mutating: bool,
    /// Keyboard path, e.g. `Ctrl+Shift+M` or `palette: materials`.
    pub keyboard: String,
}

/// D06 descriptor for one workstream.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EditorSurfaceDescriptor {
    pub schema_version: u32,
    pub workstream: String,
    pub placement: EditorPlacement,
    /// Accessible name announced to assistive tech (D17 link).
    pub aria_label: String,
    pub affordances: Vec<EditorAffordance>,
    /// Copy/state contracts; all three are required so a panel
    /// never ships as a blank box.
    pub empty_state: String,
    pub error_state: String,
    pub loading_state: String,
    /// Undo affordance copy for mutating surfaces, e.g.
    /// "Ctrl+Z undoes the last materials change".
    pub undo_hint: Option<String>,
}

impl EditorSurfaceDescriptor {
    pub fn validate(&self) -> Vec<String> {
        let mut problems = Vec::new();
        if self.schema_version != SCRIPT_EDITOR_SCHEMA_VERSION {
            problems.push(format!(
                "schema_version {} unsupported",
                self.schema_version
            ));
        }
        if !is_snake_case(&self.workstream) {
            problems.push(format!("workstream {:?} is not a slug", self.workstream));
        }
        if self.aria_label.trim().len() < 4 {
            problems.push("aria_label is required for every editor surface".into());
        }
        if self.affordances.is_empty() {
            problems.push("editor surface declares no affordances".into());
        }
        let mut any_mutating = false;
        for affordance in &self.affordances {
            if affordance.label.trim().is_empty() {
                problems.push("affordance with empty label".into());
            }
            if affordance.keyboard.trim().is_empty() {
                problems.push(format!(
                    "affordance {:?} has no keyboard path",
                    affordance.label
                ));
            }
            if affordance.mutating {
                any_mutating = true;
                // RM-1600: no UI-only mutations bypassing the
                // session command layer.
                if affordance.command.is_none() {
                    problems.push(format!(
                        "mutating affordance {:?} dispatches no session command (UI-only mutation)",
                        affordance.label
                    ));
                }
            }
            if let Some(command) = &affordance.command {
                if !is_snake_case(command) {
                    problems.push(format!("command {command:?} is not snake_case"));
                }
            }
        }
        for (name, state) in [
            ("empty_state", &self.empty_state),
            ("error_state", &self.error_state),
            ("loading_state", &self.loading_state),
        ] {
            if state.trim().len() < 8 {
                problems.push(format!("{name} contract is missing or trivial"));
            }
        }
        if any_mutating && self.undo_hint.is_none() {
            problems.push("mutating editor surface must state its undo hint".into());
        }
        problems
    }

    pub fn is_valid(&self) -> bool {
        self.validate().is_empty()
    }

    /// Commands this surface dispatches (for Phase B parity
    /// checks against the registry and MCP catalog).
    pub fn dispatched_commands(&self) -> Vec<&str> {
        let mut commands: Vec<&str> = self
            .affordances
            .iter()
            .filter_map(|a| a.command.as_deref())
            .collect();
        commands.sort_unstable();
        commands.dedup();
        commands
    }
}

/// Honest minimum D06 surface: inspector section whose two
/// affordances dispatch the default command pair.
pub fn default_editor_surface(workstream_slug: &str, title: &str) -> EditorSurfaceDescriptor {
    EditorSurfaceDescriptor {
        schema_version: SCRIPT_EDITOR_SCHEMA_VERSION,
        workstream: workstream_slug.to_string(),
        placement: EditorPlacement::InspectorSection,
        aria_label: format!("{title} inspector"),
        affordances: vec![
            EditorAffordance {
                label: format!("Inspect {title}"),
                command: Some(format!("{workstream_slug}_inspect")),
                mutating: false,
                keyboard: format!("palette: {workstream_slug} inspect"),
            },
            EditorAffordance {
                label: format!("Apply {title} change"),
                command: Some(format!("{workstream_slug}_apply")),
                mutating: true,
                keyboard: format!("palette: {workstream_slug} apply"),
            },
        ],
        empty_state: format!("No {title} data yet; run inspect or open a project."),
        error_state: "Show the structured error code, message, and hint verbatim.".into(),
        loading_state: "Skeleton rows with an aria-busy region; no layout shift.".into(),
        undo_hint: Some(format!("Ctrl+Z undoes the last {title} change.")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_valid() {
        let script = default_script_surface("materials_pbr", "Materials and PBR");
        assert_eq!(script.validate(), Vec::<String>::new());
        assert_eq!(script.max_capability(), ScriptCapability::WriteScene);
        let editor = default_editor_surface("materials_pbr", "Materials and PBR");
        assert_eq!(editor.validate(), Vec::<String>::new());
        assert_eq!(
            editor.dispatched_commands(),
            ["materials_pbr_apply", "materials_pbr_inspect"]
        );
    }

    #[test]
    fn script_example_lint_catches_host_access_and_imbalance() {
        let mut script = default_script_surface("lighting", "Lighting");
        script.example = "let x = std::fs::read(\"a\")?; inspect(".into();
        let problems = script.validate();
        assert!(problems.iter().any(|p| p.contains("forbidden")));
        assert!(problems.iter().any(|p| p.contains("unbalanced")));
    }

    #[test]
    fn capability_without_command_is_rejected() {
        let mut script = default_script_surface("cameras", "Cameras");
        script.functions[1].lowers_to_command = None;
        assert!(script
            .validate()
            .iter()
            .any(|p| p.contains("names no session command")));
        script.functions[0].capability = ScriptCapability::Pure;
        assert!(script
            .validate()
            .iter()
            .any(|p| p.contains("must not lower")));
    }

    #[test]
    fn ui_only_mutation_is_rejected() {
        let mut editor = default_editor_surface("shadows", "Shadows");
        editor.affordances[1].command = None;
        assert!(editor
            .validate()
            .iter()
            .any(|p| p.contains("UI-only mutation")));
        editor.affordances[1].command = Some("shadows_apply".into());
        editor.undo_hint = None;
        assert!(editor.validate().iter().any(|p| p.contains("undo hint")));
    }

    #[test]
    fn editor_state_contracts_are_required() {
        let mut editor = default_editor_surface("culling_lod", "Culling and LOD");
        editor.empty_state = String::new();
        editor.aria_label = String::new();
        editor.affordances[0].keyboard = String::new();
        let problems = editor.validate();
        assert_eq!(problems.len(), 3);
    }

    #[test]
    fn module_path_must_match_slug() {
        let mut script = default_script_surface("scene_graph", "Scene graph");
        script.module_path = "studio.scene".into();
        assert!(script.validate().iter().any(|p| p.contains("module_path")));
    }
}
