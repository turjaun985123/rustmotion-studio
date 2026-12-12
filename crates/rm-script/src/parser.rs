//! Recursive-descent parser (RM-1053) producing an
//! editor-inspectable AST with stable node IDs and source ranges
//! (RM-1054). Doc comments attach to the following function
//! declaration (RM-1055).

use crate::lexer::{Lexer, StrPart, Token, TokenKind};
use crate::{ErrorKind, ScriptError, ScriptResult, Span};
use std::sync::Arc;

#[derive(Debug)]
pub struct Program {
    pub stmts: Vec<Stmt>,
    pub node_count: usize,
}

#[derive(Debug)]
pub struct Stmt {
    pub id: u32,
    pub span: Span,
    pub kind: StmtKind,
}

#[derive(Debug)]
pub enum StmtKind {
    Let {
        name: String,
        value: Expr,
    },
    Assign {
        name: String,
        op: AssignOp,
        value: Expr,
    },
    /// `record.field = value` / `list[i] = value` on a variable.
    AssignPath {
        name: String,
        path: Vec<PathSeg>,
        value: Expr,
    },
    FnDecl {
        name: String,
        params: Vec<String>,
        body: Arc<Vec<Stmt>>,
        doc: Option<String>,
    },
    If {
        cond: Expr,
        then: Vec<Stmt>,
        otherwise: Vec<Stmt>,
    },
    While {
        cond: Expr,
        body: Vec<Stmt>,
    },
    For {
        var: String,
        iter: Expr,
        body: Vec<Stmt>,
    },
    Return(Option<Expr>),
    Break,
    Continue,
    Expr(Expr),
    Block(Vec<Stmt>),
}

#[derive(Debug)]
pub enum PathSeg {
    Field(String),
    Index(Expr),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AssignOp {
    Set,
    Add,
    Sub,
    Mul,
    Div,
}

#[derive(Debug)]
pub struct Expr {
    pub id: u32,
    pub span: Span,
    pub kind: ExprKind,
}

#[derive(Debug)]
pub enum ExprKind {
    Null,
    Bool(bool),
    Number(f64),
    Duration(f64),
    Angle(f64),
    Str(Vec<StrSegment>),
    Ident(String),
    List(Vec<Expr>),
    Record(Vec<(String, Expr)>),
    Unary(UnOp, Box<Expr>),
    Binary(Box<Expr>, BinOp, Box<Expr>),
    Call(Box<Expr>, Vec<Expr>),
    Field(Box<Expr>, String),
    OptionalField(Box<Expr>, String),
    Index(Box<Expr>, Box<Expr>),
    Lambda {
        params: Vec<String>,
        body: Arc<Vec<Stmt>>,
    },
}

#[derive(Debug)]
pub enum StrSegment {
    Text(String),
    Expr(Expr),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum UnOp {
    Neg,
    Not,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    Eq,
    NotEq,
    Lt,
    LtEq,
    Gt,
    GtEq,
    And,
    Or,
    NullCoalesce,
}

pub fn parse(source: &str) -> ScriptResult<Program> {
    let tokens = Lexer::new(source).tokenize()?;
    let mut parser = Parser {
        tokens,
        pos: 0,
        next_id: 1,
        pending_doc: None,
    };
    let stmts = parser.parse_program()?;
    Ok(Program {
        node_count: parser.next_id as usize,
        stmts,
    })
}

/// Parse an interpolation sub-expression; spans are rebased onto
/// the enclosing file position approximately (line/col of the
/// `${` start).
fn parse_sub_expr(src: &str, base: Span, next_id: &mut u32) -> ScriptResult<Expr> {
    let tokens = Lexer::new(src).tokenize().map_err(|mut e| {
        if let Some(span) = &mut e.span {
            span.line = base.line;
            span.col += base.col;
        }
        e
    })?;
    let mut parser = Parser {
        tokens,
        pos: 0,
        next_id: *next_id,
        pending_doc: None,
    };
    let expr = parser.parse_expr()?;
    *next_id = parser.next_id;
    Ok(expr)
}

struct Parser {
    tokens: Vec<Token>,
    pos: usize,
    next_id: u32,
    pending_doc: Option<String>,
}

impl Parser {
    fn id(&mut self) -> u32 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    fn peek(&self) -> &TokenKind {
        &self.tokens[self.pos.min(self.tokens.len() - 1)].kind
    }

