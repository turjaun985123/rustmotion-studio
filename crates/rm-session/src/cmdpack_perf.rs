//! Phase C: session/MCP/CLI surface for the perf pack
//! (`rm-core::perf_*`, `rm-render::perf_*`). RM-1850 law kept:
//! these handlers report budgets/profiles/model math only — no
//! measured performance number is claimed anywhere here;
//! measured baselines remain execution wiring + user hardware.

use serde_json::{json, Value};

use crate::cmdpack_common::{
    apply_envelope, arg, finite, inspect_envelope, invalid, opt_f64, req_str, spec_for,
    unknown_command, ArgKind, PackSpec,
};
use crate::registry::{ApprovalClass, CapabilityClass, JournalExclusion};
use crate::SessionResult;
use rm_core::perf_budgets::{editor_frame_budget_ms, named_profiles, EditorMode};
use rm_core::perf_kernels::{pack_bone_palette, prune_influences};

const READ: CapabilityClass = CapabilityClass::Read;
const RO: Option<JournalExclusion> = Some(JournalExclusion::ReadOnly);

pub const SPECS: &[PackSpec] = &[
    PackSpec {
        name: "perf_profiles_inspect", pack: "perf", category: "perf",
        mutating: false, journaled: false, capability: READ,
        approval: ApprovalClass::None, confirm_arg: None, journal_exclusion: RO,
        description: "List named device performance profiles with tier and thermal note (budget data, not measured performance)",
        cli: &["perf-profiles", "inspect"], args: &[],
    },
    PackSpec {
        name: "perf_frame_budget_inspect", pack: "perf", category: "perf",
        mutating: false, journaled: false, capability: READ,
        approval: ApprovalClass::None, confirm_arg: None, journal_exclusion: RO,
        description: "Editor frame budget in ms for a mode (playback|scrubbing|selection|idle) and whether a supplied frame time fits it",
        cli: &["perf-frame-budget", "inspect"],
        args: &[
            arg("mode", ArgKind::Str, true, "playback|scrubbing|selection|idle"),
            arg("frame_ms", ArgKind::Num, false, "Frame time to check against the budget"),
        ],
    },
    PackSpec {
        name: "perf_skinning_inspect", pack: "perf", category: "perf",
        mutating: false, journaled: false, capability: READ,
        approval: ApprovalClass::None, confirm_arg: None, journal_exclusion: RO,
        description: "Prune skinning influences below an epsilon and pack the used-bone palette (kernel model math on supplied influences)",
        cli: &["perf-skinning", "inspect"],
        args: &[
            arg("influences", ArgKind::Arr, true, "[[bone_index, weight], ...]"),
            arg("epsilon", ArgKind::Num, false, "Prune threshold (default 0.001)"),
        ],
    },
    PackSpec {
        name: "perf_profile_apply", pack: "perf", category: "perf",
        mutating: true, journaled: true, capability: CapabilityClass::Write,
        approval: ApprovalClass::None, confirm_arg: None, journal_exclusion: None,
        description: "Select a named device performance profile for the session (effect plan: set_perf_profile); unknown profiles refused",
        cli: &["perf-profile", "apply"],
        args: &[arg("profile", ArgKind::Str, true, "Named profile from perf_profiles_inspect")],
    },
];

fn parse_mode(text: &str) -> SessionResult<EditorMode> {
    match text {
        "playback" => Ok(EditorMode::Playback),
        "scrubbing" => Ok(EditorMode::Scrubbing),
        "selection" => Ok(EditorMode::Selection),
        "idle" => Ok(EditorMode::Idle),
        other => Err(invalid(format!("unknown editor mode '{other}'"))
            .hint("playback|scrubbing|selection|idle")),
    }
}

