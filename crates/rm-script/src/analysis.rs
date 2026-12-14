//! Language-server backend for RMScript (Wave 8): diagnostics,
//! document symbols, completions, hover, go-to-definition, and
//! references. Pure functions over source text — no host, no I/O —
//! so the editor bridge, CLI, and MCP tools can all share them.
//!
//! Positions are 1-based line/column with columns counting
//! Unicode scalar values, matching [`crate::Span`], so Bangla
//! identifiers and text do not skew positions.

use crate::builtins;
use crate::lexer::{Lexer, Token, TokenKind};
use crate::parser::{self, Expr, ExprKind, PathSeg, Stmt, StmtKind, StrSegment};
use crate::{ErrorKind, Span};
use std::collections::BTreeSet;

/// One diagnostic. `severity` is `"error"` or `"warning"`;
/// `code` is a stable `rmscript.*` identifier for tooling.
#[derive(Debug, Clone, serde::Serialize)]
pub struct Diagnostic {
    pub code: String,
    pub message: String,
    pub span: Span,
    pub severity: String,
    pub suggestion: Option<String>,
}

/// One document symbol (function declaration or top-level let).
#[derive(Debug, Clone, serde::Serialize)]
pub struct Symbol {
    pub name: String,
    pub kind: String,
    pub span: Span,
    pub detail: String,
}

/// One completion candidate. `kind` is `"keyword"`, `"function"`,
/// or `"variable"`.
#[derive(Debug, Clone, serde::Serialize)]
pub struct Completion {
    pub label: String,
    pub kind: String,
    pub detail: String,
}

const KEYWORDS: &[&str] = &[
    "let", "fn", "if", "else", "while", "for", "in", "return", "break", "continue", "true",
    "false", "null",
];

// ---- declaration collection ------------------------------------------

enum DeclKind {
    Fn {
        params: Vec<String>,
        doc: Option<String>,
    },
    Let,
}

struct Decl {
    name: String,
    kind: DeclKind,
    /// Span of the whole statement (starts at `fn` / `let`).
    stmt_span: Span,
}

/// Everything name-shaped in a program, collected recursively so
/// nested functions, lambdas, and loop variables do not produce
/// false "unknown function" diagnostics.
#[derive(Default)]
struct Names {
    /// Every callable/bound name: fn decls, lets, params, loop vars.
    bound: BTreeSet<String>,
    /// Fn/let declarations in traversal (approx. source) order.
    decls: Vec<Decl>,
}

fn collect_stmt(stmt: &Stmt, names: &mut Names) {
    match &stmt.kind {
        StmtKind::Let { name, value } => {
            names.bound.insert(name.clone());
            names.decls.push(Decl {
                name: name.clone(),
                kind: DeclKind::Let,
                stmt_span: stmt.span,
            });
            collect_expr(value, names);
        }
        StmtKind::Assign { value, .. } => collect_expr(value, names),
        StmtKind::AssignPath { path, value, .. } => {
            for seg in path {
                if let PathSeg::Index(expr) = seg {
                    collect_expr(expr, names);
                }
            }
            collect_expr(value, names);
        }
        StmtKind::FnDecl {
            name,
            params,
            body,
            doc,
        } => {
            names.bound.insert(name.clone());
            for param in params {
                names.bound.insert(param.clone());
            }
            names.decls.push(Decl {
                name: name.clone(),
                kind: DeclKind::Fn {
                    params: params.clone(),
                    doc: doc.clone(),
                },
                stmt_span: stmt.span,
            });
            for inner in body.iter() {
                collect_stmt(inner, names);
            }
        }
        StmtKind::If {
            cond,
            then,
            otherwise,
        } => {
            collect_expr(cond, names);
            for inner in then.iter().chain(otherwise.iter()) {
                collect_stmt(inner, names);
            }
        }
        StmtKind::While { cond, body } => {
            collect_expr(cond, names);
            for inner in body {
                collect_stmt(inner, names);
            }
        }
        StmtKind::For { var, iter, body } => {
            names.bound.insert(var.clone());
            collect_expr(iter, names);
            for inner in body {
                collect_stmt(inner, names);
            }
        }
        StmtKind::Return(Some(expr)) | StmtKind::Expr(expr) => collect_expr(expr, names),
        StmtKind::Block(stmts) => {
            for inner in stmts {
                collect_stmt(inner, names);
            }
        }
        StmtKind::Return(None) | StmtKind::Break | StmtKind::Continue => {}
    }
}

