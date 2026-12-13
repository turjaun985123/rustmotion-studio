//! Secret scanning and diagnostic redaction (Phase A write-all).
//!
//! Roadmap: RM-1868 (secrets out of projects, scripts, logs,
//! manifests, previews, agent outputs), RM-1885 (redact
//! usernames, tokens, paths, private URLs from diagnostics),
//! RM-1889 (secret regression cases). Plan 3: H01 x D44,
//! H17 x D44.
//!
//! Pure text logic, no regex dependency: a small set of
//! high-signal detectors (known token prefixes, `key=value`
//! assignments, bearer headers, URL credentials, PEM blocks,
//! home-directory paths). Detection is deliberately biased to
//! over-redact in diagnostics; it is NOT a guarantee that an
//! arbitrary secret is caught — see docs/mega/security-cells.md.
//!
//! Test fixtures assemble fake tokens at runtime so no
//! secret-shaped literal ever lands in the repository.

use serde_json::Value;

pub const REDACTED: &str = "[redacted]";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SecretKind {
    KnownPrefixToken,
    Assignment,
    BearerToken,
    UrlCredentials,
    PemBlock,
    HomePath,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub kind: SecretKind,
    /// Byte range in the scanned text. Never carries the secret
    /// itself, so findings are safe to log.
    pub start: usize,
    pub end: usize,
}

/// Well-known credential prefixes. The prefix alone is not a
/// secret; a minimum tail length keeps prose mentions ("the
/// ghp_ prefix") from matching.
const KNOWN_PREFIXES: &[(&str, usize)] = &[
    ("ghp_", 20),
    ("gho_", 20),
    ("github_pat_", 20),
    ("sk-", 20),
    ("sk_live_", 16),
    ("rk_live_", 16),
    ("AKIA", 16),
    ("xoxb-", 10),
    ("xoxp-", 10),
    ("AIza", 20),
    ("-----BEGIN", 0),
];

const SECRET_KEYS: &[&str] = &[
    "api_key",
    "apikey",
    "api-key",
    "access_token",
    "auth_token",
    "token",
    "secret",
    "password",
    "passwd",
    "private_key",
    "client_secret",
    "authorization",
    "cookie",
    "session_id",
];

fn is_token_char(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-' | b'.' | b'/' | b'+' | b'=')
}

