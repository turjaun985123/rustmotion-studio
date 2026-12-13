//! Dimension-surfaces pack: D04 command/session API and D07
//! agent/MCP tool descriptor models.
//!
//! Phase A write-all: not yet wired into `lib.rs`. Self-contained
//! (std + serde + serde_json), no I/O.
//!
//! Grounding in the live system this models:
//! - `registry::COMMAND_REGISTRY` is the single source of truth
//!   for session commands (category, mutating, journaled,
//!   capability, approval, confirm_arg, journal exclusion).
//! - `journal::JOURNAL_COMMANDS` / `EXCLUDED_COMMANDS` partition
//!   that registry; replay must never regenerate artifacts or
//!   re-run code.
//! - `rm-mcp` tools mirror session commands 1:1 by name, with a
//!   JSON-Schema `inputSchema` (x-schema-version 1, injected
//!   `session_id`) and readOnly/destructive/openWorld hints.
//!
//! A `CommandDescriptor` is the contract a workstream's D04 cell
//! must satisfy before Phase B may claim it; `default_pair`
//! generates the honest minimum (inspect + apply) every
//! workstream owes. Generated names are *proposed* contracts,
//! not existing registry entries — `cross_check_registry`
//! reports which proposed names already exist in a supplied
//! registry name list and which are still missing, so Phase B
//! never mistakes a descriptor for a wired command.
#![allow(dead_code)]

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

pub const COMMAND_DESCRIPTOR_SCHEMA_VERSION: u32 = 1;
pub const MAX_COMMAND_ARGS: usize = 32;
pub const MAX_COMMAND_EVENTS: usize = 16;

/// Mirrors `registry::CapabilityClass` (strongest scope a
/// handler may require; `None` = deliberately ungated).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Capability {
    None,
    Read,
    Write,
    Export,
}

impl Capability {
    pub const fn as_str(&self) -> &'static str {
        match self {
            Capability::None => "none",
            Capability::Read => "read",
            Capability::Write => "write",
            Capability::Export => "export",
        }
    }
}

/// Mirrors `registry::ApprovalClass`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Approval {
    None,
    Destructive,
    Expensive,
    FinalDelivery,
}

/// Mirrors `registry::JournalExclusion`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum JournalExclusion {
    ReadOnly,
    JobControl,
    Artifact,
    CodeExec,
    DebugSession,
}

/// How a mutating command is undone (D04 + D18 contract).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UndoBehavior {
    /// Read-only: nothing to undo.
    NotApplicable,
    /// Inverse edit on the editor undo stack.
    UndoStack,
    /// Checkpoint/snapshot restore (coarse mutations).
    Checkpoint,
    /// Explicitly irreversible; requires approval + confirm arg.
    Irreversible,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ArgType {
    String,
    Integer,
    Number,
    Bool,
    Object,
    Array,
    /// Workspace-confined path (session layer canonicalizes).
    Path,
}

