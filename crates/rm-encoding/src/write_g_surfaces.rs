//! Domain G surface dimensions for remaining cells:
//! D01 outcome, D04 command/session, D05 RMScript, D06
//! editor, D07 MCP, D26 docs, D27 tutorial, D28 preset,
//! D29 CLI, D30 web, D31 native, D32 distributed worker.
//!
//! Each function takes the concrete workstream profile from
//! `write_g_catalog` and validates against it: another
//! workstream's command/tool/panel is rejected, stale
//! revisions are refused, and approval-gated actions need
//! approval. Models only: session/script/editor/MCP/CLI
//! wiring and browser/device proof are integrator/human
//! work, named per cell in the catalog gaps.

use crate::write_g_catalog::WorkstreamProfile;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SurfaceError {
    WrongWorkstream { expected: String, got: String },
    StaleRevision { expected: u64, got: u64 },
    ApprovalRequired(String),
    CapabilityMissing(String),
    Invalid(String),
}

impl SurfaceError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::WrongWorkstream { .. } => "surface.wrong_workstream",
            Self::StaleRevision { .. } => "surface.stale_revision",
            Self::ApprovalRequired(_) => "surface.approval_required",
            Self::CapabilityMissing(_) => "surface.capability_missing",
            Self::Invalid(_) => "surface.invalid",
        }
    }
}

pub type SurfaceResult<T> = Result<T, SurfaceError>;

fn wrong(expected: &str, got: &str) -> SurfaceError {
    SurfaceError::WrongWorkstream {
        expected: expected.to_string(),
        got: got.to_string(),
    }
}

// ---------------------------------------------------------- D01 outcome

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutcomeSpec {
    pub outcome: &'static str,
    pub non_goal: &'static str,
    pub user: &'static str,
}

pub fn outcome_spec(p: &WorkstreamProfile) -> SurfaceResult<OutcomeSpec> {
    for (name, value) in [
        ("outcome", p.outcome),
        ("non_goal", p.non_goal),
        ("user", p.user),
    ] {
        if value.trim().len() < 12 {
            return Err(SurfaceError::Invalid(format!(
                "{} {name} too short to be a scope statement",
                p.code
            )));
        }
    }
    Ok(OutcomeSpec {
        outcome: p.outcome,
        non_goal: p.non_goal,
        user: p.user,
    })
}

// ------------------------------------------------- D04 command / session

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandSpec {
    pub name: &'static str,
    pub entity: &'static str,
    pub result: String,
    pub event: String,
    pub undo: &'static str,
}

pub fn command_spec(p: &WorkstreamProfile) -> CommandSpec {
    CommandSpec {
        name: p.command,
        entity: p.entity,
        result: format!("{}_result", p.command),
        event: format!("{}_applied", p.command),
        undo: p.undo,
    }
}

/// Minimal session state the command law operates on.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SessionState {
    pub revision: u64,
    pub applied: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandOutcome {
    pub revision: u64,
    pub event: String,
    pub undo: &'static str,
}

/// Apply this workstream's command: wrong command and stale
/// revision are refused; success bumps revision once and
/// returns the event + undo inverse name.
pub fn apply_command(
    p: &WorkstreamProfile,
    state: &mut SessionState,
    command: &str,
    expected_revision: u64,
) -> SurfaceResult<CommandOutcome> {
    if command != p.command {
        return Err(wrong(p.command, command));
    }
    if expected_revision != state.revision {
        return Err(SurfaceError::StaleRevision {
            expected: state.revision,
            got: expected_revision,
        });
    }
    state.revision += 1;
    state.applied.push(command.to_string());
    Ok(CommandOutcome {
        revision: state.revision,
        event: command_spec(p).event,
        undo: p.undo,
    })
}

/// Undo the last application of this workstream's command.
pub fn undo_command(
    p: &WorkstreamProfile,
    state: &mut SessionState,
    undo: &str,
) -> SurfaceResult<u64> {
    if undo != p.undo {
        return Err(wrong(p.undo, undo));
    }
    match state.applied.pop() {
        Some(applied) if applied == p.command => {
            state.revision += 1;
            Ok(state.revision)
        }
        Some(other) => {
            state.applied.push(other.clone());
            Err(wrong(p.command, &other))
        }
        None => Err(SurfaceError::Invalid(format!(
            "{}: nothing to undo",
            p.code
        ))),
    }
}

// -------------------------------------------------------- D05 RMScript

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScriptFn {
    pub name: &'static str,
    pub capability: &'static str,
    pub example: String,
}

pub fn script_surface(p: &WorkstreamProfile) -> ScriptFn {
    ScriptFn {
        name: p.script_fn,
        capability: p.capability,
        example: format!("{}(\"{}\")", p.script_fn, p.entity),
    }
}

