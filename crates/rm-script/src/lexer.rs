//! Unicode-aware lexer with precise spans (RM-1052, RM-1056).
//! Identifiers may be Bangla or any alphabetic script; keywords
//! are ASCII. Strings support escapes, `${}` interpolation, and
//! `"""` multiline form (RM-1059). Numeric suffixes `s`, `ms`,
//! `deg` produce duration/angle literals (RM-1057).

use crate::{ErrorKind, ScriptError, ScriptResult, Span};

#[derive(Debug, Clone, PartialEq)]
pub enum StrPart {
    Text(String),
    /// Interpolation expression source + its span in the file.
    Expr(String, Span),
}

#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind {
    Number(f64),
    Duration(f64),
    Angle(f64),
    Str(Vec<StrPart>),
    Ident(String),
    /// `///` doc comment text (preserved for tooling, RM-1055).
    DocComment(String),
    Let,
    Fn,
    If,
    Else,
    While,
    For,
    In,
    Return,
    Break,
    Continue,
    True,
    False,
    Null,
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    EqEq,
    NotEq,
    Lt,
    LtEq,
    Gt,
    GtEq,
    AndAnd,
    OrOr,
    Bang,
    Assign,
    PlusAssign,
    MinusAssign,
    StarAssign,
    SlashAssign,
    QuestionQuestion,
    QuestionDot,
    Dot,
    Comma,
    Semicolon,
    Colon,
    LParen,
    RParen,
    LBrace,
    RBrace,
    LBracket,
    RBracket,
    Arrow,
    Eof,
}

#[derive(Debug, Clone)]
pub struct Token {
    pub kind: TokenKind,
    pub span: Span,
}

pub struct Lexer<'a> {
    src: &'a str,
    bytes: &'a [u8],
    pos: usize,
    line: u32,
    col: u32,
}