    fn peek_span(&self) -> Span {
        self.tokens[self.pos.min(self.tokens.len() - 1)].span
    }

    fn bump(&mut self) -> Token {
        let token = self.tokens[self.pos.min(self.tokens.len() - 1)].clone();
        if self.pos < self.tokens.len() - 1 {
            self.pos += 1;
        }
        token
    }

    fn eat(&mut self, kind: &TokenKind) -> bool {
        if self.peek() == kind {
            self.bump();
            true
        } else {
            false
        }
    }

    fn expect(&mut self, kind: &TokenKind, what: &str) -> ScriptResult<Token> {
        if self.peek() == kind {
            Ok(self.bump())
        } else {
            Err(self.error_here(format!("expected {what}, found {}", describe(self.peek()))))
        }
    }

    fn error_here(&self, message: String) -> ScriptError {
        ScriptError::new(ErrorKind::Parse, message, Some(self.peek_span()))
    }

    fn parse_program(&mut self) -> ScriptResult<Vec<Stmt>> {
        let mut stmts = Vec::new();
        while *self.peek() != TokenKind::Eof {
            if self.eat(&TokenKind::Semicolon) {
                continue;
            }
            stmts.push(self.parse_stmt()?);
        }
        Ok(stmts)
    }

    fn parse_block(&mut self) -> ScriptResult<Vec<Stmt>> {
        self.expect(&TokenKind::LBrace, "'{'")?;
        let mut stmts = Vec::new();
        while *self.peek() != TokenKind::RBrace {
            if *self.peek() == TokenKind::Eof {
                return Err(self.error_here("expected '}' to close block".into()));
            }
            if self.eat(&TokenKind::Semicolon) {
                continue;
            }
            stmts.push(self.parse_stmt()?);
        }
        self.bump(); // }
        Ok(stmts)
    }

    fn expect_semicolon(&mut self, context: &str) -> ScriptResult<()> {
        if self.eat(&TokenKind::Semicolon) {
            Ok(())
        } else {
            Err(self.error_here(format!(
                "expected ';' after {context}, found {}",
                describe(self.peek())
            )))
        }
    }

