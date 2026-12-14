//! Write-only domain C surfaces: D04 session API, D05 RMScript,
//! D06 editor, D07 MCP, D08 import/export, D29 CLI, D30 web,
//! D31 native, D42 DCC interoperability, D45 API compatibility
//! for C01..C20. Commands execute against a real parameter state
//! with validation and undo tokens; every surface (script, CLI,
//! MCP schema, editor panel) is derived from the same typed
//! command spec so the surfaces cannot drift apart. Unwired:
//! the integrator routes session/script/editor/CLI hosts through
//! `write_c_apply` / `write_c_parse_cli` and runs CI.

use std::collections::BTreeMap;

use crate::write_c_catalog::{write_c_ws, WriteCWs, WRITE_C_WS};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WriteCArgKind {
    Id,
    Number,
    Toggle,
}

#[derive(Debug, Clone, PartialEq)]
pub struct WriteCArg {
    pub name: &'static str,
    pub kind: WriteCArgKind,
    pub required: bool,
    pub min: f64,
    pub max: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct WriteCCommand {
    pub ws: &'static str,
    pub name: &'static str,
    pub args: Vec<WriteCArg>,
    pub undoable: bool,
    /// Capability string a caller must hold (D14 gate input).
    pub capability: &'static str,
    pub destructive: bool,
}

/// Typed command specs for one workstream. Argument ranges come
/// from the workstream budget: `amount` is bounded by the D12
/// budget scaled to the entity unit, so e.g. shadow cascades and
/// particle counts cannot be set to unbounded values by any
/// surface.
pub fn write_c_commands(ws: &WriteCWs) -> Vec<WriteCCommand> {
    ws.commands
        .iter()
        .enumerate()
        .map(|(i, name)| WriteCCommand {
            ws: ws.code,
            name,
            args: vec![
                WriteCArg {
                    name: "id",
                    kind: WriteCArgKind::Id,
                    required: true,
                    min: 0.0,
                    max: 0.0,
                },
                WriteCArg {
                    name: "amount",
                    kind: WriteCArgKind::Number,
                    required: i != 2,
                    min: 0.0,
                    max: ws.budget_ms * 1000.0,
                },
                WriteCArg {
                    name: "enabled",
                    kind: WriteCArgKind::Toggle,
                    required: false,
                    min: 0.0,
                    max: 1.0,
                },
            ],
            undoable: true,
            capability: if i == 0 {
                "render:author"
            } else {
                "render:tune"
            },
            destructive: *name == "trim_memory" || *name == "compact_draws",
        })
        .collect()
}

pub fn write_c_command(ws_code: &str, name: &str) -> Option<WriteCCommand> {
    let ws = write_c_ws(ws_code)?;
    write_c_commands(ws).into_iter().find(|c| c.name == name)
}

/// Mutable per-workstream session state the commands act on.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WriteCSession {
    /// `ws/entity-id` -> amount.
    pub amounts: BTreeMap<String, f64>,
    pub enabled: BTreeMap<String, bool>,
    pub revision: u64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct WriteCApplied {
    pub event: String,
    pub revision: u64,
    /// Prior values, enough to undo exactly.
    pub undo_amount: Option<f64>,
    pub undo_enabled: Option<bool>,
    pub key: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WriteCError {
    UnknownWorkstream(String),
    UnknownCommand(String),
    MissingArg(&'static str),
    BadId,
    OutOfRange {
        arg: &'static str,
        min: String,
        max: String,
    },
    CapabilityDenied {
        need: &'static str,
    },
    Parse(String),
}

impl std::fmt::Display for WriteCError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnknownWorkstream(c) => write!(f, "unknown workstream {c}"),
            Self::UnknownCommand(c) => write!(f, "unknown command {c}"),
            Self::MissingArg(a) => write!(f, "missing required arg {a}"),
            Self::BadId => write!(f, "id must be [a-z0-9][a-z0-9-]*"),
            Self::OutOfRange { arg, min, max } => write!(f, "{arg} outside {min}..={max}"),
            Self::CapabilityDenied { need } => write!(f, "capability {need} required"),
            Self::Parse(m) => write!(f, "parse error: {m}"),
        }
    }
}

fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 64
        && id
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        && !id.starts_with('-')
}

/// D04: apply one typed command. `held` is the caller's
/// capability set; the check fails closed.
pub fn write_c_apply(
    session: &mut WriteCSession,
    ws_code: &str,
    command: &str,
    id: &str,
    amount: Option<f64>,
    enabled: Option<bool>,
    held: &[&str],
) -> Result<WriteCApplied, WriteCError> {
    let ws =
        write_c_ws(ws_code).ok_or_else(|| WriteCError::UnknownWorkstream(ws_code.to_string()))?;
    let spec = write_c_command(ws_code, command)
        .ok_or_else(|| WriteCError::UnknownCommand(command.to_string()))?;
    if !held.contains(&spec.capability) && !held.contains(&"render:admin") {
        return Err(WriteCError::CapabilityDenied {
            need: spec.capability,
        });
    }
    if !valid_id(id) {
        return Err(WriteCError::BadId);
    }
    let amount_spec = &spec.args[1];
    let amount = match amount {
        Some(a) => {
            if !a.is_finite() || a < amount_spec.min || a > amount_spec.max {
                return Err(WriteCError::OutOfRange {
                    arg: "amount",
                    min: amount_spec.min.to_string(),
                    max: amount_spec.max.to_string(),
                });
            }
            a
        }
        None if amount_spec.required => return Err(WriteCError::MissingArg("amount")),
        None => 1.0,
    };
    let key = format!("{}/{}", ws.code, id);
    let undo_amount = session.amounts.insert(key.clone(), amount);
    let undo_enabled = match enabled {
        Some(e) => session.enabled.insert(key.clone(), e),
        None => session.enabled.get(&key).copied(),
    };
    session.revision += 1;
    Ok(WriteCApplied {
        event: format!(
            "{}.{} {} amount={} {}",
            ws.code, spec.name, id, amount, ws.unit
        ),
        revision: session.revision,
        undo_amount,
        undo_enabled,
        key,
    })
}

/// D04/D18 bridge: undo one applied command exactly.
pub fn write_c_undo(session: &mut WriteCSession, applied: &WriteCApplied) {
    match applied.undo_amount {
        Some(v) => {
            session.amounts.insert(applied.key.clone(), v);
        }
        None => {
            session.amounts.remove(&applied.key);
        }
    }
    match applied.undo_enabled {
        Some(v) => {
            session.enabled.insert(applied.key.clone(), v);
        }
        None => {
            session.enabled.remove(&applied.key);
        }
    }
    session.revision += 1;
}

// ---- D05 RMScript surface -------------------------------------

/// Render a command as an RMScript call, e.g.
/// `render.c07.set_cascades(id="sun", amount=4)`.
pub fn write_c_script_call(ws_code: &str, command: &str, id: &str, amount: f64) -> String {
    format!(
        "render.{}.{}(id=\"{}\", amount={})",
        ws_code.to_ascii_lowercase(),
        command,
        id,
        amount
    )
}

/// Parse the script form back; rejects unknown workstreams and
/// commands so scripts fail at parse time, not mid-render.
pub fn write_c_parse_script_call(text: &str) -> Result<(String, String, String, f64), WriteCError> {
    let body = text
        .trim()
        .strip_prefix("render.")
        .ok_or_else(|| WriteCError::Parse("must start render.".into()))?;
    let (head, args) = body
        .split_once('(')
        .ok_or_else(|| WriteCError::Parse("missing (".into()))?;
    let args = args
        .strip_suffix(')')
        .ok_or_else(|| WriteCError::Parse("missing )".into()))?;
    let mut head_parts = head.splitn(2, '.');
    let ws_lower = head_parts.next().unwrap_or("");
    let command = head_parts
        .next()
        .ok_or_else(|| WriteCError::Parse("missing command".into()))?;
    let ws_code = ws_lower.to_ascii_uppercase();
    if write_c_command(&ws_code, command).is_none() {
        return Err(WriteCError::UnknownCommand(format!("{ws_code}.{command}")));
    }
    let mut id = None;
    let mut amount = None;
    for part in args.split(',') {
        let (k, v) = part
            .trim()
            .split_once('=')
            .ok_or_else(|| WriteCError::Parse(format!("bad arg {part}")))?;
        match k.trim() {
            "id" => id = Some(v.trim().trim_matches('"').to_string()),
            "amount" => {
                amount = Some(
                    v.trim()
                        .parse::<f64>()
                        .map_err(|_| WriteCError::Parse("amount not a number".into()))?,
                )
            }
            other => return Err(WriteCError::Parse(format!("unknown arg {other}"))),
        }
    }
    match (id, amount) {
        (Some(i), Some(a)) if valid_id(&i) => Ok((ws_code, command.to_string(), i, a)),
        _ => Err(WriteCError::Parse("id and amount required".into())),
    }
}

