//! Builtin functions: pure math/string/collection helpers
//! (RM-1085, RM-1086, RM-1087, RM-1088), value constructors
//! (RM-1061..RM-1063), host queries, and scene-construction
//! builtins that collect typed Edit JSON for the host to apply
//! through the validated session path (RM-1092, RM-1093,
//! RM-1095). Scripts never touch the filesystem directly.

use crate::{CallContext, Capabilities};
use crate::{ErrorKind, ScriptError, ScriptResult, Span, Value};
use serde_json::{json, Value as Json};
use std::collections::BTreeMap;

pub fn builtin_names() -> &'static [&'static str] {
    &[
        // Values / constructors
        "vec3",
        "quat",
        "color",
        "duration",
        "angle",
        // Math
        "abs",
        "floor",
        "ceil",
        "round",
        "sqrt",
        "pow",
        "min",
        "max",
        "clamp",
        "lerp",
        "smoothstep",
        "ease",
        "sin",
        "cos",
        "tan",
        "atan2",
        "exp",
        "pi",
        "tau",
        "radians",
        "degrees",
        "frames",
        "seconds_of",
        "dot",
        "cross",
        "normalize",
        "length",
        "distance",
        "slerp",
        "mix_color",
        "random",
        "noise1",
        // Strings / conversion
        "str",
        "num",
        "len",
        "upper",
        "lower",
        "trim",
        "split",
        "join",
        "contains",
        "replace",
        "starts_with",
        "ends_with",
        "format_number",
        "to_json",
        "parse_json",
        // Collections
        "range",
        "push",
        "map",
        "filter",
        "fold",
        "sort",
        "keys",
        "values",
        "has",
        "get",
        "reverse",
        // Control / diagnostics
        "log",
        "import",
        "assert",
        "type_of",
        // Host queries
        "state",
        "scene_summary",
        "timeline_summary",
        "validate",
        "scene_nodes",
        "node_query",
        "scene_stats",
        "visual_validate",
        // Adoption Wave 8: project_state replaces the
        // deprecated state() alias; one workstream
        // subject-summary host query per counted cell.
        "project_state",
        "b15_summary",
        "b17_summary",
        "c11_summary",
        "c12_summary",
        "c13_summary",
        "d19_summary",
        "e11_summary",
        "e12_summary",
        "e13_summary",
        "f02_summary",
        "f03_summary",
        "f09_summary",
        "f10_summary",
        "f13_summary",
        "f14_summary",
        "g05_summary",
        "g06_summary",
        "g07_summary",
        "g08_summary",
        "g10_summary",
        "g11_summary",
        "g14_summary",
        "h07_summary",
        "h09_summary",
        "h17_summary",
        "h18_summary",
        "h20_summary",
        // Wave 12 animation queries + pure helpers
        "animation_state",
        "animation_evaluate",
        "easing_presets",
        // Wave 13 rigging queries + pure helpers
        "rig_state",
        "rig_health",
        "rig_template",
        "detect_role",
        "weight_color",
        // Wave 14 character acting queries + pure helpers
        "character_state",
        "character_inspect",
        "character_health",
        "character_lipsync",
        // Wave 18 asset queries
        "asset_matrix",
        "asset_report",
        // Wave 20 finishing (pure helpers)
        "delivery_presets",
        "loudness_targets",
        "caption_cps",
        // Wave 15 simulation queries
        "sim_state",
        "sim_evaluate",
        "sim_metrics",
        "viseme_for",
        "blink_at",
        // Wave 11 materials/lighting/post (pure helpers)
        "material_presets",
        "kelvin_rgb",
        // Scene construction (collect typed edits)
        "set_project",
        "add_scene",
        "remove_scene",
        "rename_scene",
        "set_scene_duration",
        "set_transition",
        "add_object",
        "set_object_transform",
        "set_object_color",
        "set_material",
        "add_character",
        "set_character_transform",
        "add_action",
        "add_dialogue",
        "edit_dialogue",
        "move_dialogue",
        "add_subtitle_cue",
        "set_subtitle_style",
        "add_text_layer",
        "add_rect_layer",
        "add_image_layer",
        "add_audio",
        "set_camera",
        "set_lights",
        "set_look",
        "keyframes",
        "add_marker",
        "add_region",
        "apply_edit",
        // Scene graph (Wave 9)
        "add_node",
        "move_node",
        "tag_node",
        "set_node_flags",
        "reparent_node",
        "delete_node",
        "group_nodes",
        "instantiate_prefab",
        "add_scene_ref",
        "add_prefab",
        // Wave 11 materials/lighting/post (collect edits)
        "set_material_preset",
        "set_material_instance",
        "set_material_library",
        "apply_lighting_preset",
        "set_environment",
        "set_post",
        // Wave 12 animation construction (collect edits)
        "anim_track",
        "anim_clip",
        "anim_strip",
        "state_machine",
        "set_anim_parameter",
        "anim_event",
        "set_animation",
        "timeline_op",
        // Wave 13 rigging construction (collect edits)
        "set_rig",
        "add_rig_template",
        "delete_rig",
        // Wave 14 character acting construction
        "set_acting",
        "add_character_profile",
        "delete_character_profile",
        "set_crowd",
        "add_acting_beat",
        // Wave 15 simulation construction
        "set_simulation",
        "add_sim_body",
        "delete_sim_body",
        "add_sim_joint",
        "add_sim_emitter",
        // Timeline helpers
        "at",
        "over",
    ]
}

/// Closest candidate by edit distance, for "did you mean".
/// Every callable builtin name: core table plus the Phase C
/// pack catalog (69 pure functions, `builtin_pack_registry`).
/// `builtin_names()` stays the core table so pack collision
/// checks keep their meaning; environments, analysis and lint
/// bind/recognize this full set.
pub fn all_builtin_names() -> Vec<&'static str> {
    let mut names: Vec<&'static str> = builtin_names().to_vec();
    names.extend(crate::builtin_pack_registry::pack_builtin_names());
    names
}

pub fn suggest(name: &str, candidates: &[String]) -> Option<String> {
    let mut best: Option<(usize, &String)> = None;
    for candidate in candidates {
        let distance = edit_distance(name, candidate);
        let threshold = (name.chars().count() / 3).max(2);
        if distance <= threshold && best.map(|(d, _)| distance < d).unwrap_or(true) {
            best = Some((distance, candidate));
        }
    }
    best.map(|(_, c)| c.clone())
}

fn edit_distance(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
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

// ---- argument helpers -------------------------------------------------

fn arity(name: &str, args: &[Value], expected: &str, ok: bool, span: Span) -> ScriptResult<()> {
    if ok {
        Ok(())
    } else {
        Err(ScriptError::new(
            ErrorKind::Arity,
            format!("{name}() takes {expected} argument(s), got {}", args.len()),
            Some(span),
        ))
    }
}

fn num(value: &Value, what: &str, span: Span) -> ScriptResult<f64> {
    match value {
        Value::Number(n) => Ok(*n),
        other => Err(ScriptError::new(
            ErrorKind::Type,
            format!("{what} must be a number, got {}", other.type_name()),
            Some(span),
        )),
    }
}

fn string(value: &Value, what: &str, span: Span) -> ScriptResult<String> {
    match value {
        Value::String(s) => Ok(s.clone()),
        other => Err(ScriptError::new(
            ErrorKind::Type,
            format!("{what} must be a string, got {}", other.type_name()),
            Some(span),
        )),
    }
}

fn record<'a>(
    value: &'a Value,
    what: &str,
    span: Span,
) -> ScriptResult<&'a BTreeMap<String, Value>> {
    match value {
        Value::Record(map) => Ok(map),
        other => Err(ScriptError::new(
            ErrorKind::Type,
            format!("{what} must be a record, got {}", other.type_name()),
            Some(span),
        )),
    }
}

fn field<'a>(map: &'a BTreeMap<String, Value>, key: &str) -> Option<&'a Value> {
    map.get(key).filter(|v| !matches!(v, Value::Null))
}

fn req_str(
    map: &BTreeMap<String, Value>,
    key: &str,
    builtin: &str,
    span: Span,
) -> ScriptResult<String> {
    match field(map, key) {
        Some(v) => string(v, &format!("{builtin} field '{key}'"), span),
        None => Err(ScriptError::new(
            ErrorKind::Type,
            format!("{builtin}() record needs a '{key}' string field"),
            Some(span),
        )),
    }
}

fn opt_str(
    map: &BTreeMap<String, Value>,
    key: &str,
    default: &str,
    span: Span,
) -> ScriptResult<String> {
    match field(map, key) {
        Some(v) => string(v, &format!("field '{key}'"), span),
        None => Ok(default.to_string()),
    }
}

fn opt_num(
    map: &BTreeMap<String, Value>,
    key: &str,
    default: f64,
    span: Span,
) -> ScriptResult<f64> {
    match field(map, key) {
        Some(v) => num(v, &format!("field '{key}'"), span),
        None => Ok(default),
    }
}

fn opt_bool(
    map: &BTreeMap<String, Value>,
    key: &str,
    default: bool,
    span: Span,
) -> ScriptResult<bool> {
    match field(map, key) {
        Some(Value::Bool(b)) => Ok(*b),
        Some(other) => Err(ScriptError::new(
            ErrorKind::Type,
            format!("field '{key}' must be a bool, got {}", other.type_name()),
            Some(span),
        )),
        None => Ok(default),
    }
}

fn frame_num(value: f64, what: &str, span: Span) -> ScriptResult<u64> {
    if value < 0.0 || value.fract() != 0.0 || value > 1e12 {
        return Err(ScriptError::new(
            ErrorKind::Type,
            format!("{what} must be a non-negative whole frame number, got {value}"),
            Some(span),
        ));
    }
    Ok(value as u64)
}

fn opt_frame(
    map: &BTreeMap<String, Value>,
    key: &str,
    default: u64,
    span: Span,
) -> ScriptResult<u64> {
    match field(map, key) {
        Some(v) => frame_num(num(v, &format!("field '{key}'"), span)?, key, span),
        None => Ok(default),
    }
}

fn vec3_json(value: &Value, what: &str, span: Span) -> ScriptResult<Json> {
    match value {
        Value::Vec3(v) => Ok(json!({"x": v[0], "y": v[1], "z": v[2]})),
        Value::List(items) if items.len() == 3 => Ok(json!({
            "x": num(&items[0], what, span)?,
            "y": num(&items[1], what, span)?,
            "z": num(&items[2], what, span)?,
        })),
        Value::Record(map) => Ok(json!({
            "x": opt_num(map, "x", 0.0, span)?,
            "y": opt_num(map, "y", 0.0, span)?,
            "z": opt_num(map, "z", 0.0, span)?,
        })),
        other => Err(ScriptError::new(
            ErrorKind::Type,
            format!("{what} must be a vec3, got {}", other.type_name()),
            Some(span),
        )),
    }
}

fn opt_vec3(
    map: &BTreeMap<String, Value>,
    key: &str,
    default: [f64; 3],
    span: Span,
) -> ScriptResult<Json> {
    match field(map, key) {
        Some(v) => vec3_json(v, &format!("field '{key}'"), span),
        None => Ok(json!({"x": default[0], "y": default[1], "z": default[2]})),
    }
}

fn color_json(value: &Value, what: &str, span: Span) -> ScriptResult<Json> {
    match value {
        Value::Color(c) => Ok(json!({"r": c[0], "g": c[1], "b": c[2], "a": c[3]})),
        Value::String(s) => {
            let c = parse_hex_color(s).ok_or_else(|| {
                ScriptError::new(
                    ErrorKind::Type,
                    format!("{what}: '{s}' is not a #rrggbb color"),
                    Some(span),
                )
            })?;
            Ok(json!({"r": c[0], "g": c[1], "b": c[2], "a": c[3]}))
        }
        Value::List(items) if items.len() == 3 || items.len() == 4 => {
            let mut c = [0.0f64; 4];
            c[3] = 1.0;
            for (i, item) in items.iter().enumerate() {
                c[i] = num(item, what, span)?;
            }
            Ok(json!({"r": c[0], "g": c[1], "b": c[2], "a": c[3]}))
        }
        Value::Record(map) => Ok(json!({
            "r": opt_num(map, "r", 0.0, span)?,
            "g": opt_num(map, "g", 0.0, span)?,
            "b": opt_num(map, "b", 0.0, span)?,
            "a": opt_num(map, "a", 1.0, span)?,
        })),
        other => Err(ScriptError::new(
            ErrorKind::Type,
            format!("{what} must be a color, got {}", other.type_name()),
            Some(span),
        )),
    }
}

fn opt_color(
    map: &BTreeMap<String, Value>,
    key: &str,
    default: [f64; 4],
    span: Span,
) -> ScriptResult<Json> {
    match field(map, key) {
        Some(v) => color_json(v, &format!("field '{key}'"), span),
        None => Ok(json!({"r": default[0], "g": default[1], "b": default[2], "a": default[3]})),
    }
}

fn parse_hex_color(s: &str) -> Option<[f64; 4]> {
    let hex = s.strip_prefix('#')?;
    if hex.len() != 6 && hex.len() != 8 {
        return None;
    }
    let byte = |i: usize| {
        u8::from_str_radix(&hex[i..i + 2], 16)
            .ok()
            .map(|v| v as f64 / 255.0)
    };
    Some([
        byte(0)?,
        byte(2)?,
        byte(4)?,
        if hex.len() == 8 { byte(6)? } else { 1.0 },
    ])
}

fn transform_json(map: &BTreeMap<String, Value>, span: Span) -> ScriptResult<Json> {
    Ok(json!({
        "position": opt_vec3(map, "position", [0.0, 0.0, 0.0], span)?,
        "rotation_euler_deg": opt_vec3(map, "rotation", [0.0, 0.0, 0.0], span)?,
        "scale": opt_vec3(map, "scale", [1.0, 1.0, 1.0], span)?,
    }))
}

/// Wrap an edit in `inScene` when the record carries `scene`.
fn maybe_scene(map: &BTreeMap<String, Value>, edit: Json, span: Span) -> ScriptResult<Json> {
    match field(map, "scene") {
        Some(v) => {
            let scene = frame_num(num(v, "field 'scene'", span)?, "scene", span)?;
            Ok(json!({"type": "inScene", "scene": scene, "edit": edit}))
        }
        None => Ok(edit),
    }
}

fn push_edit(ctx: &mut dyn CallContext, edit: Json, span: Span) -> ScriptResult<Value> {
    ctx.push_edit(edit, span)
}