fn collect_expr(expr: &Expr, names: &mut Names) {
    match &expr.kind {
        ExprKind::Lambda { params, body } => {
            for param in params {
                names.bound.insert(param.clone());
            }
            for inner in body.iter() {
                collect_stmt(inner, names);
            }
        }
        ExprKind::Call(callee, args) => {
            collect_expr(callee, names);
            for arg in args {
                collect_expr(arg, names);
            }
        }
        ExprKind::Binary(left, _, right) | ExprKind::Index(left, right) => {
            collect_expr(left, names);
            collect_expr(right, names);
        }
        ExprKind::Unary(_, inner)
        | ExprKind::Field(inner, _)
        | ExprKind::OptionalField(inner, _) => collect_expr(inner, names),
        ExprKind::List(items) => {
            for item in items {
                collect_expr(item, names);
            }
        }
        ExprKind::Record(fields) => {
            for (_, value) in fields {
                collect_expr(value, names);
            }
        }
        ExprKind::Str(segments) => {
            for segment in segments {
                if let StrSegment::Expr(inner) = segment {
                    collect_expr(inner, names);
                }
            }
        }
        _ => {}
    }
}

fn collect_program(source: &str) -> Option<(Vec<Stmt>, Names)> {
    let program = parser::parse(source).ok()?;
    let mut names = Names::default();
    for stmt in &program.stmts {
        collect_stmt(stmt, &mut names);
    }
    Some((program.stmts, names))
}

/// Span of the declared name itself (editors highlight the name,
/// not the `fn`/`let` keyword the statement span starts at): the
/// first identifier token with this name at or after the statement
/// start is the binding, since the name directly follows the
/// keyword. Falls back to the statement span if lexing fails.
fn name_span(tokens: &[Token], decl: &Decl) -> Span {
    for token in tokens {
        if token.span.start < decl.stmt_span.start {
            continue;
        }
        if let TokenKind::Ident(name) = &token.kind {
            if name == &decl.name {
                return token.span;
            }
        }
    }
    decl.stmt_span
}

fn tokenize(source: &str) -> Vec<Token> {
    Lexer::new(source).tokenize().unwrap_or_default()
}

// ---- diagnostics ------------------------------------------------------

/// Diagnostics for `source`: a lex/parse error short-circuits to a
/// single error diagnostic; otherwise unknown direct function
/// calls and duplicate function declarations are warnings.
pub fn diagnostics(source: &str) -> Vec<Diagnostic> {
    let program = match parser::parse(source) {
        Ok(program) => program,
        Err(error) => {
            let code = if error.kind == ErrorKind::Lex {
                "rmscript.lex"
            } else {
                "rmscript.parse"
            };
            return vec![Diagnostic {
                code: code.to_string(),
                message: error.message,
                span: error.span.unwrap_or_else(|| Span::new(0, 0, 1, 1)),
                severity: "error".to_string(),
                suggestion: error.suggestion,
            }];
        }
    };

    let mut names = Names::default();
    for stmt in &program.stmts {
        collect_stmt(stmt, &mut names);
    }
    let tokens = tokenize(source);
    let mut out = Vec::new();

    // Duplicate fn declarations: every decl after the first with
    // the same name (nested decls included; shadowing a builtin
    // is allowed and not flagged).
    let mut seen_fns: BTreeSet<&str> = BTreeSet::new();
    for decl in &names.decls {
        if matches!(decl.kind, DeclKind::Fn { .. }) && !seen_fns.insert(decl.name.as_str()) {
            out.push(Diagnostic {
                code: "rmscript.duplicate-function".to_string(),
                message: format!("duplicate function declaration '{}'", decl.name),
                span: name_span(&tokens, decl),
                severity: "warning".to_string(),
                suggestion: None,
            });
        }
    }

    // Unknown direct calls: not a builtin and not bound anywhere
    // in the file (fn decl, let, parameter, or loop variable).
    let mut candidates: Vec<String> = builtins::all_builtin_names()
        .iter()
        .map(|name| name.to_string())
        .collect();
    candidates.extend(names.bound.iter().cloned());
    candidates.sort();
    candidates.dedup();

    let mut calls = Vec::new();
    for stmt in &program.stmts {
        parser::collect_calls_stmt(stmt, &mut calls);
    }
    for (name, span) in calls {
        if builtins::all_builtin_names().contains(&name.as_str()) || names.bound.contains(&name) {
            continue;
        }
        out.push(Diagnostic {
            code: "rmscript.unknown-function".to_string(),
            message: format!("unknown function '{name}'"),
            span,
            severity: "warning".to_string(),
            suggestion: builtins::suggest(&name, &candidates),
        });
    }

    out.sort_by_key(|d| (d.span.start, d.code.clone()));
    out
}

// ---- document symbols -------------------------------------------------