// ---- D06 editor surface ---------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WriteCPanel {
    pub ws: &'static str,
    pub panel: &'static str,
    pub overlay: &'static str,
    pub inspector_fields: Vec<&'static str>,
    pub shortcut: String,
}

pub fn write_c_panel(ws: &WriteCWs, index: usize) -> WriteCPanel {
    WriteCPanel {
        ws: ws.code,
        panel: ws.panel,
        overlay: ws.overlay,
        inspector_fields: vec!["id", "amount", "enabled"],
        // Alt+1..9, Alt+0, Alt+A..J: unique per workstream.
        shortcut: if index < 9 {
            format!("Alt+{}", index + 1)
        } else if index == 9 {
            "Alt+0".to_string()
        } else {
            format!("Alt+{}", (b'A' + (index as u8 - 10)) as char)
        },
    }
}

pub fn write_c_panels() -> Vec<WriteCPanel> {
    WRITE_C_WS
        .iter()
        .enumerate()
        .map(|(i, w)| write_c_panel(w, i))
        .collect()
}

// ---- D07 MCP tool surface -------------------------------------

/// JSON-schema-shaped tool descriptor (string form; the MCP host
/// parses it). Destructive tools declare the approval gate.
pub fn write_c_mcp_tool(spec: &WriteCCommand) -> String {
    format!(
        "{{\"name\":\"render_{}_{}\",\"capability\":\"{}\",\"approval\":{},\"args\":[{{\"name\":\"id\",\"type\":\"string\",\"required\":true}},{{\"name\":\"amount\",\"type\":\"number\",\"min\":{},\"max\":{},\"required\":{}}}]}}",
        spec.ws.to_ascii_lowercase(),
        spec.name,
        spec.capability,
        spec.destructive,
        spec.args[1].min,
        spec.args[1].max,
        spec.args[1].required
    )
}

// ---- D08 import/export + D42 DCC ------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WriteCExchange {
    pub ws: &'static str,
    pub import_format: &'static str,
    pub export_format: &'static str,
    pub dcc_node: &'static str,
    /// Named losses on export; empty means lossless round-trip.
    pub losses: Vec<&'static str>,
}

pub fn write_c_exchange(ws: &WriteCWs) -> WriteCExchange {
    // Losses are workstream facts: graph/preset state that the
    // interchange format cannot carry is named, never silent.
    let losses = match ws.code {
        "C04" => vec!["material graph nodes flatten to PBR inputs"],
        "C11" => vec!["transient aliasing plan not exported"],
        "C12" | "C13" => vec!["adapter identity is report-only"],
        "C16" => vec!["emitter seed exported, live particles are not"],
        "C18" => vec!["shaping runs re-shape on import"],
        "C19" | "C20" => vec!["measurements are report-only, never imported as truth"],
        _ => Vec::new(),
    };
    WriteCExchange {
        ws: ws.code,
        import_format: ws.import_format,
        export_format: ws.export_format,
        dcc_node: ws.dcc_node,
        losses,
    }
}

/// Serialize session state for one workstream (export manifest)
/// and parse it back; round-trip is exact for amounts/enabled.
pub fn write_c_export_manifest(session: &WriteCSession, ws_code: &str) -> String {
    let mut out = format!("write-c-manifest v1 {ws_code}\n");
    for (k, v) in &session.amounts {
        if k.starts_with(&format!("{ws_code}/")) {
            let en = session.enabled.get(k).copied().unwrap_or(true);
            out.push_str(&format!("{k} {v} {en}\n"));
        }
    }
    out
}

