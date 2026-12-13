//! Phase C registration registry: the single catalog of pack
//! builtins (B03 stdlib + B04–B20 scene/tools query slice),
//! their signatures, and the unified dispatch entry point the
//! coordinator routes `call_builtin` fallthrough to.
//!
//! Invariants enforced by `validate_catalog` + tests:
//! - no name collides with a core builtin (`builtin_names()`),
//! - no duplicate names, every entry has signature + summary,
//! - every catalog name is dispatchable (never falls through),
//! - all entries are pure: no capability grant required, no
//!   host state, deterministic for identical arguments.

use crate::builtin_pack_scene::dispatch_scene;
use crate::builtin_pack_stdlib::dispatch_stdlib;
use crate::{ScriptResult, Span, Value};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PackBuiltin {
    pub name: &'static str,
    /// RMScript module the function belongs to (D05 surface).
    pub module: &'static str,
    /// Plan 3 workstream, e.g. "B03".
    pub workstream: &'static str,
    pub signature: &'static str,
    pub summary: &'static str,
    /// Capability required, mirroring `builtin_capability`.
    /// Pack builtins are pure, so this is always `None` today;
    /// the field exists so a future host-query pack builtin
    /// cannot register without declaring its grant.
    pub capability: Option<&'static str>,
}

const fn pure(
    name: &'static str,
    module: &'static str,
    workstream: &'static str,
    signature: &'static str,
    summary: &'static str,
) -> PackBuiltin {
    PackBuiltin {
        name,
        module,
        workstream,
        signature,
        summary,
        capability: None,
    }
}