    fn parse_stmt(&mut self) -> ScriptResult<Stmt> {
        // Doc comments attach to the next fn declaration.
        while let TokenKind::DocComment(text) = self.peek().clone() {
            self.bump();
            match &mut self.pending_doc {
                Some(existing) => {
                    existing.push('\n');
                    existing.push_str(&text);
                }
                None => self.pending_doc = Some(text),
            }
        }
        let span = self.peek_span();
        let id = self.id();
        let kind = match self.peek().clone() {
            TokenKind::Let => {
                self.bump();
                let name = self.parse_ident("variable name after 'let'")?;
                self.expect(&TokenKind::Assign, "'=' in let binding")?;
                let value = self.parse_expr()?;
                self.expect_semicolon("let binding")?;
                StmtKind::Let { name, value }
            }
            TokenKind::Fn => {
                // `fn name(...)` declaration vs lambda expression
                // statement: declaration when an identifier follows.
                let next_is_ident = matches!(
                    self.tokens.get(self.pos + 1).map(|t| &t.kind),
                    Some(TokenKind::Ident(_))
                );
                if next_is_ident {
                    self.bump();
                    let name = self.parse_ident("function name")?;
                    let params = self.parse_params()?;
                    // Take the doc before parsing the body: nested
                    // declarations must not steal it.
                    let doc = self.pending_doc.take();
                    let body = Arc::new(self.parse_block()?);
                    StmtKind::FnDecl {
                        name,
                        params,
                        body,
                        doc,
                    }
                } else {
                    let expr = self.parse_expr()?;
                    self.expect_semicolon("expression")?;
                    StmtKind::Expr(expr)
                }
            }
            TokenKind::If => {
                self.bump();
                let cond = self.parse_expr()?;
                let then = self.parse_block()?;
                let otherwise = if self.eat(&TokenKind::Else) {
                    if *self.peek() == TokenKind::If {
                        vec![self.parse_stmt()?]
                    } else {
                        self.parse_block()?
                    }
                } else {
                    Vec::new()
                };
                StmtKind::If {
                    cond,
                    then,
                    otherwise,
                }
            }
            TokenKind::While => {
                self.bump();
                let cond = self.parse_expr()?;
                let body = self.parse_block()?;
                StmtKind::While { cond, body }
            }
            TokenKind::For => {
                self.bump();
                let var = self.parse_ident("loop variable")?;
                self.expect(&TokenKind::In, "'in' in for loop")?;
                let iter = self.parse_expr()?;
                let body = self.parse_block()?;
                StmtKind::For { var, iter, body }
            }
            TokenKind::Return => {
                self.bump();
                if self.eat(&TokenKind::Semicolon) {
                    StmtKind::Return(None)
                } else {
                    let value = self.parse_expr()?;
                    self.expect_semicolon("return value")?;
                    StmtKind::Return(Some(value))
                }
            }
            TokenKind::Break => {
                self.bump();
                self.expect_semicolon("break")?;
                StmtKind::Break
            }
            TokenKind::Continue => {
                self.bump();
                self.expect_semicolon("continue")?;
                StmtKind::Continue
            }
            TokenKind::LBrace => StmtKind::Block(self.parse_block()?),
            TokenKind::Ident(name) => {
                // Assignment forms need lookahead past the ident.
                let after = self.tokens.get(self.pos + 1).map(|t| &t.kind);
                match after {
                    Some(TokenKind::Assign)
                    | Some(TokenKind::PlusAssign)
                    | Some(TokenKind::MinusAssign)
                    | Some(TokenKind::StarAssign)
                    | Some(TokenKind::SlashAssign) => {
                        self.bump(); // name
                        let op_token = self.bump().kind;
                        let op = match op_token {
                            TokenKind::Assign => AssignOp::Set,
                            TokenKind::PlusAssign => AssignOp::Add,
                            TokenKind::MinusAssign => AssignOp::Sub,
                            TokenKind::StarAssign => AssignOp::Mul,
                            _ => AssignOp::Div,
                        };
                        let value = self.parse_expr()?;
                        self.expect_semicolon("assignment")?;
                        StmtKind::Assign { name, op, value }
                    }
                    Some(TokenKind::Dot) | Some(TokenKind::LBracket) => {
                        // Possible path assignment; scan ahead for
                        // a top-level '=' before ';'. Fall back to
                        // expression statement when absent.
                        if self.looks_like_path_assign() {
                            self.bump(); // name
                            let mut path = Vec::new();
                            loop {
                                if self.eat(&TokenKind::Dot) {
                                    let field = self.parse_ident("field name")?;
                                    path.push(PathSeg::Field(field));
                                } else if self.eat(&TokenKind::LBracket) {
                                    let index = self.parse_expr()?;
                                    self.expect(&TokenKind::RBracket, "']'")?;
                                    path.push(PathSeg::Index(index));
                                } else {
                                    break;
                                }
                            }
                            self.expect(&TokenKind::Assign, "'=' in assignment")?;
                            let value = self.parse_expr()?;
                            self.expect_semicolon("assignment")?;
                            StmtKind::AssignPath { name, path, value }
                        } else {
                            let expr = self.parse_expr()?;
                            self.expect_semicolon("expression")?;
                            StmtKind::Expr(expr)
                        }
                    }
                    _ => {
                        let expr = self.parse_expr()?;
                        self.expect_semicolon("expression")?;
                        StmtKind::Expr(expr)
                    }
                }
            }
            _ => {
                let expr = self.parse_expr()?;
                self.expect_semicolon("expression")?;
                StmtKind::Expr(expr)
            }
        };
        // A doc comment not followed by fn is dropped.
        if !matches!(kind, StmtKind::FnDecl { .. }) {
            self.pending_doc = None;
        }
        Ok(Stmt { id, span, kind })
    }

    fn looks_like_path_assign(&self) -> bool {
        let mut depth = 0i32;
        let mut i = self.pos;
        while i < self.tokens.len() {
            match &self.tokens[i].kind {
                TokenKind::LBracket | TokenKind::LParen | TokenKind::LBrace => depth += 1,
                TokenKind::RBracket | TokenKind::RParen | TokenKind::RBrace => {
                    depth -= 1;
                    if depth < 0 {
                        return false;
                    }
                }
                TokenKind::Assign if depth == 0 => return true,
                TokenKind::Semicolon | TokenKind::Eof if depth == 0 => return false,
                _ => {}
            }
            i += 1;
        }
        false
    }

