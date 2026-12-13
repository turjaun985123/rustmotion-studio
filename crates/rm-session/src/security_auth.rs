//! MCP / web-review authentication, origin and CSP policy
//! (Phase A write-all; transport wiring is the fix phase).
//!
//! Roadmap: RM-1878 (authenticate + scope MCP and web-review
//! access), RM-1879 (TLS + origin validation for browser-facing
//! services), RM-1880 (CSP + secure webview defaults),
//! RM-1881 (least-privilege desktop capabilities).
//! Plan 3: H01 x D14, H17 x D14.
//!
//! Pure policy logic. Tokens are stored only as SHA-256 hashes
//! and compared in constant time; this module never logs or
//! returns a presented token. Real TLS termination, certificate
//! handling and header emission belong to the transport layer
//! and are honestly out of scope here.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

pub fn token_hash(token: &str) -> String {
    hex(&Sha256::digest(token.as_bytes()))
}

/// Constant-time equality for equal-length inputs. Length
/// itself is not secret (hashes are fixed-length hex).
pub fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

/// Access scope for an authenticated principal. Ordered: a
/// higher scope implies the lower ones for read/write, but
/// `Publish`/`Admin` are separate axes checked explicitly.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AccessScope {
    /// View state, previews, review comments.
    Review,
    /// Edit project content.
    Edit,
    /// Render/export artifacts.
    Export,
    /// Publish, grant access, change security settings.
    Admin,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Principal {
    pub id: String,
    /// SHA-256 hex of the bearer token; never the token.
    pub token_sha256: String,
    pub scope: AccessScope,
    pub expires_at: Option<i64>,
    pub revoked: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AuthError {
    /// No principal matched. Deliberately indistinguishable
    /// from a wrong token.
    Unauthenticated,
    Expired,
    Revoked,
    InsufficientScope {
        required: AccessScope,
        granted: AccessScope,
    },
}

impl AuthError {
    pub fn code(&self) -> &'static str {
        match self {
            AuthError::Unauthenticated | AuthError::Expired | AuthError::Revoked => {
                "unauthenticated"
            }
            AuthError::InsufficientScope { .. } => "capability_denied",
        }
    }
}

/// Authenticate a presented token against known principals and
/// require a minimum scope. Every principal's hash is compared
/// (no early exit on match position beyond the loop) so timing
/// does not reveal which principal matched.
pub fn authenticate<'a>(
    principals: &'a [Principal],
    presented_token: &str,
    required: AccessScope,
    now: i64,
) -> Result<&'a Principal, AuthError> {
    if presented_token.is_empty() {
        return Err(AuthError::Unauthenticated);
    }
    let presented = token_hash(presented_token);
    let mut matched: Option<&Principal> = None;
    for principal in principals {
        if constant_time_eq(presented.as_bytes(), principal.token_sha256.as_bytes()) {
            matched = Some(principal);
        }
    }
    let principal = matched.ok_or(AuthError::Unauthenticated)?;
    if principal.revoked {
        return Err(AuthError::Revoked);
    }
    if principal.expires_at.is_some_and(|expiry| now >= expiry) {
        return Err(AuthError::Expired);
    }
    if principal.scope < required {
        return Err(AuthError::InsufficientScope {
            required,
            granted: principal.scope,
        });
    }
    Ok(principal)
}

/// Origin validation (RM-1879). Browser-facing services accept
/// only exact allowlisted origins; `null`, missing, wildcard
/// and suffix-spoofed origins (`evil-example.com` for
/// `example.com`, `example.com.evil.com`) are denied.
pub fn origin_allowed(origin: Option<&str>, allowlist: &[&str]) -> bool {
    let Some(origin) = origin else {
        return false;
    };
    if origin == "null" || origin.contains('*') {
        return false;
    }
    allowlist.iter().any(|allowed| *allowed == origin)
}

/// Transport policy (RM-1879): non-loopback binds require TLS;
/// loopback may run plain for local MCP, and that exception is
/// explicit rather than accidental.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BindExposure {
    Loopback,
    Lan,
    Public,
}

pub fn tls_required(exposure: BindExposure) -> bool {
    exposure != BindExposure::Loopback
}

pub fn check_transport(exposure: BindExposure, tls_enabled: bool) -> Result<(), &'static str> {
    if tls_required(exposure) && !tls_enabled {
        Err("TLS is required for non-loopback binds")
    } else {
        Ok(())
    }
}

/// Content-Security-Policy builder for the webview / web-review
/// surface (RM-1880). Defaults deny everything; each relaxation
/// is an explicit, named opt-in. `unsafe-inline`/`unsafe-eval`
/// are never emitted by this builder.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CspPolicy {
    pub allow_self_scripts: bool,
    pub allow_self_styles: bool,
    /// `data:` images (preview thumbnails) only.
    pub allow_data_images: bool,
    /// WASM compilation for the web runtime tier.
    pub allow_wasm: bool,
    pub connect_origins: Vec<String>,
}

impl Default for CspPolicy {
    fn default() -> Self {
        CspPolicy {
            allow_self_scripts: true,
            allow_self_styles: true,
            allow_data_images: true,
            allow_wasm: false,
            connect_origins: Vec::new(),
        }
    }
}

