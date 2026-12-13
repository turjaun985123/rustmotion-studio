//! Phase A pack: grammar model + type system helpers.
//! Plan 3 domain B: B01 Language grammar (RM-3001..3050),
//! B02 Type system (RM-3051..3100).
//!
//! Pure, std-only logic. Not yet wired into `lib.rs` (Phase B
//! declares `pub mod pack_types;`). Nothing here parses or runs
//! scripts; it is the teachable grammar inventory, the static
//! type vocabulary (units, handles, records, optionals,
//! interfaces), assignability/inference helpers, and the stable
//! diagnostic taxonomy tooling can share. Existing lexer/parser/
//! interpreter/VM remain the semantic authority until Phase B
//! differential-tests any adoption of these helpers.

use std::collections::BTreeMap;

// ----------------------------------------------------------------
// B01: grammar inventory (D01 outcome, D02 model, D26 docs data)
// ----------------------------------------------------------------

/// One grammar production, as data, so docs, LSP hover, the
/// formatter, and conformance fixtures read one source of truth.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Production {
    pub name: &'static str,
    pub syntax: &'static str,
    pub example: &'static str,
    pub since: &'static str,
}

const fn prod(name: &'static str, syntax: &'static str, example: &'static str) -> Production {
    Production {
        name,
        syntax,
        example,
        since: "1.0",
    }
}

/// The core grammar surface. Order is teaching order, stable.
pub fn grammar_productions() -> Vec<Production> {
    vec![
        prod("let", "let NAME = expr;", "let speed = 2.5;"),
        prod("assign", "NAME (=|+=|-=|*=|/=) expr;", "total += step;"),
        prod(
            "fn-decl",
            "fn NAME(params) { stmts }",
            "fn ease(t) { return t * t; }",
        ),
        prod(
            "fn-expr",
            "fn(params) { stmts }",
            "let f = fn(x) { return x + 1; };",
        ),
        prod(
            "if",
            "if expr { stmts } else { stmts }",
            "if t > 0.5 { log(\"half\"); }",
        ),
        prod(
            "for",
            "for NAME in expr { stmts }",
            "for i in range(10) { log(i); }",
        ),
        prod(
            "while",
            "while expr { stmts }",
            "while total < 10 { total += 1; }",
        ),
        prod("return", "return expr;", "return vec3(0, 1, 0);"),
        prod("list", "[expr, ...]", "let xs = [1, 2, 3];"),
        prod(
            "record",
            "{key: expr, ...}",
            "let rec = {id: \"fox\", frames: 90};",
        ),
        prod("index", "expr[expr]", "xs[0]"),
        prod("field", "expr.NAME", "rec.id"),
        prod("optional-field", "expr?.NAME", "rec?.id ?? \"none\""),
        prod(
            "call",
            "expr(args)",
            "add_scene({id: \"forest\", duration_frames: 90})",
        ),
        prod("duration", "NUMBER(s|ms)", "2s, 500ms"),
        prod("angle", "NUMBERdeg", "45deg"),
        prod("string-interp", "\"text ${expr} text\"", "\"frame ${n}\""),
        prod("import", "import \"module\";", "import \"easing\";"),
        prod("comment", "// text", "// @capabilities: read, query"),
    ]
}

pub fn production_named(name: &str) -> Option<Production> {
    grammar_productions().into_iter().find(|p| p.name == name)
}

/// Reserved words; identifiers colliding with these are a lex
/// error in the real lexer, this list lets tooling pre-check.
pub const KEYWORDS: &[&str] = &[
    "let", "fn", "if", "else", "for", "in", "while", "return", "true", "false", "null", "import",
    "break", "continue",
];

pub fn is_keyword(word: &str) -> bool {
    KEYWORDS.contains(&word)
}

/// Identifier rule: Unicode alphabetic or `_` start (Bangla names
/// are first-class), then alphanumeric or `_`; not a keyword.
pub fn is_valid_identifier(word: &str) -> bool {
    if word.is_empty() || is_keyword(word) {
        return false;
    }
    let mut chars = word.chars();
    let first = chars.next().unwrap_or('_');
    if !(first.is_alphabetic() || first == '_') {
        return false;
    }
    chars.all(|c| c.is_alphanumeric() || c == '_')
}