/// Symbols for the outline view: every fn declaration (nested
/// included) plus top-level let bindings, in source order. Empty
/// when the source does not parse.
pub fn document_symbols(source: &str) -> Vec<Symbol> {
    let Some((stmts, names)) = collect_program(source) else {
        return Vec::new();
    };
    let tokens = tokenize(source);
    let top_level_lets: BTreeSet<usize> = stmts
        .iter()
        .filter(|stmt| matches!(stmt.kind, StmtKind::Let { .. }))
        .map(|stmt| stmt.span.start)
        .collect();

    let mut out = Vec::new();
    for decl in &names.decls {
        match &decl.kind {
            DeclKind::Fn { params, doc } => {
                let mut detail = format!("fn {}({})", decl.name, params.join(", "));
                if let Some(first_line) = doc.as_deref().and_then(|d| d.lines().next()) {
                    let first_line = first_line.trim();
                    if !first_line.is_empty() {
                        detail.push_str(" — ");
                        detail.push_str(first_line);
                    }
                }
                out.push(Symbol {
                    name: decl.name.clone(),
                    kind: "function".to_string(),
                    span: name_span(&tokens, decl),
                    detail,
                });
            }
            DeclKind::Let if top_level_lets.contains(&decl.stmt_span.start) => {
                out.push(Symbol {
                    name: decl.name.clone(),
                    kind: "variable".to_string(),
                    span: name_span(&tokens, decl),
                    detail: format!("let {}", decl.name),
                });
            }
            DeclKind::Let => {}
        }
    }
    out
}

// ---- completions ------------------------------------------------------

