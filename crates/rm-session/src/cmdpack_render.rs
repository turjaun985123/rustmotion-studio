//! Phase C: session/MCP/CLI surface for the render pack
//! (`rm-core::render_pack_*`, `rm-render::pack_*`, domain C).
//! Existing renderer/material/light/post commands are not
//! re-claimed; these surface the pack math (color, camera,
//! shadow planning) and a render-settings apply plan. No GPU
//! work happens here and no visual-quality claim is made.

use serde_json::{json, Value};

use crate::cmdpack_common::{
    apply_envelope, arg, finite, inspect_envelope, invalid, opt_f64, opt_str, spec_for,
    unknown_command, ArgKind, PackSpec,
};
use crate::registry::{ApprovalClass, CapabilityClass, JournalExclusion};
use crate::SessionResult;
use rm_core::render_pack_camera::{
    classify_shot, exposure_multiplier, exposure_value, fit_distance, focal_mm_to_fov_y_deg,
    fov_x_deg,
};
use rm_core::render_pack_color::{
    gamut_clamp_soft, in_srgb_gamut, luminance, rgb_linear_to_srgb, rgb_srgb_to_linear, tone_map,
    ToneMapperPlan,
};
use rm_core::render_pack_lighting::{cascade_splits, shadow_map_bytes};

const READ: CapabilityClass = CapabilityClass::Read;
const RO: Option<JournalExclusion> = Some(JournalExclusion::ReadOnly);

pub const SPECS: &[PackSpec] = &[
    PackSpec {
        name: "render_pack_color_inspect", pack: "render", category: "render",
        mutating: false, journaled: false, capability: READ,
        approval: ApprovalClass::None, confirm_arg: None, journal_exclusion: RO,
        description: "Color pipeline math for an sRGB triple: linear conversion, luminance, gamut check, soft clamp, tone mapping at an exposure",
        cli: &["render-pack-color", "inspect"],
        args: &[
            arg("rgb", ArgKind::Arr, true, "[r, g, b] sRGB components"),
            arg("tone_mapper", ArgKind::Str, false, "none|reinhard|aces|agx|neutral (default aces)"),
            arg("exposure", ArgKind::Num, false, "Exposure multiplier (default 1)"),
        ],
    },
    PackSpec {
        name: "render_pack_camera_inspect", pack: "render", category: "render",
        mutating: false, journaled: false, capability: READ,
        approval: ApprovalClass::None, confirm_arg: None, journal_exclusion: RO,
        description: "Camera math: focal length to vertical/horizontal FOV, fit distance for a subject radius, exposure value/multiplier, shot scale",
        cli: &["render-pack-camera", "inspect"],
        args: &[
            arg("focal_mm", ArgKind::Num, true, "Focal length in mm"),
            arg("sensor_height_mm", ArgKind::Num, false, "Sensor height mm (default 24)"),
            arg("aspect", ArgKind::Num, false, "Aspect ratio w/h (default 16/9)"),
            arg("subject_radius", ArgKind::Num, false, "Subject radius for fit distance"),
            arg("subject_height_fraction", ArgKind::Num, false, "Subject height / frame height"),
        ],
    },
    PackSpec {
        name: "render_pack_shadow_inspect", pack: "render", category: "render",
        mutating: false, journaled: false, capability: READ,
        approval: ApprovalClass::None, confirm_arg: None, journal_exclusion: RO,
        description: "Shadow cascade splits and shadow-map memory for near/far, cascade count, map size",
        cli: &["render-pack-shadow", "inspect"],
        args: &[
            arg("near", ArgKind::Num, true, "Near distance"),
            arg("far", ArgKind::Num, true, "Far distance"),
            arg("cascades", ArgKind::UInt, false, "Cascade count (default 4)"),
            arg("map_size", ArgKind::UInt, false, "Shadow map size px (default 2048)"),
        ],
    },
    PackSpec {
        name: "render_pack_settings_apply", pack: "render", category: "render",
        mutating: true, journaled: true, capability: CapabilityClass::Write,
        approval: ApprovalClass::None, confirm_arg: None, journal_exclusion: None,
        description: "Set pack render settings on the session (effect plan: set_render_pack_settings: tone mapper + exposure), validated before planning",
        cli: &["render-pack-settings", "apply"],
        args: &[
            arg("tone_mapper", ArgKind::Str, true, "none|reinhard|aces|agx|neutral"),
            arg("exposure", ArgKind::Num, false, "Exposure multiplier (default 1)"),
        ],
    },
];