    fn parse_ident(&mut self, what: &str) -> ScriptResult<String> {
        match self.peek().clone() {
            TokenKind::Ident(name) => {
                self.bump();
                Ok(name)
            }
            other => Err(self.error_here(format!("expected {what}, found {}", describe(&other)))),
        }
    }

    fn parse_params(&mut self) -> ScriptResult<Vec<String>> {
        self.expect(&TokenKind::LParen, "'(' before parameters")?;
        let mut params = Vec::new();
        if *self.peek() != TokenKind::RParen {
            loop {
                params.push(self.parse_ident("parameter name")?);
                if !self.eat(&TokenKind::Comma) {
                    break;
                }
            }
        }
        self.expect(&TokenKind::RParen, "')' after parameters")?;
        Ok(params)
    }

    pub fn parse_expr(&mut self) -> ScriptResult<Expr> {
        self.parse_null_coalesce()
    }

    fn binary(&mut self, left: Expr, op: BinOp, right: Expr) -> Expr {
        let span = Span::new(
            left.span.start,
            right.span.end,
            left.span.line,
            left.span.col,
        );
        Expr {
            id: self.id(),
            span,
            kind: ExprKind::Binary(Box::new(left), op, Box::new(right)),
        }
    }

    fn parse_null_coalesce(&mut self) -> ScriptResult<Expr> {
        let mut left = self.parse_or()?;
        while *self.peek() == TokenKind::QuestionQuestion {
            self.bump();
            let right = self.parse_or()?;
            left = self.binary(left, BinOp::NullCoalesce, right);
        }
        Ok(left)
    }

    fn parse_or(&mut self) -> ScriptResult<Expr> {
        let mut left = self.parse_and()?;
        while *self.peek() == TokenKind::OrOr {
            self.bump();
            let right = self.parse_and()?;
            left = self.binary(left, BinOp::Or, right);
        }
        Ok(left)
    }

    fn parse_and(&mut self) -> ScriptResult<Expr> {
        let mut left = self.parse_equality()?;
        while *self.peek() == TokenKind::AndAnd {
            self.bump();
            let right = self.parse_equality()?;
            left = self.binary(left, BinOp::And, right);
        }
        Ok(left)
    }

    fn parse_equality(&mut self) -> ScriptResult<Expr> {
        let mut left = self.parse_comparison()?;
        loop {
            let op = match self.peek() {
                TokenKind::EqEq => BinOp::Eq,
                TokenKind::NotEq => BinOp::NotEq,
                _ => break,
            };
            self.bump();
            let right = self.parse_comparison()?;
            left = self.binary(left, op, right);
        }
        Ok(left)
    }

    fn parse_comparison(&mut self) -> ScriptResult<Expr> {
        let mut left = self.parse_additive()?;
        loop {
            let op = match self.peek() {
                TokenKind::Lt => BinOp::Lt,
                TokenKind::LtEq => BinOp::LtEq,
                TokenKind::Gt => BinOp::Gt,
                TokenKind::GtEq => BinOp::GtEq,
                _ => break,
            };
            self.bump();
            let right = self.parse_additive()?;
            left = self.binary(left, op, right);
        }
        Ok(left)
    }

    fn parse_additive(&mut self) -> ScriptResult<Expr> {
        let mut left = self.parse_multiplicative()?;
        loop {
            let op = match self.peek() {
                TokenKind::Plus => BinOp::Add,
                TokenKind::Minus => BinOp::Sub,
                _ => break,
            };
            self.bump();
            let right = self.parse_multiplicative()?;
            left = self.binary(left, op, right);
        }
        Ok(left)
    }

    fn parse_multiplicative(&mut self) -> ScriptResult<Expr> {
        let mut left = self.parse_unary()?;
        loop {
            let op = match self.peek() {
                TokenKind::Star => BinOp::Mul,
                TokenKind::Slash => BinOp::Div,
                TokenKind::Percent => BinOp::Mod,
                _ => break,
            };
            self.bump();
            let right = self.parse_unary()?;
            left = self.binary(left, op, right);
        }
        Ok(left)
    }

    fn parse_unary(&mut self) -> ScriptResult<Expr> {
        let span = self.peek_span();
        match self.peek() {
            TokenKind::Minus => {
                self.bump();
                let inner = self.parse_unary()?;
                Ok(Expr {
                    id: self.id(),
                    span,
                    kind: ExprKind::Unary(UnOp::Neg, Box::new(inner)),
                })
            }
            TokenKind::Bang => {
                self.bump();
                let inner = self.parse_unary()?;
                Ok(Expr {
                    id: self.id(),
                    span,
                    kind: ExprKind::Unary(UnOp::Not, Box::new(inner)),
                })
            }
            _ => self.parse_postfix(),
        }
    }