/// Operator precedence table (higher binds tighter), shared by
/// docs and any future pretty-printer. Associativity as data.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Assoc {
    Left,
    Right,
    None,
}

pub fn operator_precedence(op: &str) -> Option<(u8, Assoc)> {
    Some(match op {
        "??" => (1, Assoc::Right),
        "||" => (2, Assoc::Left),
        "&&" => (3, Assoc::Left),
        "==" | "!=" => (4, Assoc::None),
        "<" | "<=" | ">" | ">=" => (5, Assoc::None),
        "+" | "-" => (6, Assoc::Left),
        "*" | "/" | "%" => (7, Assoc::Left),
        "unary-" | "!" => (8, Assoc::Right),
        "." | "?." | "[]" | "()" => (9, Assoc::Left),
        _ => return None,
    })
}

// ----------------------------------------------------------------
// B02: type vocabulary
// ----------------------------------------------------------------

/// Physical / domain unit carried by a numeric type. Unit
/// mismatch is the classic invalid-scene bug (frames vs seconds,
/// degrees vs radians); the checker rejects mixing without an
/// explicit conversion helper.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Unit {
    None,
    Seconds,
    Milliseconds,
    Frames,
    Degrees,
    Radians,
    Metres,
    Pixels,
    Hertz,
    Percent,
}

impl Unit {
    pub fn name(self) -> &'static str {
        match self {
            Unit::None => "unitless",
            Unit::Seconds => "s",
            Unit::Milliseconds => "ms",
            Unit::Frames => "frames",
            Unit::Degrees => "deg",
            Unit::Radians => "rad",
            Unit::Metres => "m",
            Unit::Pixels => "px",
            Unit::Hertz => "hz",
            Unit::Percent => "%",
        }
    }
    /// Units convertible by a pure scale factor (no fps context).
    pub fn scale_to(self, to: Unit) -> Option<f64> {
        match (self, to) {
            (a, b) if a == b => Some(1.0),
            (Unit::Seconds, Unit::Milliseconds) => Some(1000.0),
            (Unit::Milliseconds, Unit::Seconds) => Some(0.001),
            (Unit::Degrees, Unit::Radians) => Some(std::f64::consts::PI / 180.0),
            (Unit::Radians, Unit::Degrees) => Some(180.0 / std::f64::consts::PI),
            (Unit::Percent, Unit::None) => Some(0.01),
            (Unit::None, Unit::Percent) => Some(100.0),
            _ => None,
        }
    }
    pub fn convert(self, value: f64, to: Unit) -> Option<f64> {
        self.scale_to(to).map(|s| value * s)
    }
}

/// Opaque host handle kinds: a script may hold and pass these,
/// never forge or inspect internals (D03 stable identity).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum HandleKind {
    Node,
    Scene,
    Clip,
    Bone,
    Asset,
    Material,
    Camera,
    Light,
}

impl HandleKind {
    pub fn name(self) -> &'static str {
        match self {
            HandleKind::Node => "Node",
            HandleKind::Scene => "Scene",
            HandleKind::Clip => "Clip",
            HandleKind::Bone => "Bone",
            HandleKind::Asset => "Asset",
            HandleKind::Material => "Material",
            HandleKind::Camera => "Camera",
            HandleKind::Light => "Light",
        }
    }
}

/// Static type. `Any` is the gradual-typing escape hatch for
/// unannotated code; `Never` is the bottom type (diverging fn).
#[derive(Debug, Clone, PartialEq)]
pub enum Type {
    Any,
    Never,
    Null,
    Bool,
    Number(Unit),
    Str,
    Vec3,
    Quat,
    Color,
    List(Box<Type>),
    Record(BTreeMap<String, Type>),
    Optional(Box<Type>),
    Handle(HandleKind),
    Fn(Vec<Type>, Box<Type>),
    /// Named interface; fields resolved via `InterfaceRegistry`.
    Interface(String),
}

