//! Phase A pack: language-server features, formatter rules,
//! linter rules. Plan 3 domain B: B18 Language server
//! (RM-3851..3900), plus B01 formatter/linter surface.
//!
//! Pure text logic extending analysis.rs: position conversion
//! (UTF-16 for LSP vs Unicode scalars internally — Bangla text
//! must not skew columns), completion ranking, signature help,
//! rename/definition data shapes, semantic-token classification,
//! formatting options, and lint rules with stable codes. The
//! LSP transport itself stays in the host (Phase B wiring).

use std::collections::BTreeMap;

// ----------------------------------------------------------------
// positions: line/col (1-based, scalar cols) <-> byte <-> UTF-16
// ----------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Position {
    /// 0-based line (LSP convention).
    pub line: u32,
    /// 0-based character in UTF-16 code units (LSP convention).
    pub character: u32,
}

/// Byte offset -> LSP position. Columns count UTF-16 units so
/// editors agree even with Bangla/emoji before the cursor.
pub fn byte_to_position(source: &str, byte_offset: usize) -> Position {
    // Snap a mid-character offset down to its char boundary;
    // editors can send offsets inside a Bangla/emoji scalar.
    let mut byte_offset = byte_offset.min(source.len());
    while !source.is_char_boundary(byte_offset) {
        byte_offset -= 1;
    }
    let mut line = 0u32;
    let mut line_start = 0usize;
    for (i, c) in source.char_indices() {
        if i >= byte_offset {
            break;
        }
        if c == '\n' {
            line += 1;
            line_start = i + 1;
        }
    }
    let character = source[line_start..byte_offset.min(source.len())]
        .chars()
        .map(|c| c.len_utf16() as u32)
        .sum();
    Position { line, character }
}

/// LSP position -> byte offset; clamps past-end positions to
/// the line end instead of erroring (editors send those).
pub fn position_to_byte(source: &str, pos: Position) -> usize {
    let mut offset = 0usize;
    for (line, chunk) in source.split_inclusive('\n').enumerate() {
        if line as u32 == pos.line {
            let mut utf16_seen = 0u32;
            for (i, c) in chunk.char_indices() {
                if utf16_seen >= pos.character {
                    return offset + i;
                }
                utf16_seen += c.len_utf16() as u32;
            }
            return offset + chunk.trim_end_matches('\n').len();
        }
        offset += chunk.len();
    }
    source.len()
}

/// Word at a byte offset (identifier chars, Unicode-aware).
pub fn word_at_byte(source: &str, byte_offset: usize) -> Option<(String, usize, usize)> {
    let bytes = source.as_bytes();
    // Snap a mid-character offset down to its char boundary
    // instead of panicking on the slice below.
    let mut byte_offset = byte_offset.min(bytes.len());
    while !source.is_char_boundary(byte_offset) {
        byte_offset -= 1;
    }
    let mut start = byte_offset;
    while start > 0 {
        let prev = source[..start].chars().next_back()?;
        if prev.is_alphanumeric() || prev == '_' {
            start -= prev.len_utf8();
        } else {
            break;
        }
    }
    let mut end = byte_offset.min(bytes.len());
    while end < bytes.len() {
        let next = source[end..].chars().next()?;
        if next.is_alphanumeric() || next == '_' {
            end += next.len_utf8();
        } else {
            break;
        }
    }
    if start == end {
        return None;
    }
    Some((source[start..end].to_string(), start, end))
}

// ----------------------------------------------------------------
// completion / hover / signature help data
// ----------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompletionKind {
    Function,
    Variable,
    Keyword,
    Module,
    Snippet,
    Field,
}

