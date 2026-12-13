//! Host binding: grant enforcement (Phase E writer 4;
//! Plan 3 G12 secrets/sandbox, H01 security architecture,
//! H06 plugin SDK).
//!
//! Phase D actuators record grants in session state and
//! honestly label security grants
//! `pending_server_config` — "the server-config host flips
//! enforcement, never this layer" (`actuator_grants`) — and
//! left "server-config enforcement of security grants,
//! plugin/script sandbox enforcement" as consuming hosts.
//! This module is that consumer:
//!
//! - [`enforce_pending`] drives an injected
//!   [`GrantEnforcer`] (the real server-config / sandbox
//!   host) over every pending security grant and every
//!   plugin/script grant set, flipping a security grant to
//!   `enforced` **only** on an enforcer receipt. A failed
//!   grant stays pending and is reported, never silently
//!   dropped or marked enforced; already-enforced grants
//!   are skipped, so re-running enforcement is idempotent.
//!   An unknown enforcement value fails closed: it is
//!   reported and never sent to the enforcer.
//! - [`security_allows`], [`plugin_allows`], and
//!   [`script_allows`] are the check side every consumer
//!   must use: a pending grant allows **nothing**, path
//!   prefixes match on segment boundaries (a grant for
//!   `projects/a` does not allow `projects/ab`), a plugin
//!   grant allows only while the plugin lifecycle is
//!   `enabled` (quarantined/revoked/disabled deny even with
//!   grants recorded), and script write capabilities are
//!   re-derived rather than trusting the stored
//!   `write_capable` flag.
//!
//! The enforcer is injected IO: the real binding writes
//! server config / applies sandbox policy in the host that
//! owns those mechanisms; tests inject a recording/failing
//! fake. This module claims enforcement bookkeeping and
//! check discipline — it does not claim an OS sandbox, a
//! WASM runtime, or a running server exists. Subprocess
//! plugins remain `ApiGateOnly`, exactly as Phase D left
//! them.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::actuator_common::{PackState, SecurityGrantState};
use crate::security_paths::{is_within_allowlist, normalize_relative};

/// Enforcement value written by `actuator_grants`.
pub const ENFORCEMENT_PENDING: &str = "pending_server_config";
/// Enforcement value after an enforcer receipt.
pub const ENFORCEMENT_ENFORCED: &str = "enforced";

/// Script capabilities that make a package write-capable.
/// Mirrors `actuator_grants::SCRIPT_WRITE_CAPABILITIES`
/// (itself a mirror of `cmdpack_script`); re-derived here
/// so a tampered `write_capable` flag cannot widen access.
const SCRIPT_WRITE_CAPABILITIES: &[&str] = &[
    "write.scene",
    "write.timeline",
    "export.render",
    "export.file",
    "network",
    "fs.write",
    "process",
];

/// Receipt from the enforcing host for one grant set.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EnforcementReceipt {
    /// Host-side identifier (config revision, sandbox
    /// profile id, …); must be non-empty.
    pub receipt_id: String,
}

/// Injected enforcing host (server config / sandbox).
/// Each call applies one grant set or fails without
/// partial application — atomicity inside the host is the
/// host's contract, stated here so callers do not assume
/// this module can roll back a half-written config.
pub trait GrantEnforcer {
    fn enforce_security_grant(
        &mut self,
        grant: &SecurityGrantState,
    ) -> Result<EnforcementReceipt, String>;
    fn enforce_plugin_grants(
        &mut self,
        plugin_id: &str,
        lifecycle: Option<&str>,
        grants: &BTreeSet<String>,
    ) -> Result<EnforcementReceipt, String>;
    fn enforce_script_grants(
        &mut self,
        package_id: &str,
        capabilities: &BTreeSet<String>,
    ) -> Result<EnforcementReceipt, String>;
}

/// Per-grant outcome of one enforcement pass.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EnforcementOutcome {
    /// `security:<capability>:<path_prefix>`,
    /// `plugin:<id>`, or `script:<package>`.
    pub subject: String,
    /// `enforced`, `already_enforced`, `failed`, or
    /// `refused_unknown_state`.
    pub result: String,
    pub detail: String,
}

/// Summary of one enforcement pass. `fully_enforced` is
/// true only when nothing failed or was refused.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EnforcementReport {
    pub outcomes: Vec<EnforcementOutcome>,
    pub enforced_now: usize,
    pub already_enforced: usize,
    pub failed: usize,
    pub fully_enforced: bool,
}

fn check_receipt(receipt: &EnforcementReceipt) -> Result<(), String> {
    if receipt.receipt_id.trim().is_empty() {
        return Err("enforcer returned an empty receipt id".to_string());
    }
    Ok(())
}