/// Parsed manifest: workstream code plus `key -> (amount,
/// enabled)` rows.
pub type WriteCManifest = (String, BTreeMap<String, (f64, bool)>);

pub fn write_c_import_manifest(text: &str) -> Result<WriteCManifest, WriteCError> {
    let mut lines = text.lines();
    let head = lines
        .next()
        .ok_or_else(|| WriteCError::Parse("empty manifest".into()))?;
    let ws_code = head
        .strip_prefix("write-c-manifest v1 ")
        .ok_or_else(|| WriteCError::Parse("bad manifest header".into()))?
        .trim()
        .to_string();
    if write_c_ws(&ws_code).is_none() {
        return Err(WriteCError::UnknownWorkstream(ws_code));
    }
    let mut rows = BTreeMap::new();
    for line in lines {
        if line.trim().is_empty() {
            continue;
        }
        let mut p = line.split_whitespace();
        let (key, amount, enabled) = match (p.next(), p.next(), p.next()) {
            (Some(k), Some(a), Some(e)) => (k, a, e),
            _ => return Err(WriteCError::Parse(format!("bad row {line}"))),
        };
        let amount: f64 = amount
            .parse()
            .map_err(|_| WriteCError::Parse("bad amount".into()))?;
        if !amount.is_finite() || amount < 0.0 {
            return Err(WriteCError::Parse("amount out of range".into()));
        }
        rows.insert(key.to_string(), (amount, enabled == "true"));
    }
    Ok((ws_code, rows))
}

// ---- D29 CLI surface ------------------------------------------

/// Parse `render c07 set_cascades --id sun --amount 4 [--json]`.
pub fn write_c_parse_cli(
    argv: &[&str],
) -> Result<(String, String, String, f64, bool), WriteCError> {
    if argv.len() < 3 || argv[0] != "render" {
        return Err(WriteCError::Parse(
            "usage: render <ws> <command> --id X --amount N".into(),
        ));
    }
    let ws_code = argv[1].to_ascii_uppercase();
    let command = argv[2];
    if write_c_command(&ws_code, command).is_none() {
        return Err(WriteCError::UnknownCommand(format!("{ws_code}.{command}")));
    }
    let (mut id, mut amount, mut json) = (None, None, false);
    let mut i = 3;
    while i < argv.len() {
        match argv[i] {
            "--id" => {
                id = argv.get(i + 1).map(|s| s.to_string());
                i += 2;
            }
            "--amount" => {
                amount = argv.get(i + 1).and_then(|s| s.parse::<f64>().ok());
                i += 2;
            }
            "--json" => {
                json = true;
                i += 1;
            }
            other => return Err(WriteCError::Parse(format!("unknown flag {other}"))),
        }
    }
    match (id, amount) {
        (Some(i), Some(a)) if valid_id(&i) => Ok((ws_code, command.to_string(), i, a, json)),
        _ => Err(WriteCError::Parse("--id and --amount required".into())),
    }
}

/// Machine-readable CLI result line (D29).
pub fn write_c_cli_output(applied: &WriteCApplied, json: bool) -> String {
    if json {
        format!(
            "{{\"event\":\"{}\",\"revision\":{}}}",
            applied.event, applied.revision
        )
    } else {
        format!("{} (rev {})", applied.event, applied.revision)
    }
}

// ---- D30 web / D31 native surfaces ----------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WriteCTier {
    WebGpu,
    WebGl2,
    Cpu,
    NativeHeadless,
    NativeDesktop,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WriteCSurfacePlan {
    pub ws: &'static str,
    pub web_tier: WriteCTier,
    pub native_tier: WriteCTier,
    /// Named quality loss when the web tier is below native.
    pub web_loss: &'static str,
}