/// Capability a builtin requires, if any (RM-1107). Pure
/// computation needs no grant; host queries need `query`,
/// scene construction needs `write`, module import needs
/// `read`. No builtin requires `export` yet.
pub fn builtin_capability(name: &str) -> Option<&'static str> {
    if let Some(capability) = crate::builtin_pack_registry::pack_builtin_capability(name) {
        return Some(capability);
    }
    match name {
        "state" | "scene_summary" | "timeline_summary" | "validate" | "scene_nodes"
        | "node_query" | "scene_stats" | "visual_validate" | "project_state" | "b15_summary"
        | "b17_summary" | "c11_summary" | "c12_summary" | "c13_summary" | "d19_summary"
        | "e11_summary" | "e12_summary" | "e13_summary" | "f02_summary" | "f03_summary"
        | "f09_summary" | "f10_summary" | "f13_summary" | "f14_summary" | "g05_summary"
        | "g06_summary" | "g07_summary" | "g08_summary" | "g10_summary" | "g11_summary"
        | "g14_summary" | "h07_summary" | "h09_summary" | "h17_summary" | "h18_summary"
        | "h20_summary" | "animation_state" | "animation_evaluate" | "rig_state" | "rig_health"
        | "character_state" | "character_inspect" | "character_health" | "character_lipsync"
        | "sim_state" | "sim_evaluate" | "sim_metrics" | "asset_report" => Some("query"),
        "import" => Some("read"),
        "set_project"
        | "add_scene"
        | "remove_scene"
        | "rename_scene"
        | "set_scene_duration"
        | "set_transition"
        | "add_object"
        | "set_object_transform"
        | "set_object_color"
        | "set_material"
        | "add_character"
        | "set_character_transform"
        | "add_action"
        | "add_dialogue"
        | "edit_dialogue"
        | "move_dialogue"
        | "add_subtitle_cue"
        | "set_subtitle_style"
        | "add_text_layer"
        | "add_rect_layer"
        | "add_image_layer"
        | "add_audio"
        | "set_camera"
        | "set_lights"
        | "set_look"
        | "keyframes"
        | "add_marker"
        | "add_region"
        | "apply_edit"
        | "add_node"
        | "move_node"
        | "tag_node"
        | "set_node_flags"
        | "reparent_node"
        | "delete_node"
        | "group_nodes"
        | "instantiate_prefab"
        | "add_scene_ref"
        | "add_prefab"
        | "set_material_preset"
        | "set_material_instance"
        | "set_material_library"
        | "apply_lighting_preset"
        | "set_environment"
        | "set_post"
        | "anim_track"
        | "anim_clip"
        | "anim_strip"
        | "state_machine"
        | "set_anim_parameter"
        | "anim_event"
        | "set_animation"
        | "timeline_op"
        | "set_rig"
        | "add_rig_template"
        | "delete_rig"
        | "set_acting"
        | "add_character_profile"
        | "delete_character_profile"
        | "set_crowd"
        | "add_acting_beat"
        | "set_simulation"
        | "add_sim_body"
        | "delete_sim_body"
        | "add_sim_joint"
        | "add_sim_emitter" => Some("write"),
        _ => None,
    }
}

pub fn check_capability(capabilities: &Capabilities, name: &str, span: Span) -> ScriptResult<()> {
    if let Some(required) = builtin_capability(name) {
        if !capabilities.allows(required) {
            return Err(ScriptError::new(
                ErrorKind::Capability,
                format!("builtin '{name}' requires capability '{required}' which was not granted"),
                Some(span),
            ));
        }
    }
    Ok(())
}

fn capitalized(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}

// ---- dispatch ----------------------------------------------------------