impl Type {
    pub fn number() -> Type {
        Type::Number(Unit::None)
    }
    pub fn display(&self) -> String {
        match self {
            Type::Any => "any".into(),
            Type::Never => "never".into(),
            Type::Null => "null".into(),
            Type::Bool => "bool".into(),
            Type::Number(Unit::None) => "number".into(),
            Type::Number(u) => format!("number<{}>", u.name()),
            Type::Str => "string".into(),
            Type::Vec3 => "vec3".into(),
            Type::Quat => "quat".into(),
            Type::Color => "color".into(),
            Type::List(t) => format!("list<{}>", t.display()),
            Type::Record(fields) => {
                let parts: Vec<String> = fields
                    .iter()
                    .map(|(k, v)| format!("{k}: {}", v.display()))
                    .collect();
                format!("{{{}}}", parts.join(", "))
            }
            Type::Optional(t) => format!("{}?", t.display()),
            Type::Handle(k) => k.name().into(),
            Type::Fn(params, ret) => {
                let parts: Vec<String> = params.iter().map(|p| p.display()).collect();
                format!("fn({}) -> {}", parts.join(", "), ret.display())
            }
            Type::Interface(name) => name.clone(),
        }
    }
    /// Parse the annotation syntax used in docs/fixtures:
    /// `number<s>`, `list<string>`, `Node`, `bool?`, primitives.
    /// Returns None on unknown syntax (caller reports D10 code).
    pub fn parse(text: &str) -> Option<Type> {
        let text = text.trim();
        if let Some(inner) = text.strip_suffix('?') {
            return Type::parse(inner).map(|t| Type::Optional(Box::new(t)));
        }
        if let Some(inner) = text.strip_prefix("list<").and_then(|s| s.strip_suffix('>')) {
            return Type::parse(inner).map(|t| Type::List(Box::new(t)));
        }
        if let Some(inner) = text
            .strip_prefix("number<")
            .and_then(|s| s.strip_suffix('>'))
        {
            let unit = match inner {
                "s" => Unit::Seconds,
                "ms" => Unit::Milliseconds,
                "frames" => Unit::Frames,
                "deg" => Unit::Degrees,
                "rad" => Unit::Radians,
                "m" => Unit::Metres,
                "px" => Unit::Pixels,
                "hz" => Unit::Hertz,
                "%" => Unit::Percent,
                _ => return None,
            };
            return Some(Type::Number(unit));
        }
        Some(match text {
            "any" => Type::Any,
            "never" => Type::Never,
            "null" => Type::Null,
            "bool" => Type::Bool,
            "number" => Type::number(),
            "string" => Type::Str,
            "vec3" => Type::Vec3,
            "quat" => Type::Quat,
            "color" => Type::Color,
            "Node" => Type::Handle(HandleKind::Node),
            "Scene" => Type::Handle(HandleKind::Scene),
            "Clip" => Type::Handle(HandleKind::Clip),
            "Bone" => Type::Handle(HandleKind::Bone),
            "Asset" => Type::Handle(HandleKind::Asset),
            "Material" => Type::Handle(HandleKind::Material),
            "Camera" => Type::Handle(HandleKind::Camera),
            "Light" => Type::Handle(HandleKind::Light),
            other if is_valid_identifier(other) => Type::Interface(other.to_string()),
            _ => return None,
        })
    }
}

/// Named record interfaces (structural, width-subtyped).
#[derive(Debug, Clone, Default)]
pub struct InterfaceRegistry {
    interfaces: BTreeMap<String, BTreeMap<String, Type>>,
}

impl InterfaceRegistry {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn define(&mut self, name: &str, fields: BTreeMap<String, Type>) -> Result<(), String> {
        if !is_valid_identifier(name) {
            return Err(format!("invalid interface name '{name}'"));
        }
        if self.interfaces.contains_key(name) {
            return Err(format!("interface '{name}' already defined"));
        }
        self.interfaces.insert(name.to_string(), fields);
        Ok(())
    }
    pub fn fields(&self, name: &str) -> Option<&BTreeMap<String, Type>> {
        self.interfaces.get(name)
    }
    pub fn names(&self) -> Vec<&str> {
        self.interfaces.keys().map(|s| s.as_str()).collect()
    }
}