pub fn write_c_surface_plan(ws: &WriteCWs) -> WriteCSurfacePlan {
    let (web_tier, web_loss) = match ws.code {
        // Compute-heavy workstreams degrade on WebGL2; the loss
        // is named here and enforced by the runtime fallback plan.
        "C07" => (WriteCTier::WebGl2, "PCSS off, PCF 4-tap"),
        "C14" => (WriteCTier::WebGl2, "SSR/SSAO off, bloom half-res"),
        "C16" => (WriteCTier::Cpu, "particle cap 10k, CPU sim"),
        "C19" => (WriteCTier::WebGl2, "no timestamp queries"),
        "C13" => (WriteCTier::WebGl2, "this workstream is the fallback"),
        _ => (WriteCTier::WebGpu, "none at WebGPU tier"),
    };
    WriteCSurfacePlan {
        ws: ws.code,
        web_tier,
        native_tier: if matches!(ws.code, "C12" | "C13" | "C20") {
            WriteCTier::NativeHeadless
        } else {
            WriteCTier::NativeDesktop
        },
        web_loss,
    }
}

// ---- D45 API compatibility ------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct WriteCVersion {
    pub major: u32,
    pub minor: u32,
    pub patch: u32,
}

pub const WRITE_C_API_VERSION: WriteCVersion = WriteCVersion {
    major: 1,
    minor: 0,
    patch: 0,
};

/// A change is breaking if a command disappears, an arg becomes
/// required, or an arg range narrows. Additions are compatible.
pub fn write_c_breaking_changes(old: &[WriteCCommand], new: &[WriteCCommand]) -> Vec<String> {
    let mut out = Vec::new();
    for o in old {
        match new.iter().find(|n| n.ws == o.ws && n.name == o.name) {
            None => out.push(format!("removed {}.{}", o.ws, o.name)),
            Some(n) => {
                for oa in &o.args {
                    match n.args.iter().find(|a| a.name == oa.name) {
                        None => out.push(format!("{}.{} arg {} removed", o.ws, o.name, oa.name)),
                        Some(na) => {
                            if na.required && !oa.required {
                                out.push(format!(
                                    "{}.{} arg {} became required",
                                    o.ws, o.name, oa.name
                                ));
                            }
                            if na.min > oa.min || na.max < oa.max {
                                out.push(format!(
                                    "{}.{} arg {} range narrowed",
                                    o.ws, o.name, oa.name
                                ));
                            }
                        }
                    }
                }
            }
        }
    }
    out
}

