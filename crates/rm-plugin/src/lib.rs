//! Plugin ecosystem SDK — pure logic layer (Plan 2 WS19
//! RM-1901..1950, Plan 3 H06/H07).
//!
//! The Wave 5 host in `rm-collab::plugins` executes subprocess
//! plugins behind a coarse read/write/export capability gate.
//! This crate is the typed model above that host: manifest v2,
//! granular capabilities, declarative contributions, registry /
//! dependency / lockfile resolution, lifecycle state machine,
//! signing + checksum verification model, sandbox policy
//! derivation, and conformance / audit reports.
//!
//! Invariants (RM-1950):
//! - Pure logic only: no process spawning, no network, no
//!   filesystem writes. Hosts inject effects; this crate decides.
//! - Deny by default: an undeclared capability, contribution,
//!   host, or path is refused, never silently allowed.
//! - Identity is namespaced: every contributed id must live
//!   under the plugin id, so plugins cannot shadow core or
//!   each other.
//! - Compatibility is explicit: engine / scene / script / MCP /
//!   plugin-API versions are checked before enable, and API
//!   deprecations carry a window, never a surprise removal.
//! - Trust is verifiable offline: checksums, signature
//!   metadata, trusted-key policy, and revocation are data the
//!   host can check without a marketplace connection. This
//!   crate models signatures; cryptographic verification is
//!   injected through [`trust::SignatureVerifier`] so no crypto
//!   dependency is smuggled into the model layer.
//! - Isolation honesty: a sandbox *policy* is not an OS
//!   sandbox. Enforcement (WASM runtime, OS confinement) is a
//!   host responsibility and is reported as blocked until it
//!   exists; see `docs/mega/plugin-cells.md`.
#![forbid(unsafe_code)]

pub mod capability;
pub mod conformance;
pub mod contributions;
pub mod lifecycle;
pub mod manifest;
pub mod registry;
pub mod sandbox;
pub mod trust;
pub mod version;
pub mod wasm_plugin;

// Phase C wiring: execution models (docs/mega/c-exec-cells.md).
pub mod exec_host;
pub mod exec_sandbox;

// Phase D wiring: plugin execution hosts
// (docs/mega/d-hosts-cells.md). The subprocess host is an API
// gate, not an OS sandbox; no WASM runtime is claimed.
pub mod host_declarative;
pub mod host_subprocess;

// Domain H fix wiring: plugin SDK + marketplace write-all
// pack (docs/mega/w-h-cells.md, audit fix-h-audit.md).
pub mod write_h_marketplace;
pub mod write_h_sdk;

/// Plugin API version this SDK describes. The Wave 5 subprocess
/// protocol is API 1; manifest v2 / granular capabilities are
/// API 2. Hosts accept a window, see
/// [`version::ApiWindow`].
pub const PLUGIN_API_VERSION: u32 = 2;
/// Oldest plugin API still accepted (deprecated, not removed).
pub const PLUGIN_API_MIN_SUPPORTED: u32 = 1;
/// Manifest schema version written by this SDK.
pub const MANIFEST_SCHEMA_VERSION: u32 = 2;

/// Stable machine-readable error taxonomy (Plan 3 D10 for
/// H06/H07). `code()` spellings are a public contract: session,
/// MCP, CLI, and editor surfaces forward them unchanged.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum PluginError {
    #[error("invalid plugin id: {0}")]
    InvalidId(String),
    #[error("invalid version: {0}")]
    InvalidVersion(String),
    #[error("invalid manifest: {0}")]
    InvalidManifest(String),
    #[error("capability denied: {0}")]
    CapabilityDenied(String),
    #[error("incompatible: {0}")]
    Incompatible(String),
    #[error("not found: {0}")]
    NotFound(String),
    #[error("conflict: {0}")]
    Conflict(String),
    #[error("lifecycle: {0}")]
    Lifecycle(String),
    #[error("trust verification failed: {0}")]
    Trust(String),
    #[error("revoked: {0}")]
    Revoked(String),
    #[error("sandbox denied: {0}")]
    SandboxDenied(String),
}

impl PluginError {
    pub fn code(&self) -> &'static str {
        match self {
            PluginError::InvalidId(_) => "plugin_invalid_id",
            PluginError::InvalidVersion(_) => "plugin_invalid_version",
            PluginError::InvalidManifest(_) => "plugin_invalid_manifest",
            PluginError::CapabilityDenied(_) => "plugin_capability_denied",
            PluginError::Incompatible(_) => "plugin_incompatible",
            PluginError::NotFound(_) => "plugin_not_found",
            PluginError::Conflict(_) => "plugin_conflict",
            PluginError::Lifecycle(_) => "plugin_lifecycle",
            PluginError::Trust(_) => "plugin_trust_failed",
            PluginError::Revoked(_) => "plugin_revoked",
            PluginError::SandboxDenied(_) => "plugin_sandbox_denied",
        }
    }

    /// Whether retrying the same operation unchanged could
    /// succeed. Almost nothing here is transient: fix the
    /// manifest, grant, version, or trust state first.
    pub fn retryable(&self) -> bool {
        false
    }
}

pub type PluginResult<T> = Result<T, PluginError>;

/// One validation finding. Diagnostics accumulate: a broken
/// manifest reports every problem at once instead of failing
/// on the first, so authors fix a package in one pass.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Diagnostic {
    pub code: String,
    pub severity: Severity,
    pub field: String,
    pub message: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Error,
    Warning,
}

impl Diagnostic {
    pub fn error(code: &str, field: &str, message: impl Into<String>) -> Self {
        Diagnostic {
            code: code.to_string(),
            severity: Severity::Error,
            field: field.to_string(),
            message: message.into(),
        }
    }
    pub fn warning(code: &str, field: &str, message: impl Into<String>) -> Self {
        Diagnostic {
            code: code.to_string(),
            severity: Severity::Warning,
            field: field.to_string(),
            message: message.into(),
        }
    }
    pub fn is_error(&self) -> bool {
        self.severity == Severity::Error
    }
}

/// True when no diagnostic is an error.
pub fn diagnostics_ok(diagnostics: &[Diagnostic]) -> bool {
    !diagnostics.iter().any(Diagnostic::is_error)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn error_codes_are_stable_and_namespaced() {
        let errors = [
            PluginError::InvalidId("x".into()),
            PluginError::CapabilityDenied("x".into()),
            PluginError::Revoked("x".into()),
        ];
        for e in &errors {
            assert!(e.code().starts_with("plugin_"), "{}", e.code());
            assert!(!e.retryable());
        }
        assert_eq!(errors[1].code(), "plugin_capability_denied");
    }
}