impl ArgType {
    pub const fn json_schema_type(&self) -> &'static str {
        match self {
            ArgType::String | ArgType::Path => "string",
            ArgType::Integer => "integer",
            ArgType::Number => "number",
            ArgType::Bool => "boolean",
            ArgType::Object => "object",
            ArgType::Array => "array",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArgDescriptor {
    pub name: String,
    pub arg_type: ArgType,
    pub required: bool,
    pub description: String,
}

/// D04 descriptor: one typed session command.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommandDescriptor {
    pub schema_version: u32,
    /// snake_case dispatch name, e.g. `materials_pbr_inspect`.
    pub name: String,
    /// Workstream slug this command serves (surface_catalog).
    pub workstream: String,
    pub category: String,
    pub description: String,
    pub args: Vec<ArgDescriptor>,
    /// Result shape summary; must name the machine-readable
    /// fields a caller may rely on (never prose-only).
    pub result_fields: Vec<String>,
    /// Event names emitted on success (state-change notices).
    pub events: Vec<String>,
    pub mutating: bool,
    pub journaled: bool,
    pub journal_exclusion: Option<JournalExclusion>,
    pub capability: Capability,
    pub approval: Approval,
    /// Confirmation argument the handler enforces, if any.
    pub confirm_arg: Option<String>,
    pub undo: UndoBehavior,
    /// Stable error codes this command may return (D10 link).
    pub error_codes: Vec<String>,
}

fn is_snake_case(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 64
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
        && !name.starts_with('_')
        && !name.ends_with('_')
        && !name.contains("__")
}

impl CommandDescriptor {
    /// Every contract violation, in stable order (empty = valid).
    /// Rules mirror the registry/journal invariants audited in
    /// `registry.rs` and `journal.rs`.
    pub fn validate(&self) -> Vec<String> {
        let mut problems = Vec::new();
        if self.schema_version != COMMAND_DESCRIPTOR_SCHEMA_VERSION {
            problems.push(format!(
                "schema_version {} unsupported",
                self.schema_version
            ));
        }
        if !is_snake_case(&self.name) {
            problems.push(format!("name {:?} is not clean snake_case", self.name));
        }
        if !is_snake_case(&self.workstream) {
            problems.push(format!("workstream {:?} is not a slug", self.workstream));
        }
        if self.description.trim().len() < 12 {
            problems.push("description too short to be a contract".into());
        }
        if self.args.len() > MAX_COMMAND_ARGS {
            problems.push(format!("more than {MAX_COMMAND_ARGS} args"));
        }
        let mut seen: Vec<&str> = Vec::new();
        for arg in &self.args {
            if !is_snake_case(&arg.name) {
                problems.push(format!("arg {:?} is not snake_case", arg.name));
            }
            if seen.contains(&arg.name.as_str()) {
                problems.push(format!("duplicate arg {}", arg.name));
            }
            seen.push(&arg.name);
            if arg.description.trim().is_empty() {
                problems.push(format!("arg {} has no description", arg.name));
            }
            // session_id is injected by the MCP layer; a command
            // must never declare it as its own argument.
            if arg.name == "session_id" {
                problems.push("session_id is transport-injected, not a command arg".into());
            }
        }
        if self.result_fields.is_empty() {
            problems.push("result_fields must name the machine-readable result".into());
        }
        if self.events.len() > MAX_COMMAND_EVENTS {
            problems.push(format!("more than {MAX_COMMAND_EVENTS} events"));
        }
        for event in &self.events {
            if !is_snake_case(event) {
                problems.push(format!("event {event:?} is not snake_case"));
            }
        }
        if self.error_codes.is_empty() {
            problems.push("error_codes must list stable failure codes".into());
        }
        // Journal partition: exactly one of journaled / excluded.
        if self.journaled && self.journal_exclusion.is_some() {
            problems.push("journaled command must not carry an exclusion".into());
        }
        if !self.journaled && self.journal_exclusion.is_none() {
            problems.push("non-journaled command must state its exclusion reason".into());
        }
        if !self.mutating {
            if self.journaled {
                problems.push("read-only command must not be journaled".into());
            }
            if self.undo != UndoBehavior::NotApplicable {
                problems.push("read-only command must declare undo not_applicable".into());
            }
            if self.capability == Capability::Write || self.capability == Capability::Export {
                problems.push("read-only command must not require write/export".into());
            }
        } else {
            if self.undo == UndoBehavior::NotApplicable {
                problems.push("mutating command must declare undo behavior".into());
            }
            if self.capability == Capability::None || self.capability == Capability::Read {
                problems.push("mutating command must require write or export".into());
            }
            // A mutating command excluded from the journal is
            // only honest for artifact/code-exec/job/debug
            // reasons; read_only exclusion on a mutation would
            // silently break crash recovery.
            if self.journal_exclusion == Some(JournalExclusion::ReadOnly) {
                problems.push("mutating command cannot claim read_only journal exclusion".into());
            }
        }
        if self.undo == UndoBehavior::Irreversible {
            if self.approval == Approval::None {
                problems.push("irreversible command needs an approval class".into());
            }
            match &self.confirm_arg {
                Some(arg) if self.args.iter().any(|a| &a.name == arg && a.required) => {}
                _ => problems.push("irreversible command needs a required confirm argument".into()),
            }
        }
        if let Some(arg) = &self.confirm_arg {
            if !self.args.iter().any(|a| &a.name == arg) {
                problems.push(format!("confirm_arg {arg} is not a declared arg"));
            }
        }
        problems
    }

    pub fn is_valid(&self) -> bool {
        self.validate().is_empty()
    }
}

/// D07 descriptor: the MCP tool mirroring one command 1:1.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct McpToolDescriptor {
    /// Must equal the command name (rm-mcp 1:1 contract).
    pub name: String,
    pub description: String,
    /// Preconditions an agent must establish first (e.g. a
    /// project is open), stated for the tool schema.
    pub preconditions: Vec<String>,
    pub read_only_hint: bool,
    pub destructive_hint: bool,
    /// Always false in this studio: no tool reaches the open
    /// world; a true value is a contract violation.
    pub open_world_hint: bool,
    pub approval: Approval,
}

