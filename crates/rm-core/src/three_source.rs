//! Three.js JS/TS source converter (documented subset).
//!
//! Parses the scene-construction subset of a Three.js program
//! — `new THREE.Mesh/BoxGeometry/MeshStandardMaterial/...`,
//! `position.set/rotation/scale`, `scene.add`, lights, camera,
//! fog/background, texture loads, and simple counted `for`
//! loops — into the same scene JSON the migration bridge
//! consumes, so RON + RMS + report come from one code path.
//! A simple loop that creates named meshes is preserved as an
//! RMScript `for` loop instead of being unrolled.
//!
//! Anything outside the subset (render loop, event handlers,
//! procedural animation, arbitrary functions/control flow) is
//! reported `manual`/`skipped` with its statement text — never
//! silently dropped or faked. See docs/WEB.md for the subset.

use std::collections::BTreeMap;

use serde_json::{json, Map, Value};

use crate::three::{convert_three_scene, ConvertedScene, ReportEntry, ThreeError};

// ---------------------------------------------------------------------
// Lexer
// ---------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
enum Tok {
    Ident(String),
    Number(f64),
    Str(String),
    /// Template literal parts: literal, expr-source, literal...
    Template(Vec<String>),
    Punct(String),
}

fn lex(source: &str) -> Result<Vec<Tok>, ThreeError> {
    let chars: Vec<char> = source.chars().collect();
    let mut i = 0usize;
    let mut out = Vec::new();
    let err = |msg: &str| ThreeError {
        code: "three_source_parse",
        path: "$source".to_string(),
        message: msg.to_string(),
    };
    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() {
            i += 1;
            continue;
        }
        if c == '/' && chars.get(i + 1) == Some(&'/') {
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
            }
            continue;
        }
        if c == '/' && chars.get(i + 1) == Some(&'*') {
            i += 2;
            while i + 1 < chars.len() && !(chars[i] == '*' && chars[i + 1] == '/') {
                i += 1;
            }
            i = (i + 2).min(chars.len());
            continue;
        }
        if c.is_ascii_alphabetic() || c == '_' || c == '$' {
            let start = i;
            while i < chars.len()
                && (chars[i].is_ascii_alphanumeric() || chars[i] == '_' || chars[i] == '$')
            {
                i += 1;
            }
            out.push(Tok::Ident(chars[start..i].iter().collect()));
            continue;
        }
        if c.is_ascii_digit()
            || (c == '.'
                && chars
                    .get(i + 1)
                    .map(|d| d.is_ascii_digit())
                    .unwrap_or(false))
        {
            let start = i;
            if c == '0' && matches!(chars.get(i + 1), Some('x') | Some('X')) {
                i += 2;
                while i < chars.len() && chars[i].is_ascii_hexdigit() {
                    i += 1;
                }
                let text: String = chars[start + 2..i].iter().collect();
                let value = u64::from_str_radix(&text, 16).map_err(|_| err("bad hex number"))?;
                out.push(Tok::Number(value as f64));
                continue;
            }
            while i < chars.len()
                && (chars[i].is_ascii_digit() || chars[i] == '.' || chars[i] == '_')
            {
                if chars[i] == '.' && chars[start..i].contains(&'.') {
                    break;
                }
                i += 1;
            }
            if matches!(chars.get(i), Some('e') | Some('E')) {
                i += 1;
                if matches!(chars.get(i), Some('+') | Some('-')) {
                    i += 1;
                }
                while i < chars.len() && chars[i].is_ascii_digit() {
                    i += 1;
                }
            }
            let text: String = chars[start..i].iter().filter(|c| **c != '_').collect();
            let value: f64 = text.parse().map_err(|_| err("bad number"))?;
            out.push(Tok::Number(value));
            continue;
        }
        if c == '"' || c == '\'' {
            let quote = c;
            i += 1;
            let mut text = String::new();
            while i < chars.len() && chars[i] != quote {
                if chars[i] == '\\' && i + 1 < chars.len() {
                    i += 1;
                    text.push(match chars[i] {
                        'n' => '\n',
                        't' => '\t',
                        other => other,
                    });
                } else {
                    text.push(chars[i]);
                }
                i += 1;
            }
            i += 1;
            out.push(Tok::Str(text));
            continue;
        }
        if c == '`' {
            i += 1;
            let mut parts: Vec<String> = Vec::new();
            let mut current = String::new();
            loop {
                if i >= chars.len() {
                    return Err(err("unterminated template literal"));
                }
                if chars[i] == '`' {
                    i += 1;
                    parts.push(current);
                    break;
                }
                if chars[i] == '$' && chars.get(i + 1) == Some(&'{') {
                    parts.push(current);
                    current = String::new();
                    i += 2;
                    let mut depth = 1;
                    let mut expr = String::new();
                    while i < chars.len() && depth > 0 {
                        if chars[i] == '{' {
                            depth += 1;
                        } else if chars[i] == '}' {
                            depth -= 1;
                            if depth == 0 {
                                i += 1;
                                break;
                            }
                        }
                        expr.push(chars[i]);
                        i += 1;
                    }
                    parts.push(expr);
                    continue;
                }
                current.push(chars[i]);
                i += 1;
            }
            out.push(Tok::Template(parts));
            continue;
        }
        let three: String = chars[i..(i + 3).min(chars.len())].iter().collect();
        let two: String = chars[i..(i + 2).min(chars.len())].iter().collect();
        if ["===", "!==", "..."].contains(&three.as_str()) {
            out.push(Tok::Punct(three));
            i += 3;
        } else if [
            "==", "!=", "<=", ">=", "&&", "||", "++", "--", "+=", "-=", "*=", "/=", "=>", "?.",
            "**",
        ]
        .contains(&two.as_str())
        {
            out.push(Tok::Punct(two));
            i += 2;
        } else {
            out.push(Tok::Punct(c.to_string()));
            i += 1;
        }
    }
    Ok(out)
}

// ---------------------------------------------------------------------
// AST
// ---------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
enum Expr {
    Number(f64),
    Str(String),
    Bool(bool),
    Null,
    Ident(String),
    Template(Vec<TemplatePart>),
    Array(Vec<Expr>),
    Object(Vec<(String, Expr)>),
    Member(Box<Expr>, String),
    Call(Box<Expr>, Vec<Expr>),
    New(Box<Expr>, Vec<Expr>),
    Binary(String, Box<Expr>, Box<Expr>),
    Unary(String, Box<Expr>),
    Assign(Box<Expr>, Box<Expr>),
}

#[derive(Debug, Clone, PartialEq)]
enum TemplatePart {
    Text(String),
    Expr(Box<Expr>),
}

struct Parser {
    toks: Vec<Tok>,
    pos: usize,
}

impl Parser {
    fn peek(&self) -> Option<&Tok> {
        self.toks.get(self.pos)
    }
    fn next(&mut self) -> Option<Tok> {
        let tok = self.toks.get(self.pos).cloned();
        if tok.is_some() {
            self.pos += 1;
        }
        tok
    }
    fn eat_punct(&mut self, punct: &str) -> bool {
        if self.peek() == Some(&Tok::Punct(punct.to_string())) {
            self.pos += 1;
            true
        } else {
            false
        }
    }
    fn expect_punct(&mut self, punct: &str) -> Result<(), String> {
        if self.eat_punct(punct) {
            Ok(())
        } else {
            Err(format!("expected '{punct}', found {:?}", self.peek()))
        }
    }
    fn eat_ident(&mut self, name: &str) -> bool {
        if self.peek() == Some(&Tok::Ident(name.to_string())) {
            self.pos += 1;
            true
        } else {
            false
        }
    }
    fn peek_ident(&self, name: &str) -> bool {
        self.peek() == Some(&Tok::Ident(name.to_string()))
    }

    fn parse_expr(&mut self) -> Result<Expr, String> {
        self.parse_assign()
    }

    fn parse_assign(&mut self) -> Result<Expr, String> {
        let left = self.parse_binary(0)?;
        if self.eat_punct("=") {
            let right = self.parse_assign()?;
            return Ok(Expr::Assign(Box::new(left), Box::new(right)));
        }
        for op in ["+=", "-=", "*=", "/="] {
            if self.eat_punct(op) {
                let right = self.parse_assign()?;
                let combined = Expr::Binary(
                    op.trim_end_matches('=').to_string(),
                    Box::new(left.clone()),
                    Box::new(right),
                );
                return Ok(Expr::Assign(Box::new(left), Box::new(combined)));
            }
        }
        Ok(left)
    }