/// Drive the enforcer over all grants in `state`.
///
/// Security grants flip `pending_server_config` ->
/// `enforced` only on receipt. Plugin/script grant sets
/// have no enforcement field in `PackState` today, so they
/// are enforced on every pass (the enforcer must be
/// idempotent) and reported per pass; adding an enforced
/// marker for them is integrator work, not faked here.
/// One grant's failure does not stop the pass — every
/// grant gets an outcome — but `fully_enforced` stays
/// false until a pass with zero failures.
pub fn enforce_pending<E>(state: &mut PackState, enforcer: &mut E) -> EnforcementReport
where
    E: GrantEnforcer,
{
    let mut outcomes = Vec::new();
    let mut enforced_now = 0usize;
    let mut already_enforced = 0usize;
    let mut failed = 0usize;

    for grant in &mut state.security_grants {
        let subject = format!("security:{}:{}", grant.capability, grant.path_prefix);
        match grant.enforcement.as_str() {
            ENFORCEMENT_ENFORCED => {
                already_enforced += 1;
                outcomes.push(EnforcementOutcome {
                    subject,
                    result: "already_enforced".to_string(),
                    detail: String::new(),
                });
            }
            ENFORCEMENT_PENDING => {
                let snapshot = grant.clone();
                match enforcer
                    .enforce_security_grant(&snapshot)
                    .and_then(|receipt| check_receipt(&receipt).map(|()| receipt))
                {
                    Ok(receipt) => {
                        grant.enforcement = ENFORCEMENT_ENFORCED.to_string();
                        enforced_now += 1;
                        outcomes.push(EnforcementOutcome {
                            subject,
                            result: "enforced".to_string(),
                            detail: receipt.receipt_id,
                        });
                    }
                    Err(error) => {
                        failed += 1;
                        outcomes.push(EnforcementOutcome {
                            subject,
                            result: "failed".to_string(),
                            detail: error,
                        });
                    }
                }
            }
            other => {
                failed += 1;
                outcomes.push(EnforcementOutcome {
                    subject,
                    result: "refused_unknown_state".to_string(),
                    detail: format!("unknown enforcement state '{other}'"),
                });
            }
        }
    }

    // Snapshot plugin/script sets first: the enforcer is
    // external IO and must not observe a half-updated state.
    let plugins: Vec<(String, Option<String>, BTreeSet<String>)> = state
        .plugins
        .iter()
        .map(|(id, plugin)| (id.clone(), plugin.lifecycle.clone(), plugin.grants.clone()))
        .collect();
    for (plugin_id, lifecycle, grants) in plugins {
        if grants.is_empty() {
            continue;
        }
        let subject = format!("plugin:{plugin_id}");
        // A revoked/uninstalled plugin's grants are never
        // pushed to the enforcer; the lifecycle already
        // denies every check.
        if matches!(lifecycle.as_deref(), Some("revoked" | "uninstalled")) {
            outcomes.push(EnforcementOutcome {
                subject,
                result: "already_enforced".to_string(),
                detail: format!(
                    "lifecycle {} denies all checks; grants not pushed",
                    lifecycle.as_deref().unwrap_or_default()
                ),
            });
            already_enforced += 1;
            continue;
        }
        match enforcer
            .enforce_plugin_grants(&plugin_id, lifecycle.as_deref(), &grants)
            .and_then(|receipt| check_receipt(&receipt).map(|()| receipt))
        {
            Ok(receipt) => {
                enforced_now += 1;
                outcomes.push(EnforcementOutcome {
                    subject,
                    result: "enforced".to_string(),
                    detail: receipt.receipt_id,
                });
            }
            Err(error) => {
                failed += 1;
                outcomes.push(EnforcementOutcome {
                    subject,
                    result: "failed".to_string(),
                    detail: error,
                });
            }
        }
    }

    let scripts: Vec<(String, BTreeSet<String>)> = state
        .script_grants
        .iter()
        .map(|(id, grant)| (id.clone(), grant.capabilities.clone()))
        .collect();
    for (package_id, capabilities) in scripts {
        if capabilities.is_empty() {
            continue;
        }
        let subject = format!("script:{package_id}");
        match enforcer
            .enforce_script_grants(&package_id, &capabilities)
            .and_then(|receipt| check_receipt(&receipt).map(|()| receipt))
        {
            Ok(receipt) => {
                enforced_now += 1;
                outcomes.push(EnforcementOutcome {
                    subject,
                    result: "enforced".to_string(),
                    detail: receipt.receipt_id,
                });
            }
            Err(error) => {
                failed += 1;
                outcomes.push(EnforcementOutcome {
                    subject,
                    result: "failed".to_string(),
                    detail: error,
                });
            }
        }
    }

    EnforcementReport {
        fully_enforced: failed == 0,
        outcomes,
        enforced_now,
        already_enforced,
        failed,
    }
}