pub const PACK_BUILTINS: &[PackBuiltin] = &[
    // B03 stdlib — math
    pure(
        "inverse_lerp",
        "studio.math",
        "B03",
        "inverse_lerp(a, b, x) -> number?",
        "Position of x between a and b; null when a == b.",
    ),
    pure(
        "remap",
        "studio.math",
        "B03",
        "remap(x, in_lo, in_hi, out_lo, out_hi) -> number?",
        "Map x from one range to another; null on empty input range.",
    ),
    pure(
        "smootherstep",
        "studio.math",
        "B03",
        "smootherstep(edge0, edge1, x) -> number",
        "Quintic smoothstep with zero first/second derivatives at edges.",
    ),
    pure(
        "sign",
        "studio.math",
        "B03",
        "sign(x) -> number",
        "-1, 0, or 1.",
    ),
    pure(
        "mod_euclid",
        "studio.math",
        "B03",
        "mod_euclid(a, b) -> number?",
        "Euclidean modulo, always non-negative; null when b == 0.",
    ),
    pure(
        "wrap_degrees",
        "studio.math",
        "B03",
        "wrap_degrees(deg) -> number",
        "Wrap an angle into [0, 360).",
    ),
    pure(
        "lerp_angle",
        "studio.math",
        "B03",
        "lerp_angle(a, b, t) -> number",
        "Shortest-arc angle interpolation in degrees.",
    ),
    pure(
        "round_to",
        "studio.math",
        "B03",
        "round_to(x, places) -> number",
        "Round to decimal places (-9..=15).",
    ),
    pure(
        "approx_eq",
        "studio.math",
        "B03",
        "approx_eq(a, b, eps?) -> bool",
        "Approximate equality within eps (default 1e-9).",
    ),
    // B03 stdlib — vec3
    pure(
        "vec3_add",
        "studio.vec3",
        "B03",
        "vec3_add(a, b) -> vec3",
        "Component-wise sum.",
    ),
    pure(
        "vec3_sub",
        "studio.vec3",
        "B03",
        "vec3_sub(a, b) -> vec3",
        "Component-wise difference.",
    ),
    pure(
        "vec3_cross",
        "studio.vec3",
        "B03",
        "vec3_cross(a, b) -> vec3",
        "Cross product.",
    ),
    pure(
        "vec3_scale",
        "studio.vec3",
        "B03",
        "vec3_scale(v, s) -> vec3",
        "Scalar multiplication.",
    ),
    pure(
        "vec3_lerp",
        "studio.vec3",
        "B03",
        "vec3_lerp(a, b, t) -> vec3",
        "Linear interpolation.",
    ),
    pure(
        "vec3_normalize",
        "studio.vec3",
        "B03",
        "vec3_normalize(v) -> vec3?",
        "Unit vector; null for the zero vector.",
    ),
    // B03 stdlib — easing / random / noise
    pure(
        "easing_eval",
        "studio.easing",
        "B03",
        "easing_eval(curve, t) -> number",
        "Evaluate a named easing curve at t in [0, 1].",
    ),
    pure(
        "easing_names",
        "studio.easing",
        "B03",
        "easing_names() -> list",
        "All easing curve names.",
    ),
    pure(
        "cubic_bezier",
        "studio.easing",
        "B03",
        "cubic_bezier(x1, y1, x2, y2, t) -> number",
        "CSS-style cubic-bezier easing.",
    ),
    pure(
        "random_at",
        "studio.random",
        "B03",
        "random_at(seed, index) -> number",
        "Deterministic seeded value in [0, 1) at an index.",
    ),
    pure(
        "random_stream",
        "studio.random",
        "B03",
        "random_stream(seed, count) -> list",
        "Deterministic seeded stream, count <= 100000.",
    ),
    pure(
        "noise2d",
        "studio.random",
        "B03",
        "noise2d(seed, x, y) -> number",
        "Seeded value noise in [0, 1].",
    ),
    pure(
        "fbm2d",
        "studio.random",
        "B03",
        "fbm2d(seed, x, y, octaves?) -> number",
        "Fractal Brownian motion over value noise.",
    ),
    // B03 stdlib — strings
    pure(
        "char_count",
        "studio.string",
        "B03",
        "char_count(s) -> number",
        "Unicode scalar count (Bangla-safe), not bytes.",
    ),
    pure(
        "substring_chars",
        "studio.string",
        "B03",
        "substring_chars(s, start, len) -> string",
        "Substring by scalar index.",
    ),
    pure(
        "repeat_str",
        "studio.string",
        "B03",
        "repeat_str(s, n) -> string",
        "Repeat, capped at 1MB.",
    ),
    pure(
        "pad_start",
        "studio.string",
        "B03",
        "pad_start(s, width, pad?) -> string",
        "Left-pad to width.",
    ),
    pure(
        "pad_end",
        "studio.string",
        "B03",
        "pad_end(s, width, pad?) -> string",
        "Right-pad to width.",
    ),
    pure(
        "slugify",
        "studio.string",
        "B03",
        "slugify(s) -> string",
        "URL-style slug.",
    ),
    pure(
        "wrap_text",
        "studio.string",
        "B03",
        "wrap_text(s, width) -> list",
        "Word-wrap into lines.",
    ),
    // B03 stdlib — collections
    pure(
        "sum_list",
        "studio.collections",
        "B03",
        "sum_list(xs) -> number",
        "Sum of a number list.",
    ),
    pure(
        "mean_list",
        "studio.collections",
        "B03",
        "mean_list(xs) -> number?",
        "Mean; null when empty.",
    ),
    pure(
        "median_list",
        "studio.collections",
        "B03",
        "median_list(xs) -> number?",
        "Median; null when empty.",
    ),
    pure(
        "min_max_list",
        "studio.collections",
        "B03",
        "min_max_list(xs) -> record?",
        "{min, max}; null when empty.",
    ),
    pure(
        "chunk_list",
        "studio.collections",
        "B03",
        "chunk_list(xs, n) -> list",
        "Split into chunks of n.",
    ),
    pure(
        "frequencies",
        "studio.collections",
        "B03",
        "frequencies(xs) -> record",
        "Count occurrences of each string.",
    ),
    pure(
        "range_step",
        "studio.collections",
        "B03",
        "range_step(start, end, step) -> list",
        "Stepped range, capped at 100000 entries.",
    ),
    // B03 stdlib — time / color / inventory
    pure(
        "frames_to_seconds",
        "studio.time",
        "B03",
        "frames_to_seconds(frames, fps) -> number?",
        "Frames to seconds; null on bad fps.",
    ),
    pure(
        "seconds_to_frames",
        "studio.time",
        "B03",
        "seconds_to_frames(seconds, fps) -> number?",
        "Seconds to frames; null on bad fps.",
    ),
    pure(
        "format_timecode",
        "studio.time",
        "B03",
        "format_timecode(frame, fps) -> string",
        "HH:MM:SS:FF timecode.",
    ),
    pure(
        "parse_timecode",
        "studio.time",
        "B03",
        "parse_timecode(text, fps) -> number?",
        "Parse HH:MM:SS:FF; null when malformed.",
    ),
    pure(
        "format_duration_ms",
        "studio.time",
        "B03",
        "format_duration_ms(ms) -> string",
        "Human duration from milliseconds.",
    ),
    pure(
        "parse_hex_color",
        "studio.color",
        "B03",
        "parse_hex_color(text) -> color?",
        "Parse #rrggbb[aa]; null when malformed.",
    ),
    pure(
        "to_hex_color",
        "studio.color",
        "B03",
        "to_hex_color(c) -> string",
        "Format as #rrggbb.",
    ),
    pure(
        "color_lerp",
        "studio.color",
        "B03",
        "color_lerp(a, b, t) -> color",
        "Linear color interpolation.",
    ),
    pure(
        "rgb_to_hsl",
        "studio.color",
        "B03",
        "rgb_to_hsl(c) -> record",
        "{h, s, l}.",
    ),
    pure(
        "hsl_to_rgb",
        "studio.color",
        "B03",
        "hsl_to_rgb(h, s, l, a?) -> color",
        "HSL to RGBA color.",
    ),
    pure(
        "relative_luminance",
        "studio.color",
        "B03",
        "relative_luminance(c) -> number",
        "WCAG relative luminance.",
    ),
    pure(
        "contrast_ratio",
        "studio.color",
        "B03",
        "contrast_ratio(a, b) -> number",
        "WCAG contrast ratio, 1..=21.",
    ),
    pure(
        "stdlib_modules",
        "studio.stdlib",
        "B03",
        "stdlib_modules() -> list",
        "Stdlib module inventory.",
    ),
    // B04–B20 scene / tools query slice
    pure(
        "validate_id",
        "studio.scene",
        "B04",
        "validate_id(id) -> record",
        "{ok, id, problems} for the stable-id rule.",
    ),
    pure(
        "asset_kind_for",
        "studio.assets",
        "B07",
        "asset_kind_for(path) -> string?",
        "Asset kind from file extension.",
    ),
    pure(
        "asset_preflight",
        "studio.assets",
        "B07",
        "asset_preflight(assets, required_kinds?) -> record",
        "Duplicate/hash/required-kind problems.",
    ),
    pure(
        "curve_sample",
        "studio.animation",
        "B05",
        "curve_sample(keys, frame, interp?) -> number?",
        "Sample [[frame, value], ...] at a frame.",
    ),
    pure(
        "state_machine_tick",
        "studio.animation",
        "B05",
        "state_machine_tick(initial, states, transitions, context) -> string",
        "One guarded transition step.",
    ),
    pure(
        "two_bone_ik",
        "studio.rigging",
        "B06",
        "two_bone_ik(l1, l2, distance) -> record?",
        "{shoulder_deg, elbow_deg}; null when unreachable.",
    ),
    pure(
        "skin_weight_problems",
        "studio.rigging",
        "B06",
        "skin_weight_problems(vertices, max_influences?) -> list",
        "Per-vertex skin-weight problems.",
    ),
    pure(
        "is_keyword",
        "studio.language",
        "B01",
        "is_keyword(word) -> bool",
        "RMScript keyword check.",
    ),
    pure(
        "is_valid_identifier",
        "studio.language",
        "B01",
        "is_valid_identifier(word) -> bool",
        "Identifier rule, Bangla names allowed.",
    ),
    pure(
        "diagnostic_catalog",
        "studio.language",
        "B02",
        "diagnostic_catalog() -> list",
        "RMS001.. diagnostic catalog.",
    ),
    pure(
        "diagnostic_info",
        "studio.language",
        "B02",
        "diagnostic_info(code) -> record?",
        "One diagnostic by code.",
    ),
    pure(
        "lint_quick_fixes",
        "studio.language",
        "B18",
        "lint_quick_fixes() -> list",
        "Linter quick-fix catalog.",
    ),
    pure(
        "format_source",
        "studio.language",
        "B18",
        "format_source(source) -> string",
        "Format RMScript source (<= 1MB).",
    ),
    pure(
        "capability_check",
        "studio.sandbox",
        "B12",
        "capability_check(names) -> record",
        "Grantable? Forbidden capabilities rejected.",
    ),
    pure(
        "semver_parse",
        "studio.packages",
        "B13",
        "semver_parse(version) -> record?",
        "{major, minor, patch, display}.",
    ),
    pure(
        "script_compatibility",
        "studio.packages",
        "B20",
        "script_compatibility(script, runtime) -> string",
        "compatible | deprecated_but_working | breaking.",
    ),
    pure(
        "edition_features",
        "studio.packages",
        "B20",
        "edition_features(edition) -> list?",
        "Features of a language edition.",
    ),
    pure(
        "is_pure_builtin",
        "studio.compiler",
        "B14",
        "is_pure_builtin(name) -> bool",
        "Optimizer purity classification.",
    ),
    pure(
        "assert_approx",
        "studio.testing",
        "B19",
        "assert_approx(actual, expected, eps?) -> bool",
        "Fail the script when not approximately equal.",
    ),
    pure(
        "compare_golden",
        "studio.testing",
        "B19",
        "compare_golden(actual, expected) -> record",
        "{ok, problems} golden comparison.",
    ),
];