    fn parse_binary(&mut self, min_prec: u8) -> Result<Expr, String> {
        fn prec(op: &str) -> Option<u8> {
            Some(match op {
                "||" => 1,
                "&&" => 2,
                "==" | "!=" | "===" | "!==" => 3,
                "<" | ">" | "<=" | ">=" => 4,
                "+" | "-" => 5,
                "*" | "/" | "%" => 6,
                "**" => 7,
                _ => return None,
            })
        }
        let mut left = self.parse_unary()?;
        loop {
            let op = match self.peek() {
                Some(Tok::Punct(p)) => p.clone(),
                _ => break,
            };
            let Some(p) = prec(&op) else { break };
            if p < min_prec {
                break;
            }
            self.pos += 1;
            let right = self.parse_binary(p + 1)?;
            left = Expr::Binary(op, Box::new(left), Box::new(right));
        }
        Ok(left)
    }

    fn parse_unary(&mut self) -> Result<Expr, String> {
        if self.eat_punct("-") {
            return Ok(Expr::Unary("-".into(), Box::new(self.parse_unary()?)));
        }
        if self.eat_punct("!") {
            return Ok(Expr::Unary("!".into(), Box::new(self.parse_unary()?)));
        }
        if self.eat_punct("+") {
            return self.parse_unary();
        }
        if self.eat_ident("new") {
            let callee = self.parse_postfix()?;
            return Ok(match callee {
                Expr::Call(target, args) => Expr::New(target, args),
                other => Expr::New(Box::new(other), Vec::new()),
            });
        }
        if self.eat_ident("typeof") || self.eat_ident("await") {
            return self.parse_unary();
        }
        self.parse_postfix()
    }

    fn parse_postfix(&mut self) -> Result<Expr, String> {
        let mut expr = self.parse_primary()?;
        loop {
            if self.eat_punct(".") || self.eat_punct("?.") {
                match self.next() {
                    Some(Tok::Ident(name)) => expr = Expr::Member(Box::new(expr), name),
                    other => return Err(format!("expected member name, found {other:?}")),
                }
            } else if self.peek() == Some(&Tok::Punct("(".to_string())) {
                self.pos += 1;
                let mut args = Vec::new();
                if !self.eat_punct(")") {
                    loop {
                        args.push(self.parse_expr()?);
                        if self.eat_punct(",") {
                            continue;
                        }
                        self.expect_punct(")")?;
                        break;
                    }
                }
                expr = Expr::Call(Box::new(expr), args);
            } else if self.peek() == Some(&Tok::Punct("++".to_string()))
                || self.peek() == Some(&Tok::Punct("--".to_string()))
            {
                let op = if self.next() == Some(Tok::Punct("++".into())) {
                    "+"
                } else {
                    "-"
                };
                expr = Expr::Assign(
                    Box::new(expr.clone()),
                    Box::new(Expr::Binary(
                        op.into(),
                        Box::new(expr),
                        Box::new(Expr::Number(1.0)),
                    )),
                );
            } else if self.eat_punct("[") {
                let index = self.parse_expr()?;
                self.expect_punct("]")?;
                expr = Expr::Call(
                    Box::new(Expr::Member(Box::new(expr), "__index".into())),
                    vec![index],
                );
            } else {
                break;
            }
        }
        Ok(expr)
    }

    fn parse_primary(&mut self) -> Result<Expr, String> {
        match self.next() {
            Some(Tok::Number(n)) => Ok(Expr::Number(n)),
            Some(Tok::Str(s)) => Ok(Expr::Str(s)),
            Some(Tok::Template(parts)) => {
                let mut out = Vec::new();
                for (i, part) in parts.into_iter().enumerate() {
                    if i % 2 == 0 {
                        out.push(TemplatePart::Text(part));
                    } else {
                        let toks = lex(&part).map_err(|e| e.message)?;
                        let mut sub = Parser { toks, pos: 0 };
                        out.push(TemplatePart::Expr(Box::new(sub.parse_expr()?)));
                    }
                }
                Ok(Expr::Template(out))
            }
            Some(Tok::Ident(name)) => Ok(match name.as_str() {
                "true" => Expr::Bool(true),
                "false" => Expr::Bool(false),
                "null" | "undefined" => Expr::Null,
                _ => Expr::Ident(name),
            }),
            Some(Tok::Punct(p)) if p == "(" => {
                let expr = self.parse_expr()?;
                self.expect_punct(")")?;
                Ok(expr)
            }
            Some(Tok::Punct(p)) if p == "[" => {
                let mut items = Vec::new();
                if !self.eat_punct("]") {
                    loop {
                        items.push(self.parse_expr()?);
                        if self.eat_punct(",") {
                            if self.eat_punct("]") {
                                break;
                            }
                            continue;
                        }
                        self.expect_punct("]")?;
                        break;
                    }
                }
                Ok(Expr::Array(items))
            }
            Some(Tok::Punct(p)) if p == "{" => {
                let mut fields = Vec::new();
                if !self.eat_punct("}") {
                    loop {
                        let key = match self.next() {
                            Some(Tok::Ident(name)) => name,
                            Some(Tok::Str(s)) => s,
                            other => return Err(format!("expected object key, found {other:?}")),
                        };
                        if self.eat_punct(":") {
                            let value = self.parse_expr()?;
                            fields.push((key, value));
                        } else {
                            fields.push((key.clone(), Expr::Ident(key)));
                        }
                        if self.eat_punct(",") {
                            if self.eat_punct("}") {
                                break;
                            }
                            continue;
                        }
                        self.expect_punct("}")?;
                        break;
                    }
                }
                Ok(Expr::Object(fields))
            }
            other => Err(format!("unexpected token {other:?}")),
        }
    }

    fn skip_block(&mut self) {
        if !self.eat_punct("{") {
            return;
        }
        let mut depth = 1;
        while depth > 0 {
            match self.next() {
                Some(Tok::Punct(p)) if p == "{" => depth += 1,
                Some(Tok::Punct(p)) if p == "}" => depth -= 1,
                None => break,
                _ => {}
            }
        }
    }

    fn skip_statement(&mut self) {
        let mut depth = 0i32;
        while let Some(tok) = self.peek().cloned() {
            match &tok {
                Tok::Punct(p) if p == "{" => {
                    if depth == 0 {
                        self.skip_block();
                        return;
                    }
                    depth += 1;
                }
                Tok::Punct(p) if p == "}" => {
                    if depth == 0 {
                        return;
                    }
                    depth -= 1;
                }
                Tok::Punct(p) if p == ";" && depth == 0 => {
                    self.pos += 1;
                    return;
                }
                _ => {}
            }
            self.pos += 1;
        }
    }
}

// ---------------------------------------------------------------------
// Interpreter: build scene JSON from the subset
// ---------------------------------------------------------------------

#[derive(Debug, Clone)]
enum Val {
    Number(f64),
    Str(String),
    Bool(bool),
    Null,
    Array(Vec<Val>),
    Object(BTreeMap<String, Val>),
    /// Reference to a constructed Three.js object (env id).
    Ref(usize),
}

impl Val {
    fn as_number(&self) -> Option<f64> {
        match self {
            Val::Number(n) => Some(*n),
            _ => None,
        }
    }
    fn to_json(&self) -> Value {
        match self {
            Val::Number(n) => json!(n),
            Val::Str(s) => json!(s),
            Val::Bool(b) => json!(b),
            Val::Null => Value::Null,
            Val::Array(items) => Value::Array(items.iter().map(|v| v.to_json()).collect()),
            Val::Object(map) => {
                let mut out = Map::new();
                for (k, v) in map {
                    out.insert(k.clone(), v.to_json());
                }
                Value::Object(out)
            }
            Val::Ref(_) => Value::Null,
        }
    }
}

#[derive(Debug, Clone)]
struct SourceObject {
    kind: String,
    /// Scene-JSON fragment under construction.
    json: Map<String, Value>,
    children: Vec<usize>,
    geometry: Option<usize>,
    material: Option<usize>,
    instances: Vec<Value>,
}

struct LoopInfo {
    var: String,
    start: f64,
    end: f64,
    step: f64,
    inclusive: bool,
    /// Node names created by the loop (for RMS replacement).
    node_names: Vec<String>,
    /// RMS loop body template (add_node line with ${var}).
    rms_body: Option<String>,
}

struct Interpreter {
    env: BTreeMap<String, Val>,
    objects: Vec<SourceObject>,
    scene: Option<usize>,
    camera: Option<usize>,
    skipped: Vec<ReportEntry>,
    manual: Vec<ReportEntry>,
    statement: usize,
    loops: Vec<LoopInfo>,
    /// Objects created in the current loop iteration.
    loop_created: Option<Vec<usize>>,
}

impl Interpreter {
    fn path(&self) -> String {
        format!("$source.statement[{}]", self.statement)
    }
    fn skip(&mut self, kind: &str, detail: String) {
        self.skipped.push(ReportEntry {
            path: self.path(),
            kind: kind.to_string(),
            detail,
        });
    }
    fn manual(&mut self, kind: &str, detail: String) {
        self.manual.push(ReportEntry {
            path: self.path(),
            kind: kind.to_string(),
            detail,
        });
    }

