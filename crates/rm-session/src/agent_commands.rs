//! Agentic Studio pack (Plan 3, domain A): typed command
//! synthesis, tool-call validation, RMScript repair hints.
//!
//! Covers A04 (typed command synthesis, RM-2151..RM-2200) and
//! A05 (RMScript generation and repair, RM-2201..RM-2250) at
//! the pure-logic layer. Phase A write-all: not yet wired into
//! `lib.rs`; Phase B adds the `mod` line and runs CI.
//! Self-contained (std + serde + serde_json), no I/O.
//!
//! Outcome (D01): agents produce valid typed commands instead
//! of brittle UI actions. Every proposed tool call is checked
//! against a declared spec — known tool, required fields, JSON
//! types, capability, path confinement — before dispatch, with
//! stable error codes and a smallest-safe-fix hint (D09/D10).
//! RMScript drafts get deterministic diagnostics (unbalanced
//! delimiters, unknown builtins with a did-you-mean suggestion)
//! so repair loops converge instead of guessing.
#![allow(dead_code)]

use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const AGENT_COMMAND_SCHEMA_VERSION: u32 = 1;
/// Bounded argument size (D13): a tool call is not a file dump.
pub const MAX_TOOL_ARG_BYTES: usize = 256 * 1024;
pub const MAX_BATCH_OPS: usize = 512;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ArgType {
    String,
    Number,
    Integer,
    Bool,
    Object,
    Array,
    Any,
}

impl ArgType {
    pub fn matches(&self, value: &Value) -> bool {
        match self {
            ArgType::String => value.is_string(),
            ArgType::Number => value.is_number(),
            ArgType::Integer => value.as_i64().is_some() || value.as_u64().is_some(),
            ArgType::Bool => value.is_boolean(),
            ArgType::Object => value.is_object(),
            ArgType::Array => value.is_array(),
            ArgType::Any => true,
        }
    }

    pub const fn as_str(&self) -> &'static str {
        match self {
            ArgType::String => "string",
            ArgType::Number => "number",
            ArgType::Integer => "integer",
            ArgType::Bool => "bool",
            ArgType::Object => "object",
            ArgType::Array => "array",
            ArgType::Any => "any",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ArgSpec {
    pub name: String,
    pub arg_type: ArgType,
    pub required: bool,
    /// Field holds a workspace-relative path and must be
    /// confined (no absolute paths, no `..` escape).
    pub is_path: bool,
}

impl ArgSpec {
    pub fn required(name: &str, arg_type: ArgType) -> ArgSpec {
        ArgSpec {
            name: name.to_string(),
            arg_type,
            required: true,
            is_path: false,
        }
    }

    pub fn optional(name: &str, arg_type: ArgType) -> ArgSpec {
        ArgSpec {
            name: name.to_string(),
            arg_type,
            required: false,
            is_path: false,
        }
    }

    pub fn path(mut self) -> ArgSpec {
        self.is_path = true;
        self
    }
}

/// Declared contract for one tool (D04 command API, D07 agent
/// tool shape). `capability` uses the same read/write/export
/// vocabulary as the session registry.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ToolSpec {
    pub name: String,
    pub capability: String,
    pub mutating: bool,
    pub args: Vec<ArgSpec>,
}

/// A proposed tool call from an agent (D02).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ToolCall {
    pub tool: String,
    pub arguments: Value,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToolCallIssue {
    pub code: String,
    pub message: String,
    pub hint: Option<String>,
}

impl ToolCallIssue {
    fn new(code: &str, message: String, hint: Option<String>) -> ToolCallIssue {
        ToolCallIssue {
            code: code.to_string(),
            message,
            hint,
        }
    }
}

/// Validation verdict: `issues` block dispatch, `warnings`
/// (e.g. unknown extra fields) do not (D09 preflight).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ToolCallVerdict {
    pub tool: String,
    pub issues: Vec<ToolCallIssue>,
    pub warnings: Vec<ToolCallIssue>,
}

impl ToolCallVerdict {
    pub fn is_dispatchable(&self) -> bool {
        self.issues.is_empty()
    }
}