/// Is a value of type `from` assignable where `to` is expected?
/// Gradual: `Any` flows both ways. Records: width subtyping
/// (extra fields allowed), depth checked. Optionals: `T` and
/// `null` flow into `T?`, never the reverse without a guard.
/// Numbers: unit must match exactly (convert explicitly).
pub fn is_assignable(from: &Type, to: &Type, registry: &InterfaceRegistry) -> bool {
    match (from, to) {
        (Type::Any, _) | (_, Type::Any) => true,
        (Type::Never, _) => true,
        (_, Type::Optional(inner)) => {
            matches!(from, Type::Null)
                || is_assignable(from, inner, registry)
                || matches!(from, Type::Optional(f)
                    if is_assignable(f, inner, registry))
        }
        (Type::Optional(_), _) => false,
        (Type::Record(have), Type::Interface(name)) => match registry.fields(name) {
            Some(want) => want.iter().all(|(k, wt)| {
                have.get(k)
                    .map(|ht| is_assignable(ht, wt, registry))
                    .unwrap_or(false)
            }),
            None => false,
        },
        (Type::Record(have), Type::Record(want)) => want.iter().all(|(k, wt)| {
            have.get(k)
                .map(|ht| is_assignable(ht, wt, registry))
                .unwrap_or(false)
        }),
        (Type::List(a), Type::List(b)) => is_assignable(a, b, registry),
        (Type::Fn(pa, ra), Type::Fn(pb, rb)) => {
            pa.len() == pb.len()
                && pa.iter().zip(pb.iter()).all(|(a, b)| {
                    // parameters contravariant, return covariant
                    is_assignable(b, a, registry)
                })
                && is_assignable(ra, rb, registry)
        }
        _ => from == to,
    }
}

/// Least upper bound for branch/element joins; `Any` when no
/// precise join exists (gradual fallback, never a false error).
pub fn join(a: &Type, b: &Type) -> Type {
    if a == b {
        return a.clone();
    }
    match (a, b) {
        (Type::Never, t) | (t, Type::Never) => t.clone(),
        (Type::Null, t) | (t, Type::Null) => match t {
            Type::Optional(_) | Type::Any => t.clone(),
            _ => Type::Optional(Box::new(t.clone())),
        },
        (Type::List(x), Type::List(y)) => Type::List(Box::new(join(x, y))),
        (Type::Record(x), Type::Record(y)) => {
            // common fields only: the join knows less
            let mut out = BTreeMap::new();
            for (k, vx) in x {
                if let Some(vy) = y.get(k) {
                    out.insert(k.clone(), join(vx, vy));
                }
            }
            Type::Record(out)
        }
        _ => Type::Any,
    }
}

/// Result type of a binary operator, or a diagnostic message.
/// Encodes the unit algebra: same-unit add/sub, unitless scaling,
/// duration ratios are unitless, angle+angle stays angle.
pub fn binary_result(op: &str, a: &Type, b: &Type) -> Result<Type, String> {
    if matches!(a, Type::Any) || matches!(b, Type::Any) {
        return Ok(Type::Any);
    }
    match op {
        "==" | "!=" | "<" | "<=" | ">" | ">=" => {
            if a == b || matches!((a, b), (Type::Number(_), Type::Number(_))) {
                Ok(Type::Bool)
            } else {
                Err(format!(
                    "cannot compare {} with {}",
                    a.display(),
                    b.display()
                ))
            }
        }
        "&&" | "||" => {
            if *a == Type::Bool && *b == Type::Bool {
                Ok(Type::Bool)
            } else {
                Err(format!("'{op}' needs bool operands"))
            }
        }
        "+" => match (a, b) {
            (Type::Str, Type::Str) => Ok(Type::Str),
            (Type::Vec3, Type::Vec3) => Ok(Type::Vec3),
            (Type::Number(x), Type::Number(y)) if x == y => Ok(Type::Number(*x)),
            _ => Err(format!("cannot add {} and {}", a.display(), b.display())),
        },
        "-" => match (a, b) {
            (Type::Vec3, Type::Vec3) => Ok(Type::Vec3),
            (Type::Number(x), Type::Number(y)) if x == y => Ok(Type::Number(*x)),
            _ => Err(format!(
                "cannot subtract {} from {}",
                b.display(),
                a.display()
            )),
        },
        "*" => match (a, b) {
            (Type::Number(Unit::None), Type::Number(u))
            | (Type::Number(u), Type::Number(Unit::None)) => Ok(Type::Number(*u)),
            (Type::Vec3, Type::Number(Unit::None)) | (Type::Number(Unit::None), Type::Vec3) => {
                Ok(Type::Vec3)
            }
            _ => Err(format!(
                "cannot multiply {} by {}",
                a.display(),
                b.display()
            )),
        },
        "/" => match (a, b) {
            (Type::Number(x), Type::Number(y)) if x == y => Ok(Type::number()),
            (Type::Number(u), Type::Number(Unit::None)) => Ok(Type::Number(*u)),
            (Type::Vec3, Type::Number(Unit::None)) => Ok(Type::Vec3),
            _ => Err(format!("cannot divide {} by {}", a.display(), b.display())),
        },
        "%" => match (a, b) {
            (Type::Number(x), Type::Number(y)) if x == y => Ok(Type::Number(*x)),
            _ => Err("modulo needs matching numeric units".into()),
        },
        "??" => match a {
            Type::Optional(inner) => Ok(join(inner, b)),
            Type::Null => Ok(b.clone()),
            _ => Ok(a.clone()),
        },
        _ => Err(format!("unknown operator '{op}'")),
    }
}