pub fn call_builtin(
    ctx: &mut dyn CallContext,
    name: &'static str,
    args: Vec<Value>,
    span: Span,
) -> ScriptResult<Value> {
    check_capability(ctx.capabilities(), name, span)?;
    match name {
        // -- constructors --
        "vec3" => {
            arity(name, &args, "3", args.len() == 3, span)?;
            Ok(Value::Vec3([
                num(&args[0], "vec3 x", span)?,
                num(&args[1], "vec3 y", span)?,
                num(&args[2], "vec3 z", span)?,
            ]))
        }
        "quat" => {
            arity(name, &args, "4", args.len() == 4, span)?;
            let q = [
                num(&args[0], "quat x", span)?,
                num(&args[1], "quat y", span)?,
                num(&args[2], "quat z", span)?,
                num(&args[3], "quat w", span)?,
            ];
            let len = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3]).sqrt();
            if len == 0.0 {
                return Err(ScriptError::new(
                    ErrorKind::Runtime,
                    "quat() of a zero quaternion",
                    Some(span),
                ));
            }
            Ok(Value::Quat([
                q[0] / len,
                q[1] / len,
                q[2] / len,
                q[3] / len,
            ]))
        }
        "color" => match args.len() {
            1 => {
                let s = string(&args[0], "color", span)?;
                let c = parse_hex_color(&s).ok_or_else(|| {
                    ScriptError::new(
                        ErrorKind::Type,
                        format!("'{s}' is not a #rrggbb color"),
                        Some(span),
                    )
                })?;
                Ok(Value::Color(c))
            }
            3 | 4 => Ok(Value::Color([
                num(&args[0], "color r", span)?,
                num(&args[1], "color g", span)?,
                num(&args[2], "color b", span)?,
                if args.len() == 4 {
                    num(&args[3], "color a", span)?
                } else {
                    1.0
                },
            ])),
            _ => Err(ScriptError::new(
                ErrorKind::Arity,
                format!("color() takes 1, 3, or 4 argument(s), got {}", args.len()),
                Some(span),
            )),
        },
        "duration" => {
            arity(name, &args, "1", args.len() == 1, span)?;
            Ok(Value::Duration(num(&args[0], "duration seconds", span)?))
        }
        "angle" => {
            arity(name, &args, "1", args.len() == 1, span)?;
            Ok(Value::Angle(num(&args[0], "angle degrees", span)?))
        }
        // -- math --
        "abs" | "floor" | "ceil" | "round" | "sqrt" | "sin" | "cos" | "tan" | "ln" | "exp" => {
            arity(name, &args, "1", args.len() == 1, span)?;
            let x = num(&args[0], name, span)?;
            let result = match name {
                "abs" => x.abs(),
                "floor" => x.floor(),
                "ceil" => x.ceil(),
                "round" => x.round(),
                "sqrt" => {
                    if x < 0.0 {
                        return Err(ScriptError::new(
                            ErrorKind::Runtime,
                            "sqrt of a negative number",
                            Some(span),
                        ));
                    }
                    x.sqrt()
                }
                "sin" => x.sin(),
                "cos" => x.cos(),
                "tan" => x.tan(),
                "ln" => x.ln(),
                _ => x.exp(),
            };
            Ok(Value::Number(result))
        }
        "pow" | "atan2" | "min" | "max" => {
            arity(name, &args, "2", args.len() == 2, span)?;
            let a = num(&args[0], name, span)?;
            let b = num(&args[1], name, span)?;
            Ok(Value::Number(match name {
                "pow" => a.powf(b),
                "atan2" => a.atan2(b),
                "min" => a.min(b),
                _ => a.max(b),
            }))
        }
        "clamp" => {
            arity(name, &args, "3", args.len() == 3, span)?;
            let x = num(&args[0], "clamp value", span)?;
            let lo = num(&args[1], "clamp min", span)?;
            let hi = num(&args[2], "clamp max", span)?;
            Ok(Value::Number(x.clamp(lo.min(hi), lo.max(hi))))
        }
        "lerp" => {
            arity(name, &args, "3", args.len() == 3, span)?;
            let t = num(&args[2], "lerp t", span)?;
            match (&args[0], &args[1]) {
                (Value::Number(a), Value::Number(b)) => Ok(Value::Number(a + (b - a) * t)),
                (Value::Vec3(a), Value::Vec3(b)) => Ok(Value::Vec3([
                    a[0] + (b[0] - a[0]) * t,
                    a[1] + (b[1] - a[1]) * t,
                    a[2] + (b[2] - a[2]) * t,
                ])),
                (Value::Color(a), Value::Color(b)) => Ok(Value::Color([
                    a[0] + (b[0] - a[0]) * t,
                    a[1] + (b[1] - a[1]) * t,
                    a[2] + (b[2] - a[2]) * t,
                    a[3] + (b[3] - a[3]) * t,
                ])),
                (a, b) => Err(ScriptError::new(
                    ErrorKind::Type,
                    format!(
                        "lerp() needs two numbers, vec3s, or colors, got {} and {}",
                        a.type_name(),
                        b.type_name()
                    ),
                    Some(span),
                )),
            }
        }
        "smoothstep" => {
            arity(
                name,
                &args,
                "1 or 3",
                args.len() == 1 || args.len() == 3,
                span,
            )?;
            let t = if args.len() == 1 {
                num(&args[0], "smoothstep t", span)?
            } else {
                let edge0 = num(&args[0], "smoothstep edge0", span)?;
                let edge1 = num(&args[1], "smoothstep edge1", span)?;
                let x = num(&args[2], "smoothstep x", span)?;
                if edge1 == edge0 {
                    return Err(ScriptError::new(
                        ErrorKind::Runtime,
                        "smoothstep edges must differ",
                        Some(span),
                    ));
                }
                (x - edge0) / (edge1 - edge0)
            };
            let t = t.clamp(0.0, 1.0);
            Ok(Value::Number(t * t * (3.0 - 2.0 * t)))
        }
        "ease" => {
            arity(name, &args, "2", args.len() == 2, span)?;
            let kind = string(&args[0], "ease name", span)?;
            let t = num(&args[1], "ease t", span)?.clamp(0.0, 1.0);
            let result = match kind.as_str() {
                "linear" => t,
                "step" => {
                    if t >= 1.0 {
                        1.0
                    } else {
                        0.0
                    }
                }
                "smoothstep" => t * t * (3.0 - 2.0 * t),
                "cubic" => {
                    if t < 0.5 {
                        4.0 * t * t * t
                    } else {
                        1.0 - (-2.0 * t + 2.0).powi(3) / 2.0
                    }
                }
                "ease_in" => t * t,
                "ease_out" => 1.0 - (1.0 - t) * (1.0 - t),
                other => {
                    return Err(ScriptError::new(
                        ErrorKind::Type,
                        format!("unknown easing '{other}' (linear, step, smoothstep, cubic, ease_in, ease_out)"),
                        Some(span),
                    ))
                }
            };
            Ok(Value::Number(result))
        }
        "pi" => {
            arity(name, &args, "0", args.is_empty(), span)?;
            Ok(Value::Number(std::f64::consts::PI))
        }
        "tau" => {
            arity(name, &args, "0", args.is_empty(), span)?;
            Ok(Value::Number(std::f64::consts::TAU))
        }
        "radians" => {
            arity(name, &args, "1", args.len() == 1, span)?;
            let degrees = match &args[0] {
                Value::Angle(d) => *d,
                other => num(other, "radians", span)?,
            };
            Ok(Value::Number(degrees.to_radians()))
        }
        "degrees" => {
            arity(name, &args, "1", args.len() == 1, span)?;
            Ok(Value::Angle(
                num(&args[0], "degrees radians", span)?.to_degrees(),
            ))
        }
        "frames" => {
            arity(name, &args, "2", args.len() == 2, span)?;
            let seconds = match &args[0] {
                Value::Duration(s) => *s,
                other => num(other, "frames duration", span)?,
            };
            let fps = num(&args[1], "frames fps", span)?;
            Ok(Value::Number((seconds * fps).round()))
        }
        "seconds_of" => {
            arity(name, &args, "2", args.len() == 2, span)?;
            let frames = num(&args[0], "seconds_of frames", span)?;
            let fps = num(&args[1], "seconds_of fps", span)?;
            if fps == 0.0 {
                return Err(ScriptError::new(
                    ErrorKind::Runtime,
                    "seconds_of with fps 0",
                    Some(span),
                ));
            }
            Ok(Value::Duration(frames / fps))
        }
        "dot" | "cross" | "distance" => {
            arity(name, &args, "2", args.len() == 2, span)?;
            let (a, b) = match (&args[0], &args[1]) {
                (Value::Vec3(a), Value::Vec3(b)) => (*a, *b),
                (a, b) => {
                    return Err(ScriptError::new(
                        ErrorKind::Type,
                        format!(
                            "{name}() needs two vec3s, got {} and {}",
                            a.type_name(),
                            b.type_name()
                        ),
                        Some(span),
                    ))
                }
            };
            match name {
                "dot" => Ok(Value::Number(a[0] * b[0] + a[1] * b[1] + a[2] * b[2])),
                "cross" => Ok(Value::Vec3([
                    a[1] * b[2] - a[2] * b[1],
                    a[2] * b[0] - a[0] * b[2],
                    a[0] * b[1] - a[1] * b[0],
                ])),
                _ => {
                    let d = [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
                    Ok(Value::Number(
                        (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt(),
                    ))
                }
            }
        }
        "normalize" | "length" => {
            arity(name, &args, "1", args.len() == 1, span)?;
            match &args[0] {
                Value::Vec3(v) => {
                    let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
                    if name == "length" {
                        Ok(Value::Number(len))
                    } else if len == 0.0 {
                        Err(ScriptError::new(
                            ErrorKind::Runtime,
                            "normalize of a zero vec3",
                            Some(span),
                        ))
                    } else {
                        Ok(Value::Vec3([v[0] / len, v[1] / len, v[2] / len]))
                    }
                }
                Value::String(s) if name == "length" => Ok(Value::Number(s.chars().count() as f64)),
                Value::List(items) if name == "length" => Ok(Value::Number(items.len() as f64)),
                other => Err(ScriptError::new(
                    ErrorKind::Type,
                    format!("{name}() does not accept {}", other.type_name()),
                    Some(span),
                )),
            }
        }
        "slerp" => {
            arity(name, &args, "3", args.len() == 3, span)?;
            let (a, b) = match (&args[0], &args[1]) {
                (Value::Quat(a), Value::Quat(b)) => (*a, *b),
                (a, b) => {
                    return Err(ScriptError::new(
                        ErrorKind::Type,
                        format!(
                            "slerp() needs two quats, got {} and {}",
                            a.type_name(),
                            b.type_name()
                        ),
                        Some(span),
                    ))
                }
            };
            let t = num(&args[2], "slerp t", span)?.clamp(0.0, 1.0);
            // Shortest path: flip b when the dot product is negative.
            let mut dot = a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3];
            let mut b = b;
            if dot < 0.0 {
                dot = -dot;
                b = [-b[0], -b[1], -b[2], -b[3]];
            }
            let result = if dot > 0.9995 {
                let mut r = [
                    a[0] + (b[0] - a[0]) * t,
                    a[1] + (b[1] - a[1]) * t,
                    a[2] + (b[2] - a[2]) * t,
                    a[3] + (b[3] - a[3]) * t,
                ];
                let len = (r[0] * r[0] + r[1] * r[1] + r[2] * r[2] + r[3] * r[3]).sqrt();
                for component in &mut r {
                    *component /= len;
                }
                r
            } else {
                let theta = dot.clamp(-1.0, 1.0).acos();
                let sin_theta = theta.sin();
                let wa = ((1.0 - t) * theta).sin() / sin_theta;
                let wb = (t * theta).sin() / sin_theta;
                [
                    wa * a[0] + wb * b[0],
                    wa * a[1] + wb * b[1],
                    wa * a[2] + wb * b[2],
                    wa * a[3] + wb * b[3],
                ]
            };
            Ok(Value::Quat(result))
        }
        "mix_color" => {
            arity(name, &args, "3", args.len() == 3, span)?;
            let t = num(&args[2], "mix_color t", span)?;
            let a = color_components(&args[0], span)?;
            let b = color_components(&args[1], span)?;
            Ok(Value::Color([
                a[0] + (b[0] - a[0]) * t,
                a[1] + (b[1] - a[1]) * t,
                a[2] + (b[2] - a[2]) * t,
                a[3] + (b[3] - a[3]) * t,
            ]))
        }
        "random" => {
            // Seeded, stream-separated by (seed, index): the same
            // pair always yields the same value in [0, 1).
            arity(name, &args, "2", args.len() == 2, span)?;
            let seed = num(&args[0], "random seed", span)? as i64 as u64;
            let index = num(&args[1], "random index", span)? as i64 as u64;
            Ok(Value::Number(seeded_unit(seed, index)))
        }
        "noise1" => {
            // Deterministic value noise over one dimension.
            arity(name, &args, "2", args.len() == 2, span)?;
            let seed = num(&args[0], "noise1 seed", span)? as i64 as u64;
            let x = num(&args[1], "noise1 x", span)?;
            let base = x.floor();
            let frac = x - base;
            let a = seeded_unit(seed, base as i64 as u64);
            let b = seeded_unit(seed, (base + 1.0) as i64 as u64);
            let t = frac * frac * (3.0 - 2.0 * frac);
            Ok(Value::Number(a + (b - a) * t))
        }
        // -- strings / conversion --
        "str" => {
            arity(name, &args, "1", args.len() == 1, span)?;
            Ok(Value::String(args[0].display()))
        }
        "num" => {
            arity(name, &args, "1", args.len() == 1, span)?;
            match &args[0] {
                Value::Number(n) => Ok(Value::Number(*n)),
                Value::String(s) => s.trim().parse::<f64>().map(Value::Number).map_err(|_| {
                    ScriptError::new(
                        ErrorKind::Runtime,
                        format!("cannot parse '{s}' as a number"),
                        Some(span),
                    )
                }),
                Value::Bool(b) => Ok(Value::Number(if *b { 1.0 } else { 0.0 })),
                Value::Duration(s) => Ok(Value::Number(*s)),
                Value::Angle(d) => Ok(Value::Number(*d)),
                other => Err(ScriptError::new(
                    ErrorKind::Type,
                    format!("num() does not accept {}", other.type_name()),
                    Some(span),
                )),
            }
        }
        "len" => {
            arity(name, &args, "1", args.len() == 1, span)?;
            match &args[0] {
                Value::String(s) => Ok(Value::Number(s.chars().count() as f64)),
                Value::List(items) => Ok(Value::Number(items.len() as f64)),
                Value::Record(map) => Ok(Value::Number(map.len() as f64)),
                other => Err(ScriptError::new(
                    ErrorKind::Type,
                    format!("len() does not accept {}", other.type_name()),
                    Some(span),
                )),
            }
        }
        "upper" | "lower" | "trim" => {
            arity(name, &args, "1", args.len() == 1, span)?;
            let s = string(&args[0], name, span)?;
            Ok(Value::String(match name {
                "upper" => s.to_uppercase(),
                "lower" => s.to_lowercase(),
                _ => s.trim().to_string(),
            }))
        }
        "split" => {
            arity(name, &args, "2", args.len() == 2, span)?;
            let s = string(&args[0], "split string", span)?;
            let sep = string(&args[1], "split separator", span)?;
            if sep.is_empty() {
                return Err(ScriptError::new(
                    ErrorKind::Runtime,
                    "split separator must not be empty",
                    Some(span),
                ));
            }
            Ok(Value::List(
                s.split(&sep)
                    .map(|part| Value::String(part.to_string()))
                    .collect(),
            ))
        }
        "join" => {
            arity(name, &args, "2", args.len() == 2, span)?;
            let sep = string(&args[1], "join separator", span)?;
            match &args[0] {
                Value::List(items) => Ok(Value::String(
                    items
                        .iter()
                        .map(|v| v.display())
                        .collect::<Vec<_>>()
                        .join(&sep),
                )),
                other => Err(ScriptError::new(
                    ErrorKind::Type,
                    format!("join() needs a list, got {}", other.type_name()),
                    Some(span),
                )),
            }
        }
        "contains" | "starts_with" | "ends_with" => {
            arity(name, &args, "2", args.len() == 2, span)?;
            match (&args[0], &args[1]) {
                (Value::String(s), Value::String(needle)) => Ok(Value::Bool(match name {
                    "contains" => s.contains(needle.as_str()),
                    "starts_with" => s.starts_with(needle.as_str()),
                    _ => s.ends_with(needle.as_str()),
                })),
                (Value::List(items), needle) => Ok(Value::Bool(items.iter().any(|item| {
                    item.display() == needle.display() && item.type_name() == needle.type_name()
                }))),
                (a, b) => Err(ScriptError::new(
                    ErrorKind::Type,
                    format!(
                        "{name}() needs strings or a list, got {} and {}",
                        a.type_name(),
                        b.type_name()
                    ),
                    Some(span),
                )),
            }
        }
        "replace" => {
            arity(name, &args, "3", args.len() == 3, span)?;
            let s = string(&args[0], "replace string", span)?;
            let from = string(&args[1], "replace from", span)?;
            let to = string(&args[2], "replace to", span)?;
            Ok(Value::String(s.replace(&from, &to)))
        }
        "format_number" => {
            arity(name, &args, "2", args.len() == 2, span)?;
            let x = num(&args[0], "format_number value", span)?;
            let decimals = num(&args[1], "format_number decimals", span)?;
            if !(0.0..=15.0).contains(&decimals) || decimals.fract() != 0.0 {
                return Err(ScriptError::new(
                    ErrorKind::Type,
                    "format_number decimals must be a whole number in 0..=15",
                    Some(span),
                ));
            }
            Ok(Value::String(format!("{:.*}", decimals as usize, x)))
        }
        "to_json" => {
            arity(name, &args, "1", args.len() == 1, span)?;
            Ok(Value::String(args[0].to_json().to_string()))
        }
        "parse_json" => {
            arity(name, &args, "1", args.len() == 1, span)?;
            let s = string(&args[0], "parse_json", span)?;
            let parsed: Json = serde_json::from_str(&s).map_err(|e| {
                ScriptError::new(ErrorKind::Runtime, format!("invalid JSON: {e}"), Some(span))
            })?;
            Ok(Value::from_json(&parsed))
        }
        // -- collections --
        "range" => {
            arity(
                name,
                &args,
                "1 or 2",
                args.len() == 1 || args.len() == 2,
                span,
            )?;
            let (start, end) = if args.len() == 1 {
                (0.0, num(&args[0], "range end", span)?)
            } else {
                (
                    num(&args[0], "range start", span)?,
                    num(&args[1], "range end", span)?,
                )
            };
            if (end - start).abs() > 1_000_000.0 {
                return Err(ScriptError::new(
                    ErrorKind::Budget,
                    "range() is capped at 1,000,000 entries",
                    Some(span),
                ));
            }
            let mut out = Vec::new();
            let mut current = start;
            if start <= end {
                while current < end {
                    out.push(Value::Number(current));
                    current += 1.0;
                }
            } else {
                while current > end {
                    out.push(Value::Number(current));
                    current -= 1.0;
                }
            }
            Ok(Value::List(out))
        }
        "push" => {
            arity(name, &args, "2", args.len() == 2, span)?;
            match &args[0] {
                Value::List(items) => {
                    let mut out = items.clone();
                    out.push(args[1].clone());
                    Ok(Value::List(out))
                }
                other => Err(ScriptError::new(
                    ErrorKind::Type,
                    format!("push() needs a list, got {}", other.type_name()),
                    Some(span),
                )),
            }
        }
        "map" | "filter" => {
            arity(name, &args, "2", args.len() == 2, span)?;
            let items = match &args[0] {
                Value::List(items) => items.clone(),
                other => {
                    return Err(ScriptError::new(
                        ErrorKind::Type,
                        format!("{name}() needs a list, got {}", other.type_name()),
                        Some(span),
                    ))
                }
            };
            let function = args[1].clone();
            let mut out = Vec::new();
            for item in items {
                let result = ctx.call(function.clone(), vec![item.clone()], span)?;
                if name == "map" {
                    out.push(result);
                } else if result.truthy() {
                    out.push(item);
                }
            }
            Ok(Value::List(out))
        }
        "fold" => {
            arity(name, &args, "3", args.len() == 3, span)?;
            let items = match &args[0] {
                Value::List(items) => items.clone(),
                other => {
                    return Err(ScriptError::new(
                        ErrorKind::Type,
                        format!("fold() needs a list, got {}", other.type_name()),
                        Some(span),
                    ))
                }
            };
            let mut acc = args[1].clone();
            let function = args[2].clone();
            for item in items {
                acc = ctx.call(function.clone(), vec![acc, item], span)?;
            }
            Ok(acc)
        }
        "sort" => {
            arity(name, &args, "1", args.len() == 1, span)?;
            match &args[0] {
                Value::List(items) => {
                    let mut out = items.clone();
                    // Deterministic total order by (type, display).
                    out.sort_by(|a, b| {
                        a.type_name().cmp(b.type_name()).then_with(|| match (a, b) {
                            (Value::Number(x), Value::Number(y)) => {
                                x.partial_cmp(y).unwrap_or(std::cmp::Ordering::Equal)
                            }
                            _ => a.display().cmp(&b.display()),
                        })
                    });
                    Ok(Value::List(out))
                }
                other => Err(ScriptError::new(
                    ErrorKind::Type,
                    format!("sort() needs a list, got {}", other.type_name()),
                    Some(span),
                )),
            }
        }
        "keys" | "values" => {
            arity(name, &args, "1", args.len() == 1, span)?;
            let map = record(&args[0], name, span)?;
            if name == "keys" {
                Ok(Value::List(
                    map.keys().cloned().map(Value::String).collect(),
                ))
            } else {
                Ok(Value::List(map.values().cloned().collect()))
            }
        }
        "has" => {
            arity(name, &args, "2", args.len() == 2, span)?;
            let map = record(&args[0], "has record", span)?;
            let key = string(&args[1], "has key", span)?;
            Ok(Value::Bool(map.contains_key(&key)))
        }
        "get" => {
            arity(
                name,
                &args,
                "2 or 3",
                args.len() == 2 || args.len() == 3,
                span,
            )?;
            let map = record(&args[0], "get record", span)?;
            let key = string(&args[1], "get key", span)?;
            Ok(map
                .get(&key)
                .cloned()
                .unwrap_or_else(|| args.get(2).cloned().unwrap_or(Value::Null)))
        }
        "reverse" => {
            arity(name, &args, "1", args.len() == 1, span)?;
            match &args[0] {
                Value::List(items) => Ok(Value::List(items.iter().rev().cloned().collect())),
                Value::String(s) => Ok(Value::String(s.chars().rev().collect())),
                other => Err(ScriptError::new(
                    ErrorKind::Type,
                    format!("reverse() does not accept {}", other.type_name()),
                    Some(span),
                )),
            }
        }
        "import" => {
            arity(name, &args, "1", args.len() == 1, span)?;
            let module = string(&args[0], "import module name", span)?;
            ctx.import_module(&module, span)
        }
        // -- diagnostics --
        "log" => {
            arity(name, &args, "1", args.len() == 1, span)?;
            ctx.push_log(args[0].display());
            Ok(Value::Null)
        }
        "assert" => {
            arity(
                name,
                &args,
                "1 or 2",
                args.len() == 1 || args.len() == 2,
                span,
            )?;
            if args[0].truthy() {
                Ok(Value::Bool(true))
            } else {
                let message = if args.len() == 2 {
                    args[1].display()
                } else {
                    "assertion failed".to_string()
                };
                Err(ScriptError::new(ErrorKind::Runtime, message, Some(span)))
            }
        }
        "type_of" => {
            arity(name, &args, "1", args.len() == 1, span)?;
            Ok(Value::String(args[0].type_name().to_string()))
        }
        // -- Wave 11 pure helpers --
        "material_presets" => {
            arity(name, &args, "0", args.is_empty(), span)?;
            let presets: Vec<Json> = rm_core::materials::MaterialPreset::all()
                .iter()
                .map(|preset| {
                    json!({
                        "name": preset.as_str(),
                        "material": serde_json::to_value(preset.material())
                            .unwrap_or(Json::Null),
                    })
                })
                .collect();
            Ok(Value::from_json(&json!(presets)))
        }
        "kelvin_rgb" => {
            arity(name, &args, "1", args.len() == 1, span)?;
            let kelvin = num(&args[0], "kelvin", span)? as f32;
            match rm_core::materials::kelvin_to_rgb(kelvin) {
                Ok(rgb) => Ok(Value::List(vec![
                    Value::Number(rgb[0] as f64),
                    Value::Number(rgb[1] as f64),
                    Value::Number(rgb[2] as f64),
                ])),
                Err(e) => Err(ScriptError::new(
                    ErrorKind::Type,
                    format!("[{}] {}", e.code, e.message),
                    Some(span),
                )),
            }
        }
        "visual_validate" => {
            arity(name, &args, "0", args.is_empty(), span)?;
            match ctx.host_query("visual_validate") {
                Ok(value) => Ok(Value::from_json(&value)),
                Err(message) => Err(ScriptError::new(ErrorKind::Host, message, Some(span))),
            }
        }
        // -- Wave 12 animation --
        "easing_presets" => {
            arity(name, &args, "0", args.is_empty(), span)?;
            let presets: Vec<Json> = rm_animation::easing_presets()
                .iter()
                .map(|(name, curve)| json!({"name": name, "bezier": curve}))
                .collect();
            Ok(Value::from_json(&json!(presets)))
        }
        "rig_template" => {
            arity(name, &args, "1 or 2", (1..=2).contains(&args.len()), span)?;
            let template = string(&args[0], "template", span)?;
            let size = match args.get(1) {
                Some(value) => num(value, "size", span)? as f32,
                None => 1.7,
            };
            let rig = match template.as_str() {
                "humanoid" | "biped" => rm_core::rig::humanoid_template(size),
                "quadruped" => rm_core::rig::quadruped_template(size),
                "prop" => rm_core::rig::prop_template(),
                other => {
                    return Err(ScriptError::new(
                        ErrorKind::Type,
                        format!("unknown rig template '{other}'"),
                        Some(span),
                    ))
                }
            };
            Ok(Value::from_json(&rm_core::rig::export_rig_json(&rig)))
        }
        "detect_role" => {
            arity(name, &args, "1", args.len() == 1, span)?;
            let bone = string(&args[0], "bone name", span)?;
            match rm_core::rig::detect_role(&bone) {
                Some((role, confidence)) => Ok(Value::from_json(
                    &json!({"role": role, "confidence": confidence}),
                )),
                None => Ok(Value::Null),
            }
        }
        "weight_color" => {
            arity(name, &args, "1", args.len() == 1, span)?;
            let weight = num(&args[0], "weight", span)? as f32;
            Ok(Value::from_json(&json!(rm_core::rig::weight_color(weight))))
        }
        "animation_state" | "animation_evaluate" | "rig_state" | "rig_health"
        | "character_state" | "character_inspect" | "character_health" | "character_lipsync"
        | "sim_state" | "sim_evaluate" | "sim_metrics" => {
            arity(name, &args, "0 or 1", args.len() <= 1, span)?;
            let query_args = match args.first() {
                Some(Value::Number(frame)) => json!({"frame": *frame as u64}),
                Some(value) => value.to_json(),
                None => json!({}),
            };
            match ctx.host_query_with_args(name, &query_args) {
                Ok(value) => Ok(Value::from_json(&value)),
                Err(message) => Err(ScriptError::new(ErrorKind::Host, message, Some(span))),
            }
        }
        "viseme_for" => {
            arity(name, &args, "1", args.len() == 1, span)?;
            let text = string(&args[0], "text", span)?;
            let units = rm_core::acting::speakable_units(&text);
            Ok(Value::from_json(&json!({
                "units": units,
                "visemes": units.iter().map(|u| rm_core::acting::viseme_for_unit(u)).collect::<Vec<_>>(),
            })))
        }
        "blink_at" => {
            arity(name, &args, "1", args.len() == 1, span)?;
            let frame = num(&args[0], "frame", span)? as u64;
            Ok(Value::Number(
                rm_core::acting::blink_at(frame, 96, 7, 14) as f64
            ))
        }
        // -- host queries --
        "asset_matrix" => {
            arity(name, &args, "0", args.is_empty(), span)?;
            Ok(Value::from_json(&rm_core::assets::interchange_matrix()))
        }
        "delivery_presets" => {
            arity(name, &args, "0", args.is_empty(), span)?;
            Ok(Value::from_json(&json!([
                {"name": "preview", "kind": "preview", "width": 640, "height": 360, "codec": "h264", "container": "mp4"},
                {"name": "draft", "kind": "draft", "width": 960, "height": 540, "codec": "h264", "container": "mp4"},
                {"name": "review", "kind": "review", "width": 1280, "height": 720, "codec": "h264", "container": "mp4"},
                {"name": "final", "kind": "final", "codec": "h264", "container": "mp4", "loudness": "youtube"},
                {"name": "archival", "kind": "archival", "codec": "prores", "container": "mov"},
                {"name": "alpha-overlay", "kind": "archival", "codec": "prores", "container": "mov", "alpha": true},
                {"name": "youtube-1080p", "kind": "social", "width": 1920, "height": 1080, "codec": "h264", "container": "mp4", "loudness": "youtube"},
                {"name": "youtube-4k", "kind": "social", "width": 3840, "height": 2160, "codec": "hevc", "container": "mp4", "loudness": "youtube"},
                {"name": "reels-9x16", "kind": "social", "width": 1080, "height": 1920, "codec": "h264", "container": "mp4", "loudness": "youtube"},
                {"name": "tiktok-9x16", "kind": "social", "width": 1080, "height": 1920, "codec": "h264", "container": "mp4", "loudness": "youtube"},
                {"name": "shorts-9x16", "kind": "social", "width": 1080, "height": 1920, "codec": "h264", "container": "mp4", "loudness": "youtube"},
                {"name": "square-1x1", "kind": "social", "width": 1080, "height": 1080, "codec": "h264", "container": "mp4", "loudness": "youtube"},
                {"name": "podcast-video", "kind": "social", "width": 1920, "height": 1080, "codec": "h264", "container": "mp4", "loudness": "podcast"},
                {"name": "broadcast", "kind": "broadcast", "width": 1920, "height": 1080, "codec": "hevc", "container": "mp4", "loudness": "broadcast-ebu"},
                {"name": "web", "kind": "web", "width": 1280, "height": 720, "codec": "vp9", "container": "webm", "loudness": "youtube"},
                {"name": "mobile", "kind": "mobile", "width": 1280, "height": 720, "codec": "h264", "container": "mp4", "loudness": "youtube"},
                {"name": "low-resource", "kind": "draft", "width": 640, "height": 360, "codec": "h264", "container": "mp4"}
            ])))
        }
        "loudness_targets" => {
            arity(name, &args, "0", args.is_empty(), span)?;
            Ok(Value::from_json(&json!([
                {"name": "youtube", "integrated_lufs": -14.0, "true_peak_dbtp": -1.5},
                {"name": "podcast", "integrated_lufs": -16.0, "true_peak_dbtp": -1.0},
                {"name": "broadcast-ebu", "integrated_lufs": -23.0, "true_peak_dbtp": -1.0},
                {"name": "broadcast-atsc", "integrated_lufs": -24.0, "true_peak_dbtp": -2.0}
            ])))
        }
        "caption_cps" => {
            arity(name, &args, "2", args.len() == 2, span)?;
            let text = string(&args[0], "text", span)?;
            let seconds = num(&args[1], "seconds", span)?;
            if seconds <= 0.0 {
                return Err(ScriptError::new(
                    ErrorKind::Type,
                    "caption_cps seconds must be positive",
                    Some(span),
                ));
            }
            // Visible clusters: combining marks (incl. Bengali
            // vowel signs/virama) do not count separately.
            let chars = text
                .chars()
                .filter(|c| {
                    !matches!(
                        *c,
                        '\u{0300}'..='\u{036F}'
                            | '\u{0981}'..='\u{0983}'
                            | '\u{09BC}'
                            | '\u{09BE}'..='\u{09C4}'
                            | '\u{09C7}'..='\u{09C8}'
                            | '\u{09CB}'..='\u{09CD}'
                            | '\u{09D7}'
                            | '\u{200C}'..='\u{200D}'
                    )
                })
                .count();
            Ok(Value::Number(chars as f64 / seconds))
        }
        "asset_report" => {
            arity(name, &args, "0", args.is_empty(), span)?;
            match ctx.host_query("asset_report") {
                Ok(value) => Ok(Value::from_json(&value)),
                Err(message) => Err(ScriptError::new(ErrorKind::Host, message, Some(span))),
            }
        }
        "scene_nodes" | "node_query" | "scene_stats" => {
            arity(name, &args, "0 or 1", args.len() <= 1, span)?;
            let query_args = match args.first() {
                Some(value) => value.to_json(),
                None => json!({}),
            };
            match ctx.host_query_with_args(name, &query_args) {
                Ok(value) => Ok(Value::from_json(&value)),
                Err(message) => Err(ScriptError::new(ErrorKind::Host, message, Some(span))),
            }
        }
        "state" | "project_state" | "scene_summary" | "timeline_summary" | "validate" => {
            arity(name, &args, "0", args.is_empty(), span)?;
            if name == "state" {
                // Adoption Wave 8 D46 (B leg): exact
                // warning text, mirrored as
                // B_DEPRECATION_WARNING in rm-session.
                ctx.push_log("state() is deprecated; use project_state()".to_string());
            }
            let query = if name == "state" || name == "project_state" {
                "project_state"
            } else if name == "validate" {
                "project_validate"
            } else {
                name
            };
            match ctx.host_query(query) {
                Ok(value) => Ok(Value::from_json(&value)),
                Err(message) => Err(ScriptError::new(ErrorKind::Host, message, Some(span))),
            }
        }
        // Adoption Wave 8 D05: workstream subject
        // summaries, answered by the host under the
        // builtin's own name.
        "b15_summary" | "b17_summary" | "c11_summary" | "c12_summary" | "c13_summary"
        | "d19_summary" | "e11_summary" | "e12_summary" | "e13_summary" | "f02_summary"
        | "f03_summary" | "f09_summary" | "f10_summary" | "f13_summary" | "f14_summary"
        | "g05_summary" | "g06_summary" | "g07_summary" | "g08_summary" | "g10_summary"
        | "g11_summary" | "g14_summary" | "h07_summary" | "h09_summary" | "h17_summary"
        | "h18_summary" | "h20_summary" => {
            arity(name, &args, "0", args.is_empty(), span)?;
            match ctx.host_query(name) {
                Ok(value) => Ok(Value::from_json(&value)),
                Err(message) => Err(ScriptError::new(ErrorKind::Host, message, Some(span))),
            }
        }
        // -- timeline helpers --
        "at" => {
            arity(name, &args, "1", args.len() == 1, span)?;
            Ok(args[0].clone())
        }
        "over" => {
            arity(name, &args, "2", args.len() == 2, span)?;
            let mut map = BTreeMap::new();
            map.insert("start_frame".to_string(), args[0].clone());
            map.insert("duration_frames".to_string(), args[1].clone());
            Ok(Value::Record(map))
        }
        // -- Phase C pack builtins (pure; catalog dispatch) --
        _ if crate::builtin_pack_registry::is_pack_builtin(name) => {
            crate::builtin_pack_registry::dispatch_pack_builtin(name, &args, span)
                .expect("pack builtin is dispatchable")
        }
        // -- scene construction --
        _ => scene_builtin(ctx, name, args, span),
    }
}