impl CspPolicy {
    pub fn header_value(&self) -> String {
        let script = match (self.allow_self_scripts, self.allow_wasm) {
            (true, true) => "'self' 'wasm-unsafe-eval'",
            (true, false) => "'self'",
            (false, true) => "'wasm-unsafe-eval'",
            (false, false) => "'none'",
        };
        let style = if self.allow_self_styles {
            "'self'"
        } else {
            "'none'"
        };
        let img = if self.allow_data_images {
            "'self' data:"
        } else {
            "'self'"
        };
        let connect = if self.connect_origins.is_empty() {
            "'self'".to_string()
        } else {
            format!("'self' {}", self.connect_origins.join(" "))
        };
        format!(
            "default-src 'none'; script-src {script}; style-src {style}; \
             img-src {img}; connect-src {connect}; object-src 'none'; \
             base-uri 'none'; frame-ancestors 'none'; form-action 'none'"
        )
    }

    /// Validate a policy someone else wrote (e.g. loaded from
    /// config): reject the relaxations that defeat CSP.
    pub fn audit_header(header: &str) -> Vec<&'static str> {
        let lower = header.to_ascii_lowercase();
        let mut problems = Vec::new();
        if lower.contains("'unsafe-inline'") {
            problems.push("unsafe-inline defeats script/style CSP");
        }
        if lower.contains("'unsafe-eval'") && !lower.contains("'wasm-unsafe-eval'") {
            problems.push("unsafe-eval defeats script CSP");
        }
        if !lower.contains("default-src") {
            problems.push("missing default-src");
        }
        if lower.contains("default-src *") || lower.contains("script-src *") {
            problems.push("wildcard source defeats CSP");
        }
        if !lower.contains("object-src") {
            problems.push("missing object-src");
        }
        problems
    }
}

/// Desktop capability posture (RM-1881): the shell gets the
/// minimum filesystem scope; anything broader must be named.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DesktopScope {
    pub workspace_root: String,
    pub allow_home_read: bool,
    pub allow_shell: bool,
    pub allow_network: bool,
}

impl DesktopScope {
    pub fn least_privilege(workspace_root: &str) -> DesktopScope {
        DesktopScope {
            workspace_root: workspace_root.to_string(),
            allow_home_read: false,
            allow_shell: false,
            allow_network: false,
        }
    }

    /// Human-reviewable list of every widening from the minimum.
    pub fn widenings(&self) -> Vec<&'static str> {
        let mut widenings = Vec::new();
        if self.allow_home_read {
            widenings.push("reads outside the workspace root (home)");
        }
        if self.allow_shell {
            widenings.push("shell/process execution");
        }
        if self.allow_network {
            widenings.push("network access");
        }
        widenings
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn principals() -> Vec<Principal> {
        vec![
            Principal {
                id: "reviewer".into(),
                token_sha256: token_hash("review-token-fixture"),
                scope: AccessScope::Review,
                expires_at: None,
                revoked: false,
            },
            Principal {
                id: "owner".into(),
                token_sha256: token_hash("owner-token-fixture"),
                scope: AccessScope::Admin,
                expires_at: Some(1000),
                revoked: false,
            },
        ]
    }

    #[test]
    fn authentication_scopes_expiry_and_revocation() {
        let principals = principals();
        assert_eq!(
            authenticate(&principals, "review-token-fixture", AccessScope::Review, 0)
                .unwrap()
                .id,
            "reviewer"
        );
        assert!(matches!(
            authenticate(&principals, "review-token-fixture", AccessScope::Export, 0),
            Err(AuthError::InsufficientScope { .. })
        ));
        assert_eq!(
            authenticate(&principals, "wrong", AccessScope::Review, 0),
            Err(AuthError::Unauthenticated)
        );
        assert_eq!(
            authenticate(&principals, "", AccessScope::Review, 0),
            Err(AuthError::Unauthenticated)
        );
        assert_eq!(
            authenticate(&principals, "owner-token-fixture", AccessScope::Admin, 1000),
            Err(AuthError::Expired)
        );
        let mut revoked = principals.clone();
        revoked[0].revoked = true;
        assert_eq!(
            authenticate(&revoked, "review-token-fixture", AccessScope::Review, 0),
            Err(AuthError::Revoked)
        );
    }

    #[test]
    fn origins_are_exact_match_only() {
        let allow = ["https://review.example.com"];
        assert!(origin_allowed(Some("https://review.example.com"), &allow));
        assert!(!origin_allowed(
            Some("https://review.example.com.evil.com"),
            &allow
        ));
        assert!(!origin_allowed(
            Some("https://evil-review.example.com"),
            &allow
        ));
        assert!(!origin_allowed(Some("null"), &allow));
        assert!(!origin_allowed(None, &allow));
    }

    #[test]
    fn transport_and_csp_policy() {
        assert!(check_transport(BindExposure::Loopback, false).is_ok());
        assert!(check_transport(BindExposure::Public, false).is_err());
        assert!(check_transport(BindExposure::Lan, true).is_ok());
        let header = CspPolicy::default().header_value();
        assert!(header.contains("default-src 'none'"));
        assert!(!header.contains("unsafe-inline"));
        assert!(CspPolicy::audit_header(&header).is_empty());
        assert!(!CspPolicy::audit_header("script-src 'unsafe-inline' *").is_empty());
    }

    #[test]
    fn desktop_scope_starts_at_minimum() {
        let scope = DesktopScope::least_privilege("/work/project");
        assert!(scope.widenings().is_empty());
    }
}