/// Scan text and return findings (ranges only). Overlapping
/// findings are merged by [`redact_text`].
pub fn scan_text(text: &str) -> Vec<Finding> {
    let bytes = text.as_bytes();
    let mut findings = Vec::new();

    // Known-prefix tokens and PEM headers.
    for (prefix, min_tail) in KNOWN_PREFIXES {
        let mut from = 0;
        while let Some(found) = text[from..].find(prefix) {
            let start = from + found;
            let mut end = start + prefix.len();
            if *prefix == "-----BEGIN" {
                // Whole PEM block if the footer exists, else line.
                let footer = text[end..]
                    .find("-----END")
                    .map(|i| end + i)
                    .and_then(|i| text[i..].find("-----").map(|j| i + j + 5));
                end = footer.unwrap_or_else(|| {
                    text[end..]
                        .find('\n')
                        .map(|i| end + i)
                        .unwrap_or(text.len())
                });
                findings.push(Finding {
                    kind: SecretKind::PemBlock,
                    start,
                    end,
                });
            } else {
                while end < bytes.len() && is_token_char(bytes[end]) {
                    end += 1;
                }
                if end - (start + prefix.len()) >= *min_tail {
                    findings.push(Finding {
                        kind: SecretKind::KnownPrefixToken,
                        start,
                        end,
                    });
                }
            }
            from = start + prefix.len();
        }
    }

    // key=value / key: value assignments with secret-ish keys.
    let lower = text.to_ascii_lowercase();
    for key in SECRET_KEYS {
        let mut from = 0;
        while let Some(found) = lower[from..].find(key) {
            let key_start = from + found;
            let mut cursor = key_start + key.len();
            // Skip optional quote, whitespace, separator.
            while cursor < bytes.len()
                && matches!(bytes[cursor], b'"' | b'\'' | b' ' | b'\t')
            {
                cursor += 1;
            }
            if cursor < bytes.len() && matches!(bytes[cursor], b'=' | b':') {
                cursor += 1;
                while cursor < bytes.len()
                    && matches!(bytes[cursor], b'"' | b'\'' | b' ' | b'\t')
                {
                    cursor += 1;
                }
                let value_start = cursor;
                while cursor < bytes.len()
                    && !matches!(
                        bytes[cursor],
                        b'"' | b'\'' | b' ' | b'\t' | b'\n' | b',' | b'}' | b']' | b';'
                    )
                {
                    cursor += 1;
                }
                // Short values ("token: none") are prose, and an
                // already-redacted value needs no second pass.
                if cursor - value_start >= 8
                    && &text[value_start..cursor] != REDACTED
                {
                    findings.push(Finding {
                        kind: SecretKind::Assignment,
                        start: value_start,
                        end: cursor,
                    });
                }
            }
            from = key_start + key.len();
        }
    }

    // Bearer tokens.
    let mut from = 0;
    while let Some(found) = lower[from..].find("bearer ") {
        let start = from + found + "bearer ".len();
        let mut end = start;
        while end < bytes.len() && is_token_char(bytes[end]) {
            end += 1;
        }
        if end - start >= 8 {
            findings.push(Finding {
                kind: SecretKind::BearerToken,
                start,
                end,
            });
        }
        from = start;
    }

    // URL credentials: scheme://user:pass@host
    let mut from = 0;
    while let Some(found) = text[from..].find("://") {
        let auth_start = from + found + 3;
        let rest = &text[auth_start..];
        let authority_end = rest
            .find(['/', '?', '#', ' ', '\n'])
            .unwrap_or(rest.len());
        let authority = &rest[..authority_end];
        if let Some(at) = authority.rfind('@') {
            if authority[..at].contains(':') {
                findings.push(Finding {
                    kind: SecretKind::UrlCredentials,
                    start: auth_start,
                    end: auth_start + at,
                });
            }
        }
        from = auth_start;
    }

    findings.sort_by_key(|finding| (finding.start, finding.end));
    findings
}

/// Replace every finding with `[redacted]`, merging overlaps.
/// Idempotent: redacting redacted text changes nothing.
pub fn redact_text(text: &str) -> String {
    let findings = scan_text(text);
    if findings.is_empty() {
        return text.to_string();
    }
    let mut out = String::with_capacity(text.len());
    let mut cursor = 0;
    for finding in findings {
        if finding.end <= cursor {
            continue;
        }
        if finding.start > cursor {
            out.push_str(&text[cursor..finding.start]);
        }
        out.push_str(REDACTED);
        cursor = finding.end;
    }
    out.push_str(&text[cursor..]);
    out
}

pub fn contains_secret(text: &str) -> bool {
    !scan_text(text).is_empty()
}

/// Redact a filesystem path for diagnostics (RM-1885): home
/// directories collapse to `~`, and the username segment never
/// survives. Non-home absolute paths keep their shape so errors
/// stay actionable.
pub fn redact_path(path: &str, home: Option<&str>, username: Option<&str>) -> String {
    let mut out = path.to_string();
    if let Some(home) = home.filter(|home| !home.is_empty()) {
        if let Some(rest) = out.strip_prefix(home) {
            out = format!("~{rest}");
        }
    }
    // /home/<user>/... and /Users/<user>/... even without `home`.
    for root in ["/home/", "/Users/"] {
        if let Some(rest) = out.strip_prefix(root) {
            let tail = rest
                .find('/')
                .map(|index| &rest[index..])
                .unwrap_or("");
            out = format!("~{tail}");
        }
    }
    if let Some(username) = username.filter(|name| name.len() >= 3) {
        out = out.replace(username, REDACTED);
    }
    out
}

/// Recursively redact a JSON value: secret-named keys lose
/// their values entirely, every string is text-scanned. Used
/// before arguments reach logs, manifests or agent outputs.
pub fn redact_json(value: &Value) -> Value {
    match value {
        Value::Object(map) => Value::Object(
            map.iter()
                .map(|(key, inner)| {
                    let lowered = key.to_ascii_lowercase();
                    let value = if SECRET_KEYS.contains(&lowered.as_str()) {
                        Value::String(REDACTED.to_string())
                    } else {
                        redact_json(inner)
                    };
                    (key.clone(), value)
                })
                .collect(),
        ),
        Value::Array(items) => Value::Array(items.iter().map(redact_json).collect()),
        Value::String(text) => Value::String(redact_text(text)),
        other => other.clone(),
    }
}