fn color_components(value: &Value, span: Span) -> ScriptResult<[f64; 4]> {
    match value {
        Value::Color(c) => Ok(*c),
        Value::String(s) => parse_hex_color(s).ok_or_else(|| {
            ScriptError::new(
                ErrorKind::Type,
                format!("'{s}' is not a #rrggbb color"),
                Some(span),
            )
        }),
        other => Err(ScriptError::new(
            ErrorKind::Type,
            format!("expected a color, got {}", other.type_name()),
            Some(span),
        )),
    }
}

/// SplitMix64-style deterministic unit value for (seed, index).
fn seeded_unit(seed: u64, index: u64) -> f64 {
    let mut z = seed
        .wrapping_add(index.wrapping_mul(0x9E37_79B9_7F4A_7C15))
        .wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^= z >> 31;
    (z >> 11) as f64 / (1u64 << 53) as f64
}

fn string_list_json(map: &BTreeMap<String, Value>, key: &str, span: Span) -> ScriptResult<Json> {
    match field(map, key) {
        None => Ok(json!([])),
        Some(Value::List(items)) => {
            let mut out = Vec::new();
            for item in items {
                out.push(json!(string(item, &format!("field '{key}' entry"), span)?));
            }
            Ok(Json::Array(out))
        }
        Some(other) => Err(ScriptError::new(
            ErrorKind::Type,
            format!(
                "field '{key}' must be a list of strings, got {}",
                other.type_name()
            ),
            Some(span),
        )),
    }
}

/// Full material JSON from flat fields on `map`, with an
/// optional nested `material: {...}` record taking precedence
/// field-by-field. This is what lets generated RMScript bind a
/// reused material to a variable (`let mat_hero = {...};
/// add_node({..., material: mat_hero})`) while hand-written
/// scripts keep using flat fields. Defaults match
/// `Material::default()` exactly.
fn material_json(map: &BTreeMap<String, Value>, span: Span) -> ScriptResult<Json> {
    let nested = match field(map, "material") {
        Some(value) => Some(record(value, "field 'material'", span)?.clone()),
        None => None,
    };
    // Field lookup: nested material record wins over flat fields.
    let get = |key: &str| -> Option<&Value> {
        nested
            .as_ref()
            .and_then(|m| field(m, key))
            .or_else(|| field(map, key))
    };
    let num_or = |key: &str, default: f64| -> ScriptResult<f64> {
        match get(key) {
            Some(v) => num(v, &format!("material field '{key}'"), span),
            None => Ok(default),
        }
    };
    let bool_or = |key: &str, default: bool| -> ScriptResult<bool> {
        match get(key) {
            Some(Value::Bool(b)) => Ok(*b),
            Some(other) => Err(ScriptError::new(
                ErrorKind::Type,
                format!(
                    "material field '{key}' must be a bool, got {}",
                    other.type_name()
                ),
                Some(span),
            )),
            None => Ok(default),
        }
    };
    let color_or = |key: &str, default: [f64; 4]| -> ScriptResult<Json> {
        match get(key) {
            Some(v) => color_json(v, &format!("material field '{key}'"), span),
            None => Ok(json!({"r": default[0], "g": default[1], "b": default[2], "a": default[3]})),
        }
    };
    let alpha_mode = match get("alpha_mode") {
        Some(v) => capitalized(&string(v, "material field 'alpha_mode'", span)?.to_lowercase()),
        None => "Opaque".to_string(),
    };
    let textures = match get("textures") {
        Some(value) => {
            let tex = record(value, "material field 'textures'", span)?;
            let slot = |key: &str| -> ScriptResult<Json> {
                match field(tex, key) {
                    Some(v) => Ok(json!(string(v, &format!("texture slot '{key}'"), span)?)),
                    None => Ok(Json::Null),
                }
            };
            json!({
                "base_color": slot("base_color")?,
                "metallic_roughness": slot("metallic_roughness")?,
                "normal": slot("normal")?,
                "occlusion": slot("occlusion")?,
                "emissive": slot("emissive")?,
            })
        }
        None => json!({}),
    };
    Ok(json!({
        "base_color": color_or("color", [0.8, 0.8, 0.8, 1.0])?,
        "metallic": num_or("metallic", 0.0)?,
        "roughness": num_or("roughness", 0.85)?,
        "emissive": color_or("emissive", [0.0, 0.0, 0.0, 1.0])?,
        "emissive_intensity": num_or("emissive_intensity", 1.0)?,
        "alpha_mode": alpha_mode,
        "alpha_cutoff": num_or("alpha_cutoff", 0.5)?,
        "double_sided": bool_or("double_sided", false)?,
        "cast_shadow": bool_or("cast_shadow", true)?,
        "receive_shadow": bool_or("receive_shadow", true)?,
        "premultiplied": bool_or("premultiplied", false)?,
        "clearcoat": num_or("clearcoat", 0.0)?,
        "clearcoat_roughness": num_or("clearcoat_roughness", 0.0)?,
        "sheen": num_or("sheen", 0.0)?,
        "sheen_color": color_or("sheen_color", [1.0, 1.0, 1.0, 1.0])?,
        "anisotropy": num_or("anisotropy", 0.0)?,
        "anisotropy_rotation": num_or("anisotropy_rotation", 0.0)?,
        "transmission": num_or("transmission", 0.0)?,
        "ior": num_or("ior", 1.5)?,
        "thickness": num_or("thickness", 0.0)?,
        "attenuation_color": color_or("attenuation_color", [1.0, 1.0, 1.0, 1.0])?,
        "subsurface": num_or("subsurface", 0.0)?,
        "subsurface_color": color_or("subsurface_color", [1.0, 1.0, 1.0, 1.0])?,
        "iridescence": num_or("iridescence", 0.0)?,
        "normal_scale": num_or("normal_scale", 1.0)?,
        "ao_strength": num_or("ao_strength", 1.0)?,
        "textures": textures,
    }))
}