    fn parse_postfix(&mut self) -> ScriptResult<Expr> {
        let mut expr = self.parse_primary()?;
        loop {
            let span = self.peek_span();
            match self.peek().clone() {
                TokenKind::LParen => {
                    self.bump();
                    let mut args = Vec::new();
                    if *self.peek() != TokenKind::RParen {
                        loop {
                            args.push(self.parse_expr()?);
                            if !self.eat(&TokenKind::Comma) {
                                break;
                            }
                            if *self.peek() == TokenKind::RParen {
                                break;
                            }
                        }
                    }
                    self.expect(&TokenKind::RParen, "')' after arguments")?;
                    expr = Expr {
                        id: self.id(),
                        span: expr.span,
                        kind: ExprKind::Call(Box::new(expr), args),
                    };
                }
                TokenKind::Dot => {
                    self.bump();
                    let field = self.parse_ident("field name after '.'")?;
                    expr = Expr {
                        id: self.id(),
                        span,
                        kind: ExprKind::Field(Box::new(expr), field),
                    };
                }
                TokenKind::QuestionDot => {
                    self.bump();
                    let field = self.parse_ident("field name after '?.'")?;
                    expr = Expr {
                        id: self.id(),
                        span,
                        kind: ExprKind::OptionalField(Box::new(expr), field),
                    };
                }
                TokenKind::LBracket => {
                    self.bump();
                    let index = self.parse_expr()?;
                    self.expect(&TokenKind::RBracket, "']'")?;
                    expr = Expr {
                        id: self.id(),
                        span,
                        kind: ExprKind::Index(Box::new(expr), Box::new(index)),
                    };
                }
                _ => break,
            }
        }
        Ok(expr)
    }