impl McpToolDescriptor {
    /// Derive the only honest MCP mirror of a command.
    pub fn from_command(command: &CommandDescriptor) -> McpToolDescriptor {
        McpToolDescriptor {
            name: command.name.clone(),
            description: command.description.clone(),
            preconditions: if command.capability == Capability::None {
                Vec::new()
            } else {
                vec!["a project is open in the session".into()]
            },
            read_only_hint: !command.mutating,
            destructive_hint: command.approval == Approval::Destructive
                || command.undo == UndoBehavior::Irreversible,
            open_world_hint: false,
            approval: command.approval,
        }
    }

    /// Cross-check against its command; empty = faithful mirror.
    pub fn validate_against(&self, command: &CommandDescriptor) -> Vec<String> {
        let mut problems = Vec::new();
        if self.name != command.name {
            problems.push(format!(
                "MCP tool {} does not mirror command {} 1:1",
                self.name, command.name
            ));
        }
        if self.read_only_hint == command.mutating {
            problems.push("readOnlyHint contradicts command mutating flag".into());
        }
        if command.undo == UndoBehavior::Irreversible && !self.destructive_hint {
            problems.push("irreversible command must carry destructiveHint".into());
        }
        if self.open_world_hint {
            problems.push("openWorldHint must stay false: tools are workspace-confined".into());
        }
        if self.approval != command.approval {
            problems.push("MCP approval gate differs from command approval class".into());
        }
        if command.mutating && self.preconditions.is_empty() {
            problems.push("mutating tool must state preconditions for agents".into());
        }
        problems
    }

    /// JSON-Schema `inputSchema` in the exact rm-mcp shape:
    /// object, x-schema-version 1, injected `session_id`,
    /// required list from the command args.
    pub fn input_schema(&self, command: &CommandDescriptor) -> Value {
        let mut properties = serde_json::Map::new();
        properties.insert(
            "session_id".into(),
            json!({"type": "string", "description": "Named session (default: \"default\")"}),
        );
        let mut required: Vec<Value> = Vec::new();
        for arg in &command.args {
            properties.insert(
                arg.name.clone(),
                json!({"type": arg.arg_type.json_schema_type(), "description": arg.description}),
            );
            if arg.required {
                required.push(json!(arg.name));
            }
        }
        json!({
            "type": "object",
            "x-schema-version": COMMAND_DESCRIPTOR_SCHEMA_VERSION,
            "properties": properties,
            "required": required,
            "additionalProperties": true,
        })
    }
}

/// The honest minimum D04/D07 pair every workstream owes: a
/// read-only `<slug>_inspect` and a journaled, undoable
/// `<slug>_apply`. Workstreams with richer real commands
/// replace/extend this pair in Phase B; the pair is the floor,
/// never evidence the surface already exists.
pub fn default_pair(workstream_slug: &str, title: &str) -> (CommandDescriptor, CommandDescriptor) {
    let inspect = CommandDescriptor {
        schema_version: COMMAND_DESCRIPTOR_SCHEMA_VERSION,
        name: format!("{workstream_slug}_inspect"),
        workstream: workstream_slug.to_string(),
        category: workstream_slug.to_string(),
        description: format!("Inspect {title} state without mutating the project"),
        args: vec![ArgDescriptor {
            name: "target".into(),
            arg_type: ArgType::String,
            required: false,
            description: "Optional stable id or name to narrow the inspection".into(),
        }],
        result_fields: vec!["summary".into(), "items".into(), "warnings".into()],
        events: Vec::new(),
        mutating: false,
        journaled: false,
        journal_exclusion: Some(JournalExclusion::ReadOnly),
        capability: Capability::Read,
        approval: Approval::None,
        confirm_arg: None,
        undo: UndoBehavior::NotApplicable,
        error_codes: vec!["no_project_open".into(), "not_found".into()],
    };
    let apply = CommandDescriptor {
        schema_version: COMMAND_DESCRIPTOR_SCHEMA_VERSION,
        name: format!("{workstream_slug}_apply"),
        workstream: workstream_slug.to_string(),
        category: workstream_slug.to_string(),
        description: format!("Apply a validated {title} change as one undoable edit"),
        args: vec![
            ArgDescriptor {
                name: "change".into(),
                arg_type: ArgType::Object,
                required: true,
                description: "Typed change record; validated before any mutation".into(),
            },
            ArgDescriptor {
                name: "dry_run".into(),
                arg_type: ArgType::Bool,
                required: false,
                description: "Validate and report the diff without applying".into(),
            },
        ],
        result_fields: vec!["applied".into(), "diff".into(), "warnings".into()],
        events: vec![format!("{workstream_slug}_changed")],
        mutating: true,
        journaled: true,
        journal_exclusion: None,
        capability: Capability::Write,
        approval: Approval::None,
        confirm_arg: None,
        undo: UndoBehavior::UndoStack,
        error_codes: vec![
            "no_project_open".into(),
            "validation_failed".into(),
            "capability_denied".into(),
        ],
    };
    (inspect, apply)
}