fn parse_tone_mapper(text: &str) -> SessionResult<(ToneMapperPlan, &'static str)> {
    match text {
        "none" => Ok((ToneMapperPlan::None, "none")),
        "reinhard" => Ok((ToneMapperPlan::Reinhard, "reinhard")),
        "aces" => Ok((ToneMapperPlan::AcesFilmic, "aces")),
        "agx" => Ok((ToneMapperPlan::AgxApprox, "agx")),
        "neutral" => Ok((ToneMapperPlan::NeutralKhronos, "neutral")),
        other => Err(invalid(format!("unknown tone_mapper '{other}'"))
            .hint("none|reinhard|aces|agx|neutral")),
    }
}

fn rgb_arg(args: &Value) -> SessionResult<[f32; 3]> {
    let items = args
        .get("rgb")
        .and_then(Value::as_array)
        .filter(|a| a.len() == 3)
        .ok_or_else(|| invalid("rgb must be [r, g, b]"))?;
    let mut rgb = [0f32; 3];
    for (i, item) in items.iter().enumerate() {
        let v = item
            .as_f64()
            .ok_or_else(|| invalid("rgb components must be numbers"))?;
        rgb[i] = finite(v, "rgb")? as f32;
    }
    Ok(rgb)
}

fn positive(args: &Value, key: &str, default: f64) -> SessionResult<f32> {
    let v = finite(opt_f64(args, key).unwrap_or(default), key)?;
    if v <= 0.0 {
        return Err(invalid(format!("{key} must be > 0")));
    }
    Ok(v as f32)
}

