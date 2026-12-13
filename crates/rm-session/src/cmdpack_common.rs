//! Phase C writer 1: shared contract for pack command surfaces
//! (D04 session command / D07 MCP tool / D29 CLI) over the Phase A
//! packs. New files only; the integrator wires these into
//! `lib.rs`, `registry::COMMAND_REGISTRY`, `dispatch_command`,
//! `rm-mcp::tool_definitions`, and the `rm-cli` clap tree.
//!
//! Design, mirroring the live system:
//! - A [`PackSpec`] is exactly the data one `registry::CommandInfo`
//!   row carries (category, mutating, journaled, capability,
//!   approval, confirm_arg, journal exclusion, description) plus
//!   the argument schema `rm-mcp` needs and the kebab CLI path
//!   `rm-cli` needs. One spec therefore generates all three
//!   surfaces (D04/D07/D29) from a single source, the same 1:1
//!   mirror law the existing 204 commands follow.
//! - Handlers are pure: `handle(name, args) -> SessionResult<Value>`.
//!   Inspect handlers never mutate; apply handlers validate the
//!   full payload, honour `dry_run`, require their confirm arg
//!   when classified destructive/final-delivery, and return a
//!   deterministic *effect plan* (`effects: [...]`) instead of
//!   performing I/O. The integrator's dispatch arm executes the
//!   effects against session/project state (and only then does
//!   journaling in `dispatch_inner` record the command). This
//!   keeps every handler unit-testable without a session, a
//!   project, or a filesystem, and makes dry-run == apply minus
//!   execution by construction.
//! - Classification honesty (registry.rs rules): a mutating
//!   command is journaled or carries exactly one exclusion, and
//!   never the `read_only` exclusion; a read-only command is
//!   never journaled. [`PackSpec::validate`] enforces this plus
//!   naming/schema invariants, and every pack's tests run it over
//!   its whole spec table.
//!
//! No I/O, no wall clock, deterministic output (sorted keys via
//! `serde_json`'s default map, stable effect order).

use serde_json::{json, Map, Value};

use crate::registry::{ApprovalClass, CapabilityClass, CommandInfo, JournalExclusion};
use crate::{SessionResult, StructuredError};

/// Argument kinds, mapped to JSON-Schema types for the MCP mirror.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArgKind {
    Str,
    /// Unsigned integer (frame, count, bytes); schema minimum 0.
    UInt,
    Num,
    Bool,
    Obj,
    Arr,
}

impl ArgKind {
    pub const fn schema_type(&self) -> &'static str {
        match self {
            ArgKind::Str => "string",
            ArgKind::UInt => "integer",
            ArgKind::Num => "number",
            ArgKind::Bool => "boolean",
            ArgKind::Obj => "object",
            ArgKind::Arr => "array",
        }
    }

    fn accepts(&self, value: &Value) -> bool {
        match self {
            ArgKind::Str => value.is_string(),
            ArgKind::UInt => value.as_u64().is_some(),
            ArgKind::Num => value.is_number(),
            ArgKind::Bool => value.is_boolean(),
            ArgKind::Obj => value.is_object(),
            ArgKind::Arr => value.is_array(),
        }
    }
}

/// One declared command argument.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ArgSpec {
    pub name: &'static str,
    pub kind: ArgKind,
    pub required: bool,
    pub description: &'static str,
}

pub const fn arg(
    name: &'static str,
    kind: ArgKind,
    required: bool,
    description: &'static str,
) -> ArgSpec {
    ArgSpec {
        name,
        kind,
        required,
        description,
    }
}

/// Arguments every pack command accepts in addition to its own:
/// `session_id` is transport-injected by rm-mcp (never declared
/// per command), `dry_run` is the D29 scriptability contract for
/// mutating commands and a harmless no-op on inspect commands.
pub const UNIVERSAL_ARGS: &[&str] = &["session_id", "dry_run"];

/// One pack command: registry row + MCP schema + CLI path.
#[derive(Debug, Clone, Copy)]
pub struct PackSpec {
    pub name: &'static str,
    /// Phase A pack this command surfaces (agent, pipeline, ...).
    pub pack: &'static str,
    pub category: &'static str,
    pub mutating: bool,
    pub journaled: bool,
    pub capability: CapabilityClass,
    pub approval: ApprovalClass,
    pub confirm_arg: Option<&'static str>,
    pub journal_exclusion: Option<JournalExclusion>,
    pub description: &'static str,
    /// Kebab CLI path, e.g. `&["agent-plan", "inspect"]` for
    /// `rustmotion agent-plan inspect --json`.
    pub cli: &'static [&'static str],
    pub args: &'static [ArgSpec],
}

