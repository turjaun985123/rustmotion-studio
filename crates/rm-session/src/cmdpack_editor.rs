//! Phase C: session/MCP/CLI surface for the editor pack
//! (domain E, `editor/src/pack*.ts`). The editor UI remains
//! the execution authority for panels; these session commands
//! are the D04 side of RM-1600 (no UI-only mutations): palette
//! ranking over the shared command registry shape, workspace
//! layout plans, and accessibility contract checks. A panel
//! affordance dispatches one of these (or an existing session
//! command) instead of mutating editor-only state.

use serde_json::{json, Value};

use crate::cmdpack_common::{
    apply_envelope, arg, inspect_envelope, invalid, opt_u64, req_str, spec_for, str_array,
    unknown_command, ArgKind, PackSpec,
};
use crate::registry::{ApprovalClass, CapabilityClass, JournalExclusion, COMMAND_REGISTRY};
use crate::SessionResult;

const READ: CapabilityClass = CapabilityClass::Read;
const RO: Option<JournalExclusion> = Some(JournalExclusion::ReadOnly);

/// Panels mirrored from the editor pack layout vocabulary.
const PANELS: &[&str] = &[
    "viewport",
    "outliner",
    "inspector",
    "timeline",
    "curve_editor",
    "material_graph",
    "rig_editor",
    "asset_browser",
    "script_ide",
    "console",
    "command_palette",
    "collab_review",
];

pub const SPECS: &[PackSpec] = &[
    PackSpec {
        name: "editor_pack_palette_inspect", pack: "editor", category: "editor",
        mutating: false, journaled: false, capability: READ,
        approval: ApprovalClass::None, confirm_arg: None, journal_exclusion: RO,
        description: "Rank session commands for the editor command palette by fuzzy subsequence match over name/category/description, with classification echo",
        cli: &["editor-pack-palette", "inspect"],
        args: &[
            arg("query", ArgKind::Str, true, "Palette query text"),
            arg("limit", ArgKind::UInt, false, "Max results (default 20, max 100)"),
            arg("mutating_only", ArgKind::Bool, false, "Only mutating commands"),
        ],
    },
    PackSpec {
        name: "editor_pack_layout_apply", pack: "editor", category: "editor",
        mutating: true, journaled: true, capability: CapabilityClass::Write,
        approval: ApprovalClass::None, confirm_arg: None, journal_exclusion: None,
        description: "Set workspace layout panel visibility (effect plan: set_editor_layout); unknown panels refused, viewport cannot be hidden",
        cli: &["editor-pack-layout", "apply"],
        args: &[
            arg("visible_panels", ArgKind::Arr, true, "Panels to show"),
            arg("layout_name", ArgKind::Str, false, "Named layout to save as"),
        ],
    },
    PackSpec {
        name: "editor_pack_a11y_inspect", pack: "editor", category: "editor",
        mutating: false, journaled: false, capability: READ,
        approval: ApprovalClass::None, confirm_arg: None, journal_exclusion: RO,
        description: "Accessibility contract check for an editor surface descriptor: aria label present, keyboard path declared, mutating affordances name their session command (RM-1600)",
        cli: &["editor-pack-a11y", "inspect"],
        args: &[
            arg("panel", ArgKind::Str, true, "Panel/surface id"),
            arg("aria_label", ArgKind::Str, false, "Accessible label"),
            arg("keyboard_path", ArgKind::Str, false, "Keyboard route to the affordance"),
            arg("dispatches", ArgKind::Str, false, "Session command a mutating affordance dispatches"),
            arg("mutating", ArgKind::Bool, false, "Affordance mutates state"),
        ],
    },
];

/// Fuzzy subsequence score mirroring `editor/src/packCommands.ts`
/// `fuzzyScore`: consecutive runs, word starts, prefix/exact
/// bonuses. `None` when the query is not a subsequence.
pub fn fuzzy_score(query: &str, text: &str) -> Option<f64> {
    let q: Vec<char> = query.trim().to_ascii_lowercase().chars().collect();
    if q.is_empty() {
        return Some(0.0);
    }
    let t: Vec<char> = text.to_ascii_lowercase().chars().collect();
    let mut score = 0.0f64;
    let mut ti = 0usize;
    let mut prev_matched = false;
    for ch in &q {
        if *ch == ' ' {
            prev_matched = false;
            continue;
        }
        let mut found = None;
        for (i, tc) in t.iter().enumerate().skip(ti) {
            if tc == ch {
                found = Some(i);
                break;
            }
        }
        let i = found?;
        score += 1.0;
        if prev_matched && i == ti {
            score += 4.0;
        }
        if i == 0 || matches!(t[i - 1], ' ' | '-' | '_') {
            score += 3.0;
        }
        score -= ((i - ti) as f64 * 0.1).min(3.0);
        ti = i + 1;
        prev_matched = true;
    }
    let qtext: String = q.iter().collect();
    let ttext: String = t.iter().collect();
    if ttext.starts_with(&qtext) {
        score += 10.0;
    }
    if ttext == qtext {
        score += 20.0;
    }
    Some(score)
}