/// True when a path stays inside the workspace root: relative,
/// no `..` component, no NUL, not empty (D14 security).
pub fn path_is_confined(path: &str) -> bool {
    if path.is_empty() || path.contains('\0') {
        return false;
    }
    if path.starts_with('/') || path.starts_with('\\') {
        return false;
    }
    // Windows drive form, e.g. C:\ or C:/
    let bytes = path.as_bytes();
    if bytes.len() >= 2 && bytes[1] == b':' && bytes[0].is_ascii_alphabetic() {
        return false;
    }
    !path.split(['/', '\\']).any(|part| part == "..")
}

/// Validate one proposed tool call against the spec catalog
/// and the granted capability ceiling (D07/D09/D14).
pub fn validate_tool_call(
    call: &ToolCall,
    catalog: &[ToolSpec],
    granted_capability: &str,
) -> ToolCallVerdict {
    let mut issues = Vec::new();
    let mut warnings = Vec::new();
    let rank = |cap: &str| match cap {
        "none" => 0,
        "read" => 1,
        "write" => 2,
        "export" => 3,
        _ => -1,
    };
    let Some(spec) = catalog.iter().find(|s| s.name == call.tool) else {
        issues.push(ToolCallIssue::new(
            "agent.unknown_tool",
            format!("unknown tool '{}'", call.tool),
            Some("list tools first and use an exact name".to_string()),
        ));
        return ToolCallVerdict {
            tool: call.tool.clone(),
            issues,
            warnings,
        };
    };
    if rank(&spec.capability) > rank(granted_capability) {
        issues.push(ToolCallIssue::new(
            "agent.capability_not_granted",
            format!(
                "tool '{}' needs '{}' capability, granted '{}'",
                spec.name, spec.capability, granted_capability
            ),
            Some("ask a human to grant the scope or choose a read-only tool".to_string()),
        ));
    }
    let serialized_len = serde_json::to_string(&call.arguments)
        .map(|s| s.len())
        .unwrap_or(usize::MAX);
    if serialized_len > MAX_TOOL_ARG_BYTES {
        issues.push(ToolCallIssue::new(
            "agent.arguments_too_large",
            format!("arguments are {serialized_len} bytes, limit {MAX_TOOL_ARG_BYTES}"),
            Some("split the call or reference files by path".to_string()),
        ));
    }
    let Some(obj) = call.arguments.as_object() else {
        issues.push(ToolCallIssue::new(
            "agent.arguments_not_object",
            "tool arguments must be a JSON object".to_string(),
            None,
        ));
        return ToolCallVerdict {
            tool: call.tool.clone(),
            issues,
            warnings,
        };
    };
    for arg in &spec.args {
        match obj.get(&arg.name) {
            None => {
                if arg.required {
                    issues.push(ToolCallIssue::new(
                        "agent.missing_argument",
                        format!("missing required argument '{}'", arg.name),
                        Some(format!("add '{}' as {}", arg.name, arg.arg_type.as_str())),
                    ));
                }
            }
            Some(value) => {
                if !arg.arg_type.matches(value) {
                    issues.push(ToolCallIssue::new(
                        "agent.argument_type_mismatch",
                        format!(
                            "argument '{}' must be {}, got {}",
                            arg.name,
                            arg.arg_type.as_str(),
                            json_kind(value)
                        ),
                        None,
                    ));
                } else if arg.is_path {
                    if let Some(path) = value.as_str() {
                        if !path_is_confined(path) {
                            issues.push(ToolCallIssue::new(
                                "agent.path_escapes_workspace",
                                format!("path argument '{}' escapes the workspace", arg.name),
                                Some("use a workspace-relative path without '..'".to_string()),
                            ));
                        }
                    }
                }
            }
        }
    }
    for key in obj.keys() {
        if !spec.args.iter().any(|a| &a.name == key) {
            warnings.push(ToolCallIssue::new(
                "agent.unknown_argument",
                format!("unknown argument '{key}' will be ignored"),
                suggestion_for(key, spec.args.iter().map(|a| a.name.as_str())),
            ));
        }
    }
    ToolCallVerdict {
        tool: call.tool.clone(),
        issues,
        warnings,
    }
}