impl CompletionKind {
    /// LSP CompletionItemKind numeric values.
    pub fn lsp_kind(self) -> u32 {
        match self {
            CompletionKind::Function => 3,
            CompletionKind::Variable => 6,
            CompletionKind::Keyword => 14,
            CompletionKind::Module => 9,
            CompletionKind::Snippet => 15,
            CompletionKind::Field => 5,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompletionItem {
    pub label: String,
    pub kind: CompletionKind,
    pub detail: String,
    pub documentation: String,
    /// Text inserted; may contain $1/$0 snippet stops.
    pub insert_text: String,
}

/// Rank completions for a prefix: exact-prefix first, then
/// subsequence (fuzzy) matches, alphabetical within a tier.
/// Deterministic; capped at `limit`.
pub fn rank_completions(
    items: &[CompletionItem],
    prefix: &str,
    limit: usize,
) -> Vec<CompletionItem> {
    let prefix_lower = prefix.to_lowercase();
    let mut scored: Vec<(u8, String, CompletionItem)> = Vec::new();
    for item in items {
        let label_lower = item.label.to_lowercase();
        let tier = if prefix.is_empty() || label_lower.starts_with(&prefix_lower) {
            0
        } else if is_subsequence(&prefix_lower, &label_lower) {
            1
        } else {
            continue;
        };
        scored.push((tier, label_lower, item.clone()));
    }
    scored.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
    scored
        .into_iter()
        .take(limit)
        .map(|(_, _, item)| item)
        .collect()
}

fn is_subsequence(needle: &str, haystack: &str) -> bool {
    let mut chars = haystack.chars();
    needle.chars().all(|n| chars.any(|h| h == n))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SignatureHelp {
    pub label: String,
    pub parameters: Vec<String>,
    pub active_parameter: usize,
}

/// Signature help for a call being typed: count top-level
/// commas since the opening paren to find the active parameter.
pub fn active_parameter(source_before_cursor: &str) -> Option<usize> {
    let mut depth = 0i32;
    let mut commas = 0usize;
    let mut in_string = false;
    let mut chars = source_before_cursor.chars().peekable();
    let mut saw_paren = false;
    while let Some(c) = chars.next() {
        if in_string {
            if c == '\\' {
                chars.next();
            } else if c == '"' {
                in_string = false;
            }
            continue;
        }
        match c {
            '"' => in_string = true,
            '(' | '[' | '{' => {
                depth += 1;
                if c == '(' {
                    saw_paren = true;
                }
            }
            ')' | ']' | '}' => depth -= 1,
            ',' if depth == 1 => commas += 1,
            _ => {}
        }
    }
    if saw_paren && depth >= 1 {
        Some(commas)
    } else {
        None
    }
}

/// Hover markdown for a builtin/user symbol.
pub fn hover_markdown(name: &str, signature: &str, doc: &str, capability: Option<&str>) -> String {
    let mut out = format!("```rmscript\n{signature}\n```\n\n{doc}");
    if let Some(cap) = capability {
        out.push_str(&format!("\n\nRequires capability: `{cap}`"));
    }
    let _ = name;
    out
}

// ----------------------------------------------------------------
// symbols, rename, semantic tokens
// ----------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SymbolKind {
    Function,
    Variable,
    Module,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocSymbol {
    pub name: String,
    pub kind: SymbolKind,
    pub line: u32,
    pub detail: String,
}

/// Extract top-level `fn name` / `let name` symbols by line
/// scan (the real parser remains authority; this is the fast
/// outline path and its fixture shape).
pub fn outline_symbols(source: &str) -> Vec<DocSymbol> {
    let mut out = Vec::new();
    for (i, raw) in source.lines().enumerate() {
        let line = raw.trim_start();
        if raw.len() - line.len() > 0 {
            continue; // top-level only
        }
        if let Some(rest) = line.strip_prefix("fn ") {
            if let Some(name) = leading_ident(rest) {
                out.push(DocSymbol {
                    name,
                    kind: SymbolKind::Function,
                    line: i as u32,
                    detail: "function".into(),
                });
            }
        } else if let Some(rest) = line.strip_prefix("let ") {
            if let Some(name) = leading_ident(rest) {
                out.push(DocSymbol {
                    name,
                    kind: SymbolKind::Variable,
                    line: i as u32,
                    detail: "variable".into(),
                });
            }
        }
    }
    out
}

fn leading_ident(text: &str) -> Option<String> {
    let mut name = String::new();
    for c in text.chars() {
        if c.is_alphanumeric() || c == '_' {
            name.push(c);
        } else {
            break;
        }
    }
    if name.is_empty() {
        None
    } else {
        Some(name)
    }
}

/// All whole-word occurrences of an identifier (rename /
/// references), skipping strings and line comments.
pub fn identifier_occurrences(source: &str, name: &str) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut i = 0usize;
    let chars: Vec<(usize, char)> = source.char_indices().collect();
    let mut idx = 0usize;
    while idx < chars.len() {
        let (byte, c) = chars[idx];
        if c == '"' {
            // skip string
            idx += 1;
            while idx < chars.len() {
                if chars[idx].1 == '\\' {
                    idx += 2;
                    continue;
                }
                if chars[idx].1 == '"' {
                    idx += 1;
                    break;
                }
                idx += 1;
            }
            continue;
        }
        if c == '/' && chars.get(idx + 1).map(|(_, c)| *c) == Some('/') {
            while idx < chars.len() && chars[idx].1 != '\n' {
                idx += 1;
            }
            continue;
        }
        if c.is_alphabetic() || c == '_' {
            let start = byte;
            let mut end = byte;
            while idx < chars.len() && (chars[idx].1.is_alphanumeric() || chars[idx].1 == '_') {
                end = chars[idx].0 + chars[idx].1.len_utf8();
                idx += 1;
            }
            if &source[start..end] == name {
                out.push((start, end));
            }
            i = end;
            continue;
        }
        idx += 1;
        i = byte;
    }
    let _ = i;
    out
}

/// Rename plan: edits (byte ranges) + validation. Renaming to
/// a keyword or an existing top-level name is rejected.
pub fn plan_rename(
    source: &str,
    old: &str,
    new: &str,
    keywords: &[&str],
) -> Result<Vec<(usize, usize, String)>, String> {
    if new.is_empty()
        || !new
            .chars()
            .next()
            .map(|c| c.is_alphabetic() || c == '_')
            .unwrap_or(false)
        || !new.chars().all(|c| c.is_alphanumeric() || c == '_')
    {
        return Err(format!("'{new}' is not a valid identifier"));
    }
    if keywords.contains(&new) {
        return Err(format!("'{new}' is a keyword"));
    }
    let occurrences = identifier_occurrences(source, old);
    if occurrences.is_empty() {
        return Err(format!("'{old}' does not occur in this file"));
    }
    if old != new && !identifier_occurrences(source, new).is_empty() {
        return Err(format!("'{new}' already exists in this file"));
    }
    Ok(occurrences
        .into_iter()
        .map(|(s, e)| (s, e, new.to_string()))
        .collect())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SemanticToken {
    Keyword,
    Function,
    Variable,
    Number,
    StringLiteral,
    Comment,
    Operator,
}

/// Classify one line into semantic tokens (byte ranges) for
/// editor highlighting. Strings/comments win over code.
pub fn semantic_tokens_line(
    line: &str,
    keywords: &[&str],
    functions: &[&str],
) -> Vec<(usize, usize, SemanticToken)> {
    let mut out = Vec::new();
    let chars: Vec<(usize, char)> = line.char_indices().collect();
    let mut idx = 0usize;
    while idx < chars.len() {
        let (byte, c) = chars[idx];
        if c == '/' && chars.get(idx + 1).map(|(_, c)| *c) == Some('/') {
            out.push((byte, line.len(), SemanticToken::Comment));
            break;
        }
        if c == '"' {
            let start = byte;
            idx += 1;
            let mut end = line.len();
            while idx < chars.len() {
                if chars[idx].1 == '\\' {
                    idx += 2;
                    continue;
                }
                if chars[idx].1 == '"' {
                    end = chars[idx].0 + 1;
                    idx += 1;
                    break;
                }
                idx += 1;
            }
            out.push((start, end, SemanticToken::StringLiteral));
            continue;
        }
        if c.is_ascii_digit() {
            let start = byte;
            let mut end = byte;
            while idx < chars.len() && (chars[idx].1.is_ascii_digit() || chars[idx].1 == '.') {
                end = chars[idx].0 + 1;
                idx += 1;
            }
            out.push((start, end, SemanticToken::Number));
            continue;
        }
        if c.is_alphabetic() || c == '_' {
            let start = byte;
            let mut end = byte;
            while idx < chars.len() && (chars[idx].1.is_alphanumeric() || chars[idx].1 == '_') {
                end = chars[idx].0 + chars[idx].1.len_utf8();
                idx += 1;
            }
            let word = &line[start..end];
            let kind = if keywords.contains(&word) {
                SemanticToken::Keyword
            } else if functions.contains(&word) {
                SemanticToken::Function
            } else {
                SemanticToken::Variable
            };
            out.push((start, end, kind));
            continue;
        }
        if !c.is_whitespace() {
            out.push((byte, byte + c.len_utf8(), SemanticToken::Operator));
        }
        idx += 1;
    }
    out
}

// ----------------------------------------------------------------
// formatter rules
// ----------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormatOptions {
    pub indent_width: usize,
    pub max_blank_lines: usize,
    pub final_newline: bool,
    pub trim_trailing: bool,
}

impl Default for FormatOptions {
    fn default() -> FormatOptions {
        FormatOptions {
            indent_width: 4,
            max_blank_lines: 1,
            final_newline: true,
            trim_trailing: true,
        }
    }
}

/// Conservative formatter: reindents by brace depth, collapses
/// blank runs, trims trailing space. Never rewrites tokens, so
/// strings/comments survive byte-for-byte (existing law).
/// Idempotent: format(format(x)) == format(x).
pub fn format_with(source: &str, options: &FormatOptions) -> String {
    let mut out_lines: Vec<String> = Vec::new();
    let mut depth: i32 = 0;
    let mut blank_run = 0usize;
    for raw in source.lines() {
        let line = raw.trim();
        if line.is_empty() {
            blank_run += 1;
            if blank_run <= options.max_blank_lines && !out_lines.is_empty() {
                out_lines.push(String::new());
            }
            continue;
        }
        blank_run = 0;
        let mut line_depth = depth;
        if line.starts_with('}') || line.starts_with(']') || line.starts_with(')') {
            line_depth = (depth - 1).max(0);
        }
        let indent = " ".repeat(options.indent_width * line_depth.max(0) as usize);
        let content = if options.trim_trailing {
            line.trim_end()
        } else {
            line
        };
        out_lines.push(format!("{indent}{content}"));
        depth += brace_delta(line);
        if depth < 0 {
            depth = 0;
        }
    }
    while out_lines.last().map(|l| l.is_empty()).unwrap_or(false) {
        out_lines.pop();
    }
    let mut out = out_lines.join("\n");
    if options.final_newline && !out.is_empty() {
        out.push('\n');
    }
    out
}

/// Net brace/bracket delta ignoring strings and comments.
pub fn brace_delta(line: &str) -> i32 {
    let mut delta = 0i32;
    let mut chars = line.chars().peekable();
    let mut in_string = false;
    while let Some(c) = chars.next() {
        if in_string {
            if c == '\\' {
                chars.next();
            } else if c == '"' {
                in_string = false;
            }
            continue;
        }
        match c {
            '"' => in_string = true,
            '/' if chars.peek() == Some(&'/') => break,
            '{' | '[' | '(' => delta += 1,
            '}' | ']' | ')' => delta -= 1,
            _ => {}
        }
    }
    delta
}

// ----------------------------------------------------------------
// linter rules (stable codes, line-precise, fix hints)
// ----------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LintFinding {
    pub code: &'static str,
    pub line: u32,
    pub message: String,
    pub fix_hint: Option<String>,
}

pub struct LintConfig {
    pub max_line_chars: usize,
    pub deprecated: BTreeMap<String, String>, // name -> replacement
}

impl Default for LintConfig {
    fn default() -> LintConfig {
        LintConfig {
            max_line_chars: 120,
            // Adoption Wave 8 D46 (B leg): state() is
            // deprecated for project_state(); RMS-L06
            // warns on it by default.
            deprecated: [("state".to_string(), "project_state".to_string())]
                .into_iter()
                .collect(),
        }
    }
}

/// Line-based lint pass complementing the AST lint in lib.rs:
/// trailing whitespace, tabs, long lines, TODO markers,
/// deprecated names, empty blocks, missing final newline.
pub fn lint_lines(source: &str, config: &LintConfig) -> Vec<LintFinding> {
    let mut out = Vec::new();
    for (i, raw) in source.lines().enumerate() {
        let line_no = i as u32 + 1;
        if raw.ends_with(' ') || raw.ends_with('\t') {
            out.push(LintFinding {
                code: "RMS-L01",
                line: line_no,
                message: "trailing whitespace".into(),
                fix_hint: Some("trim trailing whitespace".into()),
            });
        }
        if raw.starts_with('\t') {
            out.push(LintFinding {
                code: "RMS-L02",
                line: line_no,
                message: "tab indentation".into(),
                fix_hint: Some("use spaces (formatter default 4)".into()),
            });
        }
        if raw.chars().count() > config.max_line_chars {
            out.push(LintFinding {
                code: "RMS-L03",
                line: line_no,
                message: format!(
                    "line is {} chars (max {})",
                    raw.chars().count(),
                    config.max_line_chars
                ),
                fix_hint: None,
            });
        }
        if raw.contains("TODO") || raw.contains("FIXME") {
            out.push(LintFinding {
                code: "RMS-L04",
                line: line_no,
                message: "unresolved TODO/FIXME marker".into(),
                fix_hint: None,
            });
        }
        if raw.trim() == "{}" || raw.trim().ends_with("{}") {
            out.push(LintFinding {
                code: "RMS-L05",
                line: line_no,
                message: "empty block".into(),
                fix_hint: Some("add a comment explaining the empty block".into()),
            });
        }
        for (name, replacement) in &config.deprecated {
            if !identifier_occurrences(raw, name).is_empty() {
                out.push(LintFinding {
                    code: "RMS-L06",
                    line: line_no,
                    message: format!("'{name}' is deprecated"),
                    fix_hint: Some(format!("use '{replacement}'")),
                });
            }
        }
    }
    if !source.is_empty() && !source.ends_with('\n') {
        out.push(LintFinding {
            code: "RMS-L07",
            line: source.lines().count() as u32,
            message: "missing final newline".into(),
            fix_hint: Some("add a trailing newline".into()),
        });
    }
    out
}

/// Quick-fix catalogue the LSP code-action provider renders.
pub fn quick_fixes() -> Vec<(&'static str, &'static str)> {
    vec![
        ("RMS-L01", "Trim trailing whitespace"),
        ("RMS-L02", "Convert tabs to spaces"),
        ("RMS-L06", "Replace deprecated name"),
        ("RMS-L07", "Add final newline"),
        ("RMS003", "Rename to suggested name"),
        ("RMS008", "Add capability to header"),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn positions_round_trip_with_bangla_and_emoji() {
        let source = "let নাম = \"শিয়াল\";\nlet x = 1;\n";
        for offset in [0, 4, 10, source.len() - 1] {
            let pos = byte_to_position(source, offset);
            let back = position_to_byte(source, pos);
            // round-trip lands on a char boundary at/after offset
            assert!(
                source.is_char_boundary(back),
                "{offset} -> {pos:?} -> {back}"
            );
        }
        let pos = byte_to_position(source, source.find("let x").unwrap());
        assert_eq!(
            pos,
            Position {
                line: 1,
                character: 0
            }
        );
        // past-end clamps to line end
        let clamped = position_to_byte(
            source,
            Position {
                line: 1,
                character: 999,
            },
        );
        assert_eq!(&source[clamped..], "\n");
    }

    #[test]
    fn word_at_and_occurrences_skip_strings_comments() {
        let source = "let fox = 1; // fox comment\nlog(\"fox\"); fox + fox2;";
        let (word, s, e) = word_at_byte(source, 5).unwrap();
        assert_eq!(word, "fox");
        assert_eq!(&source[s..e], "fox");
        // Mid-character offset inside a Bangla identifier
        // snaps to the boundary instead of panicking.
        let bangla = "let \u{09a8}\u{09be}\u{09ae} = 1;";
        let (word, s, e) = word_at_byte(bangla, 5).unwrap();
        assert_eq!(&bangla[s..e], word);
        assert_eq!(word.chars().count(), 3);
        let occ = identifier_occurrences(source, "fox");
        assert_eq!(occ.len(), 2); // declaration + use, not string/comment/fox2
    }

    #[test]
    fn completion_ranking() {
        let item = |label: &str| CompletionItem {
            label: label.into(),
            kind: CompletionKind::Function,
            detail: String::new(),
            documentation: String::new(),
            insert_text: label.into(),
        };
        let items = vec![
            item("add_scene"),
            item("add_node"),
            item("advance"),
            item("log"),
        ];
        let ranked = rank_completions(&items, "add", 10);
        let labels: Vec<&str> = ranked.iter().map(|i| i.label.as_str()).collect();
        assert_eq!(labels, vec!["add_node", "add_scene"]);
        // fuzzy subsequence tier
        let fuzzy = rank_completions(&items, "adsc", 10);
        assert_eq!(fuzzy[0].label, "add_scene");
        assert_eq!(rank_completions(&items, "zzz", 10).len(), 0);
        assert_eq!(CompletionKind::Function.lsp_kind(), 3);
    }

    #[test]
    fn signature_help_active_parameter() {
        assert_eq!(active_parameter("add_scene({id: \"x\""), Some(0));
        assert_eq!(active_parameter("clamp(x, 0,"), Some(2));
        assert_eq!(active_parameter("clamp(\"a,b\", 0"), Some(1));
        assert_eq!(active_parameter("let x = 1;"), None);
        let hover = hover_markdown(
            "add_scene",
            "add_scene(spec)",
            "Add a scene.",
            Some("write"),
        );
        assert!(hover.contains("Requires capability: `write`"));
    }

    #[test]
    fn outline_rename_and_semantic_tokens() {
        let source = "fn ease(t) {\n    return t;\n}\nlet speed = 2;\n";
        let symbols = outline_symbols(source);
        assert_eq!(symbols.len(), 2);
        assert_eq!(symbols[0].name, "ease");
        assert_eq!(symbols[1].kind, SymbolKind::Variable);
        let plan = plan_rename(source, "speed", "velocity", &["let", "fn"]).unwrap();
        assert_eq!(plan.len(), 1);
        assert!(plan_rename(source, "speed", "let", &["let"]).is_err());
        assert!(plan_rename(source, "speed", "ease", &[]).is_err());
        assert!(plan_rename(source, "ghost", "x", &[]).is_err());
        let tokens = semantic_tokens_line(
            "let x = add_scene(\"forest\"); // note",
            &["let"],
            &["add_scene"],
        );
        let kinds: Vec<SemanticToken> = tokens.iter().map(|(_, _, k)| *k).collect();
        assert!(kinds.contains(&SemanticToken::Keyword));
        assert!(kinds.contains(&SemanticToken::Function));
        assert!(kinds.contains(&SemanticToken::StringLiteral));
        assert!(kinds.contains(&SemanticToken::Comment));
    }

    #[test]
    fn formatter_is_idempotent_and_preserves_strings() {
        let source = "fn f() {\nreturn \"a { b }\";\n}\n\n\n\nlet x = 1;   \n";
        let once = format_with(source, &FormatOptions::default());
        let twice = format_with(&once, &FormatOptions::default());
        assert_eq!(once, twice);
        assert!(once.contains("    return \"a { b }\";"));
        assert!(!once.contains("\n\n\n"));
        assert!(once.ends_with('\n'));
        assert_eq!(brace_delta("x = \"{\"; // }"), 0);
        assert_eq!(brace_delta("if x {"), 1);
    }

    #[test]
    fn lint_rules_fire_with_codes() {
        let source = "let x = 1;   \n\tlet y = 2;\n// TODO fix\nold_ease(1);";
        let mut config = LintConfig::default();
        config.deprecated.insert("old_ease".into(), "ease".into());
        let findings = lint_lines(source, &config);
        let codes: Vec<&str> = findings.iter().map(|f| f.code).collect();
        assert!(codes.contains(&"RMS-L01"));
        assert!(codes.contains(&"RMS-L02"));
        assert!(codes.contains(&"RMS-L04"));
        assert!(codes.contains(&"RMS-L06"));
        assert!(codes.contains(&"RMS-L07"));
        assert!(lint_lines("let x = 1;\n", &LintConfig::default()).is_empty());
        assert_eq!(quick_fixes().len(), 6);
    }
}
