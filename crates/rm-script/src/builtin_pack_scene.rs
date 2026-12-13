//! Phase C registration: pack_scene / pack_types /
//! pack_sandbox / pack_compiler / pack_debug / pack_lsp /
//! pack_reactive surfaces exposed as pure script builtins
//! (B04–B20 query + validation slice). Scene-mutating host
//! effects stay with the existing edit-collecting builtins;
//! these return validated records/strings the script can pass
//! to `apply_edit` or inspect, never ambient authority.

use crate::builtin_pack_stdlib::{arity, list_strs, num, opt_num, record, string, uint};
use crate::pack_sandbox::{
    edition_features, script_runs_on, Capability, Compatibility, GrantSet, SemVer,
};
use crate::pack_scene::{
    asset_preflight, two_bone_ik, validate_id, validate_skin_weights, AssetKind, AssetRef, Curve,
    Interpolation, StateMachine,
};
use crate::{ErrorKind, ScriptError, ScriptResult, Span, Value};

fn type_err(message: String, span: Span) -> ScriptError {
    ScriptError::new(ErrorKind::Type, message, Some(span))
}

fn str_list(items: Vec<String>) -> Value {
    Value::List(items.into_iter().map(Value::String).collect())
}

fn asset_kind(name: &str, span: Span) -> ScriptResult<AssetKind> {
    Ok(match name {
        "model" => AssetKind::Model,
        "texture" => AssetKind::Texture,
        "audio" => AssetKind::Audio,
        "font" => AssetKind::Font,
        "script" => AssetKind::Script,
        "data" => AssetKind::Data,
        other => {
            return Err(type_err(
                format!("unknown asset kind '{other}' (model|texture|audio|font|script|data)"),
                span,
            ))
        }
    })
}

fn field_str(
    map: &std::collections::BTreeMap<String, Value>,
    key: &str,
    span: Span,
) -> ScriptResult<String> {
    match map.get(key) {
        Some(v) => string(v, key, span),
        None => Err(type_err(
            format!("record needs a '{key}' string field"),
            span,
        )),
    }
}