pub fn check_script_call(
    p: &WorkstreamProfile,
    function: &str,
    granted_capabilities: &[&str],
) -> SurfaceResult<()> {
    if function != p.script_fn {
        return Err(wrong(p.script_fn, function));
    }
    if !granted_capabilities.contains(&p.capability) {
        return Err(SurfaceError::CapabilityMissing(p.capability.to_string()));
    }
    Ok(())
}

// ---------------------------------------------------------- D06 editor

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PanelSpec {
    pub panel: &'static str,
    pub entity: &'static str,
    pub aria_role: &'static str,
    pub keyboard: &'static str,
    pub label_en: &'static str,
    pub label_bn: &'static str,
}

pub fn editor_surface(p: &WorkstreamProfile) -> PanelSpec {
    PanelSpec {
        panel: p.panel,
        entity: p.entity,
        aria_role: "region",
        keyboard: "Tab/Shift-Tab focus, Enter activate, Esc close",
        label_en: p.panel,
        label_bn: p.label_bn,
    }
}

pub fn validate_panel(p: &WorkstreamProfile, panel: &str) -> SurfaceResult<()> {
    if panel != p.panel {
        return Err(wrong(p.panel, panel));
    }
    if p.label_bn.trim().is_empty() {
        return Err(SurfaceError::Invalid(format!(
            "{}: missing Bangla panel label",
            p.code
        )));
    }
    Ok(())
}

// ------------------------------------------------------------- D07 MCP

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpToolSpec {
    pub tool: &'static str,
    pub input_fields: Vec<&'static str>,
    pub result_fields: Vec<&'static str>,
    pub approval_action: &'static str,
}

pub fn mcp_tool_spec(p: &WorkstreamProfile) -> McpToolSpec {
    McpToolSpec {
        tool: p.mcp_tool,
        input_fields: vec!["entity_id", "expected_revision"],
        result_fields: vec!["ok", "revision", "event"],
        approval_action: p.approval,
    }
}

/// The approval-gated action (publish, purge, restore, ...)
/// refuses to run through MCP without explicit approval.
pub fn check_mcp_call(
    p: &WorkstreamProfile,
    tool: &str,
    action: &str,
    approved: bool,
) -> SurfaceResult<()> {
    if tool != p.mcp_tool {
        return Err(wrong(p.mcp_tool, tool));
    }
    if action == p.approval && !approved {
        return Err(SurfaceError::ApprovalRequired(p.approval.to_string()));
    }
    Ok(())
}

// ------------------------------------------------------------ D26 docs

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocSpec {
    pub path: &'static str,
    pub title: &'static str,
    pub sections: Vec<&'static str>,
}

pub fn doc_spec(p: &WorkstreamProfile) -> DocSpec {
    DocSpec {
        path: p.doc,
        title: p.title,
        sections: vec!["Outcome", "Command", "Limits", "Runbook"],
    }
}

// -------------------------------------------------------- D27 tutorial

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TutorialSpec {
    pub name: &'static str,
    pub steps: Vec<String>,
}

pub fn tutorial_spec(p: &WorkstreamProfile) -> TutorialSpec {
    TutorialSpec {
        name: p.tutorial,
        steps: vec![
            format!("Open the {} panel", p.panel),
            format!("Run {} on one {}", p.command, p.entity),
            format!("Inspect the {} proof artifact", p.proof),
            format!("Approve {} only after the proof verifies", p.approval),
        ],
    }
}

pub fn validate_tutorial(p: &WorkstreamProfile, spec: &TutorialSpec) -> SurfaceResult<()> {
    if spec.name != p.tutorial {
        return Err(wrong(p.tutorial, spec.name));
    }
    let joined = spec.steps.join("\n");
    if !joined.contains(p.command) || !joined.contains(p.panel) {
        return Err(SurfaceError::Invalid(format!(
            "{}: tutorial must name its command and panel",
            p.code
        )));
    }
    if spec.steps.len() < 3 || spec.steps.iter().any(|s| s.trim().is_empty()) {
        return Err(SurfaceError::Invalid(format!(
            "{}: tutorial steps incomplete",
            p.code
        )));
    }
    Ok(())
}

// ---------------------------------------------------------- D28 preset

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PresetSpec {
    pub name: &'static str,
    pub scale_percent: u32,
    pub budget_ms: u64,
    pub memory_mb: u64,
}

pub fn preset_spec(p: &WorkstreamProfile) -> PresetSpec {
    PresetSpec {
        name: p.preset,
        scale_percent: 100,
        budget_ms: p.budget_ms,
        memory_mb: p.memory_mb,
    }
}