fn number_list_json(map: &BTreeMap<String, Value>, key: &str, span: Span) -> ScriptResult<Json> {
    match field(map, key) {
        None => Ok(json!([])),
        Some(Value::List(items)) => {
            let mut out = Vec::new();
            for item in items {
                out.push(json!(num(item, &format!("field '{key}' entry"), span)?));
            }
            Ok(Json::Array(out))
        }
        Some(other) => Err(ScriptError::new(
            ErrorKind::Type,
            format!(
                "field '{key}' must be a list of numbers, got {}",
                other.type_name()
            ),
            Some(span),
        )),
    }
}

/// NodeKind JSON from a script record (Wave 9 `add_node`).
fn node_kind_json(map: &BTreeMap<String, Value>, span: Span) -> ScriptResult<Json> {
    let kind = opt_str(map, "kind", "group", span)?
        .to_ascii_lowercase()
        .replace('-', "_");
    let color = opt_color(map, "color", [0.8, 0.8, 0.8, 1.0], span)?;
    let material = material_json(map, span)?;
    let geometry = capitalized(&opt_str(map, "geometry", "cube", span)?.to_lowercase());
    Ok(match kind.as_str() {
        "group" => json!("Group"),
        "mesh" => json!({"Mesh": {
            "geometry": geometry,
            "material": material,
            "skin": field(map, "skin").map(|v| string(v, "field 'skin'", span)).transpose()?,
            "morph_weights": number_list_json(map, "morph_weights", span)?,
        }}),
        "custom_mesh" => {
            // Inline indexed geometry; `mesh_data: {...}` record
            // (variable-bound for reuse) or flat fields.
            let data = match field(map, "mesh_data") {
                Some(value) => record(value, "field 'mesh_data'", span)?.clone(),
                None => map.clone(),
            };
            let vec3_list = |key: &str| -> ScriptResult<Json> {
                match field(&data, key) {
                    None => Ok(json!([])),
                    Some(Value::List(items)) => {
                        let mut out = Vec::new();
                        for item in items {
                            out.push(vec3_json(item, &format!("field '{key}' entry"), span)?);
                        }
                        Ok(Json::Array(out))
                    }
                    Some(other) => Err(ScriptError::new(
                        ErrorKind::Type,
                        format!(
                            "field '{key}' must be a list of vec3, got {}",
                            other.type_name()
                        ),
                        Some(span),
                    )),
                }
            };
            let pair_list = |key: &str| -> ScriptResult<Json> {
                match field(&data, key) {
                    None => Ok(json!([])),
                    Some(Value::List(items)) => {
                        let mut out = Vec::new();
                        for item in items {
                            match item {
                                Value::List(pair) if pair.len() == 2 => out.push(json!([
                                    num(&pair[0], "uv entry", span)?,
                                    num(&pair[1], "uv entry", span)?,
                                ])),
                                other => {
                                    return Err(ScriptError::new(
                                        ErrorKind::Type,
                                        format!(
                                            "field '{key}' entries must be [u, v], got {}",
                                            other.type_name()
                                        ),
                                        Some(span),
                                    ))
                                }
                            }
                        }
                        Ok(Json::Array(out))
                    }
                    Some(other) => Err(ScriptError::new(
                        ErrorKind::Type,
                        format!(
                            "field '{key}' must be a list of [u, v], got {}",
                            other.type_name()
                        ),
                        Some(span),
                    )),
                }
            };
            let color_list = match field(&data, "colors") {
                None => json!([]),
                Some(Value::List(items)) => {
                    let mut out = Vec::new();
                    for item in items {
                        out.push(color_json(item, "field 'colors' entry", span)?);
                    }
                    Json::Array(out)
                }
                Some(other) => {
                    return Err(ScriptError::new(
                        ErrorKind::Type,
                        format!(
                            "field 'colors' must be a list of colors, got {}",
                            other.type_name()
                        ),
                        Some(span),
                    ))
                }
            };
            let indices = match field(&data, "indices") {
                None => json!([]),
                Some(Value::List(items)) => {
                    let mut out = Vec::new();
                    for item in items {
                        out.push(json!(frame_num(
                            num(item, "field 'indices' entry", span)?,
                            "index",
                            span
                        )?));
                    }
                    Json::Array(out)
                }
                Some(other) => {
                    return Err(ScriptError::new(
                        ErrorKind::Type,
                        format!(
                            "field 'indices' must be a list of numbers, got {}",
                            other.type_name()
                        ),
                        Some(span),
                    ))
                }
            };
            json!({"CustomMesh": {
                "positions": vec3_list("positions")?,
                "normals": vec3_list("normals")?,
                "uvs": pair_list("uvs")?,
                "colors": color_list,
                "indices": indices,
                "material": material,
                "skin": field(map, "skin").map(|v| string(v, "field 'skin'", span)).transpose()?,
                "morph_weights": number_list_json(map, "morph_weights", span)?,
            }})
        }
        "instanced_mesh" => {
            let mut instances = Vec::new();
            if let Some(Value::List(items)) = field(map, "instances") {
                for item in items {
                    let record = record(item, "instance", span)?;
                    instances.push(json!({
                        "position": opt_vec3(record, "position", [0.0, 0.0, 0.0], span)?,
                        "rotation_euler_deg": opt_vec3(record, "rotation", [0.0, 0.0, 0.0], span)?,
                        "scale": opt_vec3(record, "scale", [1.0, 1.0, 1.0], span)?,
                        "color": opt_color(record, "color", [1.0, 1.0, 1.0, 1.0], span)?,
                    }));
                }
            }
            json!({"InstancedMesh": {
                "geometry": geometry,
                "material": material,
                "instances": instances,
            }})
        }
        "camera" => json!({"Camera": {
            "fov_degrees": opt_num(map, "fov", 45.0, span)?,
            "near": opt_num(map, "near", 0.1, span)?,
            "far": opt_num(map, "far", 100.0, span)?,
            "active": opt_bool(map, "active", false, span)?,
            "look_at": match field(map, "look_at") {
                Some(v) => vec3_json(v, "field 'look_at'", span)?,
                None => Json::Null,
            },
            "shot": opt_str(map, "shot", "", span)?,
            "projection": capitalized(&opt_str(map, "projection", "perspective", span)?.to_lowercase()),
            "ortho_half_height": opt_num(map, "ortho_half_height", 3.0, span)?,
        }}),
        "light" => json!({"Light": {
            "light": capitalized(&opt_str(map, "light", "point", span)?.to_lowercase()),
            "color": color,
            "intensity": opt_num(map, "intensity", 1.0, span)?,
            "range": opt_num(map, "range", 0.0, span)?,
            "direction": opt_vec3(map, "direction", [0.0, -1.0, 0.0], span)?,
            "inner_cone_degrees": opt_num(map, "inner_cone", 20.0, span)?,
            "outer_cone_degrees": opt_num(map, "outer_cone", 35.0, span)?,
            "cast_shadow": opt_bool(map, "cast_shadow", false, span)?,
            "area_size": opt_vec3(map, "area_size", [0.0, 0.0, 0.0], span)?,
        }}),
        "character" => json!({"Character": {
            "asset": req_str(map, "asset", "add_node", span)?,
            "clip": field(map, "clip").map(|v| string(v, "field 'clip'", span)).transpose()?,
        }}),
        "rig" => json!({"Rig": {
            "skeleton_asset": field(map, "asset").map(|v| string(v, "field 'asset'", span)).transpose()?,
            "character": field(map, "character").map(|v| string(v, "field 'character'", span)).transpose()?,
        }}),
        "particle" => json!({"Particle": {
            "seed": opt_frame(map, "seed", 0, span)?,
            "count": opt_frame(map, "count", 0, span)?,
            "spread": opt_num(map, "spread", 1.0, span)?,
        }}),
        "audio" => json!({"Audio": {
            "clip": field(map, "asset").map(|v| string(v, "field 'asset'", span)).transpose()?,
            "gain_db": opt_num(map, "gain_db", 0.0, span)?,
            "spatial": opt_bool(map, "spatial", false, span)?,
            "range": opt_num(map, "range", 0.0, span)?,
        }}),
        "overlay" => json!({"Overlay": {
            "layer": field(map, "layer").map(|v| string(v, "field 'layer'", span)).transpose()?,
        }}),
        "text" => json!({"Text": {
            "text": opt_str(map, "text", "", span)?,
            "font_size_px": opt_num(map, "font_size_px", 48.0, span)?,
            "color": color,
        }}),
        "sprite" => json!({"Sprite": {
            "asset": req_str(map, "asset", "add_node", span)?,
            "billboard": opt_bool(map, "billboard", true, span)?,
        }}),
        "curve" => {
            let points = match field(map, "points") {
                Some(Value::List(items)) => items
                    .iter()
                    .map(|item| vec3_json(item, "curve point", span))
                    .collect::<ScriptResult<Vec<_>>>()?,
                _ => Vec::new(),
            };
            json!({"Curve": {"points": points, "closed": opt_bool(map, "closed", false, span)?}})
        }
        "environment" => json!({"Environment": {
            "sky_color": color,
            "fog_density": opt_num(map, "fog_density", 0.0, span)?,
        }}),
        "terrain" => json!({"Terrain": {
            "size": opt_vec3(map, "size", [10.0, 0.0, 10.0], span)?,
            "material": material,
        }}),
        "physics" => json!({"Physics": {
            "body": capitalized(&opt_str(map, "body", "static", span)?.to_lowercase()),
            "mass": opt_num(map, "mass", 1.0, span)?,
            "collider": capitalized(&opt_str(map, "collider", "box", span)?.to_lowercase()),
        }}),
        "scene_ref" => json!({"SceneRef": {
            "target_scene": req_str(map, "target_scene", "add_node", span)?,
            "time_offset_frames": opt_num(map, "time_offset_frames", 0.0, span)? as i64,
        }}),
        "prefab_instance" => json!({"PrefabInstance": {
            "prefab": req_str(map, "prefab", "add_node", span)?,
            "overrides": field(map, "overrides").map(|v| v.to_json()).unwrap_or_else(|| json!([])),
        }}),
        other => {
            return Err(ScriptError::new(
                ErrorKind::Type,
                format!("unknown node kind '{other}'"),
                Some(span),
            ))
        }
    })
}

fn node_json(map: &BTreeMap<String, Value>, span: Span) -> ScriptResult<Json> {
    Ok(json!({
        "name": req_str(map, "name", "add_node", span)?,
        "kind": node_kind_json(map, span)?,
        "parent": field(map, "parent").map(|v| string(v, "field 'parent'", span)).transpose()?,
        "order": opt_num(map, "order", 0.0, span)? as i64,
        "transform": transform_json(map, span)?,
        "pivot": opt_vec3(map, "pivot", [0.0, 0.0, 0.0], span)?,
        "visible": opt_bool(map, "visible", true, span)?,
        "selectable": opt_bool(map, "selectable", true, span)?,
        "locked": opt_bool(map, "locked", false, span)?,
        "render_enabled": opt_bool(map, "render_enabled", true, span)?,
        "layers": string_list_json(map, "layers", span)?,
        "tags": string_list_json(map, "tags", span)?,
        "metadata": field(map, "metadata").map(|v| v.to_json()).unwrap_or_else(|| json!({})),
        "components": field(map, "components").map(|v| v.to_json()).unwrap_or_else(|| json!([])),
    }))
}