pub fn pack_builtin_names() -> Vec<&'static str> {
    PACK_BUILTINS.iter().map(|entry| entry.name).collect()
}

pub fn lookup_pack_builtin(name: &str) -> Option<&'static PackBuiltin> {
    PACK_BUILTINS.iter().find(|entry| entry.name == name)
}

pub fn is_pack_builtin(name: &str) -> bool {
    lookup_pack_builtin(name).is_some()
}

/// Capability a pack builtin requires, mirroring
/// `builtins::builtin_capability` for the unified table.
pub fn pack_builtin_capability(name: &str) -> Option<&'static str> {
    lookup_pack_builtin(name).and_then(|entry| entry.capability)
}

/// Unified dispatch: stdlib pack first, then scene/tools pack.
/// `None` means the name belongs to neither pack.
pub fn dispatch_pack_builtin(
    name: &str,
    args: &[Value],
    span: Span,
) -> Option<ScriptResult<Value>> {
    dispatch_stdlib(name, args, span).or_else(|| dispatch_scene(name, args, span))
}

/// Catalog self-check for integration/CI: returns every
/// violation in stable order; empty means the catalog is
/// consistent with the core builtin table and dispatchers.
pub fn validate_catalog() -> Vec<String> {
    let mut problems = Vec::new();
    let core = crate::builtin_names();
    let mut seen: Vec<&str> = Vec::new();
    for entry in PACK_BUILTINS {
        if seen.contains(&entry.name) {
            problems.push(format!("duplicate pack builtin '{}'", entry.name));
        }
        seen.push(entry.name);
        if core.contains(&entry.name) {
            problems.push(format!(
                "pack builtin '{}' collides with a core builtin",
                entry.name
            ));
        }
        if entry.signature.is_empty() || entry.summary.is_empty() {
            problems.push(format!(
                "pack builtin '{}' lacks signature/summary",
                entry.name
            ));
        }
        if !entry.signature.starts_with(entry.name) {
            problems.push(format!(
                "pack builtin '{}' signature does not start with its name",
                entry.name
            ));
        }
        if !entry.module.starts_with("studio.") {
            problems.push(format!(
                "pack builtin '{}' module '{}' is not a studio.* module",
                entry.name, entry.module
            ));
        }
        // Dispatchability probe: wrong-arity call must still be
        // claimed by a dispatcher (Some), never fall through.
        if dispatch_pack_builtin(
            entry.name,
            &[
                Value::Null,
                Value::Null,
                Value::Null,
                Value::Null,
                Value::Null,
                Value::Null,
            ],
            Span::new(0, 0, 1, 1),
        )
        .is_none()
        {
            problems.push(format!("pack builtin '{}' is not dispatchable", entry.name));
        }
    }
    problems
}