pub fn handle(name: &str, args: &Value) -> SessionResult<Value> {
    let spec = spec_for(SPECS, name).ok_or_else(|| unknown_command("perf", SPECS, name))?;
    match name {
        "perf_profiles_inspect" => {
            spec.check_args(args)?;
            let profiles = named_profiles();
            Ok(inspect_envelope(
                spec,
                json!({
                    "measured": false,
                    "profiles": profiles.iter().map(|(name, p)| json!({
                        "name": name,
                        "class": format!("{:?}", p.class),
                        "tier": format!("{:?}", p.tier),
                        "thermal_note": p.thermal_note,
                    })).collect::<Vec<_>>(),
                }),
            ))
        }
        "perf_frame_budget_inspect" => {
            spec.check_args(args)?;
            let mode = parse_mode(req_str(args, "mode")?)?;
            let budget = editor_frame_budget_ms(mode);
            let frame = opt_f64(args, "frame_ms")
                .map(|v| finite(v, "frame_ms"))
                .transpose()?;
            Ok(inspect_envelope(
                spec,
                json!({
                    "mode": format!("{mode:?}").to_ascii_lowercase(),
                    "budget_ms": budget,
                    "frame_ms": frame,
                    "within_budget": frame.map(|f| f <= budget),
                    "measured": false,
                }),
            ))
        }
        "perf_skinning_inspect" => {
            spec.check_args(args)?;
            let raw = args
                .get("influences")
                .and_then(Value::as_array)
                .ok_or_else(|| invalid("influences must be [[bone, weight], ...]"))?;
            let mut influences: Vec<(u32, f32)> = Vec::new();
            for item in raw {
                let pair = item
                    .as_array()
                    .filter(|p| p.len() == 2)
                    .ok_or_else(|| invalid("each influence is [bone_index, weight]"))?;
                let bone = pair[0]
                    .as_u64()
                    .and_then(|b| u32::try_from(b).ok())
                    .ok_or_else(|| invalid("bone_index must be a u32"))?;
                let weight = pair[1]
                    .as_f64()
                    .ok_or_else(|| invalid("weight must be a number"))?;
                influences.push((bone, finite(weight, "weight")? as f32));
            }
            let epsilon = finite(opt_f64(args, "epsilon").unwrap_or(0.001), "epsilon")? as f32;
            if epsilon < 0.0 {
                return Err(invalid("epsilon must be >= 0"));
            }
            let pruned = prune_influences(&influences, epsilon);
            let used: Vec<u32> = pruned.iter().map(|(b, _)| *b).collect();
            let (palette, remap) = pack_bone_palette(&used);
            Ok(inspect_envelope(
                spec,
                json!({
                    "input_count": influences.len(),
                    "pruned": pruned.iter().map(|(b, w)| json!([b, w])).collect::<Vec<_>>(),
                    "palette": palette,
                    "remap": remap.iter().map(|(from, to)| json!({"from": from, "to": to}))
                        .collect::<Vec<_>>(),
                }),
            ))
        }
        "perf_profile_apply" => {
            let dry_run = spec.check_apply(args)?;
            let profile = req_str(args, "profile")?;
            let profiles = named_profiles();
            let found = profiles
                .iter()
                .find(|(n, _)| *n == profile)
                .ok_or_else(|| {
                    invalid(format!("unknown perf profile '{profile}'"))
                        .hint("see perf_profiles_inspect")
                })?;
            Ok(apply_envelope(
                spec,
                dry_run,
                vec![json!({
                    "op": "set_perf_profile",
                    "profile": found.0,
                    "tier": format!("{:?}", found.1.tier),
                })],
                json!({"measured": false}),
            ))
        }
        _ => Err(unknown_command("perf", SPECS, name)),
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
    fn profiles_budget_and_skinning() {
        let out = handle("perf_profiles_inspect", &json!({})).unwrap();
        assert_eq!(out["report"]["measured"], false);
        assert!(!out["report"]["profiles"].as_array().unwrap().is_empty());
        let budget = handle(
            "perf_frame_budget_inspect",
            &json!({"mode": "playback", "frame_ms": 1.0}),
        )
        .unwrap();
        assert_eq!(budget["report"]["within_budget"], true);
        let skin = handle(
            "perf_skinning_inspect",
            &json!({"influences": [[0, 0.9], [1, 0.0001]], "epsilon": 0.01}),
        )
        .unwrap();
        assert_eq!(skin["report"]["input_count"], 2);
    }

    #[test]
    fn profile_apply_refuses_unknown() {
        assert!(handle("perf_profile_apply", &json!({"profile": "nope-xyz"})).is_err());
        let profiles = handle("perf_profiles_inspect", &json!({})).unwrap();
        let first = profiles["report"]["profiles"][0]["name"].as_str().unwrap();
        let out = handle(
            "perf_profile_apply",
            &json!({"profile": first, "dry_run": true}),
        )
        .unwrap();
        assert_eq!(out["effects"][0]["op"], "set_perf_profile");
    }
}