fn scene_builtin(
    ctx: &mut dyn CallContext,
    name: &'static str,
    args: Vec<Value>,
    span: Span,
) -> ScriptResult<Value> {
    arity(name, &args, "1", args.len() == 1, span)?;
    let map = record(&args[0], &format!("{name} argument"), span)?.clone();
    let edit = match name {
        "set_project" => json!({
            "type": "setProjectSettings",
            "name": opt_str(&map, "name", "my-film", span)?,
            "width": opt_frame(&map, "width", 640, span)?,
            "height": opt_frame(&map, "height", 360, span)?,
            "fps": opt_frame(&map, "fps", 30, span)?,
            "duration_frames": opt_frame(&map, "duration_frames", 60, span)?,
            "background": match field(&map, "background") {
                Some(v) => color_json(v, "field 'background'", span)?,
                None => Json::Null,
            },
        }),
        "add_scene" => json!({
            "type": "addScene",
            "id": req_str(&map, "id", name, span)?,
            "duration_frames": opt_frame(&map, "duration_frames", 90, span)?,
        }),
        "remove_scene" => json!({
            "type": "removeScene",
            "index": opt_frame(&map, "index", 0, span)?,
        }),
        "rename_scene" => json!({
            "type": "renameScene",
            "index": opt_frame(&map, "index", 0, span)?,
            "name": req_str(&map, "name", name, span)?,
        }),
        "set_scene_duration" => json!({
            "type": "setSceneDuration",
            "index": opt_frame(&map, "index", 0, span)?,
            "duration_frames": opt_frame(&map, "duration_frames", 90, span)?,
        }),
        "set_transition" => {
            let kind = opt_str(&map, "kind", "fade", span)?;
            let kind_json = if kind == "none" {
                Json::Null
            } else {
                json!(capitalized(&kind.to_lowercase()))
            };
            json!({
                "type": "setSequenceTransition",
                "after_scene": opt_frame(&map, "after", 0, span)?,
                "kind": kind_json,
                "duration_frames": opt_frame(&map, "duration_frames", 15, span)?,
                "direction": capitalized(&opt_str(&map, "direction", "left", span)?.to_lowercase()),
            })
        }
        "add_object" => maybe_scene(
            &map,
            json!({
                "type": "addObject",
                "id": req_str(&map, "id", name, span)?,
                "kind": capitalized(&opt_str(&map, "kind", "cube", span)?.to_lowercase()),
                "transform": transform_json(&map, span)?,
                "color": opt_color(&map, "color", [0.8, 0.8, 0.8, 1.0], span)?,
            }),
            span,
        )?,
        "set_object_transform" => maybe_scene(
            &map,
            json!({
                "type": "setObjectTransform",
                "id": req_str(&map, "id", name, span)?,
                "transform": transform_json(&map, span)?,
            }),
            span,
        )?,
        "set_object_color" => maybe_scene(
            &map,
            json!({
                "type": "setObjectColor",
                "id": req_str(&map, "id", name, span)?,
                "color": match field(&map, "color") {
                    Some(v) => color_json(v, "field 'color'", span)?,
                    None => return Err(ScriptError::new(
                        ErrorKind::Type,
                        "set_object_color() record needs a 'color' field",
                        Some(span),
                    )),
                },
            }),
            span,
        )?,
        "set_material" => maybe_scene(
            &map,
            json!({
                "type": "setObjectMaterial",
                "id": req_str(&map, "id", name, span)?,
                "metallic": opt_num(&map, "metallic", 0.0, span)?,
                "roughness": opt_num(&map, "roughness", 0.5, span)?,
                "emissive": opt_color(&map, "emissive", [0.0, 0.0, 0.0, 1.0], span)?,
                "alpha_mode": capitalized(&opt_str(&map, "alpha_mode", "opaque", span)?.to_lowercase()),
                "alpha_cutoff": opt_num(&map, "alpha_cutoff", 0.5, span)?,
                "double_sided": opt_bool(&map, "double_sided", false, span)?,
                "cast_shadow": opt_bool(&map, "cast_shadow", true, span)?,
                "receive_shadow": opt_bool(&map, "receive_shadow", true, span)?,
            }),
            span,
        )?,
        "add_character" => {
            let id = req_str(&map, "id", name, span)?;
            let asset = req_str(&map, "asset", name, span)?;
            // Two edits when a transform is given: add, then place.
            let add = maybe_scene(
                &map,
                json!({
                    "type": "addCharacter", "id": id, "asset": asset,
                }),
                span,
            )?;
            push_edit(ctx, add, span)?;
            if field(&map, "position").is_some()
                || field(&map, "rotation").is_some()
                || field(&map, "scale").is_some()
            {
                let place = maybe_scene(
                    &map,
                    json!({
                        "type": "setCharacterTransform",
                        "id": id,
                        "transform": transform_json(&map, span)?,
                        "root_motion": opt_bool(&map, "root_motion", false, span)?,
                    }),
                    span,
                )?;
                return push_edit(ctx, place, span);
            }
            return Ok(Value::Number(ctx.edits_len() as f64));
        }
        "set_character_transform" => maybe_scene(
            &map,
            json!({
                "type": "setCharacterTransform",
                "id": req_str(&map, "id", name, span)?,
                "transform": transform_json(&map, span)?,
                "root_motion": opt_bool(&map, "root_motion", false, span)?,
            }),
            span,
        )?,
        "add_action" => maybe_scene(
            &map,
            json!({
                "type": "addAction",
                "character": req_str(&map, "character", name, span)?,
                "clip": req_str(&map, "clip", name, span)?,
                "start_frame": opt_frame(&map, "start_frame", 0, span)?,
                "duration_frames": opt_frame(&map, "duration_frames", 30, span)?,
                "speed": opt_num(&map, "speed", 1.0, span)?,
                "blend_in_frames": opt_frame(&map, "blend_in_frames", 0, span)?,
                "loop_mode": loop_mode_json(&map, span)?,
            }),
            span,
        )?,
        "add_dialogue" => maybe_scene(
            &map,
            json!({
                "type": "addDialogue",
                "character": field(&map, "character").map(|v| string(v, "field 'character'", span)).transpose()?,
                "text": req_str(&map, "text", name, span)?,
                "language": opt_str(&map, "language", "bn", span)?,
                "emotion": field(&map, "emotion").map(|v| string(v, "field 'emotion'", span)).transpose()?,
                "start_frame": opt_frame(&map, "start_frame", 0, span)?,
                "duration_frames": opt_frame(&map, "duration_frames", 60, span)?,
            }),
            span,
        )?,
        "edit_dialogue" => maybe_scene(
            &map,
            json!({
                "type": "editDialogue",
                "index": opt_frame(&map, "index", 0, span)?,
                "text": req_str(&map, "text", name, span)?,
                "language": opt_str(&map, "language", "bn", span)?,
                "emotion": field(&map, "emotion").map(|v| string(v, "field 'emotion'", span)).transpose()?,
            }),
            span,
        )?,
        "move_dialogue" => maybe_scene(
            &map,
            json!({
                "type": "moveDialogue",
                "index": opt_frame(&map, "index", 0, span)?,
                "start_frame": opt_frame(&map, "start_frame", 0, span)?,
            }),
            span,
        )?,
        "add_subtitle_cue" => maybe_scene(
            &map,
            json!({
                "type": "addSubtitleCue",
                "text": req_str(&map, "text", name, span)?,
                "language": opt_str(&map, "language", "bn", span)?,
                "start_frame": opt_frame(&map, "start_frame", 0, span)?,
                "end_frame": opt_frame(&map, "end_frame", 60, span)?,
            }),
            span,
        )?,
        "set_subtitle_style" => maybe_scene(
            &map,
            json!({
                "type": "setSubtitleStyle",
                "style": {
                    "font_size_px": opt_num(&map, "font_size_px", 28.0, span)?,
                    "bold": opt_bool(&map, "bold", false, span)?,
                },
            }),
            span,
        )?,
        "add_text_layer" => maybe_scene(
            &map,
            json!({
                "type": "addTextLayer",
                "id": req_str(&map, "id", name, span)?,
                "text": req_str(&map, "text", name, span)?,
                "start_frame": opt_frame(&map, "start_frame", 0, span)?,
                "duration_frames": opt_frame(&map, "duration_frames", 60, span)?,
                "font_size_px": opt_num(&map, "font_size_px", 40.0, span)?,
                "bold": opt_bool(&map, "bold", false, span)?,
            }),
            span,
        )?,
        "add_rect_layer" => maybe_scene(
            &map,
            json!({
                "type": "addRectLayer",
                "id": req_str(&map, "id", name, span)?,
                "start_frame": opt_frame(&map, "start_frame", 0, span)?,
                "duration_frames": opt_frame(&map, "duration_frames", 60, span)?,
            }),
            span,
        )?,
        "add_image_layer" => maybe_scene(
            &map,
            json!({
                "type": "addImageLayer",
                "id": req_str(&map, "id", name, span)?,
                "asset": req_str(&map, "asset", name, span)?,
                "start_frame": opt_frame(&map, "start_frame", 0, span)?,
                "duration_frames": opt_frame(&map, "duration_frames", 60, span)?,
            }),
            span,
        )?,
        "add_audio" => maybe_scene(
            &map,
            json!({
                "type": "addAudio",
                "id": req_str(&map, "id", name, span)?,
                "file": req_str(&map, "file", name, span)?,
                "start_frame": opt_frame(&map, "start_frame", 0, span)?,
            }),
            span,
        )?,
        "set_camera" => maybe_scene(
            &map,
            json!({
                "type": "setCamera",
                "camera": {
                    "position": opt_vec3(&map, "position", [0.0, 1.4, 4.2], span)?,
                    "look_at": opt_vec3(&map, "look_at", [0.0, 0.1, 0.0], span)?,
                    "fov_degrees": opt_num(&map, "fov", 45.0, span)?,
                    "near": opt_num(&map, "near", 0.1, span)?,
                    "far": opt_num(&map, "far", 100.0, span)?,
                    "projection": capitalized(&opt_str(&map, "projection", "perspective", span)?.to_lowercase()),
                    "ortho_half_height": opt_num(&map, "ortho_half_height", 3.0, span)?,
                },
            }),
            span,
        )?,
        "set_lights" => maybe_scene(
            &map,
            json!({
                "type": "setLights",
                "lights": lights_json(&map, span)?,
            }),
            span,
        )?,
        "set_look" => maybe_scene(
            &map,
            json!({
                "type": "setLook",
                "look": look_json(&map, span)?,
            }),
            span,
        )?,
        "keyframes" => maybe_scene(&map, keyframes_edit(&map, span)?, span)?,
        "add_marker" => json!({
            "type": "addMarker",
            "name": req_str(&map, "name", name, span)?,
            "frame": opt_frame(&map, "frame", 0, span)?,
            "color": opt_color(&map, "color", [1.0, 0.8, 0.2, 1.0], span)?,
        }),
        "add_region" => json!({
            "type": "addRegion",
            "name": req_str(&map, "name", name, span)?,
            "start_frame": opt_frame(&map, "start_frame", 0, span)?,
            "end_frame": opt_frame(&map, "end_frame", 60, span)?,
            "color": opt_color(&map, "color", [0.2, 0.6, 1.0, 1.0], span)?,
        }),
        "add_node" => maybe_scene(
            &map,
            json!({"type": "addNode", "node": node_json(&map, span)?}),
            span,
        )?,
        "move_node" => maybe_scene(
            &map,
            json!({
                "type": "setNodeTransform",
                "uid": req_str(&map, "uid", name, span)
                    .or_else(|_| req_str(&map, "name", name, span))?,
                "transform": transform_json(&map, span)?,
                "pivot": match field(&map, "pivot") {
                    Some(v) => vec3_json(v, "field 'pivot'", span)?,
                    None => Json::Null,
                },
            }),
            span,
        )?,
        "tag_node" => maybe_scene(
            &map,
            json!({
                "type": "tagNode",
                "uid": req_str(&map, "uid", name, span)
                    .or_else(|_| req_str(&map, "name", name, span))?,
                "tag": req_str(&map, "tag", name, span)?,
                "present": opt_bool(&map, "present", true, span)?,
            }),
            span,
        )?,
        "set_node_flags" => maybe_scene(
            &map,
            json!({
                "type": "setNodeFlags",
                "uid": req_str(&map, "uid", name, span)
                    .or_else(|_| req_str(&map, "name", name, span))?,
                "visible": field(&map, "visible").map(|v| v.to_json()),
                "selectable": field(&map, "selectable").map(|v| v.to_json()),
                "locked": field(&map, "locked").map(|v| v.to_json()),
                "render_enabled": field(&map, "render_enabled").map(|v| v.to_json()),
            }),
            span,
        )?,
        "reparent_node" => maybe_scene(
            &map,
            json!({
                "type": "reparentNode",
                "uid": req_str(&map, "uid", name, span)
                    .or_else(|_| req_str(&map, "name", name, span))?,
                "parent": field(&map, "parent").map(|v| string(v, "field 'parent'", span)).transpose()?,
                "order": field(&map, "order").map(|v| num(v, "field 'order'", span).map(|n| n as i64)).transpose()?,
            }),
            span,
        )?,
        "delete_node" => maybe_scene(
            &map,
            json!({
                "type": "deleteNode",
                "uid": req_str(&map, "uid", name, span)
                    .or_else(|_| req_str(&map, "name", name, span))?,
                "cascade": opt_bool(&map, "cascade", false, span)?,
            }),
            span,
        )?,
        "group_nodes" => maybe_scene(
            &map,
            json!({
                "type": "groupNodes",
                "uids": string_list_json(&map, "uids", span)?,
                "name": opt_str(&map, "name", "group", span)?,
            }),
            span,
        )?,
        "instantiate_prefab" => maybe_scene(
            &map,
            json!({
                "type": "instantiatePrefab",
                "prefab": req_str(&map, "prefab", name, span)?,
                "name": opt_str(&map, "name", "instance", span)?,
                "parent": field(&map, "parent").map(|v| string(v, "field 'parent'", span)).transpose()?,
                "transform": transform_json(&map, span)?,
                "overrides": field(&map, "overrides").map(|v| v.to_json()).unwrap_or_else(|| json!([])),
            }),
            span,
        )?,
        "add_scene_ref" => maybe_scene(
            &map,
            json!({
                "type": "addSceneRefNode",
                "name": opt_str(&map, "name", "scene-ref", span)?,
                "target_scene": req_str(&map, "target_scene", name, span)?,
                "parent": field(&map, "parent").map(|v| string(v, "field 'parent'", span)).transpose()?,
                "transform": transform_json(&map, span)?,
                "time_offset_frames": opt_num(&map, "time_offset_frames", 0.0, span)? as i64,
            }),
            span,
        )?,
        "add_prefab" => {
            // Project-global: never wrapped in inScene.
            let nodes = match field(&map, "nodes") {
                Some(Value::List(items)) => {
                    let mut out = Vec::new();
                    for item in items {
                        out.push(node_json(
                            record(item, "prefab template node", span)?,
                            span,
                        )?);
                    }
                    out
                }
                _ => Vec::new(),
            };
            json!({
                "type": "addPrefab",
                "prefab": {
                    "id": req_str(&map, "id", name, span)?,
                    "name": opt_str(&map, "name", "", span)?,
                    "nodes": nodes,
                    "dependencies": string_list_json(&map, "dependencies", span)?,
                    "description": opt_str(&map, "description", "", span)?,
                },
            })
        }
        "set_material_preset" => {
            let preset_name = req_str(&map, "preset", name, span)?;
            let preset = rm_core::materials::MaterialPreset::parse(&preset_name).map_err(|e| {
                ScriptError::new(
                    ErrorKind::Type,
                    format!("[{}] {}", e.code, e.message),
                    Some(span),
                )
            })?;
            maybe_scene(
                &map,
                json!({
                    "type": "setObjectMaterialFull",
                    "id": req_str(&map, "id", name, span)?,
                    "material": serde_json::to_value(preset.material())
                        .unwrap_or(Json::Null),
                    "material_instance": Json::Null,
                }),
                span,
            )?
        }
        "set_material_instance" => maybe_scene(
            &map,
            json!({
                "type": "setObjectMaterialInstance",
                "id": req_str(&map, "id", name, span)?,
                "material_instance": field(&map, "instance")
                    .map(|v| string(v, "field 'instance'", span))
                    .transpose()?,
            }),
            span,
        )?,
        "set_material_library" => json!({
            "type": "setMaterialLibrary",
            "textures": field(&map, "textures").map(|v| v.to_json()).unwrap_or_else(|| json!([])),
            "materials": field(&map, "materials").map(|v| v.to_json()).unwrap_or_else(|| json!([])),
            "material_instances": field(&map, "instances").map(|v| v.to_json()).unwrap_or_else(|| json!([])),
        }),
        "apply_lighting_preset" => {
            let preset_name = req_str(&map, "preset", name, span)?;
            let preset = rm_core::materials::LightingPreset::parse(&preset_name).map_err(|e| {
                ScriptError::new(
                    ErrorKind::Type,
                    format!("[{}] {}", e.code, e.message),
                    Some(span),
                )
            })?;
            maybe_scene(
                &map,
                json!({
                    "type": "setLights",
                    "lights": serde_json::to_value(preset.lights()).unwrap_or(Json::Null),
                }),
                span,
            )?
        }
        "set_environment" => {
            let mut look = look_json(&map, span)?;
            look["pbr_enabled"] = json!(true);
            look["environment"] = json!({
                "preset": capitalized(&opt_str(&map, "preset", "studio", span)?.to_lowercase()),
                "intensity": opt_num(&map, "intensity", 1.0, span)?,
                "rotation_degrees": opt_num(&map, "rotation_degrees", 0.0, span)?,
                "show_background": opt_bool(&map, "show_background", false, span)?,
                "irradiance_strength": opt_num(&map, "irradiance_strength", 1.0, span)?,
            });
            maybe_scene(&map, json!({"type": "setLook", "look": look}), span)?
        }
        "set_post" => {
            let mut look = look_json(&map, span)?;
            look["temperature"] = json!(opt_num(&map, "temperature", 0.0, span)?);
            look["tint"] = json!(opt_num(&map, "tint", 0.0, span)?);
            look["white_point"] = json!(opt_num(&map, "white_point", 0.0, span)?);
            look["highlight_rolloff"] = json!(opt_num(&map, "highlight_rolloff", 0.0, span)?);
            look["debug_view"] = json!(match opt_str(&map, "debug_view", "none", span)?
                .to_lowercase()
                .as_str()
            {
                "none" => "None",
                "beauty" => "Beauty",
                "normals" => "Normals",
                "uv" => "Uv",
                "base_color" => "BaseColor",
                "metallic" => "Metallic",
                "roughness" => "Roughness",
                "lights" => "Lights",
                "shadow_mask" => "ShadowMask",
                "depth" => "Depth",
                "alpha" => "Alpha",
                "object_id" => "ObjectId",
                "velocity" => "Velocity",
                "environment" => "Environment",
                other => {
                    return Err(ScriptError::new(
                        ErrorKind::Type,
                        format!("unknown debug_view '{other}'"),
                        Some(span),
                    ));
                }
            });
            if let Some(Value::List(effects)) = field(&map, "post_stack") {
                let mut stack = Vec::new();
                for effect in effects {
                    let effect = string(effect, "post_stack entry", span)?;
                    let effect = match effect.to_lowercase().as_str() {
                        "ssao" => "Ssao",
                        "ssr" => "Ssr",
                        "motion_blur" => "MotionBlur",
                        "depth_of_field" => "DepthOfField",
                        "bloom" => "Bloom",
                        "grading" => "Grading",
                        "lut" => "Lut",
                        "lens" => "Lens",
                        other => {
                            return Err(ScriptError::new(
                                ErrorKind::Type,
                                format!("unknown post effect '{other}'"),
                                Some(span),
                            ))
                        }
                    };
                    stack.push(json!({"effect": effect}));
                }
                look["post_stack"] = Json::Array(stack);
            }
            maybe_scene(&map, json!({"type": "setLook", "look": look}), span)?
        }
        // -- Wave 12 animation construction --
        "anim_track" => maybe_scene(
            &map,
            json!({
                "type": "upsertAnimTrack",
                "layer": opt_str(&map, "layer", "base", span)?,
                "track": anim_track_json(&map, span)?,
            }),
            span,
        )?,
        "anim_clip" => maybe_scene(
            &map,
            json!({
                "type": "upsertAnimClip",
                "clip": anim_clip_json(&map, span)?,
            }),
            span,
        )?,
        "anim_strip" => maybe_scene(
            &map,
            json!({
                "type": "upsertAnimStrip",
                "strip": anim_strip_json(&map, span)?,
            }),
            span,
        )?,
        "state_machine" => maybe_scene(
            &map,
            json!({
                "type": "upsertStateMachine",
                "machine": state_machine_json(&map, span)?,
                "parameters": anim_parameters_json(&map, span)?,
            }),
            span,
        )?,
        "set_anim_parameter" => maybe_scene(
            &map,
            json!({
                "type": "setAnimParameter",
                "name": req_str(&map, "name", name, span)?,
                "frame": opt_frame(&map, "frame", 0, span)?,
                "value": opt_num(&map, "value", 0.0, span)?,
            }),
            span,
        )?,
        "anim_event" => maybe_scene(
            &map,
            json!({
                "type": "addAnimEvent",
                "event": {
                    "frame": opt_frame(&map, "frame", 0, span)?,
                    "name": req_str(&map, "name", name, span)?,
                    "payload": opt_str(&map, "payload", "", span)?,
                },
            }),
            span,
        )?,
        "set_animation" => maybe_scene(
            &map,
            json!({
                "type": "setAnimation",
                "animation": field(&map, "animation").map(|v| v.to_json()).unwrap_or_else(|| json!({})),
            }),
            span,
        )?,
        "timeline_op" => maybe_scene(
            &map,
            json!({
                "type": "timelineOp",
                "op": field(&map, "op").map(|v| v.to_json()).unwrap_or_else(|| json!({})),
            }),
            span,
        )?,
        "set_rig" => maybe_scene(
            &map,
            json!({
                "type": "upsertRig",
                "rig": field(&map, "rig").map(|v| v.to_json()).unwrap_or_else(|| json!({})),
            }),
            span,
        )?,
        "add_rig_template" => {
            let template = opt_str(&map, "template", "humanoid", span)?;
            let size = opt_num(&map, "size", 1.7, span)? as f32;
            let mut rig = match template.as_str() {
                "humanoid" | "biped" => rm_core::rig::humanoid_template(size),
                "quadruped" => rm_core::rig::quadruped_template(size),
                "prop" => rm_core::rig::prop_template(),
                other => {
                    return Err(ScriptError::new(
                        ErrorKind::Type,
                        format!("unknown rig template '{other}'"),
                        Some(span),
                    ))
                }
            };
            if let Some(id) = field(&map, "id") {
                rig.id = string(id, "field 'id'", span)?.to_string();
                rig.name = rig.id.clone();
            }
            if let Some(character) = field(&map, "character") {
                rig.character = Some(string(character, "field 'character'", span)?.to_string());
            }
            maybe_scene(
                &map,
                json!({
                    "type": "upsertRig",
                    "rig": serde_json::to_value(&rig).unwrap_or_else(|_| json!({})),
                }),
                span,
            )?
        }
        "delete_rig" => maybe_scene(
            &map,
            json!({
                "type": "deleteRig",
                "id": req_str(&map, "id", name, span)?,
            }),
            span,
        )?,
        "set_acting" => maybe_scene(
            &map,
            json!({
                "type": "setActing",
                "acting": field(&map, "acting").map(|v| v.to_json()).unwrap_or_else(|| json!({})),
            }),
            span,
        )?,
        "add_character_profile" => maybe_scene(
            &map,
            json!({
                "type": "upsertCharacterProfile",
                "profile": field(&map, "profile").map(|v| v.to_json()).unwrap_or_else(|| json!({})),
            }),
            span,
        )?,
        "delete_character_profile" => maybe_scene(
            &map,
            json!({
                "type": "deleteCharacterProfile",
                "id": req_str(&map, "id", name, span)?,
            }),
            span,
        )?,
        "set_crowd" => maybe_scene(
            &map,
            json!({
                "type": "setCrowdGroups",
                "groups": field(&map, "groups").map(|v| v.to_json()).unwrap_or_else(|| json!([])),
            }),
            span,
        )?,
        "add_acting_beat" => maybe_scene(
            &map,
            json!({
                "type": "upsertActingBeat",
                "beat": field(&map, "beat").map(|v| v.to_json()).unwrap_or_else(|| json!({})),
            }),
            span,
        )?,
        "set_simulation" => maybe_scene(
            &map,
            json!({
                "type": "setSimulation",
                "simulation": field(&map, "simulation").map(|v| v.to_json()).unwrap_or_else(|| json!({})),
            }),
            span,
        )?,
        "add_sim_body" => maybe_scene(
            &map,
            json!({
                "type": "upsertSimBody",
                "body": field(&map, "body").map(|v| v.to_json()).unwrap_or_else(|| json!({})),
            }),
            span,
        )?,
        "delete_sim_body" => maybe_scene(
            &map,
            json!({
                "type": "deleteSimBody",
                "id": req_str(&map, "id", name, span)?,
            }),
            span,
        )?,
        "add_sim_joint" => maybe_scene(
            &map,
            json!({
                "type": "upsertSimJoint",
                "joint": field(&map, "joint").map(|v| v.to_json()).unwrap_or_else(|| json!({})),
            }),
            span,
        )?,
        "add_sim_emitter" => maybe_scene(
            &map,
            json!({
                "type": "upsertSimEmitter",
                "emitter": field(&map, "emitter").map(|v| v.to_json()).unwrap_or_else(|| json!({})),
            }),
            span,
        )?,
        "apply_edit" => {
            // Escape hatch: the record is the Edit JSON verbatim.
            // It still goes through host validation on apply.
            args[0].to_json()
        }
        other => {
            return Err(ScriptError::new(
                ErrorKind::Name,
                format!("unknown builtin '{other}'"),
                Some(span),
            ))
        }
    };
    push_edit(ctx, edit, span)
}