    fn new_object(&mut self, kind: &str) -> usize {
        let mut json = Map::new();
        json.insert("type".to_string(), json!(kind));
        self.objects.push(SourceObject {
            kind: kind.to_string(),
            json,
            children: Vec::new(),
            geometry: None,
            material: None,
            instances: Vec::new(),
        });
        let id = self.objects.len() - 1;
        if let Some(created) = &mut self.loop_created {
            created.push(id);
        }
        id
    }

    fn eval(&mut self, expr: &Expr) -> Result<Val, String> {
        Ok(match expr {
            Expr::Number(n) => Val::Number(*n),
            Expr::Str(s) => Val::Str(s.clone()),
            Expr::Bool(b) => Val::Bool(*b),
            Expr::Null => Val::Null,
            Expr::Ident(name) => self
                .env
                .get(name)
                .cloned()
                .ok_or_else(|| format!("unknown identifier '{name}'"))?,
            Expr::Template(parts) => {
                let mut text = String::new();
                for part in parts {
                    match part {
                        TemplatePart::Text(t) => text.push_str(t),
                        TemplatePart::Expr(e) => {
                            let value = self.eval(e)?;
                            text.push_str(&match value {
                                Val::Number(n) => {
                                    if n == n.trunc() && n.abs() < 1e15 {
                                        format!("{}", n as i64)
                                    } else {
                                        format!("{n}")
                                    }
                                }
                                Val::Str(s) => s,
                                Val::Bool(b) => b.to_string(),
                                _ => String::new(),
                            });
                        }
                    }
                }
                Val::Str(text)
            }
            Expr::Array(items) => {
                let mut out = Vec::new();
                for item in items {
                    out.push(self.eval(item)?);
                }
                Val::Array(out)
            }
            Expr::Object(fields) => {
                let mut map = BTreeMap::new();
                for (key, value) in fields {
                    map.insert(key.clone(), self.eval(value)?);
                }
                Val::Object(map)
            }
            Expr::Unary(op, inner) => {
                let value = self.eval(inner)?;
                match (op.as_str(), value) {
                    ("-", Val::Number(n)) => Val::Number(-n),
                    ("!", Val::Bool(b)) => Val::Bool(!b),
                    _ => return Err(format!("unsupported unary {op}")),
                }
            }
            Expr::Binary(op, left, right) => {
                // String concatenation.
                if op == "+" {
                    let l = self.eval(left)?;
                    if let Val::Str(ls) = &l {
                        let r = self.eval(right)?;
                        let rs = match r {
                            Val::Str(s) => s,
                            Val::Number(n) => {
                                if n == n.trunc() {
                                    format!("{}", n as i64)
                                } else {
                                    format!("{n}")
                                }
                            }
                            _ => String::new(),
                        };
                        return Ok(Val::Str(format!("{ls}{rs}")));
                    }
                    let r = self.eval(right)?;
                    if let (Val::Number(a), Val::Number(b)) = (l, r) {
                        return Ok(Val::Number(a + b));
                    }
                    return Err("unsupported + operands".into());
                }
                let l = self.eval(left)?;
                let r = self.eval(right)?;
                match (l, r) {
                    (Val::Number(a), Val::Number(b)) => Val::Number(match op.as_str() {
                        "-" => a - b,
                        "*" => a * b,
                        "/" => a / b,
                        "%" => a % b,
                        "**" => a.powf(b),
                        "<" => return Ok(Val::Bool(a < b)),
                        ">" => return Ok(Val::Bool(a > b)),
                        "<=" => return Ok(Val::Bool(a <= b)),
                        ">=" => return Ok(Val::Bool(a >= b)),
                        "==" | "===" => return Ok(Val::Bool(a == b)),
                        "!=" | "!==" => return Ok(Val::Bool(a != b)),
                        _ => return Err(format!("unsupported operator {op}")),
                    }),
                    (Val::Bool(a), Val::Bool(b)) => match op.as_str() {
                        "&&" => Val::Bool(a && b),
                        "||" => Val::Bool(a || b),
                        "==" | "===" => Val::Bool(a == b),
                        "!=" | "!==" => Val::Bool(a != b),
                        _ => return Err(format!("unsupported operator {op}")),
                    },
                    _ => return Err(format!("unsupported operands for {op}")),
                }
            }
            Expr::Member(target, member) => {
                // Math.PI etc.
                if let Expr::Ident(name) = target.as_ref() {
                    if name == "Math" {
                        return Ok(Val::Number(match member.as_str() {
                            "PI" => std::f64::consts::PI,
                            "E" => std::f64::consts::E,
                            _ => return Err(format!("Math.{member} unsupported")),
                        }));
                    }
                    if name == "THREE" {
                        // THREE.DoubleSide = 2, FrontSide = 0, BackSide = 1
                        return Ok(match member.as_str() {
                            "DoubleSide" => Val::Number(2.0),
                            "FrontSide" => Val::Number(0.0),
                            "BackSide" => Val::Number(1.0),
                            _ => Val::Str(format!("THREE.{member}")),
                        });
                    }
                }
                let value = self.eval(target)?;
                match value {
                    Val::Ref(id) => {
                        // position.x style reads from json arrays.
                        let object = &self.objects[id];
                        if let Some(array) = object.json.get(member).and_then(Value::as_array) {
                            let _ = array;
                        }
                        // transform component read: obj.position handled
                        // by caller patterns; direct reads unsupported.
                        return Err(format!("member read .{member} unsupported in subset"));
                    }
                    Val::Object(map) => map
                        .get(member)
                        .cloned()
                        .ok_or_else(|| format!("no field '{member}'"))?,
                    _ => return Err(format!("member .{member} on non-object")),
                }
            }
            Expr::Assign(target, value) => {
                let value = self.eval(value)?;
                self.assign(target, value.clone())?;
                value
            }
            Expr::New(callee, args) => {
                let kind = constructor_name(callee)
                    .ok_or_else(|| "unsupported constructor".to_string())?;
                let mut values = Vec::new();
                for arg in args {
                    values.push(self.eval(arg)?);
                }
                self.construct(&kind, values)?
            }
            Expr::Call(callee, args) => self.call(callee, args)?,
        })
    }

    fn assign(&mut self, target: &Expr, value: Val) -> Result<(), String> {
        match target {
            Expr::Ident(name) => {
                self.env.insert(name.clone(), value);
                Ok(())
            }
            Expr::Member(object_expr, member) => {
                // obj.position.x = v / obj.name = "..." / scene.fog = ...
                if let Expr::Member(inner, field) = object_expr.as_ref() {
                    if let Ok(Val::Ref(id)) = self.eval(inner) {
                        let index = match member.as_str() {
                            "x" => 0,
                            "y" => 1,
                            "z" => 2,
                            _ => return Err(format!("unsupported component .{member}")),
                        };
                        let n = value.as_number().ok_or("component must be a number")?;
                        let entry = self.objects[id]
                            .json
                            .entry(field.clone())
                            .or_insert_with(|| json!([0.0, 0.0, 0.0]));
                        if let Some(array) = entry.as_array_mut() {
                            while array.len() <= index {
                                array.push(json!(0.0));
                            }
                            array[index] = json!(n);
                        }
                        return Ok(());
                    }
                }
                if let Ok(Val::Ref(id)) = self.eval(object_expr) {
                    match member.as_str() {
                        "name" => {
                            if let Val::Str(name) = value {
                                self.objects[id].json.insert("name".into(), json!(name));
                            }
                        }
                        "castShadow" | "receiveShadow" | "visible" | "transparent" => {
                            if let Val::Bool(b) = value {
                                self.objects[id].json.insert(member.clone(), json!(b));
                            }
                        }
                        "fog" | "background" => {
                            let json_value = match &value {
                                Val::Ref(ref_id) => {
                                    Value::Object(self.objects[*ref_id].json.clone())
                                }
                                other => other.to_json(),
                            };
                            // Color object -> hex number form.
                            let json_value = if json_value.get("type").and_then(Value::as_str)
                                == Some("Color")
                            {
                                json_value.get("value").cloned().unwrap_or(json_value)
                            } else {
                                json_value
                            };
                            self.objects[id].json.insert(member.clone(), json_value);
                        }
                        "position" | "rotation" | "scale" => {
                            if let Val::Ref(ref_id) = value {
                                if let Some(array) = self.objects[ref_id].json.get("value").cloned()
                                {
                                    self.objects[id].json.insert(member.clone(), array);
                                }
                            }
                        }
                        _ => {
                            self.objects[id]
                                .json
                                .insert(member.clone(), value.to_json());
                        }
                    }
                    return Ok(());
                }
                Err("unsupported assignment target".into())
            }
            _ => Err("unsupported assignment target".into()),
        }
    }
}