/// Phase B cross-check: which proposed command names already
/// exist in the live registry (supplied as names, so this stays
/// pure) and which are still missing. Returns
/// `(present, missing)`, both in descriptor order.
pub fn cross_check_registry(
    descriptors: &[CommandDescriptor],
    registry_names: &[&str],
) -> (Vec<String>, Vec<String>) {
    let mut present = Vec::new();
    let mut missing = Vec::new();
    for descriptor in descriptors {
        if registry_names.contains(&descriptor.name.as_str()) {
            present.push(descriptor.name.clone());
        } else {
            missing.push(descriptor.name.clone());
        }
    }
    (present, missing)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_pair_is_valid_and_mirrors_to_mcp() {
        let (inspect, apply) = default_pair("materials_pbr", "Materials and PBR");
        assert_eq!(inspect.validate(), Vec::<String>::new());
        assert_eq!(apply.validate(), Vec::<String>::new());
        for command in [&inspect, &apply] {
            let tool = McpToolDescriptor::from_command(command);
            assert_eq!(tool.validate_against(command), Vec::<String>::new());
            assert!(!tool.open_world_hint);
        }
        assert!(McpToolDescriptor::from_command(&inspect).read_only_hint);
        assert!(!McpToolDescriptor::from_command(&apply).read_only_hint);
    }

    #[test]
    fn input_schema_matches_rm_mcp_shape() {
        let (_, apply) = default_pair("lighting", "Lighting");
        let schema = McpToolDescriptor::from_command(&apply).input_schema(&apply);
        assert_eq!(schema["type"], "object");
        assert_eq!(schema["x-schema-version"], 1);
        assert_eq!(schema["properties"]["session_id"]["type"], "string");
        assert_eq!(schema["properties"]["change"]["type"], "object");
        assert_eq!(schema["required"], json!(["change"]));
    }

    #[test]
    fn journal_and_undo_invariants_are_enforced() {
        let (mut inspect, mut apply) = default_pair("cameras", "Cameras");
        inspect.journaled = true;
        assert!(inspect.validate().iter().any(|p| p.contains("journal")));
        apply.journal_exclusion = Some(JournalExclusion::ReadOnly);
        apply.journaled = false;
        assert!(apply
            .validate()
            .iter()
            .any(|p| p.contains("read_only journal exclusion")));
        let (_, mut apply) = default_pair("cameras", "Cameras");
        apply.undo = UndoBehavior::NotApplicable;
        assert!(apply.validate().iter().any(|p| p.contains("undo")));
        apply.undo = UndoBehavior::Irreversible;
        // Irreversible without approval/confirm is rejected.
        assert!(apply.validate().len() >= 2);
    }

    #[test]
    fn mcp_mirror_drift_is_detected() {
        let (_, apply) = default_pair("shadows", "Shadows");
        let mut tool = McpToolDescriptor::from_command(&apply);
        tool.name = "shadow_apply".into();
        tool.open_world_hint = true;
        tool.read_only_hint = true;
        let problems = tool.validate_against(&apply);
        assert_eq!(problems.len(), 3);
    }

    #[test]
    fn registry_cross_check_separates_present_from_missing() {
        let (inspect, apply) = default_pair("scene_graph", "Scene graph");
        let (present, missing) =
            cross_check_registry(&[inspect, apply], &["scene_summary", "scene_graph_inspect"]);
        assert_eq!(present, ["scene_graph_inspect"]);
        assert_eq!(missing, ["scene_graph_apply"]);
    }

    #[test]
    fn session_id_arg_and_duplicate_args_rejected() {
        let (mut inspect, _) = default_pair("culling_lod", "Culling and LOD");
        inspect.args.push(ArgDescriptor {
            name: "session_id".into(),
            arg_type: ArgType::String,
            required: false,
            description: "sneaky".into(),
        });
        inspect.args.push(inspect.args[0].clone());
        let problems = inspect.validate();
        assert!(problems.iter().any(|p| p.contains("session_id")));
        assert!(problems.iter().any(|p| p.contains("duplicate")));
    }
}