impl<'a> Lexer<'a> {
    pub fn new(src: &'a str) -> Lexer<'a> {
        Lexer {
            src,
            bytes: src.as_bytes(),
            pos: 0,
            line: 1,
            col: 1,
        }
    }

    fn peek_char(&self) -> Option<char> {
        self.src[self.pos..].chars().next()
    }

    fn peek2(&self) -> Option<char> {
        let mut it = self.src[self.pos..].chars();
        it.next()?;
        it.next()
    }

    fn bump(&mut self) -> Option<char> {
        let c = self.peek_char()?;
        self.pos += c.len_utf8();
        if c == '\n' {
            self.line += 1;
            self.col = 1;
        } else {
            self.col += 1;
        }
        Some(c)
    }

    fn span(&self, start: usize, line: u32, col: u32) -> Span {
        Span::new(start, self.pos, line, col)
    }

    fn err(&self, message: String, start: usize, line: u32, col: u32) -> ScriptError {
        ScriptError::new(
            ErrorKind::Lex,
            message,
            Some(Span::new(start, self.pos.max(start + 1), line, col)),
        )
    }

    pub fn tokenize(mut self) -> ScriptResult<Vec<Token>> {
        let mut tokens = Vec::new();
        loop {
            self.skip_trivia(&mut tokens)?;
            let start = self.pos;
            let (line, col) = (self.line, self.col);
            let Some(c) = self.peek_char() else {
                tokens.push(Token {
                    kind: TokenKind::Eof,
                    span: Span::new(start, start, line, col),
                });
                return Ok(tokens);
            };
            let kind = match c {
                '+' => {
                    self.bump();
                    if self.peek_char() == Some('=') {
                        self.bump();
                        TokenKind::PlusAssign
                    } else {
                        TokenKind::Plus
                    }
                }
                '-' => {
                    self.bump();
                    match self.peek_char() {
                        Some('=') => {
                            self.bump();
                            TokenKind::MinusAssign
                        }
                        Some('>') => {
                            self.bump();
                            TokenKind::Arrow
                        }
                        _ => TokenKind::Minus,
                    }
                }
                '*' => {
                    self.bump();
                    if self.peek_char() == Some('=') {
                        self.bump();
                        TokenKind::StarAssign
                    } else {
                        TokenKind::Star
                    }
                }
                '/' => {
                    self.bump();
                    if self.peek_char() == Some('=') {
                        self.bump();
                        TokenKind::SlashAssign
                    } else {
                        TokenKind::Slash
                    }
                }
                '%' => {
                    self.bump();
                    TokenKind::Percent
                }
                '=' => {
                    self.bump();
                    if self.peek_char() == Some('=') {
                        self.bump();
                        TokenKind::EqEq
                    } else {
                        TokenKind::Assign
                    }
                }
                '!' => {
                    self.bump();
                    if self.peek_char() == Some('=') {
                        self.bump();
                        TokenKind::NotEq
                    } else {
                        TokenKind::Bang
                    }
                }
                '<' => {
                    self.bump();
                    if self.peek_char() == Some('=') {
                        self.bump();
                        TokenKind::LtEq
                    } else {
                        TokenKind::Lt
                    }
                }
                '>' => {
                    self.bump();
                    if self.peek_char() == Some('=') {
                        self.bump();
                        TokenKind::GtEq
                    } else {
                        TokenKind::Gt
                    }
                }
                '&' => {
                    self.bump();
                    if self.peek_char() == Some('&') {
                        self.bump();
                        TokenKind::AndAnd
                    } else {
                        return Err(self.err(
                            "single '&' is not an operator; use '&&'".into(),
                            start,
                            line,
                            col,
                        ));
                    }
                }
                '|' => {
                    self.bump();
                    if self.peek_char() == Some('|') {
                        self.bump();
                        TokenKind::OrOr
                    } else {
                        return Err(self.err(
                            "single '|' is not an operator; use '||'".into(),
                            start,
                            line,
                            col,
                        ));
                    }
                }
                '?' => {
                    self.bump();
                    match self.peek_char() {
                        Some('?') => {
                            self.bump();
                            TokenKind::QuestionQuestion
                        }
                        Some('.') => {
                            self.bump();
                            TokenKind::QuestionDot
                        }
                        _ => {
                            return Err(self.err(
                                "'?' must be '??' (null coalesce) or '?.' (optional chain)".into(),
                                start,
                                line,
                                col,
                            ))
                        }
                    }
                }
                '.' => {
                    self.bump();
                    TokenKind::Dot
                }
                ',' => {
                    self.bump();
                    TokenKind::Comma
                }
                ';' => {
                    self.bump();
                    TokenKind::Semicolon
                }
                ':' => {
                    self.bump();
                    TokenKind::Colon
                }
                '(' => {
                    self.bump();
                    TokenKind::LParen
                }
                ')' => {
                    self.bump();
                    TokenKind::RParen
                }
                '{' => {
                    self.bump();
                    TokenKind::LBrace
                }
                '}' => {
                    self.bump();
                    TokenKind::RBrace
                }
                '[' => {
                    self.bump();
                    TokenKind::LBracket
                }
                ']' => {
                    self.bump();
                    TokenKind::RBracket
                }
                '"' => self.lex_string(start, line, col)?,
                c if c.is_ascii_digit() => self.lex_number(start, line, col)?,
                c if c == '_' || c.is_alphabetic() => self.lex_ident(),
                other => {
                    self.bump();
                    return Err(self.err(
                        format!("unexpected character '{other}'"),
                        start,
                        line,
                        col,
                    ));
                }
            };
            tokens.push(Token {
                kind,
                span: self.span(start, line, col),
            });
        }
    }

    fn skip_trivia(&mut self, tokens: &mut Vec<Token>) -> ScriptResult<()> {
        loop {
            let start = self.pos;
            let (line, col) = (self.line, self.col);
            match (self.peek_char(), self.peek2()) {
                (Some(c), _) if c.is_whitespace() => {
                    self.bump();
                }
                (Some('/'), Some('/')) => {
                    // Doc comment: /// (but not ////).
                    let third = self.src[self.pos..].chars().nth(2);
                    let fourth = self.src[self.pos..].chars().nth(3);
                    let is_doc = third == Some('/') && fourth != Some('/');
                    let mut text = String::new();
                    while let Some(c) = self.peek_char() {
                        if c == '\n' {
                            break;
                        }
                        text.push(c);
                        self.bump();
                    }
                    if is_doc {
                        tokens.push(Token {
                            kind: TokenKind::DocComment(
                                text.trim_start_matches('/').trim().to_string(),
                            ),
                            span: self.span(start, line, col),
                        });
                    }
                }
                (Some('/'), Some('*')) => {
                    self.bump();
                    self.bump();
                    let mut depth = 1;
                    while depth > 0 {
                        match (self.peek_char(), self.peek2()) {
                            (None, _) => {
                                return Err(self.err(
                                    "unterminated block comment".into(),
                                    start,
                                    line,
                                    col,
                                ))
                            }
                            (Some('/'), Some('*')) => {
                                depth += 1;
                                self.bump();
                                self.bump();
                            }
                            (Some('*'), Some('/')) => {
                                depth -= 1;
                                self.bump();
                                self.bump();
                            }
                            _ => {
                                self.bump();
                            }
                        }
                    }
                }
                _ => return Ok(()),
            }
        }
    }

    fn lex_ident(&mut self) -> TokenKind {
        let start = self.pos;
        while let Some(c) = self.peek_char() {
            if c == '_' || c.is_alphanumeric() {
                self.bump();
            } else {
                break;
            }
        }
        match &self.src[start..self.pos] {
            "let" => TokenKind::Let,
            "fn" => TokenKind::Fn,
            "if" => TokenKind::If,
            "else" => TokenKind::Else,
            "while" => TokenKind::While,
            "for" => TokenKind::For,
            "in" => TokenKind::In,
            "return" => TokenKind::Return,
            "break" => TokenKind::Break,
            "continue" => TokenKind::Continue,
            "true" => TokenKind::True,
            "false" => TokenKind::False,
            "null" => TokenKind::Null,
            other => TokenKind::Ident(other.to_string()),
        }
    }

    fn lex_number(&mut self, start: usize, line: u32, col: u32) -> ScriptResult<TokenKind> {
        while matches!(self.peek_char(), Some(c) if c.is_ascii_digit() || c == '_') {
            self.bump();
        }
        // Fractional part, but not `1.method` or `1..2` style.
        if self.peek_char() == Some('.') && matches!(self.peek2(), Some(c) if c.is_ascii_digit()) {
            self.bump();
            while matches!(self.peek_char(), Some(c) if c.is_ascii_digit()) {
                self.bump();
            }
        }
        if matches!(self.peek_char(), Some('e') | Some('E')) {
            let save = (self.pos, self.line, self.col);
            self.bump();
            if matches!(self.peek_char(), Some('+') | Some('-')) {
                self.bump();
            }
            if matches!(self.peek_char(), Some(c) if c.is_ascii_digit()) {
                while matches!(self.peek_char(), Some(c) if c.is_ascii_digit()) {
                    self.bump();
                }
            } else {
                (self.pos, self.line, self.col) = save;
            }
        }
        let text: String = self.src[start..self.pos]
            .chars()
            .filter(|c| *c != '_')
            .collect();
        let value: f64 = text
            .parse()
            .map_err(|_| self.err(format!("invalid number '{text}'"), start, line, col))?;
        // Unit suffixes: 2s, 500ms, 45deg. Only when the suffix is
        // not part of a longer identifier.
        let rest = &self.src[self.pos..];
        for (suffix, make) in [("ms", 0u8), ("deg", 1u8), ("s", 2u8)] {
            if let Some(after) = rest.strip_prefix(suffix) {
                let boundary = after
                    .chars()
                    .next()
                    .map(|c| !(c == '_' || c.is_alphanumeric()))
                    .unwrap_or(true);
                if boundary {
                    for _ in suffix.chars() {
                        self.bump();
                    }
                    return Ok(match make {
                        0 => TokenKind::Duration(value / 1000.0),
                        1 => TokenKind::Angle(value),
                        _ => TokenKind::Duration(value),
                    });
                }
            }
        }
        Ok(TokenKind::Number(value))
    }

    fn lex_string(&mut self, start: usize, line: u32, col: u32) -> ScriptResult<TokenKind> {
        // Multiline """...""" (no interpolation escapes except ${}).
        if self.src[self.pos..].starts_with("\"\"\"") {
            self.bump();
            self.bump();
            self.bump();
            let mut parts = Vec::new();
            let mut text = String::new();
            loop {
                if self.pos >= self.bytes.len() {
                    return Err(self.err("unterminated multiline string".into(), start, line, col));
                }
                if self.src[self.pos..].starts_with("\"\"\"") {
                    self.bump();
                    self.bump();
                    self.bump();
                    break;
                }
                if self.src[self.pos..].starts_with("${") {
                    if !text.is_empty() {
                        parts.push(StrPart::Text(std::mem::take(&mut text)));
                    }
                    parts.push(self.lex_interpolation(start, line, col)?);
                    continue;
                }
                let c = self.bump().unwrap_or('\0');
                text.push(c);
            }
            if !text.is_empty() || parts.is_empty() {
                parts.push(StrPart::Text(text));
            }
            return Ok(TokenKind::Str(parts));
        }
        self.bump(); // opening quote
        let mut parts = Vec::new();
        let mut text = String::new();
        loop {
            match self.peek_char() {
                None | Some('\n') => {
                    return Err(self.err("unterminated string".into(), start, line, col))
                }
                Some('"') => {
                    self.bump();
                    break;
                }
                Some('\\') => {
                    self.bump();
                    match self.bump() {
                        Some('n') => text.push('\n'),
                        Some('t') => text.push('\t'),
                        Some('r') => text.push('\r'),
                        Some('\\') => text.push('\\'),
                        Some('"') => text.push('"'),
                        Some('$') => text.push('$'),
                        Some('u') => {
                            // \u{XXXX}
                            if self.bump() != Some('{') {
                                return Err(self.err(
                                    "expected '{' after \\u".into(),
                                    start,
                                    line,
                                    col,
                                ));
                            }
                            let mut hex = String::new();
                            while let Some(c) = self.peek_char() {
                                if c == '}' {
                                    break;
                                }
                                hex.push(c);
                                self.bump();
                            }
                            self.bump(); // }
                            let code = u32::from_str_radix(&hex, 16).map_err(|_| {
                                self.err(
                                    format!("invalid unicode escape \\u{{{hex}}}"),
                                    start,
                                    line,
                                    col,
                                )
                            })?;
                            let ch = char::from_u32(code).ok_or_else(|| {
                                self.err(
                                    format!("invalid unicode code point {code:#x}"),
                                    start,
                                    line,
                                    col,
                                )
                            })?;
                            text.push(ch);
                        }
                        Some(other) => {
                            return Err(self.err(
                                format!("unknown escape '\\{other}'"),
                                start,
                                line,
                                col,
                            ))
                        }
                        None => {
                            return Err(self.err("unterminated string".into(), start, line, col))
                        }
                    }
                }
                Some('$') if self.peek2() == Some('{') => {
                    if !text.is_empty() {
                        parts.push(StrPart::Text(std::mem::take(&mut text)));
                    }
                    parts.push(self.lex_interpolation(start, line, col)?);
                }
                Some(c) => {
                    text.push(c);
                    self.bump();
                }
            }
        }
        if !text.is_empty() || parts.is_empty() {
            parts.push(StrPart::Text(text));
        }
        Ok(TokenKind::Str(parts))
    }

    /// Lex `${ ... }` capturing the inner source with brace
    /// nesting and string awareness.
    fn lex_interpolation(&mut self, start: usize, line: u32, col: u32) -> ScriptResult<StrPart> {
        self.bump(); // $
        self.bump(); // {
        let expr_start = self.pos;
        let (expr_line, expr_col) = (self.line, self.col);
        let mut depth = 1i32;
        while depth > 0 {
            match self.peek_char() {
                None => {
                    return Err(self.err(
                        "unterminated string interpolation".into(),
                        start,
                        line,
                        col,
                    ))
                }
                Some('"') => {
                    // Skip a nested string.
                    self.bump();
                    while let Some(c) = self.peek_char() {
                        self.bump();
                        if c == '\\' {
                            self.bump();
                        } else if c == '"' {
                            break;
                        }
                    }
                }
                Some('{') => {
                    depth += 1;
                    self.bump();
                }
                Some('}') => {
                    depth -= 1;
                    if depth == 0 {
                        let src = self.src[expr_start..self.pos].to_string();
                        let span = Span::new(expr_start, self.pos, expr_line, expr_col);
                        self.bump(); // }
                        return Ok(StrPart::Expr(src, span));
                    }
                    self.bump();
                }
                _ => {
                    self.bump();
                }
            }
        }
        unreachable!()
    }
}