fn constructor_name(expr: &Expr) -> Option<String> {
    match expr {
        Expr::Member(target, name) => {
            if let Expr::Ident(ns) = target.as_ref() {
                if ns == "THREE" {
                    return Some(name.clone());
                }
            }
            None
        }
        Expr::Ident(name) => Some(name.clone()),
        _ => None,
    }
}

impl Interpreter {
    fn construct(&mut self, kind: &str, args: Vec<Val>) -> Result<Val, String> {
        let num_arg = |i: usize, default: f64| -> f64 {
            args.get(i).and_then(|v| v.as_number()).unwrap_or(default)
        };
        let id = self.new_object(kind);
        match kind {
            "Scene" => {
                self.scene = Some(id);
            }
            "Group" | "Object3D" | "Bone" => {}
            "Mesh" | "SkinnedMesh" | "InstancedMesh" | "Points" | "Line" | "LineSegments"
            | "LineLoop" | "Sprite" => {
                if let Some(Val::Ref(geo)) = args.first() {
                    self.objects[id].geometry = Some(*geo);
                }
                if let Some(Val::Ref(mat)) = args.get(1) {
                    self.objects[id].material = Some(*mat);
                }
                if kind == "InstancedMesh" {
                    if let Some(count) = args.get(2).and_then(|v| v.as_number()) {
                        self.objects[id]
                            .json
                            .insert("count".into(), json!(count as u64));
                    }
                }
            }
            "PerspectiveCamera" => {
                let object = &mut self.objects[id];
                object.json.insert("fov".into(), json!(num_arg(0, 45.0)));
                object.json.insert("near".into(), json!(num_arg(2, 0.1)));
                object.json.insert("far".into(), json!(num_arg(3, 100.0)));
                self.camera = Some(id);
            }
            "OrthographicCamera" => {
                let object = &mut self.objects[id];
                object.json.insert("left".into(), json!(num_arg(0, -3.0)));
                object.json.insert("right".into(), json!(num_arg(1, 3.0)));
                object.json.insert("top".into(), json!(num_arg(2, 3.0)));
                object.json.insert("bottom".into(), json!(num_arg(3, -3.0)));
                object.json.insert("near".into(), json!(num_arg(4, 0.1)));
                object.json.insert("far".into(), json!(num_arg(5, 100.0)));
                self.camera = Some(id);
            }
            "DirectionalLight" | "AmbientLight" => {
                let object = &mut self.objects[id];
                object
                    .json
                    .insert("color".into(), json!(num_arg(0, 0xffffff as f64)));
                object
                    .json
                    .insert("intensity".into(), json!(num_arg(1, 1.0)));
            }
            "PointLight" => {
                let object = &mut self.objects[id];
                object
                    .json
                    .insert("color".into(), json!(num_arg(0, 0xffffff as f64)));
                object
                    .json
                    .insert("intensity".into(), json!(num_arg(1, 1.0)));
                object
                    .json
                    .insert("distance".into(), json!(num_arg(2, 0.0)));
            }
            "SpotLight" => {
                let object = &mut self.objects[id];
                object
                    .json
                    .insert("color".into(), json!(num_arg(0, 0xffffff as f64)));
                object
                    .json
                    .insert("intensity".into(), json!(num_arg(1, 1.0)));
                object
                    .json
                    .insert("distance".into(), json!(num_arg(2, 0.0)));
                object.json.insert("angle".into(), json!(num_arg(3, 0.6)));
                object
                    .json
                    .insert("penumbra".into(), json!(num_arg(4, 0.0)));
            }
            "HemisphereLight" => {
                let object = &mut self.objects[id];
                object
                    .json
                    .insert("color".into(), json!(num_arg(0, 0xffffff as f64)));
                object
                    .json
                    .insert("groundColor".into(), json!(num_arg(1, 0x444444 as f64)));
                object
                    .json
                    .insert("intensity".into(), json!(num_arg(2, 1.0)));
            }
            "RectAreaLight" => {
                let object = &mut self.objects[id];
                object
                    .json
                    .insert("color".into(), json!(num_arg(0, 0xffffff as f64)));
                object
                    .json
                    .insert("intensity".into(), json!(num_arg(1, 1.0)));
                object.json.insert("width".into(), json!(num_arg(2, 1.0)));
                object.json.insert("height".into(), json!(num_arg(3, 1.0)));
            }
            "Fog" => {
                let object = &mut self.objects[id];
                object
                    .json
                    .insert("color".into(), json!(num_arg(0, 0x000000 as f64)));
                object.json.insert("near".into(), json!(num_arg(1, 1.0)));
                object.json.insert("far".into(), json!(num_arg(2, 100.0)));
            }
            "FogExp2" => {
                let object = &mut self.objects[id];
                object
                    .json
                    .insert("color".into(), json!(num_arg(0, 0x000000 as f64)));
                object
                    .json
                    .insert("density".into(), json!(num_arg(1, 0.01)));
            }
            "Color" => {
                let value = match args.first() {
                    Some(Val::Number(n)) => json!(*n as u64),
                    Some(Val::Str(s)) => json!(s),
                    _ => json!(0xffffff),
                };
                self.objects[id].json.insert("value".into(), value);
            }
            "Vector3" => {
                self.objects[id].json.insert(
                    "value".into(),
                    json!([num_arg(0, 0.0), num_arg(1, 0.0), num_arg(2, 0.0)]),
                );
            }
            "TextureLoader" | "CubeTextureLoader" => {}
            _ if kind.ends_with("Geometry") => {
                self.geometry_args(id, kind, &args);
            }
            _ if kind.ends_with("Material") => {
                if let Some(Val::Object(fields)) = args.first() {
                    for (key, value) in fields {
                        let json_value = match value {
                            Val::Ref(ref_id) => {
                                let target = &self.objects[*ref_id];
                                if target.kind == "Color" {
                                    target.json.get("value").cloned().unwrap_or(Value::Null)
                                } else if target.kind == "Texture" {
                                    target.json.get("src").cloned().unwrap_or(Value::Null)
                                } else {
                                    Value::Object(target.json.clone())
                                }
                            }
                            other => other.to_json(),
                        };
                        self.objects[id].json.insert(key.clone(), json_value);
                    }
                }
            }
            "WebGLRenderer" | "OrbitControls" | "Clock" | "Raycaster" | "AnimationMixer" => {
                self.skip(
                    kind,
                    format!("{kind} setup is host code, not scene content"),
                );
            }
            other => {
                self.manual(
                    other,
                    format!("constructor THREE.{other} outside the documented subset"),
                );
            }
        }
        Ok(Val::Ref(id))
    }

    fn geometry_args(&mut self, id: usize, kind: &str, args: &[Val]) {
        let num_arg = |i: usize, default: f64| -> f64 {
            args.get(i).and_then(|v| v.as_number()).unwrap_or(default)
        };
        let object = &mut self.objects[id];
        let put = |object: &mut SourceObject, key: &str, value: f64| {
            object.json.insert(key.to_string(), json!(value));
        };
        match kind {
            "BoxGeometry" => {
                put(object, "width", num_arg(0, 1.0));
                put(object, "height", num_arg(1, 1.0));
                put(object, "depth", num_arg(2, 1.0));
            }
            "SphereGeometry" => {
                put(object, "radius", num_arg(0, 0.5));
                if args.len() > 3 {
                    put(object, "phiStart", num_arg(3, 0.0));
                    put(object, "phiLength", num_arg(4, std::f64::consts::TAU));
                    put(object, "thetaStart", num_arg(5, 0.0));
                    put(object, "thetaLength", num_arg(6, std::f64::consts::PI));
                }
            }
            "PlaneGeometry" => {
                put(object, "width", num_arg(0, 1.0));
                put(object, "height", num_arg(1, 1.0));
            }
            "CylinderGeometry" => {
                put(object, "radiusTop", num_arg(0, 0.5));
                put(object, "radiusBottom", num_arg(1, 0.5));
                put(object, "height", num_arg(2, 1.0));
                if let Some(Val::Bool(open)) = args.get(4) {
                    object.json.insert("openEnded".into(), json!(open));
                }
            }
            "ConeGeometry" => {
                put(object, "radius", num_arg(0, 0.5));
                put(object, "height", num_arg(1, 1.0));
            }
            "TorusGeometry" => {
                put(object, "radius", num_arg(0, 0.35));
                put(object, "tube", num_arg(1, 0.15));
                if args.len() > 4 {
                    put(object, "arc", num_arg(4, std::f64::consts::TAU));
                }
            }
            "CapsuleGeometry" => {
                put(object, "radius", num_arg(0, 0.5));
                put(object, "length", num_arg(1, 0.5));
            }
            "CircleGeometry" => {
                put(object, "radius", num_arg(0, 0.5));
                if args.len() > 2 {
                    put(object, "thetaStart", num_arg(2, 0.0));
                    put(object, "thetaLength", num_arg(3, std::f64::consts::TAU));
                }
            }
            "RingGeometry" => {
                put(object, "innerRadius", num_arg(0, 0.25));
                put(object, "outerRadius", num_arg(1, 0.5));
            }
            "TorusKnotGeometry" => {
                put(object, "radius", num_arg(0, 0.7));
                put(object, "tube", num_arg(1, 0.2));
                put(object, "tubularSegments", num_arg(2, 128.0));
                put(object, "radialSegments", num_arg(3, 12.0));
            }
            "TetrahedronGeometry"
            | "OctahedronGeometry"
            | "IcosahedronGeometry"
            | "DodecahedronGeometry" => {
                put(object, "radius", num_arg(0, 0.5));
                put(object, "detail", num_arg(1, 0.0));
            }
            "BufferGeometry" => {}
            other => {
                self.manual(
                    other,
                    format!("geometry constructor {other} with positional args outside subset; use scene JSON for its parameters"),
                );
            }
        }
    }