/// Narrowing after a guard: `x != null` removes the optional,
/// `type_of(x) == "string"` refines `Any`. Pure model of the
/// flow analysis Phase B wires into the checker.
pub fn narrow_after_not_null(t: &Type) -> Type {
    match t {
        Type::Optional(inner) => (**inner).clone(),
        other => other.clone(),
    }
}

pub fn narrow_by_type_name(name: &str) -> Option<Type> {
    Type::parse(name)
}

// ----------------------------------------------------------------
// D10: stable diagnostic taxonomy
// ----------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    Error,
    Warning,
    Hint,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiagnosticInfo {
    pub code: &'static str,
    pub severity: Severity,
    pub title: &'static str,
    pub hint: &'static str,
    pub retryable: bool,
}

const fn diag(
    code: &'static str,
    severity: Severity,
    title: &'static str,
    hint: &'static str,
) -> DiagnosticInfo {
    DiagnosticInfo {
        code,
        severity,
        title,
        hint,
        retryable: false,
    }
}

/// Stable codes RMS001..; codes are never reused (B20 law).
pub fn diagnostic_catalog() -> Vec<DiagnosticInfo> {
    use Severity::{Error, Hint, Warning};
    vec![
        diag(
            "RMS001",
            Error,
            "unexpected token",
            "check the grammar production for this construct",
        ),
        diag(
            "RMS002",
            Error,
            "unterminated string",
            "close the quote; interpolation uses ${...}",
        ),
        diag(
            "RMS003",
            Error,
            "unknown name",
            "check spelling; see the did-you-mean suggestion",
        ),
        diag(
            "RMS004",
            Error,
            "wrong argument count",
            "hover the function for its signature",
        ),
        diag(
            "RMS005",
            Error,
            "type mismatch",
            "convert units explicitly, e.g. seconds(frames, fps)",
        ),
        diag(
            "RMS006",
            Error,
            "unit mismatch",
            "frames, seconds and degrees do not mix implicitly",
        ),
        diag(
            "RMS007",
            Error,
            "optional used without guard",
            "use ?. or ?? or check != null first",
        ),
        diag(
            "RMS008",
            Error,
            "capability denied",
            "declare the capability in the header and host grant",
        ),
        diag(
            "RMS009",
            Error,
            "budget exceeded",
            "raise the limit or make the loop bounded",
        ),
        diag(
            "RMS010",
            Error,
            "host query failed",
            "open a project or grant the query capability",
        ),
        diag(
            "RMS011",
            Warning,
            "unused variable",
            "prefix with _ if intentional",
        ),
        diag(
            "RMS012",
            Warning,
            "unreachable code",
            "remove statements after return",
        ),
        diag(
            "RMS013",
            Warning,
            "deprecated builtin",
            "see the migration note for the replacement",
        ),
        diag(
            "RMS014",
            Hint,
            "prefer const-style let",
            "this binding is never reassigned",
        ),
        diag(
            "RMS015",
            Error,
            "handle forged or stale",
            "handles come from host queries, never literals",
        ),
        diag(
            "RMS016",
            Error,
            "record field missing",
            "check the interface fields for this record",
        ),
    ]
}

pub fn diagnostic(code: &str) -> Option<DiagnosticInfo> {
    diagnostic_catalog().into_iter().find(|d| d.code == code)
}