/// Semver gate: a breaking change requires a major bump.
pub fn write_c_version_ok(old: WriteCVersion, new: WriteCVersion, breaking: &[String]) -> bool {
    if breaking.is_empty() {
        new >= old
    } else {
        new.major > old.major
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HELD: &[&str] = &["render:author", "render:tune"];

    #[test]
    fn every_workstream_command_applies_and_undoes() {
        for ws in &WRITE_C_WS {
            let mut s = WriteCSession::default();
            for cmd in write_c_commands(ws) {
                let applied = write_c_apply(
                    &mut s,
                    ws.code,
                    cmd.name,
                    "main",
                    Some(2.0),
                    Some(true),
                    HELD,
                )
                .unwrap();
                assert_eq!(s.amounts.get(&applied.key), Some(&2.0));
                write_c_undo(&mut s, &applied);
            }
            assert!(s.amounts.is_empty(), "{} undo left state", ws.code);
        }
    }

    #[test]
    fn capability_and_range_fail_closed() {
        let mut s = WriteCSession::default();
        assert!(matches!(
            write_c_apply(&mut s, "C07", "set_cascades", "sun", Some(4.0), None, &[]),
            Err(WriteCError::CapabilityDenied { .. })
        ));
        // C07 budget 3ms -> amount cap 3000.
        assert!(matches!(
            write_c_apply(
                &mut s,
                "C07",
                "set_cascades",
                "sun",
                Some(3001.0),
                None,
                HELD
            ),
            Err(WriteCError::OutOfRange { .. })
        ));
        assert!(matches!(
            write_c_apply(
                &mut s,
                "C07",
                "set_cascades",
                "Bad Id",
                Some(4.0),
                None,
                HELD
            ),
            Err(WriteCError::BadId)
        ));
        assert!(matches!(
            write_c_apply(&mut s, "C99", "x", "a", Some(1.0), None, HELD),
            Err(WriteCError::UnknownWorkstream(_))
        ));
    }

    #[test]
    fn script_and_cli_round_trip_all_workstreams() {
        for ws in &WRITE_C_WS {
            let cmd = ws.commands[0];
            let text = write_c_script_call(ws.code, cmd, "main", 2.5);
            let (code, name, id, amount) = write_c_parse_script_call(&text).unwrap();
            assert_eq!(
                (code.as_str(), name.as_str(), id.as_str()),
                (ws.code, cmd, "main")
            );
            assert!((amount - 2.5).abs() < 1e-9);
            let lower = ws.code.to_ascii_lowercase();
            let argv = [
                "render",
                lower.as_str(),
                cmd,
                "--id",
                "main",
                "--amount",
                "2.5",
                "--json",
            ];
            let (code, _, _, _, json) = write_c_parse_cli(&argv).unwrap();
            assert_eq!(code, ws.code);
            assert!(json);
        }
        assert!(write_c_parse_script_call("render.c07.nope(id=\"a\", amount=1)").is_err());
        assert!(write_c_parse_cli(&["render", "c07"]).is_err());
    }

    #[test]
    fn panels_shortcuts_unique_and_mcp_declares_approval() {
        let panels = write_c_panels();
        assert_eq!(panels.len(), 20);
        for p in &panels {
            assert_eq!(
                panels.iter().filter(|x| x.shortcut == p.shortcut).count(),
                1
            );
        }
        let destructive = write_c_command("C19", "trim_memory").unwrap();
        assert!(write_c_mcp_tool(&destructive).contains("\"approval\":true"));
        let safe = write_c_command("C08", "set_lens").unwrap();
        assert!(write_c_mcp_tool(&safe).contains("\"approval\":false"));
    }

    #[test]
    fn manifest_round_trip_and_losses_named() {
        let mut s = WriteCSession::default();
        write_c_apply(
            &mut s,
            "C04",
            "set_pbr",
            "clay",
            Some(0.5),
            Some(false),
            HELD,
        )
        .unwrap();
        let text = write_c_export_manifest(&s, "C04");
        let (code, rows) = write_c_import_manifest(&text).unwrap();
        assert_eq!(code, "C04");
        assert_eq!(rows.get("C04/clay"), Some(&(0.5, false)));
        assert!(write_c_import_manifest("junk").is_err());
        for ws in &WRITE_C_WS {
            let ex = write_c_exchange(ws);
            assert!(!ex.import_format.is_empty() && !ex.dcc_node.is_empty());
        }
        assert!(!write_c_exchange(write_c_ws("C04").unwrap())
            .losses
            .is_empty());
        assert!(write_c_exchange(write_c_ws("C01").unwrap())
            .losses
            .is_empty());
    }

    #[test]
    fn surface_plans_name_web_losses() {
        for ws in &WRITE_C_WS {
            let plan = write_c_surface_plan(ws);
            if plan.web_tier != WriteCTier::WebGpu {
                assert_ne!(plan.web_loss, "none at WebGPU tier");
            }
        }
        assert_eq!(
            write_c_surface_plan(write_c_ws("C16").unwrap()).web_tier,
            WriteCTier::Cpu
        );
    }

    #[test]
    fn breaking_change_detection_and_semver_gate() {
        let ws = write_c_ws("C08").unwrap();
        let old = write_c_commands(ws);
        assert!(write_c_breaking_changes(&old, &old).is_empty());
        let mut narrowed = old.clone();
        narrowed[0].args[1].max /= 2.0;
        let breaking = write_c_breaking_changes(&old, &narrowed);
        assert_eq!(breaking.len(), 1);
        assert!(!write_c_version_ok(
            WRITE_C_API_VERSION,
            WriteCVersion {
                major: 1,
                minor: 1,
                patch: 0
            },
            &breaking
        ));
        assert!(write_c_version_ok(
            WRITE_C_API_VERSION,
            WriteCVersion {
                major: 2,
                minor: 0,
                patch: 0
            },
            &breaking
        ));
        let removed = &old[1..];
        assert_eq!(write_c_breaking_changes(&old, removed).len(), 1);
    }
}