    fn call(&mut self, callee: &Expr, args: &[Expr]) -> Result<Val, String> {
        // Math.* functions.
        if let Expr::Member(target, name) = callee {
            if let Expr::Ident(ns) = target.as_ref() {
                if ns == "Math" {
                    let mut values = Vec::new();
                    for arg in args {
                        values.push(
                            self.eval(arg)?
                                .as_number()
                                .ok_or("Math arg must be number")?,
                        );
                    }
                    let a = values.first().copied().unwrap_or(0.0);
                    let b = values.get(1).copied().unwrap_or(0.0);
                    return Ok(Val::Number(match name.as_str() {
                        "sin" => a.sin(),
                        "cos" => a.cos(),
                        "tan" => a.tan(),
                        "sqrt" => a.sqrt(),
                        "abs" => a.abs(),
                        "floor" => a.floor(),
                        "ceil" => a.ceil(),
                        "round" => a.round(),
                        "pow" => a.powf(b),
                        "min" => a.min(b),
                        "max" => a.max(b),
                        "atan2" => a.atan2(b),
                        _ => return Err(format!("Math.{name} unsupported")),
                    }));
                }
                if ns == "console" {
                    return Ok(Val::Null);
                }
            }
        }
        if let Expr::Ident(name) = callee {
            if name == "requestAnimationFrame" {
                self.manual(
                    "requestAnimationFrame",
                    "procedural render/animation loop not converted; author animation as tracks"
                        .to_string(),
                );
                return Ok(Val::Null);
            }
        }
        // Method calls on constructed objects.
        if let Expr::Member(target, method) = callee {
            // obj.position.set(...) / obj.rotation.set / obj.scale.set
            if let Expr::Member(inner, field) = target.as_ref() {
                if method == "set" && ["position", "rotation", "scale"].contains(&field.as_str()) {
                    if let Ok(Val::Ref(id)) = self.eval(inner) {
                        let mut values = Vec::new();
                        for arg in args {
                            values.push(
                                self.eval(arg)?
                                    .as_number()
                                    .ok_or("set arg must be number")?,
                            );
                        }
                        while values.len() < 3 {
                            values.push(if field == "scale" { 1.0 } else { 0.0 });
                        }
                        self.objects[id]
                            .json
                            .insert(field.clone(), json!([values[0], values[1], values[2]]));
                        return Ok(Val::Null);
                    }
                }
                if method == "setScalar" && field == "scale" {
                    if let Ok(Val::Ref(id)) = self.eval(inner) {
                        let v = self
                            .eval(&args[0])?
                            .as_number()
                            .ok_or("setScalar arg must be number")?;
                        self.objects[id]
                            .json
                            .insert("scale".into(), json!([v, v, v]));
                        return Ok(Val::Null);
                    }
                }
            }
            if let Ok(Val::Ref(id)) = self.eval(target) {
                match method.as_str() {
                    "add" => {
                        for arg in args {
                            if let Val::Ref(child) = self.eval(arg)? {
                                if !self.objects[id].children.contains(&child) {
                                    self.objects[id].children.push(child);
                                }
                            }
                        }
                        return Ok(Val::Null);
                    }
                    "lookAt" => {
                        let mut values = Vec::new();
                        for arg in args {
                            match self.eval(arg)? {
                                Val::Number(n) => values.push(n),
                                Val::Ref(ref_id) => {
                                    if let Some(array) = self.objects[ref_id]
                                        .json
                                        .get("value")
                                        .and_then(Value::as_array)
                                    {
                                        for item in array {
                                            values.push(item.as_f64().unwrap_or(0.0));
                                        }
                                    }
                                }
                                _ => {}
                            }
                        }
                        if values.len() >= 3 {
                            self.objects[id]
                                .json
                                .insert("lookAt".into(), json!([values[0], values[1], values[2]]));
                        }
                        return Ok(Val::Null);
                    }
                    "load" => {
                        // TextureLoader.load("path")
                        let src = match args.first() {
                            Some(arg) => match self.eval(arg)? {
                                Val::Str(s) => s,
                                _ => String::new(),
                            },
                            None => String::new(),
                        };
                        let tex = self.new_object("Texture");
                        self.objects[tex].json.insert("src".into(), json!(src));
                        return Ok(Val::Ref(tex));
                    }
                    "setMatrixAt" => {
                        // inst.setMatrixAt(i, dummy.matrix)
                        if let Some(dummy_expr) = args.get(1) {
                            if let Expr::Member(dummy, _) = dummy_expr {
                                if let Ok(Val::Ref(dummy_id)) = self.eval(dummy) {
                                    let transform = json!({
                                        "position": self.objects[dummy_id].json.get("position").cloned().unwrap_or(json!([0,0,0])),
                                        "rotation": self.objects[dummy_id].json.get("rotation").cloned().unwrap_or(json!([0,0,0])),
                                        "scale": self.objects[dummy_id].json.get("scale").cloned().unwrap_or(json!([1,1,1])),
                                    });
                                    self.objects[id].instances.push(transform);
                                    return Ok(Val::Null);
                                }
                            }
                        }
                        self.manual(
                            "setMatrixAt",
                            "instance matrix not from a dummy Object3D; instances not converted"
                                .to_string(),
                        );
                        return Ok(Val::Null);
                    }
                    "updateMatrix"
                    | "updateProjectionMatrix"
                    | "setSize"
                    | "setPixelRatio"
                    | "appendChild"
                    | "render"
                    | "setAnimationLoop" => {
                        if method == "setAnimationLoop" {
                            self.manual(
                                "setAnimationLoop",
                                "procedural animation loop not converted; author animation as tracks".to_string(),
                            );
                        }
                        return Ok(Val::Null);
                    }
                    "rotateX" | "rotateY" | "rotateZ" => {
                        let angle = self
                            .eval(&args[0])?
                            .as_number()
                            .ok_or("rotate arg must be number")?;
                        let index = match method.as_str() {
                            "rotateX" => 0,
                            "rotateY" => 1,
                            _ => 2,
                        };
                        let entry = self.objects[id]
                            .json
                            .entry("rotation".to_string())
                            .or_insert_with(|| json!([0.0, 0.0, 0.0]));
                        if let Some(array) = entry.as_array_mut() {
                            let current = array[index].as_f64().unwrap_or(0.0);
                            array[index] = json!(current + angle);
                        }
                        return Ok(Val::Null);
                    }
                    "translateX" | "translateY" | "translateZ" => {
                        let amount = self
                            .eval(&args[0])?
                            .as_number()
                            .ok_or("translate arg must be number")?;
                        let index = match method.as_str() {
                            "translateX" => 0,
                            "translateY" => 1,
                            _ => 2,
                        };
                        let entry = self.objects[id]
                            .json
                            .entry("position".to_string())
                            .or_insert_with(|| json!([0.0, 0.0, 0.0]));
                        if let Some(array) = entry.as_array_mut() {
                            let current = array[index].as_f64().unwrap_or(0.0);
                            array[index] = json!(current + amount);
                        }
                        return Ok(Val::Null);
                    }
                    other => {
                        self.skip(
                            other,
                            format!("method .{other}() outside the documented subset"),
                        );
                        return Ok(Val::Null);
                    }
                }
            }
        }
        Err("unsupported call in subset".into())
    }
}

// ---------------------------------------------------------------------
// Statements
// ---------------------------------------------------------------------

impl Interpreter {
    fn run_statements(&mut self, parser: &mut Parser, top_level: bool) {
        loop {
            if parser.pos >= parser.toks.len() {
                break;
            }
            if parser.peek() == Some(&Tok::Punct("}".to_string())) {
                if top_level {
                    parser.pos += 1;
                    continue;
                }
                break;
            }
            self.statement += 1;
            self.run_statement(parser);
        }
    }