/// Edit-distance suggestion for unknown names (did-you-mean).
pub fn suggest_name<'a>(name: &str, candidates: &[&'a str]) -> Option<&'a str> {
    let mut best: Option<(&str, usize)> = None;
    for cand in candidates {
        let d = edit_distance(name, cand);
        let threshold = (name.chars().count() / 3).max(1) + 1;
        if d <= threshold && best.map(|(_, bd)| d < bd).unwrap_or(true) {
            best = Some((cand, d));
        }
    }
    best.map(|(c, _)| c)
}

pub fn edit_distance(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    let mut cur = vec![0usize; b.len() + 1];
    for i in 1..=a.len() {
        cur[0] = i;
        for j in 1..=b.len() {
            let cost = if a[i - 1] == b[j - 1] { 0 } else { 1 };
            cur[j] = (prev[j] + 1).min(cur[j - 1] + 1).min(prev[j - 1] + cost);
        }
        std::mem::swap(&mut prev, &mut cur);
    }
    prev[b.len()]
}

/// Stable handle identity: kind + host-issued id, validated
/// shape. Scripts compare handles, never construct them; this
/// is the host-side constructor/validator (D03).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Handle {
    pub kind: HandleKind,
    pub id: String,
}

impl Handle {
    pub fn new(kind: HandleKind, id: &str) -> Result<Handle, String> {
        if id.is_empty()
            || id.len() > 128
            || !id
                .chars()
                .all(|c| c.is_alphanumeric() || matches!(c, '-' | '_' | ':' | '.'))
        {
            return Err(format!("invalid {} handle id '{id}'", kind.name()));
        }
        Ok(Handle {
            kind,
            id: id.to_string(),
        })
    }
    pub fn display(&self) -> String {
        format!("{}({})", self.kind.name(), self.id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rec(fields: &[(&str, Type)]) -> Type {
        Type::Record(
            fields
                .iter()
                .map(|(k, v)| (k.to_string(), v.clone()))
                .collect(),
        )
    }

    #[test]
    fn grammar_inventory_is_teachable_and_unique() {
        let prods = grammar_productions();
        assert!(prods.len() >= 18);
        let mut names: Vec<&str> = prods.iter().map(|p| p.name).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), prods.len());
        assert!(production_named("let").is_some());
        assert!(production_named("nope").is_none());
    }

    #[test]
    fn identifiers_allow_bangla_reject_keywords() {
        assert!(is_valid_identifier("নাম"));
        assert!(is_valid_identifier("_fox2"));
        assert!(!is_valid_identifier("let"));
        assert!(!is_valid_identifier("2fast"));
        assert!(!is_valid_identifier(""));
        assert!(is_keyword("fn"));
    }

    #[test]
    fn precedence_orders_operators() {
        assert!(operator_precedence("*").unwrap().0 > operator_precedence("+").unwrap().0);
        assert!(operator_precedence("??").unwrap().0 < operator_precedence("||").unwrap().0);
        assert!(operator_precedence("~").is_none());
    }

    #[test]
    fn unit_conversions_are_exact_where_defined() {
        assert_eq!(Unit::Seconds.convert(2.0, Unit::Milliseconds), Some(2000.0));
        assert_eq!(Unit::Milliseconds.convert(500.0, Unit::Seconds), Some(0.5));
        let rad = Unit::Degrees.convert(180.0, Unit::Radians).unwrap();
        assert!((rad - std::f64::consts::PI).abs() < 1e-12);
        // frames need fps context: no pure scale
        assert_eq!(Unit::Frames.convert(30.0, Unit::Seconds), None);
    }

    #[test]
    fn type_parse_display_round_trip() {
        for text in [
            "number",
            "number<s>",
            "number<frames>",
            "string",
            "bool?",
            "list<number>",
            "list<list<string>>",
            "Node",
            "vec3",
            "any",
        ] {
            let t = Type::parse(text).expect(text);
            assert_eq!(t.display(), text, "{text}");
        }
        assert!(Type::parse("number<furlongs>").is_none());
        assert!(Type::parse("").is_none());
    }