pub fn validate_preset(p: &WorkstreamProfile, preset: &PresetSpec) -> SurfaceResult<()> {
    if preset.name != p.preset {
        return Err(wrong(p.preset, preset.name));
    }
    if preset.scale_percent == 0 || preset.scale_percent > 200 {
        return Err(SurfaceError::Invalid("scale_percent out of range".into()));
    }
    if preset.budget_ms == 0 || preset.budget_ms > p.budget_ms.saturating_mul(10) {
        return Err(SurfaceError::Invalid("budget_ms out of range".into()));
    }
    if preset.memory_mb == 0 || preset.memory_mb > p.memory_mb.saturating_mul(4) {
        return Err(SurfaceError::Invalid("memory_mb out of range".into()));
    }
    Ok(())
}

// ------------------------------------------------------------- D29 CLI

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CliSpec {
    pub argv: &'static str,
    pub json_fields: Vec<&'static str>,
}

pub fn cli_spec(p: &WorkstreamProfile) -> CliSpec {
    CliSpec {
        argv: p.cli,
        json_fields: vec!["ok", "entity", "revision"],
    }
}

/// Machine-readable CLI output must carry the contract
/// fields with the right entity; anything else is refused.
pub fn parse_cli_output(p: &WorkstreamProfile, json: &str) -> SurfaceResult<u64> {
    let value: serde_json::Value = serde_json::from_str(json)
        .map_err(|e| SurfaceError::Invalid(format!("cli json: {e}")))?;
    for field in cli_spec(p).json_fields {
        if value.get(field).is_none() {
            return Err(SurfaceError::Invalid(format!(
                "cli output missing field {field}"
            )));
        }
    }
    if value.get("entity").and_then(|v| v.as_str()) != Some(p.entity) {
        return Err(wrong(p.entity, "cli output entity"));
    }
    if value.get("ok").and_then(|v| v.as_bool()) != Some(true) {
        return Err(SurfaceError::Invalid("cli output not ok".into()));
    }
    value
        .get("revision")
        .and_then(|v| v.as_u64())
        .ok_or_else(|| SurfaceError::Invalid("cli revision not a number".into()))
}

// ------------------------------------------------------------- D30 web

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WebSurface {
    pub tier: &'static str,
    pub fallback: String,
    /// Why this cell stays Blocked until browser proof.
    pub blocked_reason: &'static str,
}

pub fn web_surface(p: &WorkstreamProfile) -> WebSurface {
    WebSurface {
        tier: "webgl2",
        fallback: format!("{} panel is read-only on canvas2d fallback", p.panel),
        blocked_reason: "browser proof on a real device owed",
    }
}

// ---------------------------------------------------------- D31 native

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NativeSurface {
    pub requirements: Vec<String>,
    pub hardware_gate: &'static str,
}

pub fn native_surface(p: &WorkstreamProfile) -> NativeSurface {
    NativeSurface {
        requirements: vec![
            "linux-x86_64".to_string(),
            format!("capability {}", p.capability),
            format!("memory budget {} MiB", p.memory_mb),
        ],
        hardware_gate: "real-device verdict owed (user PC)",
    }
}

// ------------------------------------------------- D32 distributed plan

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChunkPlan {
    pub index: u32,
    pub unit: &'static str,
    pub start: u64,
    pub end: u64,
    pub lease_ttl_s: u64,
    pub max_retries: u32,
    pub verify: &'static str,
}

/// Split `units` of this workstream's chunk unit into
/// leased, retryable, verified chunks covering exactly
/// [0, units) with no gap or overlap.
pub fn distributed_plan(
    p: &WorkstreamProfile,
    units: u64,
    chunk_size: u64,
) -> SurfaceResult<Vec<ChunkPlan>> {
    if units == 0 || chunk_size == 0 {
        return Err(SurfaceError::Invalid(
            "units and chunk_size must be positive".into(),
        ));
    }
    let mut plans = Vec::new();
    let mut start = 0u64;
    let mut index = 0u32;
    while start < units {
        let end = start.saturating_add(chunk_size).min(units);
        plans.push(ChunkPlan {
            index,
            unit: p.chunk_unit,
            start,
            end,
            lease_ttl_s: 120,
            max_retries: 3,
            verify: p.proof,
        });
        start = end;
        index += 1;
    }
    Ok(plans)
}