/// Markdown reference table (D26 surface) generated from the
/// catalog so docs cannot drift from registration.
pub fn catalog_markdown() -> String {
    let mut out =
        String::from("| Function | Module | Signature | Summary |\n| --- | --- | --- | --- |\n");
    for entry in PACK_BUILTINS {
        out.push_str(&format!(
            "| `{}` | `{}` | `{}` | {} |\n",
            entry.name, entry.module, entry.signature, entry.summary
        ));
    }
    out
}

/// Completion entries (name, signature) for LSP/editor (D06/D18).
pub fn catalog_completions(prefix: &str) -> Vec<(&'static str, &'static str)> {
    PACK_BUILTINS
        .iter()
        .filter(|entry| entry.name.starts_with(prefix))
        .map(|entry| (entry.name, entry.signature))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_is_consistent() {
        let problems = validate_catalog();
        assert!(problems.is_empty(), "{problems:?}");
        assert_eq!(PACK_BUILTINS.len(), 69);
    }

    #[test]
    fn no_core_collisions() {
        for name in pack_builtin_names() {
            assert!(
                !crate::builtin_names().contains(&name),
                "{name} collides with core"
            );
        }
    }

    #[test]
    fn lookup_and_capability() {
        let entry = lookup_pack_builtin("remap").expect("remap");
        assert_eq!(entry.workstream, "B03");
        assert_eq!(pack_builtin_capability("remap"), None);
        assert!(is_pack_builtin("curve_sample"));
        assert!(!is_pack_builtin("add_scene"));
        assert!(lookup_pack_builtin("add_scene").is_none());
    }

    #[test]
    fn dispatch_routes_both_packs() {
        let span = Span::new(0, 1, 1, 1);
        let stdlib_hit = dispatch_pack_builtin("sign", &[Value::Number(-2.0)], span)
            .expect("stdlib")
            .expect("ok");
        assert!(matches!(stdlib_hit, Value::Number(x) if x == -1.0));
        let scene_hit = dispatch_pack_builtin("is_keyword", &[Value::String("fn".into())], span)
            .expect("scene")
            .expect("ok");
        assert!(matches!(scene_hit, Value::Bool(true)));
        assert!(dispatch_pack_builtin("add_scene", &[], span).is_none());
    }

    #[test]
    fn docs_and_completions_generated() {
        let md = catalog_markdown();
        assert!(md.contains("`remap`"));
        assert_eq!(md.lines().count(), PACK_BUILTINS.len() + 2);
        let completions = catalog_completions("vec3_");
        assert_eq!(completions.len(), 6);
        assert!(catalog_completions("zzz").is_empty());
    }
}