fn json_kind(value: &Value) -> &'static str {
    match value {
        Value::Null => "null",
        Value::Bool(_) => "bool",
        Value::Number(_) => "number",
        Value::String(_) => "string",
        Value::Array(_) => "array",
        Value::Object(_) => "object",
    }
}

/// Levenshtein distance, bounded inputs only (D12 budget: names
/// are short; long strings short-circuit).
pub fn edit_distance(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().take(128).collect();
    let b: Vec<char> = b.chars().take(128).collect();
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    let mut curr = vec![0usize; b.len() + 1];
    for i in 1..=a.len() {
        curr[0] = i;
        for j in 1..=b.len() {
            let cost = if a[i - 1] == b[j - 1] { 0 } else { 1 };
            curr[j] = (prev[j] + 1).min(curr[j - 1] + 1).min(prev[j - 1] + cost);
        }
        std::mem::swap(&mut prev, &mut curr);
    }
    prev[b.len()]
}

/// Did-you-mean hint when a candidate is within distance 2.
pub fn suggestion_for<'a>(name: &str, candidates: impl Iterator<Item = &'a str>) -> Option<String> {
    let mut best: Option<(usize, &str)> = None;
    for candidate in candidates {
        let distance = edit_distance(name, candidate);
        if distance <= 2 && best.map(|(d, _)| distance < d).unwrap_or(true) {
            best = Some((distance, candidate));
        }
    }
    best.map(|(_, candidate)| format!("did you mean '{candidate}'?"))
}

/// One synthesized edit operation in a batch (A04). Ops are
/// allowlisted; anything else is rejected before dispatch.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EditOp {
    pub op: String,
    pub target_uid: Option<String>,
    pub payload: Value,
}

pub const ALLOWED_EDIT_OPS: [&str; 10] = [
    "add_node",
    "remove_node",
    "set_transform",
    "set_material",
    "add_keyframe",
    "remove_keyframe",
    "set_camera",
    "set_light",
    "add_track",
    "set_subtitle",
];

/// Ops that must name an existing target uid (D03 references).
const TARGETED_OPS: [&str; 7] = [
    "remove_node",
    "set_transform",
    "set_material",
    "add_keyframe",
    "remove_keyframe",
    "set_light",
    "set_subtitle",
];

/// Validate a synthesized edit batch as one atomic unit: size
/// bound, allowlist, target references, no duplicate removal
/// of the same uid (D09/D18: a batch that cannot apply cleanly
/// must not half-apply).
pub fn validate_edit_batch(ops: &[EditOp]) -> Vec<ToolCallIssue> {
    let mut issues = Vec::new();
    if ops.is_empty() {
        issues.push(ToolCallIssue::new(
            "agent.empty_batch",
            "edit batch has no operations".to_string(),
            None,
        ));
        return issues;
    }
    if ops.len() > MAX_BATCH_OPS {
        issues.push(ToolCallIssue::new(
            "agent.batch_too_large",
            format!("batch has {} ops, limit {MAX_BATCH_OPS}", ops.len()),
            Some("split into smaller atomic batches".to_string()),
        ));
    }
    let mut removed: Vec<&str> = Vec::new();
    for (index, op) in ops.iter().enumerate() {
        if !ALLOWED_EDIT_OPS.contains(&op.op.as_str()) {
            issues.push(ToolCallIssue::new(
                "agent.unknown_edit_op",
                format!("op {index}: unknown edit op '{}'", op.op),
                suggestion_for(&op.op, ALLOWED_EDIT_OPS.iter().copied()),
            ));
            continue;
        }
        if TARGETED_OPS.contains(&op.op.as_str()) {
            match &op.target_uid {
                Some(uid) if !uid.trim().is_empty() => {
                    if op.op == "remove_node" {
                        if removed.contains(&uid.as_str()) {
                            issues.push(ToolCallIssue::new(
                                "agent.duplicate_removal",
                                format!("op {index}: uid '{uid}' removed twice"),
                                None,
                            ));
                        }
                        removed.push(uid.as_str());
                    }
                }
                _ => issues.push(ToolCallIssue::new(
                    "agent.missing_target_uid",
                    format!("op {index}: '{}' needs a target_uid", op.op),
                    None,
                )),
            }
        }
        if !op.payload.is_object() && !op.payload.is_null() {
            issues.push(ToolCallIssue::new(
                "agent.payload_not_object",
                format!("op {index}: payload must be a JSON object"),
                None,
            ));
        }
    }
    issues
}