impl PackSpec {
    pub fn read_only(&self) -> bool {
        !self.mutating
    }

    /// The `registry::CommandInfo` row the integrator appends to
    /// `COMMAND_REGISTRY` (journal partition derives from it).
    pub fn registry_row(&self) -> CommandInfo {
        CommandInfo {
            name: self.name,
            category: self.category,
            mutating: self.mutating,
            journaled: self.journaled,
            capability: self.capability,
            approval: self.approval,
            confirm_arg: self.confirm_arg,
            journal_exclusion: self.journal_exclusion,
            description: self.description,
        }
    }

    /// The `rm-mcp::tool_definitions` entry, same shape as the
    /// existing `tool()` helper (x-schema-version 1, injected
    /// `session_id`, openWorldHint forced false). One deliberate
    /// delta: `destructiveHint` is derived from the approval
    /// class instead of the current hardcoded `false`, so MCP
    /// clients can prompt before destructive pack commands.
    pub fn mcp_tool(&self) -> Value {
        let mut props = Map::new();
        for a in self.args {
            let mut schema = json!({
                "type": a.kind.schema_type(),
                "description": a.description,
            });
            if a.kind == ArgKind::UInt {
                schema["minimum"] = json!(0);
            }
            props.insert(a.name.to_string(), schema);
        }
        props.insert(
            "dry_run".into(),
            json!({"type": "boolean", "description": "Validate and return the effect plan without executing it"}),
        );
        props.insert(
            "session_id".into(),
            json!({"type": "string", "description": "Named session (default: \"default\")"}),
        );
        let required: Vec<&str> = self
            .args
            .iter()
            .filter(|a| a.required)
            .map(|a| a.name)
            .collect();
        json!({
            "name": self.name,
            "description": self.description,
            "inputSchema": {
                "type": "object",
                "x-schema-version": 1,
                "properties": Value::Object(props),
                "required": required,
                "additionalProperties": true,
            },
            "annotations": {
                "readOnlyHint": self.read_only(),
                "destructiveHint": self.approval == ApprovalClass::Destructive,
                "openWorldHint": false,
            },
        })
    }

    /// The D29 CLI descriptor: kebab subcommand path, `--json`
    /// always, `--dry-run` iff mutating, documented exit codes
    /// matching `rm-cli` (0 ok, 2 usage/validation).
    pub fn cli_descriptor(&self) -> Value {
        json!({
            "command": self.name,
            "path": self.cli,
            "usage": format!("rustmotion {} [--json]{}", self.cli.join(" "),
                if self.mutating { " [--dry-run]" } else { "" }),
            "json": true,
            "dry_run": self.mutating,
            "exit_codes": {"0": "success", "2": "usage/validation"},
            "capability": self.capability.as_str(),
            "approval": self.approval.as_str(),
        })
    }

    /// Classification + schema invariants. Returns every
    /// violation in stable order; empty means wireable.
    pub fn validate(&self) -> Vec<String> {
        let mut problems = Vec::new();
        if self.name.is_empty()
            || !self
                .name
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
        {
            problems.push(format!("name '{}' is not snake_case", self.name));
        }
        if self.journaled && self.journal_exclusion.is_some() {
            problems.push("journaled command carries an exclusion".into());
        }
        if !self.journaled && self.journal_exclusion.is_none() {
            problems.push("non-journaled command lacks an exclusion reason".into());
        }
        if self.mutating && self.journal_exclusion == Some(JournalExclusion::ReadOnly) {
            problems.push("mutating command claims read_only exclusion".into());
        }
        if !self.mutating && self.journaled {
            problems.push("read-only command is journaled".into());
        }
        if !self.mutating && self.approval != ApprovalClass::None {
            problems.push("read-only command carries an approval class".into());
        }
        if self.mutating && self.capability == CapabilityClass::None {
            problems.push("mutating pack command must declare a capability".into());
        }
        if let Some(confirm) = self.confirm_arg {
            if !self.args.iter().any(|a| a.name == confirm) {
                problems.push(format!("confirm_arg '{confirm}' is not a declared arg"));
            }
            if self.approval == ApprovalClass::None {
                problems.push("confirm_arg without an approval class".into());
            }
        }
        if self.cli.is_empty()
            || !self.cli.iter().all(|seg| {
                !seg.is_empty()
                    && seg
                        .chars()
                        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
            })
        {
            problems.push("cli path is not kebab-case segments".into());
        }
        let mut seen: Vec<&str> = Vec::new();
        for a in self.args {
            if UNIVERSAL_ARGS.contains(&a.name) {
                problems.push(format!("arg '{}' is universal, do not redeclare", a.name));
            }
            if seen.contains(&a.name) {
                problems.push(format!("duplicate arg '{}'", a.name));
            }
            seen.push(a.name);
        }
        problems
    }

