//! Sandbox policy derivation and action evaluation
//! (RM-1905, RM-1909, RM-1910, RM-1927).
//!
//! From granted capabilities this derives the confinement a
//! host must enforce: filesystem mounts (read/write, scoped),
//! network allowlist, environment allowlist, and resource
//! budgets. [`SandboxPolicy::evaluate`] answers allow/deny
//! for a concrete attempted action with a reason, which is
//! what audit logs and denial tests consume.
//!
//! Honesty: this is policy, not enforcement. WASM plugins
//! get real confinement from the runtime's import surface;
//! subprocess plugins today have only the session-API gate
//! (see `docs/PLUGINS.md`). `enforcement` on the policy names
//! which level a kind actually gets, so UI never overclaims.

use serde::{Deserialize, Serialize};

use crate::capability::{host_covers, path_covers, Capability, CapabilitySet};
use crate::manifest::PluginKind;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Enforcement {
    /// WASM: host only exposes granted imports.
    WasmImports,
    /// Declarative/template/script packages: no native code,
    /// host renders/interprets declarations only.
    DeclarativeOnly,
    /// Subprocess/native today: session-API gate + audit.
    /// NOT an OS sandbox.
    ApiGateOnly,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Mount {
    /// Project-relative prefix.
    pub path: String,
    pub writable: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResourceBudget {
    pub wall_time_ms: u64,
    pub memory_bytes: u64,
    pub max_output_bytes: u64,
    pub max_open_files: u32,
    pub max_child_processes: u32,
}

impl Default for ResourceBudget {
    fn default() -> Self {
        ResourceBudget {
            wall_time_ms: 30_000,
            memory_bytes: 256 * 1024 * 1024,
            max_output_bytes: 1024 * 1024,
            max_open_files: 64,
            max_child_processes: 0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SandboxPolicy {
    pub enforcement: Enforcement,
    pub mounts: Vec<Mount>,
    pub network_hosts: Vec<String>,
    /// Environment variables passed through; everything else
    /// is stripped so host secrets never leak by inheritance.
    pub env_allowlist: Vec<String>,
    pub budget: ResourceBudget,
    pub allow_process_spawn: bool,
}

/// Derive the policy for a plugin kind from its *granted*
/// capabilities (not merely declared ones).
pub fn derive_policy(kind: PluginKind, granted: &CapabilitySet) -> SandboxPolicy {
    let enforcement = match kind {
        PluginKind::Wasm => Enforcement::WasmImports,
        PluginKind::Declarative | PluginKind::TemplatePack | PluginKind::RmscriptPackage => {
            Enforcement::DeclarativeOnly
        }
        PluginKind::Subprocess | PluginKind::Native => Enforcement::ApiGateOnly,
    };
    let mut mounts = Vec::new();
    let mut network_hosts = Vec::new();
    let mut allow_process_spawn = false;
    for cap in granted.iter() {
        match cap {
            Capability::FsRead { path } => mounts.push(Mount {
                path: path.clone(),
                writable: false,
            }),
            Capability::FsWrite { path } => mounts.push(Mount {
                path: path.clone(),
                writable: true,
            }),
            Capability::Network { host } => network_hosts.push(host.clone()),
            Capability::ProcessSpawn => allow_process_spawn = true,
            _ => {}
        }
    }
    mounts.sort_by(|a, b| a.path.cmp(&b.path).then(b.writable.cmp(&a.writable)));
    network_hosts.sort();
    let mut budget = ResourceBudget::default();
    if allow_process_spawn {
        budget.max_child_processes = 4;
    }
    SandboxPolicy {
        enforcement,
        mounts,
        network_hosts,
        // Locale only, so Bangla/RTL rendering inside plugins
        // matches the host; no tokens, no home paths.
        env_allowlist: vec!["LANG".into(), "LC_ALL".into(), "TZ".into()],
        budget,
        allow_process_spawn,
    }
}

/// A concrete thing a plugin tried to do.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "action", rename_all = "snake_case")]
pub enum SandboxAction {
    ReadFile { path: String },
    WriteFile { path: String },
    NetworkConnect { host: String, port: u16 },
    SpawnProcess { program: String },
    ReadEnv { name: String },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SandboxDecision {
    pub allowed: bool,
    pub reason: String,
}

fn allow(reason: &str) -> SandboxDecision {
    SandboxDecision {
        allowed: true,
        reason: reason.to_string(),
    }
}
fn deny(reason: String) -> SandboxDecision {
    SandboxDecision {
        allowed: false,
        reason,
    }
}

/// Path safety independent of mounts: absolute paths, `..`
/// escapes, and backslash tricks are always denied, even
/// under a writable mount.
fn path_is_safe(path: &str) -> bool {
    !path.starts_with('/')
        && !path.contains('\\')
        && !path.contains('\0')
        && path
            .split('/')
            .all(|segment| segment != ".." && !segment.is_empty() || segment == ".")
}

impl SandboxPolicy {
    pub fn evaluate(&self, action: &SandboxAction) -> SandboxDecision {
        match action {
            SandboxAction::ReadFile { path } => {
                if !path_is_safe(path) {
                    return deny(format!("path '{path}' escapes the project"));
                }
                if self.mounts.iter().any(|m| path_covers(&m.path, path)) {
                    allow("covered by a read mount")
                } else {
                    deny(format!("no fs_read grant covers '{path}'"))
                }
            }
            SandboxAction::WriteFile { path } => {
                if !path_is_safe(path) {
                    return deny(format!("path '{path}' escapes the project"));
                }
                if self
                    .mounts
                    .iter()
                    .any(|m| m.writable && path_covers(&m.path, path))
                {
                    allow("covered by a writable mount")
                } else {
                    deny(format!("no fs_write grant covers '{path}'"))
                }
            }
            SandboxAction::NetworkConnect { host, port } => {
                if *port != 443 && *port != 80 {
                    return deny(format!("port {port} is not allowed (http/https only)"));
                }
                if self.network_hosts.iter().any(|g| host_covers(g, host)) {
                    allow("host is on the network allowlist")
                } else {
                    deny(format!("no network grant covers '{host}'"))
                }
            }
            SandboxAction::SpawnProcess { program } => {
                if self.allow_process_spawn {
                    allow("process_spawn granted")
                } else {
                    deny(format!(
                        "spawning '{program}' needs the process_spawn capability"
                    ))
                }
            }
            SandboxAction::ReadEnv { name } => {
                if self.env_allowlist.iter().any(|n| n == name) {
                    allow("environment variable is allowlisted")
                } else {
                    deny(format!(
                        "environment variable '{name}' is stripped by the sandbox"
                    ))
                }
            }
        }
    }

    /// Budget check for a finished/running invocation
    /// (RM-1927). Returns the first exceeded budget, if any.
    pub fn check_usage(&self, usage: &UsageSample) -> Option<String> {
        if usage.wall_time_ms > self.budget.wall_time_ms {
            return Some(format!(
                "wall time {}ms exceeds budget {}ms",
                usage.wall_time_ms, self.budget.wall_time_ms
            ));
        }
        if usage.memory_bytes > self.budget.memory_bytes {
            return Some(format!(
                "memory {} bytes exceeds budget {} bytes",
                usage.memory_bytes, self.budget.memory_bytes
            ));
        }
        if usage.output_bytes > self.budget.max_output_bytes {
            return Some(format!(
                "output {} bytes exceeds budget {} bytes",
                usage.output_bytes, self.budget.max_output_bytes
            ));
        }
        None
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct UsageSample {
    pub wall_time_ms: u64,
    pub memory_bytes: u64,
    pub output_bytes: u64,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn policy() -> SandboxPolicy {
        derive_policy(
            PluginKind::Wasm,
            &CapabilitySet::new([
                Capability::FsRead {
                    path: "assets".into(),
                },
                Capability::FsWrite {
                    path: "exports".into(),
                },
                Capability::Network {
                    host: "*.example.com".into(),
                },
            ]),
        )
    }

    #[test]
    fn enforcement_level_is_honest_per_kind() {
        let none = CapabilitySet::default();
        assert_eq!(
            derive_policy(PluginKind::Wasm, &none).enforcement,
            Enforcement::WasmImports
        );
        assert_eq!(
            derive_policy(PluginKind::Subprocess, &none).enforcement,
            Enforcement::ApiGateOnly
        );
        assert_eq!(
            derive_policy(PluginKind::Declarative, &none).enforcement,
            Enforcement::DeclarativeOnly
        );
    }

    #[test]
    fn file_actions_follow_mounts_and_path_safety() {
        let p = policy();
        assert!(
            p.evaluate(&SandboxAction::ReadFile {
                path: "assets/tex/a.png".into()
            })
            .allowed
        );
        assert!(
            !p.evaluate(&SandboxAction::WriteFile {
                path: "assets/tex/a.png".into()
            })
            .allowed
        );
        assert!(
            p.evaluate(&SandboxAction::WriteFile {
                path: "exports/out.mp4".into()
            })
            .allowed
        );
        for escape in [
            "../secret",
            "assets/../../secret",
            "/etc/passwd",
            "assets\\..\\x",
        ] {
            assert!(
                !p.evaluate(&SandboxAction::ReadFile {
                    path: escape.into()
                })
                .allowed,
                "{escape}"
            );
        }
    }

    #[test]
    fn network_spawn_and_env_are_deny_by_default() {
        let p = policy();
        assert!(
            p.evaluate(&SandboxAction::NetworkConnect {
                host: "api.example.com".into(),
                port: 443
            })
            .allowed
        );
        assert!(
            !p.evaluate(&SandboxAction::NetworkConnect {
                host: "api.example.com".into(),
                port: 22
            })
            .allowed
        );
        assert!(
            !p.evaluate(&SandboxAction::NetworkConnect {
                host: "evil.test".into(),
                port: 443
            })
            .allowed
        );
        assert!(
            !p.evaluate(&SandboxAction::SpawnProcess {
                program: "sh".into()
            })
            .allowed
        );
        assert!(
            p.evaluate(&SandboxAction::ReadEnv {
                name: "LANG".into()
            })
            .allowed
        );
        assert!(
            !p.evaluate(&SandboxAction::ReadEnv {
                name: "AWS_SECRET_ACCESS_KEY".into()
            })
            .allowed
        );
    }

    #[test]
    fn budget_overruns_are_named() {
        let p = policy();
        assert!(p.check_usage(&UsageSample::default()).is_none());
        let over = UsageSample {
            wall_time_ms: p.budget.wall_time_ms + 1,
            ..Default::default()
        };
        assert!(p.check_usage(&over).unwrap().contains("wall time"));
    }
}