/// Best-effort scan for `fn name` / `let name` declarations that
/// works even when the source does not parse (the normal state
/// mid-edit). Token-based when lexing succeeds; otherwise a plain
/// word scan over the text.
fn scan_declarations(source: &str) -> Vec<(String, &'static str, String)> {
    let mut out: Vec<(String, &'static str, String)> = Vec::new();
    let tokens = tokenize(source);
    if !tokens.is_empty() {
        for pair in tokens.windows(2) {
            if let TokenKind::Ident(name) = &pair[1].kind {
                match pair[0].kind {
                    TokenKind::Fn => {
                        out.push((name.clone(), "function", format!("fn {name}(...)")))
                    }
                    TokenKind::Let => out.push((name.clone(), "variable", format!("let {name}"))),
                    _ => {}
                }
            }
        }
        return out;
    }
    // Lexing failed (e.g. unterminated string): fall back to a
    // whitespace/punctuation word scan.
    let words: Vec<&str> = source
        .split(|c: char| !(c == '_' || c.is_alphanumeric()))
        .filter(|w| !w.is_empty())
        .collect();
    for pair in words.windows(2) {
        match pair[0] {
            "fn" => out.push((
                pair[1].to_string(),
                "function",
                format!("fn {}(...)", pair[1]),
            )),
            "let" => out.push((pair[1].to_string(), "variable", format!("let {}", pair[1]))),
            _ => {}
        }
    }
    out
}

/// Completion candidates filtered by `prefix` (case-sensitive
/// `starts_with`; empty prefix returns everything), sorted by
/// label and deduped. Local declarations shadow builtins and
/// keywords of the same name.
pub fn completions(source: &str, prefix: &str) -> Vec<Completion> {
    let mut by_label: Vec<Completion> = Vec::new();
    let mut push = |label: &str, kind: &str, detail: String| {
        if label.starts_with(prefix) && !by_label.iter().any(|c| c.label == label) {
            by_label.push(Completion {
                label: label.to_string(),
                kind: kind.to_string(),
                detail,
            });
        }
    };
    // Priority order for dedup: local decls, builtins, keywords.
    for (name, kind, detail) in scan_declarations(source) {
        push(&name, kind, detail);
    }
    for name in builtins::all_builtin_names() {
        push(
            name,
            "function",
            builtin_doc(name).unwrap_or("builtin").to_string(),
        );
    }
    for keyword in KEYWORDS {
        push(keyword, "keyword", "keyword".to_string());
    }
    by_label.sort_by(|a, b| a.label.cmp(&b.label));
    by_label
}

// ---- builtin docs -----------------------------------------------------

/// One-line documentation for every builtin, `None` for unknown
/// names. (`log` is the diagnostics log; there is no math log
/// builtin despite the duplicate entry in `builtin_names()`.)
pub fn builtin_doc(name: &str) -> Option<&'static str> {
    Some(match name {
        // Values / constructors
        "vec3" => "vec3(x, y, z) — construct a 3D vector",
        "quat" => "quat(x, y, z, w) — construct a normalized quaternion",
        "color" => "color(\"#rrggbb\") or color(r, g, b[, a]) — construct a color",
        "duration" => "duration(seconds) — construct a duration value",
        "angle" => "angle(degrees) — construct an angle value",
        // Math
        "abs" => "abs(x) — absolute value",
        "floor" => "floor(x) — round down to a whole number",
        "ceil" => "ceil(x) — round up to a whole number",
        "round" => "round(x) — round to the nearest whole number",
        "sqrt" => "sqrt(x) — square root (x must not be negative)",
        "pow" => "pow(base, exponent) — raise base to a power",
        "min" => "min(a, b) — smaller of two numbers",
        "max" => "max(a, b) — larger of two numbers",
        "clamp" => "clamp(x, lo, hi) — clamp x into [lo, hi]",
        "lerp" => "lerp(a, b, t) — interpolate numbers, vec3s, or colors",
        "smoothstep" => "smoothstep(t) or smoothstep(edge0, edge1, x) — smooth 0..1 ramp",
        "ease" => "ease(name, t) — easing curve (linear, step, smoothstep, cubic, ease_in, ease_out)",
        "sin" => "sin(x) — sine of x radians",
        "cos" => "cos(x) — cosine of x radians",
        "tan" => "tan(x) — tangent of x radians",
        "atan2" => "atan2(y, x) — angle of the vector (x, y) in radians",
        "log" => "log(value) — write a diagnostics log line",
        "import" => "import(name) — import a host-provided package module as a record (needs read capability)",
        "exp" => "exp(x) — e raised to the power x",
        "pi" => "pi() — the constant π",
        "tau" => "tau() — the constant τ (2π)",
        "radians" => "radians(angle) — convert degrees/angle to radians",
        "degrees" => "degrees(radians) — convert radians to an angle",
        "frames" => "frames(duration, fps) — frame count for a duration",
        "seconds_of" => "seconds_of(frames, fps) — duration for a frame count",
        "dot" => "dot(a, b) — dot product of two vec3s",
        "cross" => "cross(a, b) — cross product of two vec3s",
        "normalize" => "normalize(v) — unit-length vec3",
        "length" => "length(v) — vec3 magnitude, or string/list length",
        "distance" => "distance(a, b) — distance between two vec3s",
        "slerp" => "slerp(a, b, t) — interpolate two quaternions",
        "mix_color" => "mix_color(a, b, t) — blend two colors",
        "random" => "random(seed, index) — deterministic seeded value in [0, 1)",
        "noise1" => "noise1(seed, x) — deterministic 1D value noise",
        // Strings / conversion
        "str" => "str(value) — display string of a value",
        "num" => "num(value) — convert a string/bool/duration/angle to a number",
        "len" => "len(value) — length of a string, list, or record",
        "upper" => "upper(s) — uppercase a string",
        "lower" => "lower(s) — lowercase a string",
        "trim" => "trim(s) — strip surrounding whitespace",
        "split" => "split(s, separator) — split a string into a list",
        "join" => "join(list, separator) — join a list into a string",
        "contains" => "contains(s, needle) or contains(list, item) — membership test",
        "replace" => "replace(s, from, to) — replace all occurrences",
        "starts_with" => "starts_with(s, prefix) — prefix test",
        "ends_with" => "ends_with(s, suffix) — suffix test",
        "format_number" => "format_number(x, decimals) — fixed-decimal string",
        "to_json" => "to_json(value) — JSON string of a value",
        "parse_json" => "parse_json(s) — parse a JSON string into a value",
        // Collections
        "range" => "range(end) or range(start, end) — list of numbers",
        "push" => "push(list, item) — new list with item appended",
        "map" => "map(list, fn) — transform each item",
        "filter" => "filter(list, fn) — keep items where fn is truthy",
        "fold" => "fold(list, init, fn) — reduce a list to one value",
        "sort" => "sort(list) — deterministically sorted copy",
        "keys" => "keys(record) — sorted record keys",
        "values" => "values(record) — record values in key order",
        "has" => "has(record, key) — whether a record has a key",
        "get" => "get(record, key[, default]) — record lookup with fallback",
        "reverse" => "reverse(list) or reverse(s) — reversed copy",
        // Control / diagnostics
        "assert" => "assert(condition[, message]) — fail the script if falsy",
        "type_of" => "type_of(value) — type name string",
        // Host queries
        "state" => "state() — host query: project state summary",
        "scene_summary" => "scene_summary() — host query: scene summary",
        "timeline_summary" => "timeline_summary() — host query: timeline summary",
        "validate" => "validate() — host query: project validation report",
        "scene_nodes" => "scene_nodes({scene, frame}) — host query: evaluated scene graph",
        "node_query" => "node_query({tag, kind, name, layer, scene}) — host query: matching nodes",
        "scene_stats" => "scene_stats({scene, frame}) — host query: scene-graph statistics",
        "visual_validate" => "visual_validate() — host query: material/look/light validation report",
        "project_state" => "project_state() — session/project state summary (replaces deprecated state())",
        "b15_summary" | "b17_summary" | "c11_summary" | "c12_summary" | "c13_summary"
        | "d19_summary" | "e11_summary" | "e12_summary" | "e13_summary" | "f02_summary"
        | "f03_summary" | "f09_summary" | "f10_summary" | "f13_summary" | "f14_summary"
        | "g05_summary" | "g06_summary" | "g07_summary" | "g08_summary" | "g10_summary"
        | "g11_summary" | "g14_summary" | "h07_summary" | "h09_summary" | "h17_summary"
        | "h18_summary" | "h20_summary" => {
            "workstream subject summary (Wave 8; needs query capability)"
        }
        "material_presets" => "material_presets() — built-in material presets with definitions",
        "kelvin_rgb" => "kelvin_rgb(k) — color temperature Kelvin to linear RGB list",
        // Scene construction (collect typed edits)
        "set_project" => "set_project({name, width, height, fps, duration_frames}) — project settings edit",
        "add_scene" => "add_scene({id, duration_frames}) — add a scene",
        "remove_scene" => "remove_scene({index}) — remove a scene",
        "rename_scene" => "rename_scene({index, name}) — rename a scene",
        "set_scene_duration" => "set_scene_duration({index, duration_frames}) — set scene length",
        "set_transition" => "set_transition({after, kind, duration_frames, direction}) — transition after a scene",
        "add_object" => "add_object({id, kind, position, rotation, scale, color, scene}) — add a 3D object",
        "set_object_transform" => "set_object_transform({id, position, rotation, scale, scene}) — move an object",
        "set_object_color" => "set_object_color({id, color, scene}) — recolor an object",
        "set_material" => "set_material({id, metallic, roughness, emissive, scene}) — object material edit",
        "add_character" => "add_character({id, asset, position, scene}) — add a character",
        "set_character_transform" => "set_character_transform({id, position, rotation, scale, scene}) — move a character",
        "add_action" => "add_action({character, clip, start_frame, duration_frames, scene}) — character action",
        "add_dialogue" => "add_dialogue({character, text, language, start_frame, duration_frames, scene}) — dialogue line",
        "edit_dialogue" => "edit_dialogue({index, text, language, scene}) — edit a dialogue line",
        "move_dialogue" => "move_dialogue({index, start_frame, scene}) — move a dialogue line",
        "add_subtitle_cue" => "add_subtitle_cue({text, language, start_frame, end_frame, scene}) — subtitle cue",
        "set_subtitle_style" => "set_subtitle_style({font_size_px, bold, scene}) — subtitle style edit",
        "add_text_layer" => "add_text_layer({id, text, start_frame, duration_frames, scene}) — text layer",
        "add_rect_layer" => "add_rect_layer({id, start_frame, duration_frames, scene}) — rectangle layer",
        "add_image_layer" => "add_image_layer({id, asset, start_frame, duration_frames, scene}) — image layer",
        "add_audio" => "add_audio({asset, start_frame, duration_frames}) — audio track edit",
        "set_camera" => "set_camera({position, target, fov, scene}) — camera edit",
        "set_lights" => "set_lights({scene, ...}) — scene lighting edit",
        "set_look" => "set_look({...}) — project look/grade edit",
        "keyframes" => "keyframes({...}) — keyframe track edit",
        "add_marker" => "add_marker({frame, label}) — timeline marker",
        "add_region" => "add_region({start_frame, end_frame, label}) — timeline region",
        "apply_edit" => "apply_edit(edit) — apply a raw typed edit record",
        "add_node" => "add_node({name, kind, parent, position, tags, layers, scene}) — add a scene-graph node",
        "move_node" => "move_node({uid, position, rotation, scale, scene}) — set node local transform",
        "tag_node" => "tag_node({uid, tag, present, scene}) — add/remove a node tag",
        "set_node_flags" => "set_node_flags({uid, visible, selectable, locked, render_enabled, scene}) — node flags",
        "reparent_node" => "reparent_node({uid, parent, order, scene}) — reparent a node",
        "delete_node" => "delete_node({uid, cascade, scene}) — delete a node",
        "group_nodes" => "group_nodes({uids, name, scene}) — group nodes",
        "instantiate_prefab" => "instantiate_prefab({prefab, name, parent, position, overrides, scene}) — prefab instance",
        "add_scene_ref" => "add_scene_ref({name, target_scene, parent, time_offset_frames, scene}) — scene reference node",
        "add_prefab" => "add_prefab({id, nodes, dependencies}) — prefab definition",
        "set_material_preset" => "set_material_preset({id, preset, scene}) — apply a material preset to an object",
        "set_material_instance" => "set_material_instance({id, instance, scene}) — assign a material instance",
        "set_material_library" => "set_material_library({textures, materials, instances}) — project material library edit",
        "apply_lighting_preset" => "apply_lighting_preset({preset, scene}) — apply a lighting preset",
        "set_environment" => "set_environment({preset, intensity, rotation_degrees, show_background, scene}) — IBL environment edit",
        "set_post" => "set_post({temperature, tint, white_point, debug_view, post_stack, scene}) — post/grade edit",
        // Wave 12 animation
        "anim_track" => "anim_track({target, layer, keys, pre_infinity, post_infinity, scene}) — typed animation track edit",
        "anim_clip" => "anim_clip({id, name, owner, duration_frames, tracks, scene}) — reusable animation clip edit",
        "anim_strip" => "anim_strip({id, clip, start_frame, duration_frames, speed, reverse, scene}) — NLA strip edit",
        "state_machine" => "state_machine({id, character, entry, states, transitions, parameters, scene}) — state machine edit",
        "set_anim_parameter" => "set_anim_parameter({name, frame, value, scene}) — parameter key edit",
        "anim_event" => "anim_event({frame, name, payload, scene}) — animation event edit",
        "set_animation" => "set_animation({animation, scene}) — replace animation system",
        "timeline_op" => "timeline_op({op, scene}) — ripple/roll/slip timeline edit",
        "animation_state" => "animation_state() — animation system + diagnostics query",
        "rig_state" => "rig_state() — rig summary + diagnostics query",
        "rig_health" => "rig_health() — rig health reports query",
        "rig_template" => "rig_template(template[, size]) — rig template export (humanoid|quadruped|prop)",
        "detect_role" => "detect_role(bone_name) — semantic bone role + confidence, or null",
        "weight_color" => "weight_color(w) — skin-weight heat color [r,g,b,a]",
        "set_rig" => "set_rig({rig, scene}) — upsert a rig",
        "add_rig_template" => "add_rig_template({template, size, id, character, scene}) — add template rig",
        "delete_rig" => "delete_rig({id, scene}) — delete a rig",
        "character_state" => "character_state() — acting profiles/crowd/library summary query",
        "character_inspect" => "character_inspect({character, frame}) — acting evaluation query",
        "character_health" => "character_health() — acting preflight health query",
        "character_lipsync" => "character_lipsync({character, from_frame, to_frame}) — viseme/jaw diagnostics",
        "viseme_for" => "viseme_for(text) — speakable units + visemes (Bangla + English)",
        "blink_at" => "blink_at(frame) — deterministic blink envelope 0..1",
        "set_acting" => "set_acting({acting, scene}) — replace acting system",
        "add_character_profile" => "add_character_profile({profile, scene}) — upsert character profile",
        "delete_character_profile" => "delete_character_profile({id, scene}) — delete profile",
        "set_crowd" => "set_crowd({groups, scene}) — replace crowd groups",
        "add_acting_beat" => "add_acting_beat({beat, scene}) — upsert acting beat",
        "sim_state" => "sim_state() — simulation bodies/joints/emitters summary query",
        "sim_evaluate" => "sim_evaluate({frame}) — deterministic simulation evaluation query",
        "sim_metrics" => "sim_metrics() — simulation preflight budgets query",
        "asset_matrix" => "asset_matrix() — interchange format x feature x fidelity matrix",
        "asset_report" => "asset_report() — asset deps/preflight/credits report query",
        "delivery_presets" => "delivery_presets() — Wave 20 delivery preset list (name/kind/size/codec/container/loudness)",
        "loudness_targets" => "loudness_targets() — loudness delivery targets (youtube/podcast/broadcast)",
        "caption_cps" => "caption_cps(text, seconds) — caption reading speed in visible chars per second",
        "set_simulation" => "set_simulation({simulation, scene}) — replace simulation system",
        "add_sim_body" => "add_sim_body({body, scene}) — upsert rigid body",
        "delete_sim_body" => "delete_sim_body({id, scene}) — delete rigid body",
        "add_sim_joint" => "add_sim_joint({joint, scene}) — upsert joint",
        "add_sim_emitter" => "add_sim_emitter({emitter, scene}) — upsert particle emitter",
        "animation_evaluate" => "animation_evaluate(frame) — evaluated animation values query",
        "easing_presets" => "easing_presets() — built-in easing curve presets",
        // Timeline helpers
        "at" => "at(value) — timeline placement helper (identity)",
        "over" => "over(start_frame, duration_frames) — timing record",
        // Phase C pack builtins: signature is the doc line.
        other => {
            return crate::builtin_pack_registry::lookup_pack_builtin(other)
                .map(|entry| entry.signature)
        }
    })
}