/// A deterministic RMScript diagnostic (A05, D10).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScriptDiagnostic {
    pub code: String,
    pub line: usize,
    pub column: usize,
    pub message: String,
    pub hint: Option<String>,
}

/// Builtins the repair pass recognizes. Mirrors the RMScript
/// scene surface at the name level only; full compilation
/// stays in `rm-script` (this layer never executes code, D14).
pub const KNOWN_BUILTINS: [&str; 16] = [
    "scene",
    "node",
    "camera",
    "light",
    "material",
    "animate",
    "keyframe",
    "track",
    "subtitle",
    "audio",
    "render",
    "preview",
    "group",
    "character",
    "prop",
    "transition",
];

/// Lint an RMScript draft: unbalanced delimiters (outside
/// strings/comments), unknown builtin calls with suggestions,
/// and lines over a sane length. Pure text analysis (D24:
/// malformed input yields diagnostics, never panics).
pub fn lint_rmscript(source: &str) -> Vec<ScriptDiagnostic> {
    let mut diagnostics = Vec::new();
    let mut stack: Vec<(char, usize, usize)> = Vec::new();
    let mut in_string = false;
    let mut escaped = false;
    for (line_no, line) in source.lines().enumerate() {
        if line.chars().count() > 240 {
            diagnostics.push(ScriptDiagnostic {
                code: "agent.line_too_long".to_string(),
                line: line_no + 1,
                column: 241,
                message: "line exceeds 240 characters".to_string(),
                hint: Some("split the statement".to_string()),
            });
        }
        let comment_at = line.find("//");
        for (col, ch) in line.chars().enumerate() {
            if let Some(at) = comment_at {
                if col >= at && !in_string {
                    break;
                }
            }
            if in_string {
                if escaped {
                    escaped = false;
                } else if ch == '\\' {
                    escaped = true;
                } else if ch == '"' {
                    in_string = false;
                }
                continue;
            }
            match ch {
                '"' => in_string = true,
                '(' | '{' | '[' => stack.push((ch, line_no + 1, col + 1)),
                ')' | '}' | ']' => {
                    let want = match ch {
                        ')' => '(',
                        '}' => '{',
                        _ => '[',
                    };
                    match stack.pop() {
                        Some((open, _, _)) if open == want => {}
                        _ => diagnostics.push(ScriptDiagnostic {
                            code: "agent.unbalanced_delimiter".to_string(),
                            line: line_no + 1,
                            column: col + 1,
                            message: format!("unmatched '{ch}'"),
                            hint: Some(format!("remove it or add '{want}' before it")),
                        }),
                    }
                }
                _ => {}
            }
        }
        // Unknown builtin calls: identifier followed by '('.
        let bytes: Vec<char> = line.chars().collect();
        let mut i = 0;
        while i < bytes.len() {
            if bytes[i] == '"' {
                i += 1;
                while i < bytes.len() && bytes[i] != '"' {
                    if bytes[i] == '\\' {
                        i += 1;
                    }
                    i += 1;
                }
                i += 1;
            } else if bytes[i].is_ascii_alphabetic() || bytes[i] == '_' {
                let start = i;
                while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == '_') {
                    i += 1;
                }
                let name: String = bytes[start..i].iter().collect();
                let mut j = i;
                while j < bytes.len() && bytes[j] == ' ' {
                    j += 1;
                }
                let in_comment = comment_at.map(|at| start >= at).unwrap_or(false);
                if j < bytes.len()
                    && bytes[j] == '('
                    && !in_comment
                    && !KNOWN_BUILTINS.contains(&name.as_str())
                    && !matches!(name.as_str(), "if" | "for" | "while" | "fn" | "return")
                {
                    diagnostics.push(ScriptDiagnostic {
                        code: "agent.unknown_builtin".to_string(),
                        line: line_no + 1,
                        column: start + 1,
                        message: format!("unknown builtin '{name}'"),
                        hint: suggestion_for(&name, KNOWN_BUILTINS.iter().copied()),
                    });
                }
            } else {
                i += 1;
            }
        }
    }
    if in_string {
        diagnostics.push(ScriptDiagnostic {
            code: "agent.unterminated_string".to_string(),
            line: source.lines().count().max(1),
            column: 1,
            message: "string literal is not terminated".to_string(),
            hint: Some("add the closing quote".to_string()),
        });
    }
    for (open, line, column) in stack {
        diagnostics.push(ScriptDiagnostic {
            code: "agent.unbalanced_delimiter".to_string(),
            line,
            column,
            message: format!("'{open}' is never closed"),
            hint: None,
        });
    }
    diagnostics.sort_by_key(|d| (d.line, d.column));
    diagnostics
}