fn loop_mode_json(map: &BTreeMap<String, Value>, span: Span) -> ScriptResult<Json> {
    let mode = opt_str(map, "loop_mode", "once", span)?;
    Ok(json!(match mode.to_lowercase().as_str() {
        "once" => "Once",
        "loop" => "Loop",
        "ping_pong" | "pingpong" => "PingPong",
        other => {
            return Err(ScriptError::new(
                ErrorKind::Type,
                format!("unknown loop_mode '{other}' (once, loop, ping_pong)"),
                Some(span),
            ));
        }
    }))
}

fn lights_json(map: &BTreeMap<String, Value>, span: Span) -> ScriptResult<Json> {
    let mut lights = json!({
        "ambient": {
            "color": opt_color(map, "ambient_color", [1.0, 1.0, 1.0, 1.0], span)?,
            "intensity": opt_num(map, "ambient_intensity", 0.25, span)?,
        },
    });
    if field(map, "direction").is_some() || opt_bool(map, "directional", false, span)? {
        lights["directional"] = json!({
            "id": opt_str(map, "directional_id", "", span)?,
            "direction": opt_vec3(map, "direction", [0.5, 1.0, 0.3], span)?,
            "color": opt_color(map, "directional_color", [1.0, 1.0, 1.0, 1.0], span)?,
            "intensity": opt_num(map, "directional_intensity", 1.0, span)?,
            "cast_shadow": opt_bool(map, "cast_shadow", false, span)?,
            "shadow_bias": opt_num(map, "shadow_bias", 0.0005, span)?,
            "shadow_extent": opt_num(map, "shadow_extent", 8.0, span)?,
            "color_temperature_kelvin": field(map, "temperature_kelvin")
                .map(|v| num(v, "field 'temperature_kelvin'", span))
                .transpose()?,
        });
    }
    if let Some(value) = field(map, "hemisphere") {
        let hemi = record(value, "field 'hemisphere'", span)?;
        lights["hemisphere"] = json!({
            "sky_color": opt_color(hemi, "sky_color", [0.8, 0.8, 0.8, 1.0], span)?,
            "ground_color": opt_color(hemi, "ground_color", [0.8, 0.8, 0.8, 1.0], span)?,
            "intensity": opt_num(hemi, "intensity", 0.25, span)?,
        });
    }
    if let Some(units) = field(map, "units") {
        lights["units"] = json!(capitalized(
            &string(units, "field 'units'", span)?.to_lowercase()
        ));
    }
    if let Some(Value::List(areas)) = field(map, "area") {
        let mut out = Vec::new();
        for area in areas {
            let area = record(area, "area light", span)?;
            out.push(json!({
                "id": opt_str(area, "id", "", span)?,
                "label": opt_str(area, "label", "", span)?,
                "group": opt_str(area, "group", "", span)?,
                "position": opt_vec3(area, "position", [0.0, 2.0, 2.0], span)?,
                "direction": opt_vec3(area, "direction", [0.0, -0.5, -1.0], span)?,
                "width": opt_num(area, "width", 2.0, span)?,
                "height": opt_num(area, "height", 1.0, span)?,
                "color": opt_color(area, "color", [1.0, 1.0, 1.0, 1.0], span)?,
                "intensity": opt_num(area, "intensity", 3.0, span)?,
                "range": opt_num(area, "range", 0.0, span)?,
                "cast_shadow": opt_bool(area, "cast_shadow", false, span)?,
                "color_temperature_kelvin": field(area, "temperature_kelvin")
                    .map(|v| num(v, "field 'temperature_kelvin'", span))
                    .transpose()?,
            }));
        }
        lights["area"] = Json::Array(out);
    }
    if let Some(Value::List(points)) = field(map, "point") {
        let mut out = Vec::new();
        for point in points {
            let point = record(point, "point light", span)?;
            out.push(json!({
                "id": opt_str(point, "id", "", span)?,
                "position": opt_vec3(point, "position", [0.0, 2.0, 0.0], span)?,
                "color": opt_color(point, "color", [1.0, 1.0, 1.0, 1.0], span)?,
                "intensity": opt_num(point, "intensity", 1.0, span)?,
                "range": opt_num(point, "range", 0.0, span)?,
                "cast_shadow": opt_bool(point, "cast_shadow", false, span)?,
            }));
        }
        lights["point"] = Json::Array(out);
    }
    if let Some(Value::List(spots)) = field(map, "spot") {
        let mut out = Vec::new();
        for spot in spots {
            let spot = record(spot, "spot light", span)?;
            out.push(json!({
                "id": opt_str(spot, "id", "", span)?,
                "position": opt_vec3(spot, "position", [0.0, 3.0, 0.0], span)?,
                "direction": opt_vec3(spot, "direction", [0.0, -1.0, 0.0], span)?,
                "color": opt_color(spot, "color", [1.0, 1.0, 1.0, 1.0], span)?,
                "intensity": opt_num(spot, "intensity", 1.0, span)?,
                "range": opt_num(spot, "range", 0.0, span)?,
                "inner_cone_degrees": opt_num(spot, "inner_cone", 20.0, span)?,
                "outer_cone_degrees": opt_num(spot, "outer_cone", 35.0, span)?,
                "cast_shadow": opt_bool(spot, "cast_shadow", false, span)?,
            }));
        }
        lights["spot"] = Json::Array(out);
    }
    Ok(lights)
}

fn look_json(map: &BTreeMap<String, Value>, span: Span) -> ScriptResult<Json> {
    let fog = match field(map, "fog") {
        Some(value) => {
            let fog = record(value, "field 'fog'", span)?;
            let mode = opt_str(fog, "mode", "linear", span)?.to_lowercase();
            json!({
                "mode": match mode.as_str() {
                    "linear" => "Linear",
                    "exponential" | "exp2" => "Exponential",
                    other => {
                        return Err(ScriptError::new(
                            ErrorKind::Type,
                            format!("fog mode '{other}' must be linear|exponential"),
                            Some(span),
                        ))
                    }
                },
                "color": opt_color(fog, "color", [0.8, 0.8, 0.8, 1.0], span)?,
                "near": opt_num(fog, "near", 8.0, span)?,
                "far": opt_num(fog, "far", 40.0, span)?,
                "density": opt_num(fog, "density", 0.03, span)?,
            })
        }
        None => Json::Null,
    };
    Ok(json!({
        "fog": fog,
        "pbr_enabled": opt_bool(map, "pbr", false, span)?,
        "tone_mapping": capitalized(&opt_str(map, "tone_mapping", "none", span)?.to_lowercase()),
        "exposure": opt_num(map, "exposure", 1.0, span)?,
        "saturation": opt_num(map, "saturation", 1.0, span)?,
        "contrast": opt_num(map, "contrast", 1.0, span)?,
        "render_profile": capitalized(&opt_str(map, "profile", "standard", span)?.to_lowercase()),
        "msaa_samples": opt_num(map, "msaa_samples", 0.0, span)? as u32,
        "shadow_cascades": opt_num(map, "shadow_cascades", 1.0, span)? as u32,
        "culling_distance": opt_num(map, "culling_distance", 0.0, span)?,
        "depth_of_field": opt_num(map, "depth_of_field", 0.0, span)?,
        "motion_blur": opt_num(map, "motion_blur", 0.0, span)?,
        "bloom": {
            "enabled": opt_bool(map, "bloom", false, span)?,
            "threshold": opt_num(map, "bloom_threshold", 0.8, span)?,
            "intensity": opt_num(map, "bloom_intensity", 0.6, span)?,
            "radius": opt_num(map, "bloom_radius", 3.0, span)?,
        },
        "vignette": opt_num(map, "vignette", 0.0, span)?,
    }))
}