// ---- word / hover / definition / references ---------------------------

fn is_word_char(c: char) -> bool {
    c == '_' || c.is_alphanumeric()
}

/// The identifier/keyword word at 1-based `line`/`col` (columns
/// count Unicode scalar values). `None` when the position is not
/// on a word character.
pub fn word_at(source: &str, line: u32, col: u32) -> Option<String> {
    if line == 0 || col == 0 {
        return None;
    }
    let text = source.lines().nth((line - 1) as usize)?;
    let chars: Vec<char> = text.chars().collect();
    let index = (col - 1) as usize;
    if index >= chars.len() || !is_word_char(chars[index]) {
        return None;
    }
    let mut start = index;
    while start > 0 && is_word_char(chars[start - 1]) {
        start -= 1;
    }
    let mut end = index;
    while end + 1 < chars.len() && is_word_char(chars[end + 1]) {
        end += 1;
    }
    Some(chars[start..=end].iter().collect())
}

/// Hover text for the word at a position: a local fn declaration
/// (signature + doc comment) or let binding shadows a builtin of
/// the same name. `None` for keywords and unknown words.
pub fn hover(source: &str, line: u32, col: u32) -> Option<String> {
    let word = word_at(source, line, col)?;
    if let Some((_, names)) = collect_program(source) {
        for decl in &names.decls {
            if decl.name != word {
                continue;
            }
            return Some(match &decl.kind {
                DeclKind::Fn { params, doc } => {
                    let mut text = format!("fn {}({})", decl.name, params.join(", "));
                    if let Some(doc) = doc {
                        if !doc.trim().is_empty() {
                            text.push('\n');
                            text.push_str(doc);
                        }
                    }
                    text
                }
                DeclKind::Let => format!("let {}", decl.name),
            });
        }
    }
    builtin_doc(&word).map(|doc| doc.to_string())
}