    /// Validate a call's arguments against the declared schema:
    /// object shape, required presence, kinds, and unknown keys
    /// (rejected, so typos fail loudly instead of being ignored;
    /// universal args always allowed).
    pub fn check_args(&self, args: &Value) -> SessionResult<()> {
        let obj = args
            .as_object()
            .ok_or_else(|| invalid("arguments must be a JSON object"))?;
        for a in self.args {
            match obj.get(a.name) {
                None if a.required => {
                    return Err(invalid(format!("missing argument '{}'", a.name))
                        .hint(format!("{}: {}", a.name, a.description)));
                }
                Some(v) if !v.is_null() && !a.kind.accepts(v) => {
                    return Err(invalid(format!(
                        "argument '{}' must be {}",
                        a.name,
                        a.kind.schema_type()
                    )));
                }
                _ => {}
            }
        }
        for key in obj.keys() {
            if !UNIVERSAL_ARGS.contains(&key.as_str()) && !self.args.iter().any(|a| a.name == key) {
                return Err(
                    invalid(format!("unknown argument '{key}' for {}", self.name))
                        .hint("see the command's inputSchema / --help"),
                );
            }
        }
        Ok(())
    }

    /// Gate an apply call: schema, then confirm arg when the
    /// classification demands one. Returns `dry_run`.
    pub fn check_apply(&self, args: &Value) -> SessionResult<bool> {
        self.check_args(args)?;
        if let Some(confirm) = self.confirm_arg {
            if args.get(confirm).and_then(Value::as_bool) != Some(true) {
                return Err(StructuredError::new(
                    "confirmation_required",
                    format!("{} requires {confirm}=true", self.name),
                )
                .hint("inspect first, then re-run with the confirm argument"));
            }
        }
        Ok(args
            .get("dry_run")
            .and_then(Value::as_bool)
            .unwrap_or(false))
    }
}

/// Look a spec up by command name in a pack table.
pub fn spec_for<'a>(specs: &'a [PackSpec], name: &str) -> Option<&'a PackSpec> {
    specs.iter().find(|s| s.name == name)
}

/// Unknown-command error shared by every pack dispatcher, with
/// the pack's valid names as the hint (agent repair loop input).
pub fn unknown_command(pack: &str, specs: &[PackSpec], name: &str) -> StructuredError {
    let names: Vec<&str> = specs.iter().map(|s| s.name).collect();
    StructuredError::new(
        "unknown_command",
        format!("no {pack} pack command named '{name}'"),
    )
    .hint(format!("valid {pack} commands: {}", names.join(", ")))
    .details(json!({"pack": pack, "command": name, "valid": names}))
}

pub fn invalid(message: impl Into<String>) -> StructuredError {
    StructuredError::new("invalid_argument", message)
}

/// Inspect result envelope: the report plus classification echo,
/// so MCP/CLI consumers see capability/approval without a
/// second registry lookup.
pub fn inspect_envelope(spec: &PackSpec, report: Value) -> Value {
    json!({
        "command": spec.name,
        "pack": spec.pack,
        "mutating": false,
        "capability": spec.capability.as_str(),
        "report": report,
    })
}

/// Apply result envelope. `effects` is the deterministic plan
/// the integrator executes; on `dry_run` it is returned
/// unexecuted and `applied` is false. `digest` fingerprints the
/// canonical effect plan (change detection, not security).
pub fn apply_envelope(spec: &PackSpec, dry_run: bool, effects: Vec<Value>, extra: Value) -> Value {
    let digest = plan_digest(&effects);
    json!({
        "command": spec.name,
        "pack": spec.pack,
        "mutating": true,
        "capability": spec.capability.as_str(),
        "approval": spec.approval.as_str(),
        "journaled": spec.journaled,
        "dry_run": dry_run,
        "applied": !dry_run,
        "effects": effects,
        "effect_count": effects.len(),
        "plan_digest": digest,
        "result": extra,
    })
}

/// FNV-1a 64 over the canonical JSON of the effect plan.
pub fn plan_digest(effects: &[Value]) -> String {
    let canonical = serde_json::to_string(effects).unwrap_or_default();
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in canonical.bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{hash:016x}")
}

// ---- typed argument extraction (post check_args) ----------------

pub fn req_str<'a>(args: &'a Value, key: &str) -> SessionResult<&'a str> {
    args.get(key)
        .and_then(Value::as_str)
        .filter(|s| !s.trim().is_empty())
        .ok_or_else(|| invalid(format!("argument '{key}' must be a non-empty string")))
}