/// Gate for RM-1868: text destined for a project file, script,
/// manifest or preview must scan clean, or the caller gets the
/// finding kinds (never the secrets) to report.
pub fn assert_secret_free(text: &str) -> Result<(), Vec<SecretKind>> {
    let findings = scan_text(text);
    if findings.is_empty() {
        Ok(())
    } else {
        let mut kinds: Vec<SecretKind> = findings.iter().map(|f| f.kind).collect();
        kinds.dedup();
        Err(kinds)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Assemble a fake token at runtime: no secret-shaped
    /// literal exists in this source file.
    fn fake(prefix: &str, tail_len: usize) -> String {
        format!("{prefix}{}", "a1".repeat(tail_len / 2))
    }

    #[test]
    fn known_prefix_tokens_are_redacted() {
        let text = format!("token is {} ok", fake("ghp_", 36));
        let redacted = redact_text(&text);
        assert_eq!(redacted, format!("token is {REDACTED} ok"));
        assert!(contains_secret(&text));
        assert!(!contains_secret(&redacted));
    }

    #[test]
    fn prose_mentions_do_not_match() {
        assert!(!contains_secret("the ghp_ prefix marks github tokens"));
        assert!(!contains_secret("token: none configured"));
        assert!(!contains_secret("frame 42 rendered in 0.3s"));
    }

    #[test]
    fn assignments_bearer_and_url_credentials() {
        let assigned = format!("api_key={} next", fake("", 24));
        assert_eq!(redact_text(&assigned), format!("api_key={REDACTED} next"));
        let bearer = format!("Authorization: Bearer {}", fake("", 24));
        assert!(!redact_text(&bearer).contains("a1a1"));
        let url = "https://user:hunter2pass@example.com/x";
        assert_eq!(
            redact_text(url),
            format!("https://{REDACTED}@example.com/x")
        );
    }

    #[test]
    fn pem_block_is_redacted_wholly() {
        // Header assembled at runtime: no PEM-shaped literal
        // (even a fake one) lands in the repository.
        let pem = format!(
            "{}BEGIN {} KEY-----\n{}\n{}END {} KEY-----",
            "-".repeat(5),
            "PRIVATE",
            fake("", 40),
            "-".repeat(5),
            "PRIVATE"
        );
        assert_eq!(redact_text(&pem), REDACTED);
    }

    #[test]
    fn redaction_is_idempotent() {
        let text = format!("api_key={} and {}", fake("", 24), fake("sk-", 24));
        let once = redact_text(&text);
        assert_eq!(redact_text(&once), once);
    }

    #[test]
    fn paths_lose_username_and_home() {
        assert_eq!(
            redact_path("/home/alice/projects/fox", None, Some("alice")),
            "~/projects/fox"
        );
        assert_eq!(
            redact_path("/Users/bob/render/a.png", None, None),
            "~/render/a.png"
        );
        assert_eq!(
            redact_path("/srv/render/a.png", Some("/home/alice"), None),
            "/srv/render/a.png"
        );
    }

    #[test]
    fn json_redaction_is_recursive() {
        let value = serde_json::json!({
            "api_key": "whatever-value-here",
            "nested": [{"note": format!("see {}", fake("ghp_", 36))}],
            "frame": 42
        });
        let redacted = redact_json(&value);
        let text = redacted.to_string();
        assert!(!text.contains("whatever-value-here"));
        assert!(!text.contains("a1a1"));
        assert_eq!(redacted["frame"], 42);
    }

    #[test]
    fn secret_free_gate_reports_kinds_only() {
        assert!(assert_secret_free("clean project text").is_ok());
        let err = assert_secret_free(&fake("ghp_", 36)).unwrap_err();
        assert_eq!(err, vec![SecretKind::KnownPrefixToken]);
    }
}