/// Repair loop decision (A05): given diagnostics across
/// attempts, stop when clean, when attempts are exhausted, or
/// when the same diagnostics repeat (no progress — escalate
/// instead of looping forever, D12/D37).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RepairDecision {
    Clean,
    Retry,
    EscalateNoProgress,
    EscalateExhausted,
}

pub fn repair_decision(history: &[Vec<ScriptDiagnostic>], max_attempts: usize) -> RepairDecision {
    let Some(last) = history.last() else {
        return RepairDecision::Retry;
    };
    if last.is_empty() {
        return RepairDecision::Clean;
    }
    if history.len() >= max_attempts.max(1) {
        return RepairDecision::EscalateExhausted;
    }
    if history.len() >= 2 {
        let previous = &history[history.len() - 2];
        let signature = |diags: &[ScriptDiagnostic]| -> Vec<String> {
            let mut codes: Vec<String> = diags.iter().map(|d| d.code.clone()).collect();
            codes.sort();
            codes
        };
        if signature(last) == signature(previous) && last.len() >= previous.len() {
            return RepairDecision::EscalateNoProgress;
        }
    }
    RepairDecision::Retry
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn catalog() -> Vec<ToolSpec> {
        vec![
            ToolSpec {
                name: "project_state".to_string(),
                capability: "read".to_string(),
                mutating: false,
                args: vec![ArgSpec::optional("full", ArgType::Bool)],
            },
            ToolSpec {
                name: "project_save".to_string(),
                capability: "write".to_string(),
                mutating: true,
                args: vec![ArgSpec::required("path", ArgType::String).path()],
            },
        ]
    }

    #[test]
    fn valid_call_dispatches() {
        let call = ToolCall {
            tool: "project_save".to_string(),
            arguments: json!({"path": "projects/fox/project.ron"}),
        };
        let verdict = validate_tool_call(&call, &catalog(), "write");
        assert!(verdict.is_dispatchable());
        assert!(verdict.warnings.is_empty());
    }

    #[test]
    fn unknown_tool_missing_arg_and_type_errors() {
        let call = ToolCall {
            tool: "nope".to_string(),
            arguments: json!({}),
        };
        assert_eq!(
            validate_tool_call(&call, &catalog(), "export").issues[0].code,
            "agent.unknown_tool"
        );
        let call = ToolCall {
            tool: "project_save".to_string(),
            arguments: json!({}),
        };
        assert_eq!(
            validate_tool_call(&call, &catalog(), "write").issues[0].code,
            "agent.missing_argument"
        );
        let call = ToolCall {
            tool: "project_state".to_string(),
            arguments: json!({"full": "yes"}),
        };
        assert_eq!(
            validate_tool_call(&call, &catalog(), "read").issues[0].code,
            "agent.argument_type_mismatch"
        );
    }

    #[test]
    fn capability_and_path_confinement() {
        let call = ToolCall {
            tool: "project_save".to_string(),
            arguments: json!({"path": "../escape.ron"}),
        };
        let verdict = validate_tool_call(&call, &catalog(), "read");
        let codes: Vec<&str> = verdict.issues.iter().map(|i| i.code.as_str()).collect();
        assert!(codes.contains(&"agent.capability_not_granted"));
        assert!(codes.contains(&"agent.path_escapes_workspace"));
        assert!(path_is_confined("a/b.ron"));
        assert!(!path_is_confined("/etc/passwd"));
        assert!(!path_is_confined("C:\\windows"));
        assert!(!path_is_confined(""));
    }

    #[test]
    fn unknown_argument_warns_with_suggestion() {
        let call = ToolCall {
            tool: "project_state".to_string(),
            arguments: json!({"ful": true}),
        };
        let verdict = validate_tool_call(&call, &catalog(), "read");
        assert!(verdict.is_dispatchable());
        assert_eq!(verdict.warnings.len(), 1);
        assert!(verdict.warnings[0]
            .hint
            .as_deref()
            .unwrap_or("")
            .contains("full"));
    }

    #[test]
    fn edit_batch_validation() {
        let good = vec![
            EditOp {
                op: "add_node".to_string(),
                target_uid: None,
                payload: json!({"name": "fox"}),
            },
            EditOp {
                op: "set_transform".to_string(),
                target_uid: Some("uid-1".to_string()),
                payload: json!({"x": 1}),
            },
        ];
        assert!(validate_edit_batch(&good).is_empty());
        let bad = vec![
            EditOp {
                op: "delete_everything".to_string(),
                target_uid: None,
                payload: json!({}),
            },
            EditOp {
                op: "remove_node".to_string(),
                target_uid: Some("uid-1".to_string()),
                payload: json!({}),
            },
            EditOp {
                op: "remove_node".to_string(),
                target_uid: Some("uid-1".to_string()),
                payload: json!({}),
            },
            EditOp {
                op: "set_camera".to_string(),
                target_uid: None,
                payload: json!(42),
            },
        ];
        let codes: Vec<String> = validate_edit_batch(&bad)
            .iter()
            .map(|i| i.code.clone())
            .collect();
        assert!(codes.contains(&"agent.unknown_edit_op".to_string()));
        assert!(codes.contains(&"agent.duplicate_removal".to_string()));
        assert!(codes.contains(&"agent.payload_not_object".to_string()));
        assert_eq!(validate_edit_batch(&[])[0].code, "agent.empty_batch");
    }

    #[test]
    fn lint_finds_problems_and_suggests() {
        let source = "scene(\"forest\")\ncamra(1, 2\nsubtitle(\"hi\")\n";
        let diags = lint_rmscript(source);
        let codes: Vec<&str> = diags.iter().map(|d| d.code.as_str()).collect();
        assert!(codes.contains(&"agent.unknown_builtin"));
        assert!(codes.contains(&"agent.unbalanced_delimiter"));
        let unknown = diags
            .iter()
            .find(|d| d.code == "agent.unknown_builtin")
            .unwrap();
        assert!(unknown.hint.as_deref().unwrap_or("").contains("camera"));
        assert!(lint_rmscript("scene(\"a (b) c\") // comment (\n").is_empty());
    }

    #[test]
    fn lint_never_panics_on_garbage() {
        for source in [
            "",
            "\"unterminated",
            "((((",
            "))))",
            "\u{1f600}(",
            "a".repeat(500).as_str(),
        ] {
            let _ = lint_rmscript(source);
        }
        let diags = lint_rmscript("\"unterminated");
        assert!(diags.iter().any(|d| d.code == "agent.unterminated_string"));
    }

    #[test]
    fn repair_loop_decisions() {
        assert_eq!(repair_decision(&[], 3), RepairDecision::Retry);
        assert_eq!(repair_decision(&[vec![]], 3), RepairDecision::Clean);
        let diag = |code: &str| ScriptDiagnostic {
            code: code.to_string(),
            line: 1,
            column: 1,
            message: String::new(),
            hint: None,
        };
        let history = vec![vec![diag("a")], vec![diag("a")]];
        assert_eq!(
            repair_decision(&history, 5),
            RepairDecision::EscalateNoProgress
        );
        let history = vec![vec![diag("a")], vec![diag("b")], vec![diag("c")]];
        assert_eq!(
            repair_decision(&history, 3),
            RepairDecision::EscalateExhausted
        );
    }

    #[test]
    fn edit_distance_basics() {
        assert_eq!(edit_distance("camera", "camera"), 0);
        assert_eq!(edit_distance("camra", "camera"), 1);
        assert!(edit_distance("", "abc") == 3);
    }
}