pub fn opt_str<'a>(args: &'a Value, key: &str) -> Option<&'a str> {
    args.get(key).and_then(Value::as_str)
}

pub fn opt_bool(args: &Value, key: &str, default: bool) -> bool {
    args.get(key).and_then(Value::as_bool).unwrap_or(default)
}

pub fn opt_u64(args: &Value, key: &str) -> Option<u64> {
    args.get(key).and_then(Value::as_u64)
}

pub fn opt_f64(args: &Value, key: &str) -> Option<f64> {
    args.get(key).and_then(Value::as_f64)
}

/// String array argument (empty when absent); non-string items
/// are a validation error, never silently dropped.
pub fn str_array(args: &Value, key: &str) -> SessionResult<Vec<String>> {
    match args.get(key) {
        None => Ok(Vec::new()),
        Some(Value::Array(items)) => items
            .iter()
            .map(|item| {
                item.as_str()
                    .map(str::to_string)
                    .ok_or_else(|| invalid(format!("argument '{key}' must be an array of strings")))
            })
            .collect(),
        Some(_) => Err(invalid(format!("argument '{key}' must be an array"))),
    }
}

/// Finite-number guard: JSON cannot carry NaN, but 1e999 parses
/// to infinity in serde_json; pack math must reject it.
pub fn finite(value: f64, key: &str) -> SessionResult<f64> {
    if value.is_finite() {
        Ok(value)
    } else {
        Err(invalid(format!("argument '{key}' must be finite")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DEMO: PackSpec = PackSpec {
        name: "demo_thing_apply",
        pack: "demo",
        category: "demo",
        mutating: true,
        journaled: true,
        capability: CapabilityClass::Write,
        approval: ApprovalClass::Destructive,
        confirm_arg: Some("confirm_demo"),
        journal_exclusion: None,
        description: "demo",
        cli: &["demo-thing", "apply"],
        args: &[
            arg("confirm_demo", ArgKind::Bool, false, "confirm"),
            arg("count", ArgKind::UInt, true, "how many"),
        ],
    };

    #[test]
    fn spec_validates_and_generates_all_surfaces() {
        assert!(DEMO.validate().is_empty(), "{:?}", DEMO.validate());
        let row = DEMO.registry_row();
        assert_eq!(row.name, "demo_thing_apply");
        assert!(row.mutating && row.journaled);
        let tool = DEMO.mcp_tool();
        assert_eq!(tool["name"], "demo_thing_apply");
        assert_eq!(tool["inputSchema"]["x-schema-version"], 1);
        assert!(tool["inputSchema"]["properties"]
            .get("session_id")
            .is_some());
        assert_eq!(tool["annotations"]["destructiveHint"], true);
        assert_eq!(tool["annotations"]["openWorldHint"], false);
        let cli = DEMO.cli_descriptor();
        assert_eq!(cli["path"][0], "demo-thing");
        assert_eq!(cli["dry_run"], true);
    }

    #[test]
    fn classification_violations_are_caught() {
        let mut bad = DEMO;
        bad.journaled = false;
        bad.journal_exclusion = Some(JournalExclusion::ReadOnly);
        assert!(bad.validate().iter().any(|p| p.contains("read_only")));
        let mut bad2 = DEMO;
        bad2.confirm_arg = Some("nope");
        assert!(bad2.validate().iter().any(|p| p.contains("confirm_arg")));
    }

    #[test]
    fn check_args_and_apply_gate() {
        assert!(DEMO.check_args(&json!({"count": 2})).is_ok());
        assert!(DEMO.check_args(&json!({})).is_err());
        assert!(DEMO.check_args(&json!({"count": "x"})).is_err());
        assert!(DEMO.check_args(&json!({"count": 1, "bogus": 1})).is_err());
        // Confirm gate: absent/false refuse, true + dry_run pass.
        assert!(DEMO.check_apply(&json!({"count": 1})).is_err());
        assert_eq!(
            DEMO.check_apply(&json!({"count": 1, "confirm_demo": true, "dry_run": true}))
                .unwrap(),
            true
        );
    }

    #[test]
    fn envelopes_and_digest_are_deterministic() {
        let effects = vec![json!({"op": "set", "key": "a", "value": 1})];
        let a = apply_envelope(&DEMO, true, effects.clone(), json!({}));
        let b = apply_envelope(&DEMO, true, effects, json!({}));
        assert_eq!(a, b);
        assert_eq!(a["applied"], false);
        assert_eq!(a["effect_count"], 1);
        let insp = inspect_envelope(&DEMO, json!({"ok": true}));
        assert_eq!(insp["mutating"], false);
    }
}