/// Span of the fn/let declaration name for the word at a position.
/// `None` for builtins and unknown words. Falls back to a token
/// scan when the source does not parse.
pub fn definition(source: &str, line: u32, col: u32) -> Option<Span> {
    let word = word_at(source, line, col)?;
    let tokens = tokenize(source);
    if let Some((_, names)) = collect_program(source) {
        for decl in &names.decls {
            if decl.name == word {
                return Some(name_span(&tokens, decl));
            }
        }
        return None;
    }
    for pair in tokens.windows(2) {
        if matches!(pair[0].kind, TokenKind::Fn | TokenKind::Let) {
            if let TokenKind::Ident(name) = &pair[1].kind {
                if name == &word {
                    return Some(pair[1].span);
                }
            }
        }
    }
    None
}

/// All identifier occurrences of the word at a position,
/// declaration included. (Identifiers inside string interpolation
/// are part of the string token and are not reported.)
pub fn references(source: &str, line: u32, col: u32) -> Vec<Span> {
    let Some(word) = word_at(source, line, col) else {
        return Vec::new();
    };
    tokenize(source)
        .into_iter()
        .filter(|token| matches!(&token.kind, TokenKind::Ident(name) if name == &word))
        .map(|token| token.span)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn diagnostics_parse_and_lex_errors() {
        let diags = diagnostics("let x = ;");
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].code, "rmscript.parse");
        assert_eq!(diags[0].severity, "error");
        assert_eq!(diags[0].span.line, 1);

        let diags = diagnostics("let x = @;");
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].code, "rmscript.lex");
        assert_eq!(diags[0].severity, "error");
    }

    #[test]
    fn diagnostics_unknown_function_with_suggestion() {
        let diags = diagnostics("add_scnee({id: \"x\"});");
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].code, "rmscript.unknown-function");
        assert_eq!(diags[0].severity, "warning");
        assert_eq!(diags[0].suggestion.as_deref(), Some("add_scene"));
        assert_eq!(diags[0].span.col, 1);
    }

    #[test]
    fn diagnostics_known_calls_are_clean() {
        // Builtin, defined fn, let-bound lambda, parameter call,
        // and a nested fn: none may be flagged.
        let source = "fn outer(g) { fn inner() { return 1; } return g(inner()); }
                      let f = fn(x) { return x; };
                      outer(f);
                      add_scene({id: \"x\", duration_frames: 10});";
        assert!(diagnostics(source).is_empty());
    }

    #[test]
    fn diagnostics_duplicate_function() {
        let diags = diagnostics("fn f() { return 1; }\nfn f() { return 2; }\nf();");
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].code, "rmscript.duplicate-function");
        assert_eq!(diags[0].span.line, 2);
    }

    #[test]
    fn document_symbols_fn_let_and_nested() {
        let source = "/// Greets the fox.\n/// Second line.\nfn greet(name) {\n    fn helper() { return 1; }\n    return helper();\n}\nlet total = 0;\n";
        let symbols = document_symbols(source);
        assert_eq!(symbols.len(), 3);
        assert_eq!(symbols[0].name, "greet");
        assert_eq!(symbols[0].kind, "function");
        assert_eq!(symbols[0].detail, "fn greet(name) — Greets the fox.");
        assert_eq!(symbols[0].span.line, 3);
        assert_eq!(symbols[1].name, "helper");
        assert_eq!(symbols[1].kind, "function");
        assert_eq!(symbols[2].name, "total");
        assert_eq!(symbols[2].kind, "variable");
        assert!(document_symbols("let x = ;").is_empty());
    }

    #[test]
    fn completions_prefix_and_all() {
        let source = "fn add_helper() { return 1; }\nlet apple = 1;\n";
        let prefixed = completions(source, "add_");
        assert!(prefixed.iter().all(|c| c.label.starts_with("add_")));
        assert!(prefixed.iter().any(|c| c.label == "add_scene"));
        assert!(prefixed.iter().any(|c| c.label == "add_helper"));

        let all = completions(source, "");
        assert!(all.iter().any(|c| c.label == "let" && c.kind == "keyword"));
        assert!(all
            .iter()
            .any(|c| c.label == "vec3" && c.kind == "function"));
        assert!(all
            .iter()
            .any(|c| c.label == "apple" && c.kind == "variable"));
        // Sorted and deduped (builtin_names lists "log" twice).
        let labels: Vec<&str> = all.iter().map(|c| c.label.as_str()).collect();
        let mut sorted = labels.clone();
        sorted.sort_unstable();
        sorted.dedup();
        assert_eq!(labels, sorted);
        // Best-effort on unparseable source.
        let broken = completions("fn my_fn( { let my_var = ", "my_");
        assert!(broken.iter().any(|c| c.label == "my_fn"));
        assert!(broken.iter().any(|c| c.label == "my_var"));
    }

    #[test]
    fn builtin_doc_covers_every_builtin() {
        for name in builtins::builtin_names() {
            assert!(builtin_doc(name).is_some(), "missing doc for {name}");
        }
        assert!(builtin_doc("log").unwrap().contains("log"));
        assert_eq!(builtin_doc("not_a_builtin"), None);
    }

    #[test]
    fn hover_builtin_defined_fn_and_let() {
        let hover_text = hover("add_scene({id: \"x\"});", 1, 2).unwrap();
        assert!(hover_text.contains("add_scene"));

        let source =
            "/// Greets.\nfn greet(name) { return name; }\ngreet(\"fox\");\nlet total = 0;\ntotal;";
        let hover_text = hover(source, 3, 2).unwrap();
        assert!(hover_text.contains("fn greet(name)"));
        assert!(hover_text.contains("Greets."));
        assert_eq!(hover(source, 5, 2).as_deref(), Some("let total"));
        assert_eq!(hover(source, 3, 6), None); // '(' is not a word
    }

    #[test]
    fn definition_and_references() {
        let source = "fn greet(name) { return name; }\ngreet(\"fox\");\nadd_scene({id: \"x\"});";
        let span = definition(source, 2, 2).unwrap();
        assert_eq!((span.line, span.col), (1, 4));
        assert_eq!(definition(source, 3, 2), None); // builtin

        let source = "let x = 1;\nx + x;";
        assert_eq!(references(source, 2, 1).len(), 3);
        assert_eq!(references(source, 1, 5).len(), 3);
    }

    #[test]
    fn bangla_identifier_word_hover_definition() {
        // Columns count Unicode scalars: "let " is 4 columns, so
        // নাম occupies columns 5..=7 on line 1.
        let source = "let নাম = 1;\nনাম + 1;";
        assert_eq!(word_at(source, 1, 6).as_deref(), Some("নাম"));
        assert_eq!(word_at(source, 2, 2).as_deref(), Some("নাম"));
        assert_eq!(hover(source, 2, 2).as_deref(), Some("let নাম"));
        let span = definition(source, 2, 2).unwrap();
        assert_eq!((span.line, span.col), (1, 5));
        assert_eq!(references(source, 2, 2).len(), 2);
        assert_eq!(word_at(source, 1, 4), None); // space after let
    }
}
