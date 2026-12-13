//! Phase C registration: pack_stdlib (B03) exposed as script
//! builtins. New file only; coordinator declares the module and
//! routes `call_builtin` fallthrough here in integration.
//! Every name is collision-checked against `builtin_names()`
//! by `builtin_pack_registry::validate_catalog`. All functions
//! are pure and deterministic (seeded randomness only), so no
//! capability grant is required.

use crate::pack_stdlib as stdlib;
use crate::{ErrorKind, ScriptError, ScriptResult, Span, Value};
use std::collections::BTreeMap;

pub(crate) fn arity(
    name: &str,
    args: &[Value],
    expected: &str,
    ok: bool,
    span: Span,
) -> ScriptResult<()> {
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

pub(crate) fn num(value: &Value, what: &str, span: Span) -> ScriptResult<f64> {
    match value {
        Value::Number(n) if n.is_finite() => Ok(*n),
        Value::Number(_) => Err(ScriptError::new(
            ErrorKind::Type,
            format!("{what} must be a finite number"),
            Some(span),
        )),
        Value::Duration(n) | Value::Angle(n) => Ok(*n),
        other => Err(ScriptError::new(
            ErrorKind::Type,
            format!("{what} must be a number, got {}", other.type_name()),
            Some(span),
        )),
    }
}

pub(crate) fn uint(value: &Value, what: &str, span: Span) -> ScriptResult<u64> {
    let n = num(value, what, span)?;
    if n < 0.0 || n.fract() != 0.0 || n > 9_007_199_254_740_992.0 {
        return Err(ScriptError::new(
            ErrorKind::Type,
            format!("{what} must be a non-negative whole number, got {n}"),
            Some(span),
        ));
    }
    Ok(n as u64)
}

pub(crate) fn string(value: &Value, what: &str, span: Span) -> ScriptResult<String> {
    match value {
        Value::String(s) => Ok(s.clone()),
        other => Err(ScriptError::new(
            ErrorKind::Type,
            format!("{what} must be a string, got {}", other.type_name()),
            Some(span),
        )),
    }
}

pub(crate) fn vec3(value: &Value, what: &str, span: Span) -> ScriptResult<[f64; 3]> {
    match value {
        Value::Vec3(v) => Ok(*v),
        Value::List(items) if items.len() == 3 => Ok([
            num(&items[0], what, span)?,
            num(&items[1], what, span)?,
            num(&items[2], what, span)?,
        ]),
        other => Err(ScriptError::new(
            ErrorKind::Type,
            format!("{what} must be a vec3, got {}", other.type_name()),
            Some(span),
        )),
    }
}

pub(crate) fn color(value: &Value, what: &str, span: Span) -> ScriptResult<[f64; 4]> {
    match value {
        Value::Color(c) => Ok(*c),
        Value::String(s) => stdlib::parse_hex_color(s).ok_or_else(|| {
            ScriptError::new(
                ErrorKind::Type,
                format!("{what}: '{s}' is not a #rrggbb color"),
                Some(span),
            )
        }),
        Value::List(items) if items.len() == 3 || items.len() == 4 => {
            let mut c = [0.0, 0.0, 0.0, 1.0];
            for (i, item) in items.iter().enumerate() {
                c[i] = num(item, what, span)?;
            }
            Ok(c)
        }
        other => Err(ScriptError::new(
            ErrorKind::Type,
            format!("{what} must be a color, got {}", other.type_name()),
            Some(span),
        )),
    }
}

pub(crate) fn list_nums(value: &Value, what: &str, span: Span) -> ScriptResult<Vec<f64>> {
    match value {
        Value::List(items) => items.iter().map(|v| num(v, what, span)).collect(),
        other => Err(ScriptError::new(
            ErrorKind::Type,
            format!(
                "{what} must be a list of numbers, got {}",
                other.type_name()
            ),
            Some(span),
        )),
    }
}

pub(crate) fn list_strs(value: &Value, what: &str, span: Span) -> ScriptResult<Vec<String>> {
    match value {
        Value::List(items) => items.iter().map(|v| string(v, what, span)).collect(),
        other => Err(ScriptError::new(
            ErrorKind::Type,
            format!(
                "{what} must be a list of strings, got {}",
                other.type_name()
            ),
            Some(span),
        )),
    }
}

pub(crate) fn record(pairs: Vec<(&str, Value)>) -> Value {
    Value::Record(
        pairs
            .into_iter()
            .map(|(k, v)| (k.to_string(), v))
            .collect::<BTreeMap<_, _>>(),
    )
}

pub(crate) fn opt_num(value: Option<f64>) -> Value {
    value.map_or(Value::Null, Value::Number)
}

fn type_err(message: String, span: Span) -> ScriptError {
    ScriptError::new(ErrorKind::Type, message, Some(span))
}

/// Dispatch one stdlib pack builtin. `None` = not ours; the
/// caller falls through to the core builtin table / Name error.
pub fn dispatch_stdlib(name: &str, args: &[Value], span: Span) -> Option<ScriptResult<Value>> {
    let result = (|| -> ScriptResult<Option<Value>> {
        Ok(Some(match name {
            // -- math extras (B03) --
            "inverse_lerp" => {
                arity(name, args, "3", args.len() == 3, span)?;
                opt_num(stdlib::inverse_lerp(
                    num(&args[0], "a", span)?,
                    num(&args[1], "b", span)?,
                    num(&args[2], "x", span)?,
                ))
            }
            "remap" => {
                arity(name, args, "5", args.len() == 5, span)?;
                opt_num(stdlib::remap(
                    num(&args[0], "x", span)?,
                    num(&args[1], "in_lo", span)?,
                    num(&args[2], "in_hi", span)?,
                    num(&args[3], "out_lo", span)?,
                    num(&args[4], "out_hi", span)?,
                ))
            }
            "smootherstep" => {
                arity(name, args, "3", args.len() == 3, span)?;
                Value::Number(stdlib::smootherstep(
                    num(&args[0], "edge0", span)?,
                    num(&args[1], "edge1", span)?,
                    num(&args[2], "x", span)?,
                ))
            }
            "sign" => {
                arity(name, args, "1", args.len() == 1, span)?;
                Value::Number(stdlib::sign(num(&args[0], "x", span)?))
            }
            "mod_euclid" => {
                arity(name, args, "2", args.len() == 2, span)?;
                opt_num(stdlib::mod_euclid(
                    num(&args[0], "a", span)?,
                    num(&args[1], "b", span)?,
                ))
            }
            "wrap_degrees" => {
                arity(name, args, "1", args.len() == 1, span)?;
                Value::Number(stdlib::wrap_degrees(num(&args[0], "deg", span)?))
            }
            "lerp_angle" => {
                arity(name, args, "3", args.len() == 3, span)?;
                Value::Number(stdlib::lerp_angle_deg(
                    num(&args[0], "a", span)?,
                    num(&args[1], "b", span)?,
                    num(&args[2], "t", span)?,
                ))
            }
            "round_to" => {
                arity(name, args, "2", args.len() == 2, span)?;
                let places = num(&args[1], "places", span)?;
                if places.fract() != 0.0 || !(-9.0..=15.0).contains(&places) {
                    return Err(type_err(
                        "places must be an integer in -9..=15".into(),
                        span,
                    ));
                }
                Value::Number(stdlib::round_to(num(&args[0], "x", span)?, places as i32))
            }
            "approx_eq" => {
                arity(name, args, "2 or 3", (2..=3).contains(&args.len()), span)?;
                let eps = if args.len() == 3 {
                    num(&args[2], "eps", span)?
                } else {
                    1e-9
                };
                Value::Bool(stdlib::approx_eq(
                    num(&args[0], "a", span)?,
                    num(&args[1], "b", span)?,
                    eps,
                ))
            }
            // -- vec3 extras --
            "vec3_add" | "vec3_sub" | "vec3_cross" => {
                arity(name, args, "2", args.len() == 2, span)?;
                let a = vec3(&args[0], "a", span)?;
                let b = vec3(&args[1], "b", span)?;
                Value::Vec3(match name {
                    "vec3_add" => stdlib::vec3_add(a, b),
                    "vec3_sub" => stdlib::vec3_sub(a, b),
                    _ => stdlib::vec3_cross(a, b),
                })
            }
            "vec3_scale" => {
                arity(name, args, "2", args.len() == 2, span)?;
                Value::Vec3(stdlib::vec3_scale(
                    vec3(&args[0], "v", span)?,
                    num(&args[1], "s", span)?,
                ))
            }
            "vec3_lerp" => {
                arity(name, args, "3", args.len() == 3, span)?;
                Value::Vec3(stdlib::vec3_lerp(
                    vec3(&args[0], "a", span)?,
                    vec3(&args[1], "b", span)?,
                    num(&args[2], "t", span)?,
                ))
            }
            "vec3_normalize" => {
                arity(name, args, "1", args.len() == 1, span)?;
                stdlib::vec3_normalize(vec3(&args[0], "v", span)?).map_or(Value::Null, Value::Vec3)
            }
            // -- easing / seeded random / noise --
            "easing_eval" => {
                arity(name, args, "2", args.len() == 2, span)?;
                let curve = string(&args[0], "curve", span)?;
                let easing = stdlib::Easing::from_name(&curve).ok_or_else(|| {
                    type_err(
                        format!("unknown easing '{curve}'; see easing_names()"),
                        span,
                    )
                })?;
                Value::Number(easing.eval(num(&args[1], "t", span)?))
            }
            "easing_names" => {
                arity(name, args, "0", args.is_empty(), span)?;
                Value::List(
                    stdlib::Easing::all()
                        .iter()
                        .map(|e| Value::String(e.name().to_string()))
                        .collect(),
                )
            }
            "cubic_bezier" => {
                arity(name, args, "5", args.len() == 5, span)?;
                Value::Number(stdlib::cubic_bezier_ease(
                    num(&args[0], "x1", span)?,
                    num(&args[1], "y1", span)?,
                    num(&args[2], "x2", span)?,
                    num(&args[3], "y2", span)?,
                    num(&args[4], "t", span)?,
                ))
            }
            "random_at" => {
                arity(name, args, "2", args.len() == 2, span)?;
                Value::Number(stdlib::random_at(
                    uint(&args[0], "seed", span)?,
                    uint(&args[1], "index", span)?,
                ))
            }
            "random_stream" => {
                arity(name, args, "2", args.len() == 2, span)?;
                let count = uint(&args[1], "count", span)?;
                if count > 100_000 {
                    return Err(type_err("count must be <= 100000".into(), span));
                }
                let mut rng = stdlib::Rng::new(uint(&args[0], "seed", span)?);
                Value::List((0..count).map(|_| Value::Number(rng.next_f64())).collect())
            }
            "noise2d" => {
                arity(name, args, "3", args.len() == 3, span)?;
                Value::Number(stdlib::value_noise_2d(
                    uint(&args[0], "seed", span)?,
                    num(&args[1], "x", span)?,
                    num(&args[2], "y", span)?,
                ))
            }
            "fbm2d" => {
                arity(name, args, "3 or 4", (3..=4).contains(&args.len()), span)?;
                let octaves = if args.len() == 4 {
                    uint(&args[3], "octaves", span)?.min(12) as u32
                } else {
                    4
                };
                Value::Number(stdlib::fbm_2d(
                    uint(&args[0], "seed", span)?,
                    num(&args[1], "x", span)?,
                    num(&args[2], "y", span)?,
                    octaves,
                ))
            }
            // -- strings (Unicode scalar safe) --
            "char_count" => {
                arity(name, args, "1", args.len() == 1, span)?;
                Value::Number(stdlib::char_count(&string(&args[0], "s", span)?) as f64)
            }
            "substring_chars" => {
                arity(name, args, "3", args.len() == 3, span)?;
                Value::String(stdlib::substring_chars(
                    &string(&args[0], "s", span)?,
                    uint(&args[1], "start", span)? as usize,
                    uint(&args[2], "len", span)? as usize,
                ))
            }
            "repeat_str" => {
                arity(name, args, "2", args.len() == 2, span)?;
                let s = string(&args[0], "s", span)?;
                let n = uint(&args[1], "n", span)? as usize;
                Value::String(stdlib::repeat_str(&s, n, 1_000_000).map_err(|e| type_err(e, span))?)
            }
            "pad_start" | "pad_end" => {
                arity(name, args, "2 or 3", (2..=3).contains(&args.len()), span)?;
                let s = string(&args[0], "s", span)?;
                let width = (uint(&args[1], "width", span)? as usize).min(10_000);
                let pad = if args.len() == 3 {
                    string(&args[2], "pad", span)?.chars().next().unwrap_or(' ')
                } else {
                    ' '
                };
                Value::String(if name == "pad_start" {
                    stdlib::pad_start(&s, width, pad)
                } else {
                    stdlib::pad_end(&s, width, pad)
                })
            }
            "slugify" => {
                arity(name, args, "1", args.len() == 1, span)?;
                Value::String(stdlib::slugify(&string(&args[0], "s", span)?))
            }
            "wrap_text" => {
                arity(name, args, "2", args.len() == 2, span)?;
                let width = (uint(&args[1], "width", span)? as usize).clamp(1, 10_000);
                Value::List(
                    stdlib::wrap_text(&string(&args[0], "s", span)?, width)
                        .into_iter()
                        .map(Value::String)
                        .collect(),
                )
            }
            // -- collections --
            "sum_list" => {
                arity(name, args, "1", args.len() == 1, span)?;
                Value::Number(stdlib::sum_f64(&list_nums(&args[0], "xs", span)?))
            }
            "mean_list" => {
                arity(name, args, "1", args.len() == 1, span)?;
                opt_num(stdlib::mean_f64(&list_nums(&args[0], "xs", span)?))
            }
            "median_list" => {
                arity(name, args, "1", args.len() == 1, span)?;
                opt_num(stdlib::median_f64(&list_nums(&args[0], "xs", span)?))
            }
            "min_max_list" => {
                arity(name, args, "1", args.len() == 1, span)?;
                match stdlib::min_max_f64(&list_nums(&args[0], "xs", span)?) {
                    Some((lo, hi)) => {
                        record(vec![("min", Value::Number(lo)), ("max", Value::Number(hi))])
                    }
                    None => Value::Null,
                }
            }
            "chunk_list" => {
                arity(name, args, "2", args.len() == 2, span)?;
                let xs = match &args[0] {
                    Value::List(items) => items.clone(),
                    other => {
                        return Err(type_err(
                            format!("xs must be a list, got {}", other.type_name()),
                            span,
                        ))
                    }
                };
                let n = uint(&args[1], "n", span)? as usize;
                let chunks = stdlib::chunk(&xs, n).map_err(|e| type_err(e, span))?;
                Value::List(chunks.into_iter().map(Value::List).collect())
            }
            "frequencies" => {
                arity(name, args, "1", args.len() == 1, span)?;
                let counts = stdlib::frequencies(&list_strs(&args[0], "xs", span)?);
                Value::Record(
                    counts
                        .into_iter()
                        .map(|(k, v)| (k, Value::Number(v as f64)))
                        .collect(),
                )
            }
            "range_step" => {
                arity(name, args, "3", args.len() == 3, span)?;
                let xs = stdlib::range_step(
                    num(&args[0], "start", span)?,
                    num(&args[1], "end", span)?,
                    num(&args[2], "step", span)?,
                    100_000,
                )
                .map_err(|e| type_err(e, span))?;
                Value::List(xs.into_iter().map(Value::Number).collect())
            }
            // -- time / timecode --
            "frames_to_seconds" => {
                arity(name, args, "2", args.len() == 2, span)?;
                opt_num(stdlib::frames_to_seconds(
                    num(&args[0], "frames", span)?,
                    num(&args[1], "fps", span)?,
                ))
            }
            "seconds_to_frames" => {
                arity(name, args, "2", args.len() == 2, span)?;
                opt_num(stdlib::seconds_to_frames(
                    num(&args[0], "seconds", span)?,
                    num(&args[1], "fps", span)?,
                ))
            }
            "format_timecode" => {
                arity(name, args, "2", args.len() == 2, span)?;
                let fps = uint(&args[1], "fps", span)?;
                if fps == 0 || fps > 240 {
                    return Err(type_err("fps must be in 1..=240".into(), span));
                }
                Value::String(stdlib::format_timecode(
                    uint(&args[0], "frame", span)?,
                    fps as u32,
                ))
            }
            "parse_timecode" => {
                arity(name, args, "2", args.len() == 2, span)?;
                let fps = uint(&args[1], "fps", span)?;
                if fps == 0 || fps > 240 {
                    return Err(type_err("fps must be in 1..=240".into(), span));
                }
                opt_num(
                    stdlib::parse_timecode(&string(&args[0], "text", span)?, fps as u32)
                        .map(|f| f as f64),
                )
            }
            "format_duration_ms" => {
                arity(name, args, "1", args.len() == 1, span)?;
                Value::String(stdlib::format_duration_ms(uint(&args[0], "ms", span)?))
            }
            // -- color --
            "parse_hex_color" => {
                arity(name, args, "1", args.len() == 1, span)?;
                stdlib::parse_hex_color(&string(&args[0], "text", span)?)
                    .map_or(Value::Null, Value::Color)
            }
            "to_hex_color" => {
                arity(name, args, "1", args.len() == 1, span)?;
                Value::String(stdlib::to_hex_color(color(&args[0], "c", span)?))
            }
            "color_lerp" => {
                arity(name, args, "3", args.len() == 3, span)?;
                Value::Color(stdlib::color_lerp(
                    color(&args[0], "a", span)?,
                    color(&args[1], "b", span)?,
                    num(&args[2], "t", span)?,
                ))
            }
            "rgb_to_hsl" => {
                arity(name, args, "1", args.len() == 1, span)?;
                let (h, s, l) = stdlib::rgb_to_hsl(color(&args[0], "c", span)?);
                record(vec![
                    ("h", Value::Number(h)),
                    ("s", Value::Number(s)),
                    ("l", Value::Number(l)),
                ])
            }
            "hsl_to_rgb" => {
                arity(name, args, "3 or 4", (3..=4).contains(&args.len()), span)?;
                let a = if args.len() == 4 {
                    num(&args[3], "a", span)?
                } else {
                    1.0
                };
                Value::Color(stdlib::hsl_to_rgb(
                    num(&args[0], "h", span)?,
                    num(&args[1], "s", span)?,
                    num(&args[2], "l", span)?,
                    a,
                ))
            }
            "relative_luminance" => {
                arity(name, args, "1", args.len() == 1, span)?;
                Value::Number(stdlib::relative_luminance(color(&args[0], "c", span)?))
            }
            "contrast_ratio" => {
                arity(name, args, "2", args.len() == 2, span)?;
                Value::Number(stdlib::contrast_ratio(
                    color(&args[0], "a", span)?,
                    color(&args[1], "b", span)?,
                ))
            }
            "stdlib_modules" => {
                arity(name, args, "0", args.is_empty(), span)?;
                Value::List(
                    stdlib::stdlib_modules()
                        .into_iter()
                        .map(|(module, fns)| {
                            record(vec![
                                ("module", Value::String(module.to_string())),
                                (
                                    "functions",
                                    Value::List(
                                        fns.into_iter()
                                            .map(|f| Value::String(f.to_string()))
                                            .collect(),
                                    ),
                                ),
                            ])
                        })
                        .collect(),
                )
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
        dispatch_stdlib(name, &args, span())
            .expect("registered")
            .expect("ok")
    }
    fn n(x: f64) -> Value {
        Value::Number(x)
    }
    fn assert_num(v: Value, expected: f64) {
        match v {
            Value::Number(x) => assert!((x - expected).abs() < 1e-9, "{x} != {expected}"),
            other => panic!("expected number {expected}, got {other:?}"),
        }
    }
    fn assert_null(v: Value) {
        assert!(matches!(v, Value::Null), "{v:?}");
    }
    fn assert_str(v: Value, expected: &str) {
        match v {
            Value::String(x) => assert_eq!(x, expected),
            other => panic!("expected string {expected}, got {other:?}"),
        }
    }

    #[test]
    fn math_extras() {
        assert_num(call("inverse_lerp", vec![n(0.0), n(10.0), n(2.5)]), 0.25);
        assert_null(call("inverse_lerp", vec![n(1.0), n(1.0), n(1.0)]));
        assert_num(
            call("remap", vec![n(5.0), n(0.0), n(10.0), n(0.0), n(100.0)]),
            50.0,
        );
        assert_num(call("sign", vec![n(-3.0)]), -1.0);
        assert_num(call("mod_euclid", vec![n(-1.0), n(3.0)]), 2.0);
        assert_num(call("round_to", vec![n(1.2345), n(2.0)]), 1.23);
        assert!(matches!(
            call("approx_eq", vec![n(1.0), n(1.0)]),
            Value::Bool(true)
        ));
    }

    #[test]
    fn vec_and_easing() {
        let a = Value::Vec3([1.0, 0.0, 0.0]);
        let b = Value::Vec3([0.0, 1.0, 0.0]);
        assert!(matches!(
            call("vec3_cross", vec![a, b]),
            Value::Vec3([0.0, 0.0, 1.0])
        ));
        assert_null(call("vec3_normalize", vec![Value::Vec3([0.0, 0.0, 0.0])]));
        assert_num(
            call("easing_eval", vec![Value::String("linear".into()), n(0.5)]),
            0.5,
        );
        assert!(dispatch_stdlib(
            "easing_eval",
            &[Value::String("nope".into()), n(0.5)],
            span()
        )
        .expect("registered")
        .is_err());
    }

    #[test]
    fn deterministic_random_and_noise() {
        let a = format!("{:?}", call("random_stream", vec![n(42.0), n(4.0)]));
        let b = format!("{:?}", call("random_stream", vec![n(42.0), n(4.0)]));
        assert_eq!(a, b);
        let r1 = format!("{:?}", call("random_at", vec![n(7.0), n(0.0)]));
        let r2 = format!("{:?}", call("random_at", vec![n(7.0), n(0.0)]));
        assert_eq!(r1, r2);
        match call("noise2d", vec![n(1.0), n(0.5), n(0.5)]) {
            Value::Number(x) => assert!((0.0..=1.0).contains(&x)),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn strings_unicode_safe() {
        // Bangla: scalar count, not bytes.
        assert_num(
            call("char_count", vec![Value::String("দৃশ্য".into())]),
            "দৃশ্য".chars().count() as f64,
        );
        assert_str(
            call("slugify", vec![Value::String("Hello World!".into())]),
            "hello-world",
        );
        assert_str(
            call(
                "pad_start",
                vec![Value::String("7".into()), n(3.0), Value::String("0".into())],
            ),
            "007",
        );
    }

    #[test]
    fn collections_time_color() {
        let xs = Value::List(vec![n(1.0), n(2.0), n(3.0)]);
        assert_num(call("sum_list", vec![xs.clone()]), 6.0);
        assert_null(call("mean_list", vec![Value::List(vec![])]));
        let tc = call("format_timecode", vec![n(90.0), n(30.0)]);
        assert_num(call("parse_timecode", vec![tc, n(30.0)]), 90.0);
        assert_str(
            call("to_hex_color", vec![Value::String("#ff0000".into())]),
            "#ff0000",
        );
        match call(
            "contrast_ratio",
            vec![
                Value::String("#000000".into()),
                Value::String("#ffffff".into()),
            ],
        ) {
            Value::Number(x) => assert!(x > 20.0, "{x}"),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn arity_and_unknown() {
        assert!(dispatch_stdlib("sign", &[], span())
            .expect("registered")
            .is_err());
        assert!(dispatch_stdlib("not_a_builtin", &[], span()).is_none());
        assert!(
            dispatch_stdlib("sign", &[Value::String("x".into())], span())
                .expect("registered")
                .is_err()
        );
    }
}