pub fn handle(name: &str, args: &Value) -> SessionResult<Value> {
    let spec = spec_for(SPECS, name).ok_or_else(|| unknown_command("editor", SPECS, name))?;
    match name {
        "editor_pack_palette_inspect" => {
            spec.check_args(args)?;
            let query = req_str(args, "query")?;
            let limit = opt_u64(args, "limit").unwrap_or(20).clamp(1, 100) as usize;
            let mutating_only = crate::cmdpack_common::opt_bool(args, "mutating_only", false);
            let mut ranked: Vec<(f64, &str, Value)> = COMMAND_REGISTRY
                .iter()
                .filter(|c| !mutating_only || c.mutating)
                .filter_map(|c| {
                    let haystack = format!("{} {} {}", c.name, c.category, c.description);
                    fuzzy_score(query, &haystack).map(|score| {
                        (
                            score,
                            c.name,
                            json!({
                                "command": c.name,
                                "category": c.category,
                                "mutating": c.mutating,
                                "capability": c.capability.as_str(),
                                "approval": c.approval.as_str(),
                                "score": score,
                            }),
                        )
                    })
                })
                .collect();
            ranked.sort_by(|a, b| {
                b.0.partial_cmp(&a.0)
                    .unwrap_or(std::cmp::Ordering::Equal)
                    .then_with(|| a.1.cmp(b.1))
            });
            ranked.truncate(limit);
            Ok(inspect_envelope(
                spec,
                json!({
                    "query": query,
                    "results": ranked.into_iter().map(|(_, _, v)| v).collect::<Vec<_>>(),
                }),
            ))
        }
        "editor_pack_layout_apply" => {
            let dry_run = spec.check_apply(args)?;
            let visible = str_array(args, "visible_panels")?;
            if visible.is_empty() {
                return Err(invalid("visible_panels must not be empty"));
            }
            for panel in &visible {
                if !PANELS.contains(&panel.as_str()) {
                    return Err(invalid(format!("unknown panel '{panel}'"))
                        .hint(format!("known panels: {}", PANELS.join(", "))));
                }
            }
            if !visible.iter().any(|p| p == "viewport") {
                return Err(invalid("viewport panel cannot be hidden"));
            }
            let hidden: Vec<&str> = PANELS
                .iter()
                .filter(|p| !visible.iter().any(|v| v == *p))
                .copied()
                .collect();
            Ok(apply_envelope(
                spec,
                dry_run,
                vec![json!({
                    "op": "set_editor_layout",
                    "layout_name": args.get("layout_name").and_then(Value::as_str),
                    "visible_panels": visible,
                    "hidden_panels": hidden,
                })],
                json!({}),
            ))
        }
        "editor_pack_a11y_inspect" => {
            spec.check_args(args)?;
            let panel = req_str(args, "panel")?;
            let mut problems: Vec<String> = Vec::new();
            if !PANELS.contains(&panel) {
                problems.push(format!("unknown panel '{panel}'"));
            }
            let aria = args.get("aria_label").and_then(Value::as_str).unwrap_or("");
            if aria.trim().is_empty() {
                problems.push("aria_label is required".into());
            }
            let keyboard = args
                .get("keyboard_path")
                .and_then(Value::as_str)
                .unwrap_or("");
            if keyboard.trim().is_empty() {
                problems.push("keyboard_path is required (no pointer-only affordance)".into());
            }
            let mutating = crate::cmdpack_common::opt_bool(args, "mutating", false);
            if mutating {
                match args.get("dispatches").and_then(Value::as_str) {
                    None => problems
                        .push("mutating affordance must name its session command (RM-1600)".into()),
                    Some(cmd) if !COMMAND_REGISTRY.iter().any(|c| c.name == cmd) => {
                        problems.push(format!(
                            "dispatches '{cmd}' is not a registered session command"
                        ));
                    }
                    _ => {}
                }
            }
            Ok(inspect_envelope(
                spec,
                json!({"panel": panel, "ok": problems.is_empty(), "problems": problems}),
            ))
        }
        _ => Err(unknown_command("editor", SPECS, name)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn specs_are_wireable() {
        for spec in SPECS {
            assert!(
                spec.validate().is_empty(),
                "{}: {:?}",
                spec.name,
                spec.validate()
            );
        }
    }

    #[test]
    fn palette_ranks_registry_commands() {
        let out = handle(
            "editor_pack_palette_inspect",
            &json!({"query": "project_open", "limit": 5}),
        )
        .unwrap();
        let results = out["report"]["results"].as_array().unwrap();
        assert!(!results.is_empty());
        assert_eq!(results[0]["command"], "project_open");
        assert!(fuzzy_score("xyzqq", "project_open").is_none());
    }

    #[test]
    fn layout_and_a11y_rules() {
        assert!(handle(
            "editor_pack_layout_apply",
            &json!({"visible_panels": ["timeline"]})
        )
        .is_err());
        let out = handle(
            "editor_pack_layout_apply",
            &json!({"visible_panels": ["viewport", "timeline"], "dry_run": true}),
        )
        .unwrap();
        assert_eq!(out["effects"][0]["op"], "set_editor_layout");
        let a11y = handle(
            "editor_pack_a11y_inspect",
            &json!({"panel": "timeline", "mutating": true}),
        )
        .unwrap();
        assert_eq!(a11y["report"]["ok"], false);
        let ok = handle(
            "editor_pack_a11y_inspect",
            &json!({"panel": "timeline", "aria_label": "Timeline",
                    "keyboard_path": "Tab to timeline, arrows move playhead",
                    "mutating": true, "dispatches": "playhead_set"}),
        )
        .unwrap();
        assert_eq!(ok["report"]["ok"], true);
    }
}
