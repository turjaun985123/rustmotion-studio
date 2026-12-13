//! Phase C: session/MCP/CLI surface for the rig pack
//! (`rm-character::pack_*`, `rm-animation::pack_*`, domain D).
//! Existing `rig_*`/`character_*`/`animation_*` commands are
//! not re-claimed; these surface pack models: facial channels
//! and expression presets, bone-name retarget roles, control
//! rig templates, and a facial-pose apply plan (values clamped
//! per channel before planning, unknown channels refused).

use serde_json::{json, Value};

use crate::cmdpack_common::{
    apply_envelope, arg, finite, inspect_envelope, invalid, opt_f64, opt_str, spec_for, str_array,
    unknown_command, ArgKind, PackSpec,
};
use crate::registry::{ApprovalClass, CapabilityClass, JournalExclusion};
use crate::SessionResult;
use rm_character::pack_control_rig::{biped_control_rig, chain_control_rig, quadruped_control_rig};
use rm_character::pack_facial::{blink_weight, expression_preset, standard_channels};
use rm_character::pack_retarget::{detect_role, normalize_bone_name};

const READ: CapabilityClass = CapabilityClass::Read;
const RO: Option<JournalExclusion> = Some(JournalExclusion::ReadOnly);

pub const SPECS: &[PackSpec] = &[
    PackSpec {
        name: "rig_pack_facial_inspect", pack: "rig", category: "rig",
        mutating: false, journaled: false, capability: READ,
        approval: ApprovalClass::None, confirm_arg: None, journal_exclusion: RO,
        description: "Standard facial channels (bipolar/default) and, when named, an expression preset's channel values plus seeded blink weight",
        cli: &["rig-pack-facial", "inspect"],
        args: &[
            arg("preset", ArgKind::Str, false, "Expression preset name"),
            arg("seed", ArgKind::UInt, false, "Blink seed"),
            arg("time_s", ArgKind::Num, false, "Blink time in seconds"),
        ],
    },
    PackSpec {
        name: "rig_pack_retarget_inspect", pack: "rig", category: "rig",
        mutating: false, journaled: false, capability: READ,
        approval: ApprovalClass::None, confirm_arg: None, journal_exclusion: RO,
        description: "Normalize bone names and detect retarget roles with confidence for a source skeleton's bone list",
        cli: &["rig-pack-retarget", "inspect"],
        args: &[arg("bones", ArgKind::Arr, true, "Bone names")],
    },
    PackSpec {
        name: "rig_pack_control_inspect", pack: "rig", category: "rig",
        mutating: false, journaled: false, capability: READ,
        approval: ApprovalClass::None, confirm_arg: None, journal_exclusion: RO,
        description: "Control-rig template summary (biped|quadruped|chain): control count, IK chains, attribute defaults",
        cli: &["rig-pack-control", "inspect"],
        args: &[
            arg("template", ArgKind::Str, true, "biped|quadruped|chain"),
            arg("segments", ArgKind::UInt, false, "Chain segments (chain template)"),
        ],
    },
    PackSpec {
        name: "rig_pack_facial_apply", pack: "rig", category: "rig",
        mutating: true, journaled: true, capability: CapabilityClass::Write,
        approval: ApprovalClass::None, confirm_arg: None, journal_exclusion: None,
        description: "Set facial channel values on a character (effect plan: set_facial_pose with per-channel clamped values); unknown channels refused",
        cli: &["rig-pack-facial", "apply"],
        args: &[
            arg("character", ArgKind::Str, true, "Character id/name"),
            arg("values", ArgKind::Obj, true, "Channel id -> value"),
        ],
    },
];