pub fn validate_distributed_plan(
    p: &WorkstreamProfile,
    plans: &[ChunkPlan],
    units: u64,
) -> SurfaceResult<()> {
    let mut cursor = 0u64;
    for (i, plan) in plans.iter().enumerate() {
        if plan.index != i as u32 || plan.start != cursor || plan.end <= plan.start {
            return Err(SurfaceError::Invalid(format!(
                "{}: chunk plan gap/overlap at {i}",
                p.code
            )));
        }
        if plan.unit != p.chunk_unit || plan.verify != p.proof {
            return Err(wrong(p.chunk_unit, plan.unit));
        }
        if plan.lease_ttl_s == 0 || plan.max_retries == 0 {
            return Err(SurfaceError::Invalid(
                "chunk needs lease ttl and retries".into(),
            ));
        }
        cursor = plan.end;
    }
    if cursor != units {
        return Err(SurfaceError::Invalid(format!(
            "{}: chunk plan covers {cursor} of {units} units",
            p.code
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::write_g_catalog::{remaining_dims, PROFILES};

    fn has(p: &WorkstreamProfile, dim: u8) -> bool {
        remaining_dims(p).contains(&dim)
    }

    #[test]
    fn outcome_command_script_editor_mcp_per_workstream() {
        for p in PROFILES {
            if has(p, 1) {
                let spec = outcome_spec(p).unwrap();
                assert_eq!(spec.outcome, p.outcome);
                assert_ne!(spec.outcome, spec.non_goal);
            }
            if has(p, 4) {
                let mut state = SessionState::default();
                let out = apply_command(p, &mut state, p.command, 0).unwrap();
                assert_eq!(out.revision, 1);
                assert_eq!(out.undo, p.undo);
                // Stale revision and wrong command refused.
                assert_eq!(
                    apply_command(p, &mut state, p.command, 0)
                        .unwrap_err()
                        .code(),
                    "surface.stale_revision"
                );
                assert!(apply_command(p, &mut state, "nope", 1).is_err());
                assert_eq!(undo_command(p, &mut state, p.undo).unwrap(), 2);
                assert!(undo_command(p, &mut state, p.undo).is_err());
            }
            if has(p, 5) {
                assert!(check_script_call(p, p.script_fn, &[p.capability]).is_ok());
                assert_eq!(
                    check_script_call(p, p.script_fn, &[]).unwrap_err().code(),
                    "surface.capability_missing"
                );
                assert!(script_surface(p).example.contains(p.script_fn));
            }
            if has(p, 6) {
                assert!(validate_panel(p, p.panel).is_ok());
                assert!(validate_panel(p, "Other Panel").is_err());
                assert_eq!(editor_surface(p).label_bn, p.label_bn);
            }
            if has(p, 7) {
                assert!(check_mcp_call(p, p.mcp_tool, "read", false).is_ok());
                assert_eq!(
                    check_mcp_call(p, p.mcp_tool, p.approval, false)
                        .unwrap_err()
                        .code(),
                    "surface.approval_required"
                );
                assert!(check_mcp_call(p, p.mcp_tool, p.approval, true).is_ok());
            }
        }
    }

    #[test]
    fn cross_workstream_misuse_is_rejected() {
        if PROFILES.len() >= 2 {
            let (a, b) = (&PROFILES[0], &PROFILES[1]);
            let mut state = SessionState::default();
            assert!(apply_command(a, &mut state, b.command, 0).is_err());
            assert!(validate_panel(a, b.panel).is_err());
            assert!(check_mcp_call(a, b.mcp_tool, "read", true).is_err());
        }
    }

    #[test]
    fn docs_tutorial_preset_cli_web_native() {
        for p in PROFILES {
            if has(p, 26) {
                assert_eq!(doc_spec(p).sections.len(), 4);
            }
            if has(p, 27) {
                validate_tutorial(p, &tutorial_spec(p)).unwrap();
            }
            if has(p, 28) {
                validate_preset(p, &preset_spec(p)).unwrap();
                let mut bad = preset_spec(p);
                bad.scale_percent = 0;
                assert!(validate_preset(p, &bad).is_err());
            }
            if has(p, 29) {
                let json = format!(
                    "{{\"ok\":true,\"entity\":\"{}\",\"revision\":7}}",
                    p.entity
                );
                assert_eq!(parse_cli_output(p, &json).unwrap(), 7);
                assert!(parse_cli_output(p, "{}").is_err());
                assert!(parse_cli_output(p, "not json").is_err());
            }
            if has(p, 30) {
                assert!(!web_surface(p).blocked_reason.is_empty());
            }
            if has(p, 31) {
                assert_eq!(native_surface(p).requirements.len(), 3);
            }
        }
    }

    #[test]
    fn distributed_plan_covers_exactly() {
        for p in PROFILES {
            if has(p, 32) {
                let plans = distributed_plan(p, 100, 30).unwrap();
                assert_eq!(plans.len(), 4);
                validate_distributed_plan(p, &plans, 100).unwrap();
                assert!(validate_distributed_plan(p, &plans, 99).is_err());
                assert!(distributed_plan(p, 0, 30).is_err());
            }
        }
    }
}