    fn run_statement(&mut self, parser: &mut Parser) {
        // import ... ;
        if parser.peek_ident("import") {
            self.skip("import", "module import (host wiring)".to_string());
            parser.skip_statement();
            return;
        }
        if parser.peek_ident("export") {
            parser.pos += 1;
            // export default <expr>; / export { ... };
            if parser.peek() == Some(&Tok::Punct("{".to_string())) {
                parser.skip_block();
                parser.eat_punct(";");
                return;
            }
            parser.eat_ident("default");
            self.run_statement(parser);
            return;
        }
        // Function declarations: procedural code = manual.
        if parser.peek_ident("function") {
            parser.pos += 1;
            let name = match parser.next() {
                Some(Tok::Ident(name)) => name,
                _ => "anonymous".to_string(),
            };
            // Skip params + body.
            if parser.eat_punct("(") {
                let mut depth = 1;
                while depth > 0 {
                    match parser.next() {
                        Some(Tok::Punct(p)) if p == "(" => depth += 1,
                        Some(Tok::Punct(p)) if p == ")" => depth -= 1,
                        None => break,
                        _ => {}
                    }
                }
            }
            parser.skip_block();
            self.manual(
                "function",
                format!("function {name}() not converted (procedural code); scene construction inside it must be inlined or ported"),
            );
            return;
        }
        if parser.peek_ident("if") || parser.peek_ident("while") || parser.peek_ident("switch") {
            let kind = match parser.next() {
                Some(Tok::Ident(name)) => name,
                _ => "control".to_string(),
            };
            // Skip condition parens then block/statement (+ else).
            if parser.eat_punct("(") {
                let mut depth = 1;
                while depth > 0 {
                    match parser.next() {
                        Some(Tok::Punct(p)) if p == "(" => depth += 1,
                        Some(Tok::Punct(p)) if p == ")" => depth -= 1,
                        None => break,
                        _ => {}
                    }
                }
            }
            if parser.peek() == Some(&Tok::Punct("{".to_string())) {
                parser.skip_block();
            } else {
                parser.skip_statement();
            }
            if parser.eat_ident("else") {
                if parser.peek() == Some(&Tok::Punct("{".to_string())) {
                    parser.skip_block();
                } else {
                    parser.skip_statement();
                }
            }
            self.manual(
                &kind,
                format!("{kind} control flow outside the documented subset; enclosed scene construction not converted"),
            );
            return;
        }
        if parser.peek_ident("for") {
            self.run_for(parser);
            return;
        }
        if parser.peek_ident("return") {
            parser.skip_statement();
            return;
        }
        // Declarations.
        if parser.peek_ident("const") || parser.peek_ident("let") || parser.peek_ident("var") {
            parser.pos += 1;
            // Destructuring: const {a} = ... -> manual.
            if parser.peek() == Some(&Tok::Punct("{".to_string()))
                || parser.peek() == Some(&Tok::Punct("[".to_string()))
            {
                self.manual(
                    "destructuring",
                    "destructuring declaration outside the documented subset".to_string(),
                );
                parser.skip_statement();
                return;
            }
            let name = match parser.next() {
                Some(Tok::Ident(name)) => name,
                _ => {
                    parser.skip_statement();
                    return;
                }
            };
            // TS type annotation: const x: THREE.Mesh = ...
            if parser.eat_punct(":") {
                // Skip type tokens until = or ;
                let mut depth = 0i32;
                while let Some(tok) = parser.peek().cloned() {
                    match &tok {
                        Tok::Punct(p) if p == "<" || p == "[" || p == "(" => depth += 1,
                        Tok::Punct(p) if p == ">" || p == "]" || p == ")" => depth -= 1,
                        Tok::Punct(p) if (p == "=" || p == ";") && depth <= 0 => break,
                        _ => {}
                    }
                    parser.pos += 1;
                }
            }
            if parser.eat_punct("=") {
                match parser.parse_expr() {
                    Ok(expr) => {
                        // Arrow function value = procedural.
                        if parser.peek() == Some(&Tok::Punct("=>".to_string())) {
                            parser.pos += 1;
                            if parser.peek() == Some(&Tok::Punct("{".to_string())) {
                                parser.skip_block();
                            } else {
                                parser.skip_statement();
                                return;
                            }
                            self.manual(
                                "arrow-function",
                                format!(
                                    "{name} = (...) => {{...}} not converted (procedural code)"
                                ),
                            );
                        } else {
                            match self.eval(&expr) {
                                Ok(value) => {
                                    self.env.insert(name, value);
                                }
                                Err(e) => self.manual("declaration", format!("{name}: {e}")),
                            }
                        }
                    }
                    Err(e) => {
                        self.manual("declaration", format!("{name}: {e}"));
                        parser.skip_statement();
                        return;
                    }
                }
            }
            parser.eat_punct(";");
            return;
        }
        // Expression statement.
        match parser.parse_expr() {
            Ok(expr) => {
                if let Err(e) = self.eval(&expr) {
                    self.manual("statement", e);
                }
            }
            Err(e) => {
                self.manual("statement", format!("unparseable statement: {e}"));
                parser.skip_statement();
                return;
            }
        }
        parser.eat_punct(";");
    }

    fn run_for(&mut self, parser: &mut Parser) {
        parser.pos += 1; // for
        if !parser.eat_punct("(") {
            self.manual("for", "malformed for loop".to_string());
            parser.skip_statement();
            return;
        }
        // Collect header tokens until matching ).
        let header_start = parser.pos;
        let mut depth = 1;
        while parser.pos < parser.toks.len() && depth > 0 {
            match &parser.toks[parser.pos] {
                Tok::Punct(p) if p == "(" => depth += 1,
                Tok::Punct(p) if p == ")" => {
                    depth -= 1;
                    if depth == 0 {
                        break;
                    }
                }
                _ => {}
            }
            parser.pos += 1;
        }
        let header: Vec<Tok> = parser.toks[header_start..parser.pos].to_vec();
        parser.eat_punct(")");
        // Body tokens.
        let body: Vec<Tok> = if parser.peek() == Some(&Tok::Punct("{".to_string())) {
            parser.pos += 1;
            let start = parser.pos;
            let mut depth = 1;
            while parser.pos < parser.toks.len() && depth > 0 {
                match &parser.toks[parser.pos] {
                    Tok::Punct(p) if p == "{" => depth += 1,
                    Tok::Punct(p) if p == "}" => {
                        depth -= 1;
                        if depth == 0 {
                            break;
                        }
                    }
                    _ => {}
                }
                parser.pos += 1;
            }
            let body = parser.toks[start..parser.pos].to_vec();
            parser.eat_punct("}");
            body
        } else {
            let start = parser.pos;
            parser.skip_statement();
            parser.toks[start..parser.pos].to_vec()
        };
        // Parse header: [let] i = start; i < end; i++ / i += step
        let mut header_parser = Parser {
            toks: header,
            pos: 0,
        };
        header_parser.eat_ident("let");
        header_parser.eat_ident("const");
        header_parser.eat_ident("var");
        let var = match header_parser.next() {
            Some(Tok::Ident(name)) => name,
            _ => {
                self.manual(
                    "for",
                    "for-of/for-in loops outside the documented subset (counted for only)"
                        .to_string(),
                );
                return;
            }
        };
        if header_parser.peek_ident("of") || header_parser.peek_ident("in") {
            self.manual(
                "for",
                "for-of/for-in loops outside the documented subset (counted for only)".to_string(),
            );
            return;
        }
        let start = if header_parser.eat_punct("=") {
            match header_parser.parse_expr().and_then(|e| self.eval(&e)) {
                Ok(Val::Number(n)) => n,
                _ => {
                    self.manual("for", "loop start must be a constant number".to_string());
                    return;
                }
            }
        } else {
            0.0
        };
        header_parser.eat_punct(";");
        // Condition: i < end | i <= end
        let mut inclusive = false;
        let end = {
            let _ = header_parser.next(); // var
            if header_parser.eat_punct("<=") {
                inclusive = true;
            } else if !header_parser.eat_punct("<") {
                self.manual(
                    "for",
                    "loop condition must be i < N or i <= N (counted for only)".to_string(),
                );
                return;
            }
            match header_parser.parse_expr().and_then(|e| self.eval(&e)) {
                Ok(Val::Number(n)) => n,
                _ => {
                    self.manual("for", "loop end must be a constant number".to_string());
                    return;
                }
            }
        };
        header_parser.eat_punct(";");
        // Step: i++ | i += step | i = i + step
        let step = {
            let rest: Vec<Tok> = header_parser.toks[header_parser.pos..].to_vec();
            if rest.iter().any(|t| *t == Tok::Punct("++".into())) {
                1.0
            } else if rest.iter().any(|t| *t == Tok::Punct("--".into())) {
                -1.0
            } else {
                match header_parser.parse_expr() {
                    Ok(Expr::Assign(_, value)) => match *value {
                        Expr::Binary(op, _, right) if op == "+" => self
                            .eval(&right)
                            .ok()
                            .and_then(|v| v.as_number())
                            .unwrap_or(1.0),
                        _ => 1.0,
                    },
                    _ => 1.0,
                }
            }
        };
        if step == 0.0 {
            self.manual("for", "loop step is zero".to_string());
            return;
        }
        let iterations = {
            let span = if inclusive {
                end - start + step
            } else {
                end - start
            };
            (span / step).ceil()
        };
        if !(0.0..=10_000.0).contains(&iterations) {
            self.manual(
                "for",
                format!("loop iteration count {iterations} outside 0..=10000 bound"),
            );
            return;
        }
        // Capture RMS loop template from the body before running.
        let rms_body = rms_loop_template(&body, &var, self);
        let mut node_names: Vec<String> = Vec::new();
        let mut i = start;
        let mut guard = 0usize;
        loop {
            let done = if step > 0.0 {
                if inclusive {
                    i > end
                } else {
                    i >= end
                }
            } else if inclusive {
                i < end
            } else {
                i <= end
            };
            if done || guard > 10_000 {
                break;
            }
            guard += 1;
            self.env.insert(var.clone(), Val::Number(i));
            self.loop_created = Some(Vec::new());
            let mut body_parser = Parser {
                toks: body.clone(),
                pos: 0,
            };
            self.run_statements(&mut body_parser, false);
            if let Some(created) = self.loop_created.take() {
                for id in created {
                    if let Some(name) = self.objects[id].json.get("name").and_then(Value::as_str) {
                        node_names.push(name.to_string());
                    }
                }
            }
            i += step;
        }
        self.loops.push(LoopInfo {
            var,
            start,
            end,
            step,
            inclusive,
            node_names,
            rms_body,
        });
    }