fn keyframes_edit(map: &BTreeMap<String, Value>, span: Span) -> ScriptResult<Json> {
    let target = req_str(map, "target", "keyframes", span)?;
    let property = opt_str(map, "property", "position", span)?;
    let property = match property.to_lowercase().as_str() {
        "position" => "Position",
        "rotation" => "RotationEulerDeg",
        "scale" => "Scale",
        other => {
            return Err(ScriptError::new(
                ErrorKind::Type,
                format!("unknown keyframe property '{other}' (position, rotation, scale)"),
                Some(span),
            ))
        }
    };
    let keys = match field(map, "keys") {
        Some(Value::List(keys)) => keys,
        _ => {
            return Err(ScriptError::new(
                ErrorKind::Type,
                "keyframes() record needs a 'keys' list of [time_seconds, vec3] or [time_seconds, vec3, easing]",
                Some(span),
            ))
        }
    };
    let mut out = Vec::new();
    for key in keys {
        let parts =
            match key {
                Value::List(parts) if parts.len() == 2 || parts.len() == 3 => parts,
                _ => return Err(ScriptError::new(
                    ErrorKind::Type,
                    "each keyframe must be [time_seconds, vec3] or [time_seconds, vec3, easing]",
                    Some(span),
                )),
            };
        let time = match &parts[0] {
            Value::Duration(s) => *s,
            other => num(other, "keyframe time", span)?,
        };
        let easing = if parts.len() == 3 {
            let name = string(&parts[2], "keyframe easing", span)?;
            match name.to_lowercase().as_str() {
                "linear" => json!("Linear"),
                "step" => json!("Step"),
                "smoothstep" => json!("Smoothstep"),
                "cubic" => json!("Cubic"),
                other => {
                    return Err(ScriptError::new(
                        ErrorKind::Type,
                        format!("unknown keyframe easing '{other}'"),
                        Some(span),
                    ))
                }
            }
        } else {
            json!("Linear")
        };
        out.push(json!({
            "time": time,
            "value": vec3_json(&parts[1], "keyframe value", span)?,
            "easing": easing,
        }));
    }
    Ok(json!({
        "type": "setTrackKeys",
        "target": target,
        "property": property,
        "keys": out,
        "loop_mode": loop_mode_json(map, span)?,
    }))
}

// ---- Wave 12 animation record -> JSON helpers -------------------------

fn anim_value_json(value: &Value, span: Span) -> ScriptResult<Json> {
    Ok(match value {
        Value::Number(n) => json!({"Scalar": n}),
        Value::Vec3(v) => json!({"Vec3": v}),
        Value::Quat(q) => json!({"Quat": q}),
        Value::Color(c) => json!({"Color": c}),
        Value::Bool(b) => json!({"Bool": b}),
        Value::String(s) => json!({"Discrete": s}),
        Value::Angle(d) => json!({"Scalar": d}),
        other => {
            return Err(ScriptError::new(
                ErrorKind::Type,
                format!(
                    "animation key value must be number/vec3/quat/color/bool/string, got {}",
                    other.type_name()
                ),
                Some(span),
            ))
        }
    })
}

fn anim_enum_json(
    map: &BTreeMap<String, Value>,
    key: &str,
    default: &str,
    allowed: &[(&str, &str)],
    span: Span,
) -> ScriptResult<Json> {
    let raw = opt_str(map, key, default, span)?;
    let normalized = raw.to_lowercase().replace('-', "_");
    for (name, json_name) in allowed {
        if normalized == *name {
            return Ok(json!(json_name));
        }
    }
    Err(ScriptError::new(
        ErrorKind::Type,
        format!(
            "unknown {key} '{raw}' (expected one of: {})",
            allowed
                .iter()
                .map(|(n, _)| *n)
                .collect::<Vec<_>>()
                .join(", ")
        ),
        Some(span),
    ))
}

fn anim_track_json(map: &BTreeMap<String, Value>, span: Span) -> ScriptResult<Json> {
    let keys = match field(map, "keys") {
        Some(Value::List(keys)) => keys,
        _ => return Err(ScriptError::new(
            ErrorKind::Type,
            "anim_track() record needs a 'keys' list of [time_seconds, value] pairs or key records",
            Some(span),
        )),
    };
    let mut out = Vec::new();
    for key in keys {
        match key {
            Value::List(parts) if parts.len() == 2 || parts.len() == 3 => {
                let time = match &parts[0] {
                    Value::Duration(s) => *s,
                    other => num(other, "key time", span)?,
                };
                let mut entry = json!({
                    "time": time,
                    "value": anim_value_json(&parts[1], span)?,
                });
                if parts.len() == 3 {
                    let interp = string(&parts[2], "key interpolation", span)?;
                    entry["interpolation"] = json!(match interp.to_lowercase().as_str() {
                        "stepped" | "step" => "Stepped",
                        "linear" => "Linear",
                        "cubic" => "Cubic",
                        "bezier" => "Bezier",
                        other => {
                            return Err(ScriptError::new(
                                ErrorKind::Type,
                                format!("unknown interpolation '{other}'"),
                                Some(span),
                            ));
                        }
                    });
                }
                out.push(entry);
            }
            Value::Record(key_map) => {
                out.push(json!({
                    "id": opt_str(key_map, "id", "", span)?,
                    "time": opt_num(key_map, "time", 0.0, span)?,
                    "value": match field(key_map, "value") {
                        Some(v) => anim_value_json(v, span)?,
                        None => return Err(ScriptError::new(
                            ErrorKind::Type,
                            "animation key record needs a 'value' field",
                            Some(span),
                        )),
                    },
                    "interpolation": anim_enum_json(key_map, "interpolation", "linear", &[
                        ("stepped", "Stepped"), ("step", "Stepped"),
                        ("linear", "Linear"), ("cubic", "Cubic"), ("bezier", "Bezier"),
                    ], span)?,
                    "tangent_mode": anim_enum_json(key_map, "tangent_mode", "auto", &[
                        ("auto", "Auto"), ("aligned", "Aligned"),
                        ("broken", "Broken"), ("flat", "Flat"),
                    ], span)?,
                }));
            }
            _ => {
                return Err(ScriptError::new(
                    ErrorKind::Type,
                    "each animation key must be [time_seconds, value] or a key record",
                    Some(span),
                ))
            }
        }
    }
    Ok(json!({
        "id": opt_str(map, "id", "", span)?,
        "name": opt_str(map, "name", "", span)?,
        "target": req_str(map, "target", "anim_track", span)?,
        "keys": out,
        "pre_infinity": anim_enum_json(map, "pre_infinity", "constant", &[
            ("constant", "Constant"), ("linear", "Linear"), ("cycle", "Cycle"),
            ("cycle_offset", "CycleOffset"), ("oscillate", "Oscillate"),
        ], span)?,
        "post_infinity": anim_enum_json(map, "post_infinity", "constant", &[
            ("constant", "Constant"), ("linear", "Linear"), ("cycle", "Cycle"),
            ("cycle_offset", "CycleOffset"), ("oscillate", "Oscillate"),
        ], span)?,
        "muted": opt_bool(map, "muted", false, span)?,
    }))
}

fn anim_clip_json(map: &BTreeMap<String, Value>, span: Span) -> ScriptResult<Json> {
    let tracks = match field(map, "tracks") {
        Some(Value::List(tracks)) => {
            let mut out = Vec::new();
            for track in tracks {
                let track_map = record(track, "clip track", span)?;
                out.push(anim_track_json(track_map, span)?);
            }
            out
        }
        _ => Vec::new(),
    };
    Ok(json!({
        "id": req_str(map, "id", "anim_clip", span)?,
        "name": opt_str(map, "name", "", span)?,
        "owner": opt_str(map, "owner", "", span)?,
        "start_frame": opt_frame(map, "start_frame", 0, span)?,
        "end_frame": opt_frame(map, "start_frame", 0, span)?
            + opt_frame(map, "duration_frames", 30, span)?,
        "loop_mode": loop_mode_json(map, span)?,
        "tracks": tracks,
    }))
}

fn anim_strip_json(map: &BTreeMap<String, Value>, span: Span) -> ScriptResult<Json> {
    Ok(json!({
        "id": req_str(map, "id", "anim_strip", span)?,
        "clip_id": req_str(map, "clip", "anim_strip", span)?,
        "start_frame": opt_frame(map, "start_frame", 0, span)?,
        "duration_frames": opt_frame(map, "duration_frames", 30, span)?,
        "offset_frames": opt_num(map, "offset_frames", 0.0, span)? as i64,
        "speed": opt_num(map, "speed", 1.0, span)?,
        "reverse": opt_bool(map, "reverse", false, span)?,
        "blend_in_frames": opt_frame(map, "blend_in_frames", 0, span)?,
        "blend_out_frames": opt_frame(map, "blend_out_frames", 0, span)?,
        "weight": opt_num(map, "weight", 1.0, span)?,
        "muted": opt_bool(map, "muted", false, span)?,
    }))
}

fn anim_parameters_json(map: &BTreeMap<String, Value>, span: Span) -> ScriptResult<Json> {
    let parameters = match field(map, "parameters") {
        Some(Value::List(parameters)) => parameters,
        _ => return Ok(json!([])),
    };
    let mut out = Vec::new();
    for parameter in parameters {
        let parameter_map = record(parameter, "parameter", span)?;
        let keys = match field(parameter_map, "keys") {
            Some(Value::List(keys)) => {
                let mut out = Vec::new();
                for key in keys {
                    match key {
                        Value::List(parts) if parts.len() == 2 => out.push(json!({
                            "frame": frame_num(num(&parts[0], "parameter key frame", span)?, "frame", span)?,
                            "value": num(&parts[1], "parameter key value", span)?,
                        })),
                        _ => {
                            return Err(ScriptError::new(
                                ErrorKind::Type,
                                "parameter keys must be [frame, value] pairs",
                                Some(span),
                            ))
                        }
                    }
                }
                out
            }
            _ => Vec::new(),
        };
        let trigger_frames = match field(parameter_map, "trigger_frames") {
            Some(Value::List(frames)) => {
                let mut out = Vec::new();
                for frame in frames {
                    out.push(json!(frame_num(
                        num(frame, "trigger frame", span)?,
                        "frame",
                        span
                    )?));
                }
                out
            }
            _ => Vec::new(),
        };
        out.push(json!({
            "name": req_str(parameter_map, "name", "state_machine parameter", span)?,
            "kind": anim_enum_json(parameter_map, "kind", "float", &[
                ("float", "Float"), ("bool", "Bool"), ("trigger", "Trigger"),
            ], span)?,
            "default_value": opt_num(parameter_map, "default", 0.0, span)?,
            "keys": keys,
            "trigger_frames": trigger_frames,
        }));
    }
    Ok(Json::Array(out))
}

fn state_machine_json(map: &BTreeMap<String, Value>, span: Span) -> ScriptResult<Json> {
    let states = match field(map, "states") {
        Some(Value::List(states)) => states,
        _ => {
            return Err(ScriptError::new(
                ErrorKind::Type,
                "state_machine() record needs a 'states' list",
                Some(span),
            ))
        }
    };
    let mut state_out = Vec::new();
    for state in states {
        let state_map = record(state, "state", span)?;
        let blend_tree = match field(state_map, "blend_tree") {
            Some(Value::Record(tree_map)) => {
                let children =
                    match field(tree_map, "children") {
                        Some(Value::List(children)) => {
                            let mut out = Vec::new();
                            for child in children {
                                match child {
                                    Value::List(parts) if parts.len() == 2 => out.push(json!({
                                        "clip": string(&parts[0], "blend child clip", span)?,
                                        "threshold": num(&parts[1], "blend child threshold", span)?,
                                    })),
                                    Value::Record(child_map) => out.push(json!({
                                        "clip": req_str(child_map, "clip", "blend child", span)?,
                                        "threshold": opt_num(child_map, "threshold", 0.0, span)?,
                                    })),
                                    _ => return Err(ScriptError::new(
                                        ErrorKind::Type,
                                        "blend children must be [clip, threshold] pairs or records",
                                        Some(span),
                                    )),
                                }
                            }
                            out
                        }
                        _ => Vec::new(),
                    };
                json!({
                    "parameter": req_str(tree_map, "parameter", "blend_tree", span)?,
                    "children": children,
                })
            }
            _ => Json::Null,
        };
        state_out.push(json!({
            "id": req_str(state_map, "id", "state", span)?,
            "clip": field(state_map, "clip")
                .map(|v| string(v, "field 'clip'", span))
                .transpose()?,
            "blend_tree": blend_tree,
            "speed": opt_num(state_map, "speed", 1.0, span)?,
            "loop_mode": loop_mode_json(state_map, span)?,
            "x": opt_num(state_map, "x", 0.0, span)?,
            "y": opt_num(state_map, "y", 0.0, span)?,
        }));
    }
    let transitions = match field(map, "transitions") {
        Some(Value::List(transitions)) => transitions,
        _ => {
            return Ok(json!({
                "id": req_str(map, "id", "state_machine", span)?,
                "name": opt_str(map, "name", "", span)?,
                "character": field(map, "character")
                    .map(|v| string(v, "field 'character'", span))
                    .transpose()?,
                "entry": req_str(map, "entry", "state_machine", span)?,
                "states": state_out,
                "transitions": [],
            }))
        }
    };
    let mut transition_out = Vec::new();
    for transition in transitions {
        let transition_map = record(transition, "transition", span)?;
        let conditions = match field(transition_map, "conditions") {
            Some(Value::List(conditions)) => {
                let mut out = Vec::new();
                for condition in conditions {
                    let condition_map = record(condition, "condition", span)?;
                    out.push(json!({
                        "parameter": req_str(condition_map, "parameter", "condition", span)?,
                        "op": anim_enum_json(condition_map, "op", "greater", &[
                            ("greater", "Greater"), ("less", "Less"),
                            ("equal", "Equal"), ("not_equal", "NotEqual"),
                            ("is_true", "True"), ("true", "True"),
                            ("is_false", "False"), ("false", "False"),
                            ("triggered", "Triggered"),
                        ], span)?,
                        "value": opt_num(condition_map, "value", 0.0, span)?,
                    }));
                }
                out
            }
            _ => Vec::new(),
        };
        transition_out.push(json!({
            "from": field(transition_map, "from")
                .map(|v| string(v, "field 'from'", span))
                .transpose()?,
            "to": req_str(transition_map, "to", "transition", span)?,
            "conditions": conditions,
            "duration_frames": opt_frame(transition_map, "blend_frames", 10, span)?,
            "exit_time": field(transition_map, "exit_time")
                .map(|v| num(v, "field 'exit_time'", span))
                .transpose()?,
            "interruptible": opt_bool(transition_map, "interruptible", true, span)?,
        }));
    }
    Ok(json!({
        "id": req_str(map, "id", "state_machine", span)?,
        "name": opt_str(map, "name", "", span)?,
        "character": field(map, "character")
            .map(|v| string(v, "field 'character'", span))
            .transpose()?,
        "entry": req_str(map, "entry", "state_machine", span)?,
        "states": state_out,
        "transitions": transition_out,
    }))
}