/// Does an **enforced** security grant allow `capability`
/// on `path`? Pending grants allow nothing. The path is
/// normalized workspace-relative first; anything that does
/// not normalize (traversal, absolute, UNC) is denied.
/// Prefix matching is segment-boundary exact via
/// `security_paths::is_within_allowlist`.
pub fn security_allows(state: &PackState, capability: &str, path: &str) -> bool {
    if !matches!(capability, "read" | "write" | "export") {
        return false;
    }
    let Ok(normalized) = normalize_relative(path) else {
        return false;
    };
    state.security_grants.iter().any(|grant| {
        grant.capability == capability
            && grant.enforcement == ENFORCEMENT_ENFORCED
            // An empty prefix would match everything in the
            // allowlist helper; a tampered grant must not.
            && !grant.path_prefix.is_empty()
            && is_within_allowlist(&normalized, &[grant.path_prefix.as_str()])
    })
}

/// Does a plugin currently hold `capability`? Only an
/// `enabled` plugin with the grant recorded allows;
/// installed/disabled/quarantined/revoked/uninstalled and
/// unknown plugins all deny.
pub fn plugin_allows(state: &PackState, plugin_id: &str, capability: &str) -> bool {
    match state.plugins.get(plugin_id) {
        Some(plugin) => {
            plugin.lifecycle.as_deref() == Some("enabled")
                && plugin.grants.contains(capability)
        }
        None => false,
    }
}

