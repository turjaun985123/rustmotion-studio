//! Sandbox enforcement decisions (Phase C; RM-1905/RM-1909/
//! RM-1910 execution leg, Plan 3 H06 x D14/D44).
//!
//! `sandbox.rs` derives policy from grants; this module is
//! the runtime side: given a concrete attempted action it
//! returns allow/deny with a stable reason, normalizes paths
//! so `..` cannot escape a mount, and escalates repeat
//! violations. Honesty boundary, encoded in
//! [`EnforcementLevel`]: only WASM import confinement and
//! declarative-only execution are real confinement today;
//! subprocess/native plugins get an API gate, which is
//! labelled as such and never reported as an OS sandbox.

use std::collections::BTreeSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PluginExecutionKind {
    Wasm,
    Declarative,
    RmscriptPackage,
    Subprocess,
    Native,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnforcementLevel {
    /// Host exposes only granted imports; ungranted
    /// capabilities are unreachable, not merely refused.
    WasmImportConfinement,
    /// No plugin code runs; host interprets declarations.
    DeclarativeOnly,
    /// Session-API gate + audit. NOT an OS sandbox: a
    /// malicious subprocess can still touch the host, which
    /// is why this level requires explicit user approval.
    ApiGateOnly,
}

impl EnforcementLevel {
    pub fn is_real_confinement(self) -> bool {
        matches!(
            self,
            Self::WasmImportConfinement | Self::DeclarativeOnly
        )
    }
    pub fn requires_explicit_approval(self) -> bool {
        matches!(self, Self::ApiGateOnly)
    }
}

pub fn enforcement_for(kind: PluginExecutionKind) -> EnforcementLevel {
    match kind {
        PluginExecutionKind::Wasm => EnforcementLevel::WasmImportConfinement,
        PluginExecutionKind::Declarative | PluginExecutionKind::RmscriptPackage => {
            EnforcementLevel::DeclarativeOnly
        }
        PluginExecutionKind::Subprocess | PluginExecutionKind::Native => {
            EnforcementLevel::ApiGateOnly
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AttemptedAction {
    ReadFile { path: String },
    WriteFile { path: String },
    NetworkFetch { host: String },
    ReadEnv { name: String },
    SpawnProcess { program: String },
    ClipboardRead,
    ClipboardWrite,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    Allow,
    Deny { code: &'static str, reason: String },
}

impl Verdict {
    pub fn allowed(&self) -> bool {
        matches!(self, Self::Allow)
    }
    fn deny(code: &'static str, reason: impl Into<String>) -> Self {
        Self::Deny {
            code,
            reason: reason.into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MountGrant {
    /// Project-relative prefix, e.g. `assets/`.
    pub prefix: String,
    pub writable: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SandboxGrants {
    pub mounts: Vec<MountGrant>,
    pub network_hosts: BTreeSet<String>,
    pub env_names: BTreeSet<String>,
    pub clipboard_read: bool,
    pub clipboard_write: bool,
    /// Spawning is denied unless a program is named here;
    /// the default empty set is the safe posture.
    pub spawn_programs: BTreeSet<String>,
}

/// Normalize a project-relative path: resolve `.`/`..`
/// lexically, reject absolute paths, drive prefixes and
/// backslash tricks. Returns None on any escape attempt —
/// the caller denies, never clamps into the sandbox.
pub fn normalize_relative_path(path: &str) -> Option<String> {
    if path.is_empty() || path.contains('\\') || path.contains('\0') {
        return None;
    }
    if path.starts_with('/') || path.starts_with('~') {
        return None;
    }
    // Windows drive prefix like `C:`.
    let bytes = path.as_bytes();
    if bytes.len() >= 2 && bytes[1] == b':' && bytes[0].is_ascii_alphabetic() {
        return None;
    }
    let mut parts: Vec<&str> = Vec::new();
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            other => parts.push(other),
        }
    }
    if parts.is_empty() {
        return None;
    }
    Some(parts.join("/"))
}

fn host_matches(allowlist: &BTreeSet<String>, host: &str) -> bool {
    let host = host.trim().to_ascii_lowercase();
    if host.is_empty() || host.contains('/') || host.contains(':') {
        return false;
    }
    allowlist.iter().any(|allowed| {
        let allowed = allowed.to_ascii_lowercase();
        if let Some(suffix) = allowed.strip_prefix("*.") {
            host.len() > suffix.len() + 1 && host.ends_with(suffix)
                && host.as_bytes()[host.len() - suffix.len() - 1] == b'.'
        } else {
            host == allowed
        }
    })
}

/// Deny-by-default evaluation of one attempted action.
pub fn evaluate(grants: &SandboxGrants, action: &AttemptedAction) -> Verdict {
    match action {
        AttemptedAction::ReadFile { path } | AttemptedAction::WriteFile { path } => {
            let write = matches!(action, AttemptedAction::WriteFile { .. });
            let Some(normalized) = normalize_relative_path(path) else {
                return Verdict::deny(
                    "sandbox_path_escape",
                    format!("path {path:?} escapes the project sandbox"),
                );
            };
            let covered = grants.mounts.iter().any(|mount| {
                let prefix = mount.prefix.trim_end_matches('/');
                (normalized == prefix || normalized.starts_with(&format!("{prefix}/")))
                    && (!write || mount.writable)
            });
            if covered {
                Verdict::Allow
            } else {
                Verdict::deny(
                    "sandbox_path_not_granted",
                    format!(
                        "{} of {normalized:?} is outside granted mounts",
                        if write { "write" } else { "read" }
                    ),
                )
            }
        }
        AttemptedAction::NetworkFetch { host } => {
            if host_matches(&grants.network_hosts, host) {
                Verdict::Allow
            } else {
                Verdict::deny(
                    "sandbox_network_not_granted",
                    format!("host {host:?} is not on the network allowlist"),
                )
            }
        }
        AttemptedAction::ReadEnv { name } => {
            if grants.env_names.contains(name) {
                Verdict::Allow
            } else {
                Verdict::deny(
                    "sandbox_env_not_granted",
                    format!("environment variable {name:?} is not allowlisted"),
                )
            }
        }
        AttemptedAction::SpawnProcess { program } => {
            if grants.spawn_programs.contains(program) {
                Verdict::Allow
            } else {
                Verdict::deny(
                    "sandbox_spawn_denied",
                    format!("spawning {program:?} is not granted"),
                )
            }
        }
        AttemptedAction::ClipboardRead => {
            if grants.clipboard_read {
                Verdict::Allow
            } else {
                Verdict::deny("sandbox_clipboard_denied", "clipboard read not granted")
            }
        }
        AttemptedAction::ClipboardWrite => {
            if grants.clipboard_write {
                Verdict::Allow
            } else {
                Verdict::deny("sandbox_clipboard_denied", "clipboard write not granted")
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Escalation {
    /// First violation: deny + audit.
    Warn,
    /// Repeat violations: suspend the session.
    Suspend,
    /// Persistent probing: quarantine pending operator review.
    Quarantine,
}

/// Violation escalation ladder over a rolling window. The
/// host feeds every Deny verdict here; Allow resets nothing
/// (a well-behaved stretch does not erase probing history
/// inside the window).
#[derive(Debug, Clone)]
pub struct ViolationTracker {
    window_ms: u64,
    violations: Vec<u64>,
}

impl ViolationTracker {
    pub fn new(window_ms: u64) -> Self {
        Self {
            window_ms: window_ms.max(1),
            violations: Vec::new(),
        }
    }

    pub fn record_violation(&mut self, now_ms: u64) -> Escalation {
        self.violations
            .retain(|at| now_ms.saturating_sub(*at) <= self.window_ms);
        self.violations.push(now_ms);
        match self.violations.len() {
            1 => Escalation::Warn,
            2..=3 => Escalation::Suspend,
            _ => Escalation::Quarantine,
        }
    }

    pub fn active_violations(&self, now_ms: u64) -> usize {
        self.violations
            .iter()
            .filter(|at| now_ms.saturating_sub(**at) <= self.window_ms)
            .count()
    }
}

/// Resource-limit verdict for a running instance: the host
/// samples usage and asks whether to let it continue, warn,
/// or kill. Killing is the only honest answer past a hard
/// cap — a plugin that ignores budgets does not get to
/// negotiate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LimitVerdict {
    Within,
    NearLimit,
    Kill,
}

pub fn limit_verdict(used: u64, cap: u64) -> LimitVerdict {
    if cap == 0 || used > cap {
        LimitVerdict::Kill
    } else if used.saturating_mul(10) >= cap.saturating_mul(9) {
        LimitVerdict::NearLimit
    } else {
        LimitVerdict::Within
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grants() -> SandboxGrants {
        SandboxGrants {
            mounts: vec![
                MountGrant {
                    prefix: "assets/".to_string(),
                    writable: false,
                },
                MountGrant {
                    prefix: "output/".to_string(),
                    writable: true,
                },
            ],
            network_hosts: ["*.example.com".to_string(), "api.test".to_string()]
                .into_iter()
                .collect(),
            env_names: ["LANG".to_string()].into_iter().collect(),
            clipboard_read: false,
            clipboard_write: true,
            spawn_programs: BTreeSet::new(),
        }
    }

    #[test]
    fn path_normalization_blocks_escapes() {
        assert_eq!(
            normalize_relative_path("assets/./tex.png").as_deref(),
            Some("assets/tex.png")
        );
        assert_eq!(
            normalize_relative_path("assets/sub/../tex.png").as_deref(),
            Some("assets/tex.png")
        );
        assert_eq!(normalize_relative_path("../secret"), None);
        assert_eq!(normalize_relative_path("assets/../../secret"), None);
        assert_eq!(normalize_relative_path("/etc/passwd"), None);
        assert_eq!(normalize_relative_path("C:/windows"), None);
        assert_eq!(normalize_relative_path("assets\\..\\secret"), None);
        assert_eq!(normalize_relative_path(""), None);
    }

    #[test]
    fn mount_read_write_enforcement() {
        let g = grants();
        assert!(evaluate(
            &g,
            &AttemptedAction::ReadFile {
                path: "assets/tex.png".to_string()
            }
        )
        .allowed());
        assert!(!evaluate(
            &g,
            &AttemptedAction::WriteFile {
                path: "assets/tex.png".to_string()
            }
        )
        .allowed());
        assert!(evaluate(
            &g,
            &AttemptedAction::WriteFile {
                path: "output/frame.png".to_string()
            }
        )
        .allowed());
        // Prefix confusion: `assets-evil/` is not `assets/`.
        assert!(!evaluate(
            &g,
            &AttemptedAction::ReadFile {
                path: "assets-evil/tex.png".to_string()
            }
        )
        .allowed());
        match evaluate(
            &g,
            &AttemptedAction::ReadFile {
                path: "../secret".to_string(),
            },
        ) {
            Verdict::Deny { code, .. } => assert_eq!(code, "sandbox_path_escape"),
            Verdict::Allow => panic!("escape must deny"),
        }
    }

    #[test]
    fn network_env_spawn_clipboard_deny_by_default() {
        let g = grants();
        assert!(evaluate(
            &g,
            &AttemptedAction::NetworkFetch {
                host: "cdn.example.com".to_string()
            }
        )
        .allowed());
        assert!(evaluate(
            &g,
            &AttemptedAction::NetworkFetch {
                host: "api.test".to_string()
            }
        )
        .allowed());
        assert!(!evaluate(
            &g,
            &AttemptedAction::NetworkFetch {
                host: "example.com".to_string()
            }
        )
        .allowed());
        assert!(!evaluate(
            &g,
            &AttemptedAction::NetworkFetch {
                host: "evilexample.com".to_string()
            }
        )
        .allowed());
        assert!(evaluate(
            &g,
            &AttemptedAction::ReadEnv {
                name: "LANG".to_string()
            }
        )
        .allowed());
        assert!(!evaluate(
            &g,
            &AttemptedAction::ReadEnv {
                name: "HOME".to_string()
            }
        )
        .allowed());
        assert!(!evaluate(
            &g,
            &AttemptedAction::SpawnProcess {
                program: "sh".to_string()
            }
        )
        .allowed());
        assert!(!evaluate(&g, &AttemptedAction::ClipboardRead).allowed());
        assert!(evaluate(&g, &AttemptedAction::ClipboardWrite).allowed());
    }

    #[test]
    fn enforcement_honesty_by_kind() {
        assert!(enforcement_for(PluginExecutionKind::Wasm).is_real_confinement());
        assert!(enforcement_for(PluginExecutionKind::Declarative).is_real_confinement());
        let gate = enforcement_for(PluginExecutionKind::Subprocess);
        assert!(!gate.is_real_confinement());
        assert!(gate.requires_explicit_approval());
        assert!(!enforcement_for(PluginExecutionKind::Native).is_real_confinement());
    }

    #[test]
    fn violation_escalation_ladder_and_window() {
        let mut tracker = ViolationTracker::new(60_000);
        assert_eq!(tracker.record_violation(0), Escalation::Warn);
        assert_eq!(tracker.record_violation(1_000), Escalation::Suspend);
        assert_eq!(tracker.record_violation(2_000), Escalation::Suspend);
        assert_eq!(tracker.record_violation(3_000), Escalation::Quarantine);
        // Old violations age out of the window.
        assert_eq!(tracker.active_violations(200_000), 0);
        assert_eq!(tracker.record_violation(200_000), Escalation::Warn);
    }

    #[test]
    fn limit_verdict_bands() {
        assert_eq!(limit_verdict(50, 100), LimitVerdict::Within);
        assert_eq!(limit_verdict(90, 100), LimitVerdict::NearLimit);
        assert_eq!(limit_verdict(100, 100), LimitVerdict::NearLimit);
        assert_eq!(limit_verdict(101, 100), LimitVerdict::Kill);
        assert_eq!(limit_verdict(0, 0), LimitVerdict::Kill);
    }
}