    fn object_json(&self, id: usize, depth: usize) -> Value {
        let object = &self.objects[id];
        let mut json = object.json.clone();
        if let Some(geo) = object.geometry {
            json.insert(
                "geometry".into(),
                Value::Object(self.objects[geo].json.clone()),
            );
        }
        if let Some(mat) = object.material {
            json.insert(
                "material".into(),
                Value::Object(self.objects[mat].json.clone()),
            );
        }
        if !object.instances.is_empty() {
            json.insert("instances".into(), Value::Array(object.instances.clone()));
            json.remove("count");
        }
        if depth < 64 && !object.children.is_empty() {
            let children: Vec<Value> = object
                .children
                .iter()
                .map(|child| self.object_json(*child, depth + 1))
                .collect();
            json.insert("children".into(), Value::Array(children));
        }
        Value::Object(json)
    }
}

// ---------------------------------------------------------------------
// RMS loop preservation
// ---------------------------------------------------------------------

fn expr_to_rms(expr: &Expr, var: &str, env: &BTreeMap<String, Val>) -> Option<String> {
    Some(match expr {
        Expr::Number(n) => {
            if *n == n.trunc() && n.abs() < 1e15 {
                format!("{}", *n as i64)
            } else {
                format!("{n}")
            }
        }
        Expr::Ident(name) => {
            if name == var {
                name.clone()
            } else {
                match env.get(name) {
                    Some(Val::Number(n)) => format!("{n}"),
                    _ => return None,
                }
            }
        }
        Expr::Unary(op, inner) if op == "-" => {
            format!("(-{})", expr_to_rms(inner, var, env)?)
        }
        Expr::Binary(op, left, right) if ["+", "-", "*", "/", "%"].contains(&op.as_str()) => {
            format!(
                "({} {} {})",
                expr_to_rms(left, var, env)?,
                op,
                expr_to_rms(right, var, env)?
            )
        }
        Expr::Member(target, member) => {
            if let Expr::Ident(ns) = target.as_ref() {
                if ns == "Math" && member == "PI" {
                    return Some("pi()".to_string());
                }
            }
            return None;
        }
        Expr::Call(callee, args) => {
            if let Expr::Member(target, name) = callee.as_ref() {
                if let Expr::Ident(ns) = target.as_ref() {
                    if ns == "Math" {
                        let rms_name = match name.as_str() {
                            "sin" | "cos" | "tan" | "sqrt" | "abs" | "floor" | "ceil" | "round" => {
                                name.as_str()
                            }
                            "pow" => "pow",
                            "min" => "min",
                            "max" => "max",
                            "atan2" => "atan2",
                            _ => return None,
                        };
                        let mut parts = Vec::new();
                        for arg in args {
                            parts.push(expr_to_rms(arg, var, env)?);
                        }
                        return Some(format!("{rms_name}({})", parts.join(", ")));
                    }
                }
            }
            return None;
        }
        _ => return None,
    })
}

fn name_expr_to_rms(expr: &Expr, var: &str) -> Option<String> {
    match expr {
        Expr::Template(parts) => {
            let mut out = String::from("\"");
            let mut uses_var = false;
            for part in parts {
                match part {
                    TemplatePart::Text(text) => out.push_str(text),
                    TemplatePart::Expr(inner) => {
                        if let Expr::Ident(name) = inner.as_ref() {
                            if name == var {
                                uses_var = true;
                                out.push_str(&format!("${{{var}}}"));
                                continue;
                            }
                        }
                        return None;
                    }
                }
            }
            out.push('"');
            if uses_var {
                Some(out)
            } else {
                None
            }
        }
        Expr::Binary(op, left, right) if op == "+" => {
            // "prefix-" + i
            if let (Expr::Str(prefix), Expr::Ident(name)) = (left.as_ref(), right.as_ref()) {
                if name == var {
                    return Some(format!("\"{prefix}${{{var}}}\""));
                }
            }
            None
        }
        _ => None,
    }
}

struct LoopTemplate {
    name_rms: String,
    position_rms: Option<[String; 3]>,
    rotation_rms: Option<[String; 3]>,
    scale_rms: Option<[String; 3]>,
}

/// Analyze a loop body for the simple mesh-creation pattern.
/// Returns None when the body is anything richer (the RMS then
/// contains the unrolled nodes, which is still exact).
fn analyze_loop_body(body: &[Tok], var: &str, env: &BTreeMap<String, Val>) -> Option<LoopTemplate> {
    let mut parser = Parser {
        toks: body.to_vec(),
        pos: 0,
    };
    let mut mesh_var: Option<String> = None;
    let mut name_rms: Option<String> = None;
    let mut position_rms = None;
    let mut rotation_rms = None;
    let mut scale_rms = None;
    let mut added = false;
    while parser.pos < parser.toks.len() {
        if parser.peek_ident("const") || parser.peek_ident("let") || parser.peek_ident("var") {
            parser.pos += 1;
            let name = match parser.next() {
                Some(Tok::Ident(name)) => name,
                _ => return None,
            };
            if !parser.eat_punct("=") {
                return None;
            }
            let expr = parser.parse_expr().ok()?;
            parser.eat_punct(";");
            match &expr {
                Expr::New(callee, _) => {
                    let kind = constructor_name(callee)?;
                    if kind != "Mesh" {
                        return None;
                    }
                    mesh_var = Some(name);
                }
                _ => return None,
            }
            continue;
        }
        let expr = parser.parse_expr().ok()?;
        parser.eat_punct(";");
        match &expr {
            Expr::Assign(target, value) => {
                if let Expr::Member(object, member) = target.as_ref() {
                    if let Expr::Ident(object_name) = object.as_ref() {
                        if Some(object_name) == mesh_var.as_ref() && member == "name" {
                            name_rms = name_expr_to_rms(value, var);
                            continue;
                        }
                        if Some(object_name) == mesh_var.as_ref()
                            && ["castShadow", "receiveShadow", "visible"].contains(&member.as_str())
                        {
                            continue;
                        }
                    }
                }
                return None;
            }
            Expr::Call(callee, args) => {
                if let Expr::Member(target, method) = callee.as_ref() {
                    if method == "add" {
                        added = true;
                        continue;
                    }
                    if method == "set" {
                        if let Expr::Member(inner, field) = target.as_ref() {
                            if let Expr::Ident(object_name) = inner.as_ref() {
                                if Some(object_name) == mesh_var.as_ref() && args.len() == 3 {
                                    let mut parts: Vec<String> = Vec::new();
                                    for arg in args {
                                        parts.push(expr_to_rms(arg, var, env)?);
                                    }
                                    let triple =
                                        [parts[0].clone(), parts[1].clone(), parts[2].clone()];
                                    match field.as_str() {
                                        "position" => position_rms = Some(triple),
                                        "rotation" => rotation_rms = Some(triple),
                                        "scale" => scale_rms = Some(triple),
                                        _ => return None,
                                    }
                                    continue;
                                }
                            }
                        }
                    }
                }
                return None;
            }
            _ => return None,
        }
    }
    if mesh_var.is_none() || !added {
        return None;
    }
    Some(LoopTemplate {
        name_rms: name_rms?,
        position_rms,
        rotation_rms,
        scale_rms,
    })
}