pub fn handle(name: &str, args: &Value) -> SessionResult<Value> {
    let spec = spec_for(SPECS, name).ok_or_else(|| unknown_command("render", SPECS, name))?;
    match name {
        "render_pack_color_inspect" => {
            spec.check_args(args)?;
            let rgb = rgb_arg(args)?;
            let (mapper, mapper_name) =
                parse_tone_mapper(opt_str(args, "tone_mapper").unwrap_or("aces"))?;
            let exposure = positive(args, "exposure", 1.0)?;
            let linear = rgb_srgb_to_linear(rgb);
            Ok(inspect_envelope(
                spec,
                json!({
                    "srgb": rgb,
                    "linear": linear,
                    "round_trip_srgb": rgb_linear_to_srgb(linear),
                    "luminance": luminance(linear),
                    "in_srgb_gamut": in_srgb_gamut(linear),
                    "gamut_clamped_linear": gamut_clamp_soft(linear),
                    "tone_mapped": tone_map(mapper, linear, exposure),
                    "tone_mapper": mapper_name,
                    "exposure": exposure,
                }),
            ))
        }
        "render_pack_camera_inspect" => {
            spec.check_args(args)?;
            let focal = positive(args, "focal_mm", 0.0).and_then(|v| {
                if args.get("focal_mm").is_none() {
                    Err(invalid("missing argument 'focal_mm'"))
                } else {
                    Ok(v)
                }
            })?;
            let sensor = positive(args, "sensor_height_mm", 24.0)?;
            let aspect = positive(args, "aspect", 16.0 / 9.0)?;
            let fov_y = focal_mm_to_fov_y_deg(focal, sensor);
            let ev = exposure_value(2.8, 1.0 / 50.0, 100.0);
            Ok(inspect_envelope(
                spec,
                json!({
                    "fov_y_deg": fov_y,
                    "fov_x_deg": fov_x_deg(fov_y, aspect),
                    "fit_distance": opt_f64(args, "subject_radius")
                        .map(|r| finite(r, "subject_radius"))
                        .transpose()?
                        .map(|r| fit_distance(r as f32, fov_y, aspect, 1.1)),
                    "reference_ev100": ev,
                    "reference_exposure_multiplier": exposure_multiplier(ev),
                    "shot_scale": opt_f64(args, "subject_height_fraction")
                        .map(|f| finite(f, "subject_height_fraction"))
                        .transpose()?
                        .map(|f| format!("{:?}", classify_shot(f as f32))),
                }),
            ))
        }
        "render_pack_shadow_inspect" => {
            spec.check_args(args)?;
            let near = positive(args, "near", 0.0)?;
            let far = positive(args, "far", 0.0)?;
            if far <= near {
                return Err(invalid("far must be greater than near"));
            }
            let cascades = crate::cmdpack_common::opt_u64(args, "cascades").unwrap_or(4);
            if cascades == 0 || cascades > 8 {
                return Err(invalid("cascades must be in 1..=8"));
            }
            let map_size = crate::cmdpack_common::opt_u64(args, "map_size").unwrap_or(2048);
            if map_size == 0 || map_size > 16384 {
                return Err(invalid("map_size must be in 1..=16384"));
            }
            Ok(inspect_envelope(
                spec,
                json!({
                    "cascade_splits": cascade_splits(near, far, cascades as usize, 0.5),
                    "shadow_map_bytes": shadow_map_bytes(
                        map_size as u32, cascades as usize, 4),
                }),
            ))
        }
        "render_pack_settings_apply" => {
            let dry_run = spec.check_apply(args)?;
            let (_, mapper_name) =
                parse_tone_mapper(crate::cmdpack_common::req_str(args, "tone_mapper")?)?;
            let exposure = positive(args, "exposure", 1.0)?;
            if exposure > 64.0 {
                return Err(invalid("exposure must be <= 64"));
            }
            Ok(apply_envelope(
                spec,
                dry_run,
                vec![json!({
                    "op": "set_render_pack_settings",
                    "tone_mapper": mapper_name,
                    "exposure": exposure,
                })],
                json!({}),
            ))
        }
        _ => Err(unknown_command("render", SPECS, name)),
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
    fn color_camera_shadow_inspect() {
        let color = handle(
            "render_pack_color_inspect",
            &json!({"rgb": [1.0, 0.5, 0.0]}),
        )
        .unwrap();
        assert_eq!(color["report"]["in_srgb_gamut"], true);
        let camera = handle(
            "render_pack_camera_inspect",
            &json!({"focal_mm": 35.0, "subject_radius": 1.0}),
        )
        .unwrap();
        assert!(camera["report"]["fov_y_deg"].as_f64().unwrap() > 0.0);
        assert!(camera["report"]["fit_distance"].as_f64().unwrap() > 0.0);
        let shadow = handle(
            "render_pack_shadow_inspect",
            &json!({"near": 0.1, "far": 100.0}),
        )
        .unwrap();
        assert_eq!(
            shadow["report"]["cascade_splits"].as_array().unwrap().len(),
            5 // near + 3 interior + far for 4 cascades
        );
    }

    #[test]
    fn settings_apply_validates() {
        assert!(handle(
            "render_pack_settings_apply",
            &json!({"tone_mapper": "bogus"})
        )
        .is_err());
        let out = handle(
            "render_pack_settings_apply",
            &json!({"tone_mapper": "agx", "exposure": 1.2, "dry_run": true}),
        )
        .unwrap();
        assert_eq!(out["effects"][0]["tone_mapper"], "agx");
    }
}