    #[test]
    fn assignability_rules() {
        let reg = InterfaceRegistry::new();
        assert!(is_assignable(&Type::number(), &Type::Any, &reg));
        assert!(is_assignable(&Type::Any, &Type::Str, &reg));
        assert!(is_assignable(
            &Type::Null,
            &Type::Optional(Box::new(Type::Str)),
            &reg
        ));
        assert!(is_assignable(
            &Type::Str,
            &Type::Optional(Box::new(Type::Str)),
            &reg
        ));
        assert!(!is_assignable(
            &Type::Optional(Box::new(Type::Str)),
            &Type::Str,
            &reg
        ));
        // unit mismatch rejected
        assert!(!is_assignable(
            &Type::Number(Unit::Frames),
            &Type::Number(Unit::Seconds),
            &reg
        ));
        // handles are nominal
        assert!(!is_assignable(
            &Type::Handle(HandleKind::Node),
            &Type::Handle(HandleKind::Scene),
            &reg
        ));
    }

    #[test]
    fn record_width_subtyping_and_interfaces() {
        let mut reg = InterfaceRegistry::new();
        reg.define(
            "SceneSpec",
            [
                ("id".into(), Type::Str),
                ("duration_frames".into(), Type::Number(Unit::Frames)),
            ]
            .into_iter()
            .collect(),
        )
        .unwrap();
        assert!(reg.define("SceneSpec", BTreeMap::new()).is_err());
        let have = rec(&[
            ("id", Type::Str),
            ("duration_frames", Type::Number(Unit::Frames)),
            ("extra", Type::Bool),
        ]);
        assert!(is_assignable(
            &have,
            &Type::Interface("SceneSpec".into()),
            &reg
        ));
        let missing = rec(&[("id", Type::Str)]);
        assert!(!is_assignable(
            &missing,
            &Type::Interface("SceneSpec".into()),
            &reg
        ));
        assert!(!is_assignable(&have, &Type::Interface("Nope".into()), &reg));
    }

    #[test]
    fn join_and_narrowing() {
        assert_eq!(
            join(&Type::Str, &Type::Null),
            Type::Optional(Box::new(Type::Str))
        );
        assert_eq!(join(&Type::Never, &Type::Bool), Type::Bool);
        assert_eq!(join(&Type::Str, &Type::Bool), Type::Any);
        let j = join(
            &rec(&[("a", Type::number()), ("b", Type::Str)]),
            &rec(&[("a", Type::number())]),
        );
        assert_eq!(j, rec(&[("a", Type::number())]));
        assert_eq!(
            narrow_after_not_null(&Type::Optional(Box::new(Type::Str))),
            Type::Str
        );
    }

    #[test]
    fn binary_unit_algebra() {
        let sec = Type::Number(Unit::Seconds);
        let frames = Type::Number(Unit::Frames);
        assert_eq!(binary_result("+", &sec, &sec).unwrap(), sec);
        assert!(binary_result("+", &sec, &frames).is_err());
        assert_eq!(binary_result("/", &sec, &sec).unwrap(), Type::number());
        assert_eq!(binary_result("*", &Type::number(), &sec).unwrap(), sec);
        assert_eq!(
            binary_result("+", &Type::Str, &Type::Str).unwrap(),
            Type::Str
        );
        assert!(binary_result("&&", &Type::Bool, &Type::number()).is_err());
        assert_eq!(
            binary_result("??", &Type::Optional(Box::new(Type::Str)), &Type::Str).unwrap(),
            Type::Str
        );
    }

    #[test]
    fn diagnostics_catalog_stable_codes() {
        let cat = diagnostic_catalog();
        let mut codes: Vec<&str> = cat.iter().map(|d| d.code).collect();
        codes.sort_unstable();
        codes.dedup();
        assert_eq!(codes.len(), cat.len());
        assert_eq!(diagnostic("RMS006").unwrap().severity, Severity::Error);
        assert!(diagnostic("RMS999").is_none());
    }

    #[test]
    fn suggestions_and_handles() {
        assert_eq!(
            suggest_name("add_scnee", &["add_scene", "add_node"]),
            Some("add_scene")
        );
        assert_eq!(suggest_name("zzzzzz", &["add_scene"]), None);
        assert_eq!(edit_distance("kitten", "sitting"), 3);
        let h = Handle::new(HandleKind::Node, "fox-1").unwrap();
        assert_eq!(h.display(), "Node(fox-1)");
        assert!(Handle::new(HandleKind::Node, "bad id!").is_err());
        assert!(Handle::new(HandleKind::Node, "").is_err());
    }
}