fn rms_loop_template(body: &[Tok], var: &str, interpreter: &Interpreter) -> Option<String> {
    // Placeholder: template is materialized after conversion
    // (needs the converted node's material/geometry). We store
    // the analysis in a side channel via encoding here.
    let template = analyze_loop_body(body, var, &interpreter.env)?;
    let encode = |triple: &Option<[String; 3]>| -> String {
        match triple {
            Some(parts) => parts.join("\u{1f}"),
            None => String::new(),
        }
    };
    Some(format!(
        "{}\u{1e}{}\u{1e}{}\u{1e}{}",
        template.name_rms,
        encode(&template.position_rms),
        encode(&template.rotation_rms),
        encode(&template.scale_rms)
    ))
}

/// Convert Three.js JS/TS source (documented subset) into the
/// same dual output as scene JSON.
pub fn convert_three_source(source: &str) -> Result<ConvertedScene, ThreeError> {
    let toks = lex(source)?;
    let mut interpreter = Interpreter {
        env: BTreeMap::new(),
        objects: Vec::new(),
        scene: None,
        camera: None,
        skipped: Vec::new(),
        manual: Vec::new(),
        statement: 0,
        loops: Vec::new(),
        loop_created: None,
    };
    let mut parser = Parser { toks, pos: 0 };
    interpreter.run_statements(&mut parser, true);

    let Some(scene_id) = interpreter.scene else {
        return Err(ThreeError {
            code: "three_source_no_scene",
            path: "$source".to_string(),
            message: "no `new THREE.Scene()` found in source subset".to_string(),
        });
    };
    let mut root = interpreter.object_json(scene_id, 0);
    if root.get("name").is_none() {
        if let Value::Object(map) = &mut root {
            map.insert("name".into(), json!("three-source-import"));
        }
    }
    let mut input = json!({"scene": root});
    if let Some(camera_id) = interpreter.camera {
        // Only attach when the camera was not added to the scene.
        let in_scene = interpreter.objects[scene_id].children.contains(&camera_id);
        if !in_scene {
            input["camera"] = interpreter.object_json(camera_id, 0);
        }
    }
    let mut converted = convert_three_scene(&input)?;
    // Merge source-level report entries at the front.
    let mut skipped = interpreter.skipped.clone();
    skipped.extend(converted.report.skipped.iter().cloned());
    converted.report.skipped = skipped;
    let mut manual = interpreter.manual.clone();
    manual.extend(converted.report.manual.iter().cloned());
    converted.report.manual = manual;
    converted.warnings = converted.report.warnings();

    // Preserve simple loops in RMS: replace unrolled add_node
    // lines for loop nodes with a for loop.
    for loop_info in &interpreter.loops {
        let Some(encoded) = &loop_info.rms_body else {
            continue;
        };
        if loop_info.node_names.len() < 2 {
            continue;
        }
        let parts: Vec<&str> = encoded.split('\u{1e}').collect();
        if parts.len() != 4 {
            continue;
        }
        let name_rms = parts[0];
        let decode = |text: &str| -> Option<Vec<String>> {
            if text.is_empty() {
                None
            } else {
                Some(text.split('\u{1f}').map(|s| s.to_string()).collect())
            }
        };
        let position = decode(parts[1]);
        let rotation = decode(parts[2]);
        let scale = decode(parts[3]);
        // Exactness guard: only position may depend on the loop
        // variable. Rotation (radians -> degrees) and scale
        // (geometry size factor) would risk 1-ulp drift between
        // the RON and RMS legs, so those loops stay unrolled.
        let depends_on_var = |exprs: &Option<Vec<String>>| -> bool {
            exprs
                .as_ref()
                .map(|parts| {
                    parts.iter().any(|part| {
                        part.split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
                            .any(|token| token == loop_info.var)
                    })
                })
                .unwrap_or(false)
        };
        if depends_on_var(&rotation) || depends_on_var(&scale) {
            continue;
        }
        let rotation = None;
        let scale = None;
        // First loop node in the project gives geometry/material.
        let Some(first) = converted
            .project
            .nodes
            .iter()
            .find(|n| loop_info.node_names.contains(&n.name))
            .cloned()
        else {
            continue;
        };
        // Build the loop add_node line from the first node's
        // RMS line, swapping name/transform for expressions.
        let rms = converted.rmscript.clone();
        let mut lines: Vec<String> = rms.lines().map(|l| l.to_string()).collect();
        let mut first_line: Option<String> = None;
        let mut insert_at: Option<usize> = None;
        let mut kept: Vec<String> = Vec::new();
        for line in lines.drain(..) {
            let is_loop_node = loop_info.node_names.iter().any(|name| {
                line.starts_with("add_node(") && line.contains(&format!("name: {name:?}"))
            });
            if is_loop_node {
                if first_line.is_none() {
                    first_line = Some(line.clone());
                    insert_at = Some(kept.len());
                }
                continue;
            }
            kept.push(line);
        }
        let (Some(template_line), Some(insert_at)) = (first_line, insert_at) else {
            continue;
        };
        let mut body = template_line;
        // name: "pillar-0" -> name: "pillar-${i}"
        if let Some(start) = body.find("name: ") {
            if let Some(end) = body[start..].find(", ") {
                body = format!(
                    "{}name: {}{}",
                    &body[..start],
                    name_rms,
                    &body[start + end..]
                );
            }
        }
        let replace_vec3 = |body: &str, field: &str, exprs: &Option<Vec<String>>| -> String {
            let Some(exprs) = exprs else {
                return body.to_string();
            };
            let needle = format!("{field}: vec3(");
            if let Some(start) = body.find(&needle) {
                if let Some(end) = body[start..].find(')') {
                    return format!(
                        "{}{field}: vec3({}, {}, {}){}",
                        &body[..start],
                        exprs[0],
                        exprs[1],
                        exprs[2],
                        &body[start + end + 1..]
                    );
                }
            }
            body.to_string()
        };
        body = replace_vec3(&body, "position", &position);
        body = replace_vec3(&body, "rotation", &rotation);
        body = replace_vec3(&body, "scale", &scale);
        let _ = first;
        let count = if loop_info.step == 1.0 && loop_info.start == 0.0 && !loop_info.inclusive {
            format!("range({})", loop_info.end as i64)
        } else {
            // General counted loop via while-free range math:
            // RMS range(n) only; offset/step folded into body
            // is not exact, so keep unrolled in that case.
            continue;
        };
        let loop_block = vec![
            format!(
                "// Preserved from source for loop ({} iterations).",
                loop_info.node_names.len()
            ),
            format!("for {} in {} {{", loop_info.var, count),
            format!("    {body}"),
            "}".to_string(),
        ];
        for (offset, line) in loop_block.into_iter().enumerate() {
            kept.insert(insert_at + offset, line);
        }
        converted.rmscript = kept.join("\n") + "\n";
        converted.report.converted.push(ReportEntry {
            path: "$source".to_string(),
            kind: "for".to_string(),
            detail: format!(
                "simple loop preserved as RMScript for loop ({} nodes)",
                loop_info.node_names.len()
            ),
        });
    }
    Ok(converted)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn source_subset_with_preserved_loop() {
        let source = r#"
            import * as THREE from "three";
            const scene = new THREE.Scene();
            scene.background = new THREE.Color(0x112233);
            const camera = new THREE.PerspectiveCamera(45, 1.7, 0.1, 100);
            camera.position.set(0, 2, 8);
            const mat = new THREE.MeshStandardMaterial({ color: 0xff0000, roughness: 0.5 });
            const geo = new THREE.BoxGeometry(1, 1, 1);
            for (let i = 0; i < 3; i++) {
                const box = new THREE.Mesh(geo, mat);
                box.name = `box-${i}`;
                box.position.set(i * 1.5, 0.5, 0);
                scene.add(box);
            }
            function animate() { requestAnimationFrame(animate); }
            animate();
        "#;
        let converted = convert_three_source(source).expect("convert");
        let names: Vec<&str> = converted
            .project
            .nodes
            .iter()
            .map(|n| n.name.as_str())
            .collect();
        assert!(
            names.contains(&"box-0") && names.contains(&"box-2"),
            "{names:?}"
        );
        assert!(
            converted.rmscript.contains("for i in range(3)"),
            "{}",
            converted.rmscript
        );
        assert!(converted.rmscript.contains("box-${i}"));
        assert!(
            converted.report.manual.iter().any(|e| e.kind == "function"),
            "{:?}",
            converted.report.manual
        );
        converted.project.validate().expect("valid");
    }
}