/// Dispatch one scene/tools pack builtin. `None` = not ours.
pub fn dispatch_scene(name: &str, args: &[Value], span: Span) -> Option<ScriptResult<Value>> {
    let result = (|| -> ScriptResult<Option<Value>> {
        Ok(Some(match name {
            // -- B04/B07 ids + assets --
            "validate_id" => {
                arity(name, args, "1", args.len() == 1, span)?;
                let id = string(&args[0], "id", span)?;
                match validate_id(&id) {
                    Ok(()) => record(vec![
                        ("ok", Value::Bool(true)),
                        ("id", Value::String(id)),
                        ("problems", Value::List(vec![])),
                    ]),
                    Err(problem) => record(vec![
                        ("ok", Value::Bool(false)),
                        ("id", Value::String(id)),
                        ("problems", str_list(vec![problem])),
                    ]),
                }
            }
            "asset_kind_for" => {
                arity(name, args, "1", args.len() == 1, span)?;
                let path = string(&args[0], "path", span)?;
                let ext = path.rsplit('.').next().unwrap_or("");
                AssetKind::from_extension(ext)
                    .map_or(Value::Null, |k| Value::String(k.name().to_string()))
            }
            "asset_preflight" => {
                arity(name, args, "1 or 2", (1..=2).contains(&args.len()), span)?;
                let items = match &args[0] {
                    Value::List(items) => items,
                    other => {
                        return Err(type_err(
                            format!(
                                "assets must be a list of records, got {}",
                                other.type_name()
                            ),
                            span,
                        ))
                    }
                };
                let mut assets = Vec::new();
                for item in items {
                    let map = match item {
                        Value::Record(map) => map,
                        other => {
                            return Err(type_err(
                                format!("asset must be a record, got {}", other.type_name()),
                                span,
                            ))
                        }
                    };
                    assets.push(AssetRef {
                        id: field_str(map, "id", span)?,
                        kind: asset_kind(&field_str(map, "kind", span)?, span)?,
                        content_hash: field_str(map, "content_hash", span).unwrap_or_default(),
                        license: field_str(map, "license", span).unwrap_or_default(),
                    });
                }
                let required = if args.len() == 2 {
                    list_strs(&args[1], "required_kinds", span)?
                        .iter()
                        .map(|k| asset_kind(k, span))
                        .collect::<ScriptResult<Vec<_>>>()?
                } else {
                    Vec::new()
                };
                let problems = asset_preflight(&assets, &required);
                record(vec![
                    ("ok", Value::Bool(problems.is_empty())),
                    ("count", Value::Number(assets.len() as f64)),
                    ("problems", str_list(problems)),
                ])
            }
            // -- B05 animation curve sampling --
            "curve_sample" => {
                arity(name, args, "2 or 3", (2..=3).contains(&args.len()), span)?;
                let keys = match &args[0] {
                    Value::List(items) => items,
                    other => {
                        return Err(type_err(
                            format!(
                                "keys must be a list of [frame, value], got {}",
                                other.type_name()
                            ),
                            span,
                        ))
                    }
                };
                let interp_name = if args.len() == 3 {
                    string(&args[2], "interp", span)?
                } else {
                    "linear".to_string()
                };
                let interp = match interp_name.as_str() {
                    "step" => Interpolation::Step,
                    "linear" => Interpolation::Linear,
                    "smooth" => Interpolation::Smooth,
                    "bezier" => Interpolation::Bezier,
                    other => {
                        return Err(type_err(
                            format!("unknown interp '{other}' (step|linear|smooth|bezier)"),
                            span,
                        ))
                    }
                };
                let mut curve = Curve::new();
                for key in keys {
                    let pair = match key {
                        Value::List(pair) if pair.len() == 2 => pair,
                        _ => return Err(type_err("each key must be [frame, value]".into(), span)),
                    };
                    let frame = uint(&pair[0], "key frame", span)?;
                    if frame > u32::MAX as u64 {
                        return Err(type_err("key frame too large".into(), span));
                    }
                    curve
                        .add_key(frame as u32, num(&pair[1], "key value", span)?, interp)
                        .map_err(|e| type_err(e, span))?;
                }
                opt_num(curve.sample(num(&args[1], "frame", span)?))
            }
            "state_machine_tick" => {
                arity(name, args, "4", args.len() == 4, span)?;
                // (initial, states, transitions[[from,guard,to]], current+guards record)
                let initial = string(&args[0], "initial", span)?;
                let mut machine = StateMachine::new(&initial).map_err(|e| type_err(e, span))?;
                for state in list_strs(&args[1], "states", span)? {
                    if state != initial {
                        machine.add_state(&state).map_err(|e| type_err(e, span))?;
                    }
                }
                let transitions = match &args[2] {
                    Value::List(items) => items,
                    other => {
                        return Err(type_err(
                            format!("transitions must be a list, got {}", other.type_name()),
                            span,
                        ))
                    }
                };
                for t in transitions {
                    let parts = list_strs(t, "transition [from, guard, to]", span)?;
                    if parts.len() != 3 {
                        return Err(type_err(
                            "each transition must be [from, guard, to]".into(),
                            span,
                        ));
                    }
                    machine
                        .add_transition(&parts[0], &parts[1], &parts[2])
                        .map_err(|e| type_err(e, span))?;
                }
                let ctx = match &args[3] {
                    Value::Record(map) => map,
                    other => {
                        return Err(type_err(
                            format!("context must be a record, got {}", other.type_name()),
                            span,
                        ))
                    }
                };
                let current = field_str(ctx, "current", span)?;
                let mut guards = std::collections::BTreeMap::new();
                if let Some(Value::Record(guard_map)) = ctx.get("guards") {
                    for (k, v) in guard_map {
                        guards.insert(k.clone(), v.truthy());
                    }
                }
                Value::String(machine.tick(&current, &guards))
            }
            // -- B06 rig helpers --
            "two_bone_ik" => {
                arity(name, args, "3", args.len() == 3, span)?;
                match two_bone_ik(
                    num(&args[0], "l1", span)?,
                    num(&args[1], "l2", span)?,
                    num(&args[2], "distance", span)?,
                ) {
                    Some((a, b)) => record(vec![
                        ("shoulder_deg", Value::Number(a)),
                        ("elbow_deg", Value::Number(b)),
                    ]),
                    None => Value::Null,
                }
            }
            "skin_weight_problems" => {
                arity(name, args, "1 or 2", (1..=2).contains(&args.len()), span)?;
                let max_influences = if args.len() == 2 {
                    uint(&args[1], "max_influences", span)? as usize
                } else {
                    4
                };
                let vertices = match &args[0] {
                    Value::List(items) => items,
                    other => {
                        return Err(type_err(
                            format!("vertices must be a list, got {}", other.type_name()),
                            span,
                        ))
                    }
                };
                let mut parsed: Vec<Vec<(String, f64)>> = Vec::new();
                for vertex in vertices {
                    let influences = match vertex {
                        Value::List(items) => items,
                        other => {
                            return Err(type_err(
                                format!(
                                    "vertex must be a list of [bone, weight], got {}",
                                    other.type_name()
                                ),
                                span,
                            ))
                        }
                    };
                    let mut row = Vec::new();
                    for influence in influences {
                        match influence {
                            Value::List(pair) if pair.len() == 2 => row.push((
                                string(&pair[0], "bone", span)?,
                                num(&pair[1], "weight", span)?,
                            )),
                            _ => {
                                return Err(type_err(
                                    "each influence must be [bone, weight]".into(),
                                    span,
                                ))
                            }
                        }
                    }
                    parsed.push(row);
                }
                str_list(validate_skin_weights(&parsed, max_influences))
            }
            // -- B01/B02/B18 language introspection --
            "is_keyword" => {
                arity(name, args, "1", args.len() == 1, span)?;
                Value::Bool(crate::pack_types::is_keyword(&string(
                    &args[0], "word", span,
                )?))
            }
            "is_valid_identifier" => {
                arity(name, args, "1", args.len() == 1, span)?;
                Value::Bool(crate::pack_types::is_valid_identifier(&string(
                    &args[0], "word", span,
                )?))
            }
            "diagnostic_catalog" => {
                arity(name, args, "0", args.is_empty(), span)?;
                Value::List(
                    crate::pack_types::diagnostic_catalog()
                        .into_iter()
                        .map(|d| {
                            record(vec![
                                ("code", Value::String(d.code.to_string())),
                                ("title", Value::String(d.title.to_string())),
                                ("hint", Value::String(d.hint.to_string())),
                                ("retryable", Value::Bool(d.retryable)),
                            ])
                        })
                        .collect(),
                )
            }
            "diagnostic_info" => {
                arity(name, args, "1", args.len() == 1, span)?;
                let code = string(&args[0], "code", span)?;
                match crate::pack_types::diagnostic(&code) {
                    Some(d) => record(vec![
                        ("code", Value::String(d.code.to_string())),
                        ("title", Value::String(d.title.to_string())),
                        ("hint", Value::String(d.hint.to_string())),
                        ("retryable", Value::Bool(d.retryable)),
                    ]),
                    None => Value::Null,
                }
            }
            "lint_quick_fixes" => {
                arity(name, args, "0", args.is_empty(), span)?;
                Value::List(
                    crate::pack_lsp::quick_fixes()
                        .into_iter()
                        .map(|(code, fix)| {
                            record(vec![
                                ("code", Value::String(code.to_string())),
                                ("fix", Value::String(fix.to_string())),
                            ])
                        })
                        .collect(),
                )
            }
            "format_source" => {
                arity(name, args, "1", args.len() == 1, span)?;
                let source = string(&args[0], "source", span)?;
                if source.len() > 1_000_000 {
                    return Err(type_err("source must be <= 1MB".into(), span));
                }
                Value::String(crate::pack_lsp::format_with(
                    &source,
                    &crate::pack_lsp::FormatOptions::default(),
                ))
            }
            // -- B12/B13/B20 sandbox + versions --
            "capability_check" => {
                arity(name, args, "1", args.len() == 1, span)?;
                let names = list_strs(&args[0], "capabilities", span)?;
                let mut caps = Vec::new();
                let mut unknown = Vec::new();
                for cap_name in &names {
                    match Capability::from_name(cap_name) {
                        Some(cap) => caps.push(cap),
                        None => unknown.push(cap_name.clone()),
                    }
                }
                if !unknown.is_empty() {
                    return Ok(Some(record(vec![
                        ("ok", Value::Bool(false)),
                        (
                            "problems",
                            str_list(
                                unknown
                                    .iter()
                                    .map(|u| format!("unknown capability '{u}'"))
                                    .collect(),
                            ),
                        ),
                    ])));
                }
                match GrantSet::new(&caps) {
                    Ok(_) => record(vec![
                        ("ok", Value::Bool(true)),
                        ("problems", Value::List(vec![])),
                    ]),
                    Err(problem) => record(vec![
                        ("ok", Value::Bool(false)),
                        ("problems", str_list(vec![problem])),
                    ]),
                }
            }
            "semver_parse" => {
                arity(name, args, "1", args.len() == 1, span)?;
                match SemVer::parse(&string(&args[0], "version", span)?) {
                    Some(v) => record(vec![
                        ("major", Value::Number(v.major as f64)),
                        ("minor", Value::Number(v.minor as f64)),
                        ("patch", Value::Number(v.patch as f64)),
                        ("display", Value::String(v.display())),
                    ]),
                    None => Value::Null,
                }
            }
            "script_compatibility" => {
                arity(name, args, "2", args.len() == 2, span)?;
                let script = SemVer::parse(&string(&args[0], "script_version", span)?)
                    .ok_or_else(|| type_err("script_version is not semver".into(), span))?;
                let runtime = SemVer::parse(&string(&args[1], "runtime_version", span)?)
                    .ok_or_else(|| type_err("runtime_version is not semver".into(), span))?;
                Value::String(
                    match script_runs_on(script, runtime) {
                        Compatibility::Compatible => "compatible",
                        Compatibility::DeprecatedButWorking => "deprecated_but_working",
                        Compatibility::Breaking => "breaking",
                    }
                    .to_string(),
                )
            }
            "edition_features" => {
                arity(name, args, "1", args.len() == 1, span)?;
                let edition = uint(&args[0], "edition", span)?;
                match edition_features(edition.min(u32::MAX as u64) as u32) {
                    Some(features) => {
                        str_list(features.into_iter().map(|f| f.to_string()).collect())
                    }
                    None => Value::Null,
                }
            }
            // -- B14/B19 compiler + testing introspection --
            "is_pure_builtin" => {
                arity(name, args, "1", args.len() == 1, span)?;
                Value::Bool(crate::pack_compiler::is_pure_builtin(&string(
                    &args[0], "name", span,
                )?))
            }
            "assert_approx" => {
                arity(name, args, "2 or 3", (2..=3).contains(&args.len()), span)?;
                let eps = if args.len() == 3 {
                    num(&args[2], "eps", span)?
                } else {
                    1e-9
                };
                match crate::pack_debug::assert_approx(
                    num(&args[0], "actual", span)?,
                    num(&args[1], "expected", span)?,
                    eps,
                    "assert_approx",
                ) {
                    Ok(()) => Value::Bool(true),
                    Err(message) => {
                        return Err(ScriptError::new(ErrorKind::Runtime, message, Some(span)))
                    }
                }
            }
            "compare_golden" => {
                arity(name, args, "2", args.len() == 2, span)?;
                match crate::pack_debug::compare_golden(
                    &string(&args[0], "actual", span)?,
                    &string(&args[1], "expected", span)?,
                ) {
                    Ok(()) => record(vec![
                        ("ok", Value::Bool(true)),
                        ("problems", Value::List(vec![])),
                    ]),
                    Err(problem) => record(vec![
                        ("ok", Value::Bool(false)),
                        ("problems", str_list(vec![problem])),
                    ]),
                }
            }
            _ => return Ok(None),
        }))
    })();
    result.transpose()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn span() -> Span {
        Span::new(0, 1, 1, 1)
    }
    fn call(name: &str, args: Vec<Value>) -> Value {
        dispatch_scene(name, &args, span())
            .expect("registered")
            .expect("ok")
    }
    fn s(text: &str) -> Value {
        Value::String(text.to_string())
    }
    fn n(x: f64) -> Value {
        Value::Number(x)
    }
    fn field<'a>(value: &'a Value, key: &str) -> &'a Value {
        match value {
            Value::Record(map) => map.get(key).expect("field"),
            other => panic!("not a record: {other:?}"),
        }
    }

    #[test]
    fn id_and_asset_validation() {
        assert!(matches!(
            field(&call("validate_id", vec![s("scene-1")]), "ok"),
            Value::Bool(true)
        ));
        assert!(matches!(
            field(&call("validate_id", vec![s("bad id!")]), "ok"),
            Value::Bool(false)
        ));
        assert!(
            matches!(call("asset_kind_for", vec![s("hero.glb")]), Value::String(k) if k == "model")
        );
        assert!(matches!(
            call("asset_kind_for", vec![s("hero.xyz")]),
            Value::Null
        ));
    }

    #[test]
    fn curve_and_state_machine() {
        let keys = Value::List(vec![
            Value::List(vec![n(0.0), n(0.0)]),
            Value::List(vec![n(10.0), n(100.0)]),
        ]);
        match call("curve_sample", vec![keys, n(5.0)]) {
            Value::Number(x) => assert!((x - 50.0).abs() < 1e-9),
            other => panic!("{other:?}"),
        }
        let ctx = record(vec![
            ("current", s("idle")),
            ("guards", record(vec![("go", Value::Bool(true))])),
        ]);
        let next = call(
            "state_machine_tick",
            vec![
                s("idle"),
                Value::List(vec![s("idle"), s("run")]),
                Value::List(vec![Value::List(vec![s("idle"), s("go"), s("run")])]),
                ctx,
            ],
        );
        assert!(matches!(next, Value::String(v) if v == "run"));
    }

    #[test]
    fn rig_helpers() {
        assert!(matches!(
            call("two_bone_ik", vec![n(1.0), n(1.0), n(5.0)]),
            Value::Null
        ));
        let problems = call(
            "skin_weight_problems",
            vec![Value::List(vec![Value::List(vec![Value::List(vec![
                s("hip"),
                n(0.5),
            ])])])],
        );
        match problems {
            Value::List(items) => assert!(!items.is_empty(), "weights must sum to 1"),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn sandbox_and_versions() {
        let forbidden = call("capability_check", vec![Value::List(vec![s("network")])]);
        assert!(matches!(field(&forbidden, "ok"), Value::Bool(false)));
        let fine = call(
            "capability_check",
            vec![Value::List(vec![s("query.scene"), s("write.scene")])],
        );
        assert!(matches!(field(&fine, "ok"), Value::Bool(true)));
        assert!(matches!(
            call("script_compatibility", vec![s("1.0.0"), s("1.2.0")]),
            Value::String(v) if v == "compatible"
        ));
        assert!(matches!(
            call("script_compatibility", vec![s("2.0.0"), s("1.2.0")]),
            Value::String(v) if v == "breaking"
        ));
        assert!(matches!(call("semver_parse", vec![s("1.0")]), Value::Null));
    }

    #[test]
    fn language_introspection() {
        assert!(matches!(
            call("is_keyword", vec![s("let")]),
            Value::Bool(true)
        ));
        assert!(matches!(
            call("diagnostic_info", vec![s("RMS999")]),
            Value::Null
        ));
        match call("diagnostic_catalog", vec![]) {
            Value::List(items) => assert!(items.len() >= 10),
            other => panic!("{other:?}"),
        }
        assert!(dispatch_scene("nope", &[], span()).is_none());
    }
}