/// Does a script package currently hold `capability`?
/// The stored `write_capable` flag is cross-checked: a
/// package whose flag disagrees with its capability set
/// (tampered or stale state) denies everything until the
/// grant is re-actuated.
pub fn script_allows(state: &PackState, package_id: &str, capability: &str) -> bool {
    match state.script_grants.get(package_id) {
        Some(grant) => {
            let derived_write_capable = grant
                .capabilities
                .iter()
                .any(|cap| SCRIPT_WRITE_CAPABILITIES.contains(&cap.as_str()));
            derived_write_capable == grant.write_capable
                && grant.capabilities.contains(capability)
        }
        None => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actuator_common::{PluginState, ScriptGrantState};
    use std::collections::BTreeMap;

    #[derive(Default)]
    struct FakeEnforcer {
        calls: Vec<String>,
        fail_subjects: BTreeSet<String>,
        empty_receipt: bool,
    }

    impl FakeEnforcer {
        fn answer(&mut self, subject: &str) -> Result<EnforcementReceipt, String> {
            self.calls.push(subject.to_string());
            if self.fail_subjects.contains(subject) {
                return Err(format!("host refused {subject} (injected)"));
            }
            Ok(EnforcementReceipt {
                receipt_id: if self.empty_receipt {
                    String::new()
                } else {
                    format!("receipt-{subject}")
                },
            })
        }
    }

    impl GrantEnforcer for FakeEnforcer {
        fn enforce_security_grant(
            &mut self,
            grant: &SecurityGrantState,
        ) -> Result<EnforcementReceipt, String> {
            self.answer(&format!(
                "security:{}:{}",
                grant.capability, grant.path_prefix
            ))
        }
        fn enforce_plugin_grants(
            &mut self,
            plugin_id: &str,
            _lifecycle: Option<&str>,
            _grants: &BTreeSet<String>,
        ) -> Result<EnforcementReceipt, String> {
            self.answer(&format!("plugin:{plugin_id}"))
        }
        fn enforce_script_grants(
            &mut self,
            package_id: &str,
            _capabilities: &BTreeSet<String>,
        ) -> Result<EnforcementReceipt, String> {
            self.answer(&format!("script:{package_id}"))
        }
    }

    fn security_grant(capability: &str, path_prefix: &str, enforcement: &str) -> SecurityGrantState {
        SecurityGrantState {
            capability: capability.to_string(),
            path_prefix: path_prefix.to_string(),
            enforcement: enforcement.to_string(),
        }
    }

    fn state() -> PackState {
        let mut plugins = BTreeMap::new();
        plugins.insert(
            "acme.lint".to_string(),
            PluginState {
                lifecycle: Some("enabled".to_string()),
                grants: ["fs_read".to_string()].into_iter().collect(),
            },
        );
        plugins.insert(
            "acme.bad".to_string(),
            PluginState {
                lifecycle: Some("revoked".to_string()),
                grants: ["network".to_string()].into_iter().collect(),
            },
        );
        let mut script_grants = BTreeMap::new();
        script_grants.insert(
            "pkg-a".to_string(),
            ScriptGrantState {
                capabilities: ["read.scene".to_string()].into_iter().collect(),
                write_capable: false,
            },
        );
        PackState {
            security_grants: vec![
                security_grant("read", "projects/a", ENFORCEMENT_PENDING),
                security_grant("write", "projects/b", ENFORCEMENT_PENDING),
            ],
            plugins,
            script_grants,
            ..PackState::default()
        }
    }

    #[test]
    fn pending_grants_allow_nothing_until_enforced() {
        let mut state = state();
        assert!(!security_allows(&state, "read", "projects/a/scene.ron"));
        let mut enforcer = FakeEnforcer::default();
        let report = enforce_pending(&mut state, &mut enforcer);
        assert!(report.fully_enforced);
        assert_eq!(report.enforced_now, 4);
        assert!(security_allows(&state, "read", "projects/a/scene.ron"));
        assert!(security_allows(&state, "read", "projects/a"));
        // Segment boundary: projects/a does not cover projects/ab.
        assert!(!security_allows(&state, "read", "projects/ab/scene.ron"));
        // Capability is exact; traversal and unknown caps deny.
        assert!(!security_allows(&state, "write", "projects/a/scene.ron"));
        assert!(!security_allows(&state, "read", "../projects/a"));
        assert!(!security_allows(&state, "admin", "projects/a"));
        // Revoked plugin grants are never pushed.
        assert!(!enforcer.calls.contains(&"plugin:acme.bad".to_string()));
        // Second pass: security grants skip, plugin/script
        // sets re-enforce idempotently.
        let report = enforce_pending(&mut state, &mut enforcer);
        assert!(report.fully_enforced);
        assert_eq!(report.already_enforced, 3);
    }

    #[test]
    fn failed_grant_stays_pending_and_pass_continues() {
        let mut state = state();
        let mut enforcer = FakeEnforcer::default();
        enforcer
            .fail_subjects
            .insert("security:write:projects/b".to_string());
        let report = enforce_pending(&mut state, &mut enforcer);
        assert!(!report.fully_enforced);
        assert_eq!(report.failed, 1);
        assert_eq!(state.security_grants[0].enforcement, ENFORCEMENT_ENFORCED);
        assert_eq!(state.security_grants[1].enforcement, ENFORCEMENT_PENDING);
        assert!(!security_allows(&state, "write", "projects/b/out.mp4"));
        // Retry with a healthy host completes enforcement.
        let mut enforcer = FakeEnforcer::default();
        let report = enforce_pending(&mut state, &mut enforcer);
        assert!(report.fully_enforced);
        assert!(security_allows(&state, "write", "projects/b/out.mp4"));
    }

    #[test]
    fn unknown_enforcement_state_and_empty_receipt_fail_closed() {
        let mut state = state();
        state.security_grants[0].enforcement = "maybe".to_string();
        let mut enforcer = FakeEnforcer::default();
        let report = enforce_pending(&mut state, &mut enforcer);
        assert!(!report.fully_enforced);
        assert!(report
            .outcomes
            .iter()
            .any(|o| o.result == "refused_unknown_state"));
        assert!(!enforcer
            .calls
            .contains(&"security:read:projects/a".to_string()));
        assert!(!security_allows(&state, "read", "projects/a/x"));

        let mut state = state();
        let mut enforcer = FakeEnforcer {
            empty_receipt: true,
            ..FakeEnforcer::default()
        };
        let report = enforce_pending(&mut state, &mut enforcer);
        assert!(!report.fully_enforced);
        assert_eq!(state.security_grants[0].enforcement, ENFORCEMENT_PENDING);
    }

    #[test]
    fn plugin_and_script_checks_gate_on_lifecycle_and_flag() {
        let mut state = state();
        assert!(plugin_allows(&state, "acme.lint", "fs_read"));
        assert!(!plugin_allows(&state, "acme.lint", "network"));
        assert!(!plugin_allows(&state, "acme.bad", "network"));
        assert!(!plugin_allows(&state, "acme.missing", "fs_read"));
        for lifecycle in ["installed", "disabled", "quarantined"] {
            state
                .plugins
                .get_mut("acme.lint")
                .unwrap()
                .lifecycle = Some(lifecycle.to_string());
            assert!(!plugin_allows(&state, "acme.lint", "fs_read"));
        }
        assert!(script_allows(&state, "pkg-a", "read.scene"));
        assert!(!script_allows(&state, "pkg-a", "write.scene"));
        // Tampered write_capable flag denies everything.
        state.script_grants.get_mut("pkg-a").unwrap().write_capable = true;
        assert!(!script_allows(&state, "pkg-a", "read.scene"));
    }
}