pub fn handle(name: &str, args: &Value) -> SessionResult<Value> {
    let spec = spec_for(SPECS, name).ok_or_else(|| unknown_command("rig", SPECS, name))?;
    match name {
        "rig_pack_facial_inspect" => {
            spec.check_args(args)?;
            let channels = standard_channels();
            let preset = match opt_str(args, "preset") {
                Some(name) => {
                    let pose = expression_preset(name)
                        .ok_or_else(|| invalid(format!("unknown expression preset '{name}'")))?;
                    Some(json!({
                        "name": name,
                        "values": pose.values,
                    }))
                }
                None => None,
            };
            let blink = match (
                crate::cmdpack_common::opt_u64(args, "seed"),
                opt_f64(args, "time_s"),
            ) {
                (Some(seed), Some(t)) => Some(blink_weight(seed, finite(t, "time_s")?)),
                _ => None,
            };
            Ok(inspect_envelope(
                spec,
                json!({
                    "channels": channels.iter().map(|c| json!({
                        "id": c.id, "bipolar": c.bipolar, "default": c.default,
                    })).collect::<Vec<_>>(),
                    "preset": preset,
                    "blink_weight": blink,
                }),
            ))
        }
        "rig_pack_retarget_inspect" => {
            spec.check_args(args)?;
            let bones = str_array(args, "bones")?;
            if bones.is_empty() {
                return Err(invalid("bones must not be empty"));
            }
            Ok(inspect_envelope(
                spec,
                json!({"bones": bones.iter().map(|b| {
                    let role = detect_role(b);
                    json!({
                        "bone": b,
                        "normalized": normalize_bone_name(b),
                        "role": role.as_ref().map(|(r, _)| r.clone()),
                        "confidence": role.as_ref().map(|(_, c)| *c),
                    })
                }).collect::<Vec<_>>()}),
            ))
        }
        "rig_pack_control_inspect" => {
            spec.check_args(args)?;
            let template = crate::cmdpack_common::req_str(args, "template")?;
            let rig = match template {
                "biped" => biped_control_rig(),
                "quadruped" => quadruped_control_rig(),
                "chain" => {
                    let segments = crate::cmdpack_common::opt_u64(args, "segments").unwrap_or(4);
                    if segments == 0 || segments > 64 {
                        return Err(invalid("segments must be in 1..=64"));
                    }
                    chain_control_rig("chain", segments as usize)
                }
                other => {
                    return Err(invalid(format!("unknown control template '{other}'"))
                        .hint("biped|quadruped|chain"));
                }
            };
            Ok(inspect_envelope(
                spec,
                json!({
                    "name": rig.name,
                    "control_count": rig.controls.len(),
                    "ik_chain_count": rig.ik_chains.len(),
                    "attributes": rig.attributes,
                }),
            ))
        }
        "rig_pack_facial_apply" => {
            let dry_run = spec.check_apply(args)?;
            let character = crate::cmdpack_common::req_str(args, "character")?;
            let values = args
                .get("values")
                .and_then(Value::as_object)
                .ok_or_else(|| invalid("values must be an object"))?;
            if values.is_empty() {
                return Err(invalid("values must not be empty"));
            }
            let channels = standard_channels();
            let mut clamped = serde_json::Map::new();
            for (id, value) in values {
                let channel = channels.iter().find(|c| &c.id == id).ok_or_else(|| {
                    invalid(format!("unknown facial channel '{id}'"))
                        .hint("see rig_pack_facial_inspect")
                })?;
                let v = value
                    .as_f64()
                    .ok_or_else(|| invalid(format!("channel '{id}' value must be a number")))?;
                clamped.insert(
                    id.clone(),
                    json!(channel.clamp_value(finite(v, id)? as f32)),
                );
            }
            Ok(apply_envelope(
                spec,
                dry_run,
                vec![json!({
                    "op": "set_facial_pose",
                    "character": character,
                    "values": Value::Object(clamped),
                })],
                json!({}),
            ))
        }
        _ => Err(unknown_command("rig", SPECS, name)),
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
    fn facial_retarget_control_inspect() {
        let facial = handle("rig_pack_facial_inspect", &json!({})).unwrap();
        assert!(!facial["report"]["channels"].as_array().unwrap().is_empty());
        let retarget = handle(
            "rig_pack_retarget_inspect",
            &json!({"bones": ["mixamorig:Hips", "LeftArm"]}),
        )
        .unwrap();
        assert_eq!(retarget["report"]["bones"].as_array().unwrap().len(), 2);
        let control = handle("rig_pack_control_inspect", &json!({"template": "biped"})).unwrap();
        assert!(control["report"]["control_count"].as_u64().unwrap() > 0);
    }

    #[test]
    fn facial_apply_clamps_and_refuses_unknown() {
        let facial = handle("rig_pack_facial_inspect", &json!({})).unwrap();
        let channel = facial["report"]["channels"][0]["id"]
            .as_str()
            .unwrap()
            .to_string();
        let mut values = serde_json::Map::new();
        values.insert(channel.clone(), json!(99.0));
        let out = handle(
            "rig_pack_facial_apply",
            &json!({"character": "hero", "values": Value::Object(values), "dry_run": true}),
        )
        .unwrap();
        let clamped = out["effects"][0]["values"][&channel].as_f64().unwrap();
        assert!(clamped <= 1.0);
        assert!(handle(
            "rig_pack_facial_apply",
            &json!({"character": "hero", "values": {"nope_channel": 0.5}})
        )
        .is_err());
    }
}