    fn parse_primary(&mut self) -> ScriptResult<Expr> {
        let token = self.bump();
        let span = token.span;
        let id = self.id();
        let kind = match token.kind {
            TokenKind::Null => ExprKind::Null,
            TokenKind::True => ExprKind::Bool(true),
            TokenKind::False => ExprKind::Bool(false),
            TokenKind::Number(n) => ExprKind::Number(n),
            TokenKind::Duration(s) => ExprKind::Duration(s),
            TokenKind::Angle(d) => ExprKind::Angle(d),
            TokenKind::Str(parts) => {
                let mut segments = Vec::new();
                for part in parts {
                    match part {
                        StrPart::Text(text) => segments.push(StrSegment::Text(text)),
                        StrPart::Expr(src, base) => {
                            let expr = parse_sub_expr(&src, base, &mut self.next_id)?;
                            segments.push(StrSegment::Expr(expr));
                        }
                    }
                }
                ExprKind::Str(segments)
            }
            TokenKind::Ident(name) => ExprKind::Ident(name),
            TokenKind::LParen => {
                let inner = self.parse_expr()?;
                self.expect(&TokenKind::RParen, "')'")?;
                return Ok(inner);
            }
            TokenKind::LBracket => {
                let mut items = Vec::new();
                if *self.peek() != TokenKind::RBracket {
                    loop {
                        items.push(self.parse_expr()?);
                        if !self.eat(&TokenKind::Comma) {
                            break;
                        }
                        if *self.peek() == TokenKind::RBracket {
                            break;
                        }
                    }
                }
                self.expect(&TokenKind::RBracket, "']'")?;
                ExprKind::List(items)
            }
            TokenKind::LBrace => {
                let mut fields = Vec::new();
                if *self.peek() != TokenKind::RBrace {
                    loop {
                        let key = match self.peek().clone() {
                            TokenKind::Ident(name) => {
                                self.bump();
                                name
                            }
                            TokenKind::Str(parts) => {
                                self.bump();
                                let mut text = String::new();
                                for part in parts {
                                    match part {
                                        StrPart::Text(t) => text.push_str(&t),
                                        StrPart::Expr(_, _) => {
                                            return Err(ScriptError::new(
                                                ErrorKind::Parse,
                                                "record keys cannot interpolate",
                                                Some(span),
                                            ))
                                        }
                                    }
                                }
                                text
                            }
                            other => {
                                return Err(self.error_here(format!(
                                    "expected record key, found {}",
                                    describe(&other)
                                )))
                            }
                        };
                        self.expect(&TokenKind::Colon, "':' after record key")?;
                        let value = self.parse_expr()?;
                        fields.push((key, value));
                        if !self.eat(&TokenKind::Comma) {
                            break;
                        }
                        if *self.peek() == TokenKind::RBrace {
                            break;
                        }
                    }
                }
                self.expect(&TokenKind::RBrace, "'}'")?;
                ExprKind::Record(fields)
            }
            TokenKind::Fn => {
                let params = self.parse_params()?;
                let body = Arc::new(self.parse_block()?);
                ExprKind::Lambda { params, body }
            }
            other => {
                return Err(ScriptError::new(
                    ErrorKind::Parse,
                    format!("expected expression, found {}", describe(&other)),
                    Some(span),
                ))
            }
        };
        Ok(Expr { id, span, kind })
    }
}

fn describe(kind: &TokenKind) -> String {
    match kind {
        TokenKind::Eof => "end of file".to_string(),
        TokenKind::Ident(name) => format!("identifier '{name}'"),
        TokenKind::Number(n) => format!("number {n}"),
        TokenKind::Str(_) => "string".to_string(),
        other => format!("'{other:?}'"),
    }
}

/// Collect direct `name(...)` calls for the linter.
pub fn collect_calls_stmt(stmt: &Stmt, out: &mut Vec<(String, Span)>) {
    match &stmt.kind {
        StmtKind::Let { value, .. } => collect_calls_expr(value, out),
        StmtKind::Assign { value, .. } => collect_calls_expr(value, out),
        StmtKind::AssignPath { path, value, .. } => {
            for seg in path {
                if let PathSeg::Index(expr) = seg {
                    collect_calls_expr(expr, out);
                }
            }
            collect_calls_expr(value, out);
        }
        StmtKind::FnDecl { body, .. } => {
            for s in body.iter() {
                collect_calls_stmt(s, out);
            }
        }
        StmtKind::If {
            cond,
            then,
            otherwise,
        } => {
            collect_calls_expr(cond, out);
            for s in then.iter().chain(otherwise.iter()) {
                collect_calls_stmt(s, out);
            }
        }
        StmtKind::While { cond, body } => {
            collect_calls_expr(cond, out);
            for s in body {
                collect_calls_stmt(s, out);
            }
        }
        StmtKind::For { iter, body, .. } => {
            collect_calls_expr(iter, out);
            for s in body {
                collect_calls_stmt(s, out);
            }
        }
        StmtKind::Return(Some(expr)) => collect_calls_expr(expr, out),
        StmtKind::Expr(expr) => collect_calls_expr(expr, out),
        StmtKind::Block(stmts) => {
            for s in stmts {
                collect_calls_stmt(s, out);
            }
        }
        _ => {}
    }
}

fn collect_calls_expr(expr: &Expr, out: &mut Vec<(String, Span)>) {
    match &expr.kind {
        ExprKind::Call(callee, args) => {
            if let ExprKind::Ident(name) = &callee.kind {
                out.push((name.clone(), callee.span));
            } else {
                collect_calls_expr(callee, out);
            }
            for arg in args {
                collect_calls_expr(arg, out);
            }
        }
        ExprKind::Binary(l, _, r) => {
            collect_calls_expr(l, out);
            collect_calls_expr(r, out);
        }
        ExprKind::Unary(_, inner)
        | ExprKind::Field(inner, _)
        | ExprKind::OptionalField(inner, _) => collect_calls_expr(inner, out),
        ExprKind::Index(a, b) => {
            collect_calls_expr(a, out);
            collect_calls_expr(b, out);
        }
        ExprKind::List(items) => {
            for item in items {
                collect_calls_expr(item, out);
            }
        }
        ExprKind::Record(fields) => {
            for (_, value) in fields {
                collect_calls_expr(value, out);
            }
        }
        ExprKind::Str(segments) => {
            for seg in segments {
                if let StrSegment::Expr(expr) = seg {
                    collect_calls_expr(expr, out);
                }
            }
        }
        ExprKind::Lambda { body, .. } => {
            for s in body.iter() {
                collect_calls_stmt(s, out);
            }
        }
        _ => {}
    }
}
