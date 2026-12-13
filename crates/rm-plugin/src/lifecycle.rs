//! Plugin lifecycle state machine (RM-1904, RM-1905,
//! RM-1930, RM-1931).
//!
//! States and legal transitions are explicit so session, CLI,
//! MCP, and editor surfaces all drive the same machine.
//! Faults are budgeted: repeated crashes quarantine the
//! plugin instead of crash-looping the host, and a revoked
//! plugin can only be uninstalled. Updates keep the previous
//! version recorded so rollback is a transition, not a hope.

use serde::{Deserialize, Serialize};

use crate::version::SemVer;
use crate::{PluginError, PluginResult};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PluginState {
    /// Seen in a registry/index, not installed.
    Available,
    /// Package present and verified, not yet enabled.
    Installed,
    Enabled,
    Disabled,
    /// Update downloaded/verified, swap not yet committed.
    Updating,
    /// Crash budget exhausted; host refuses to start it.
    Quarantined,
    /// Compromised/revoked by trust policy; uninstall only.
    Revoked,
    Uninstalled,
}

impl PluginState {
    pub fn as_str(&self) -> &'static str {
        match self {
            PluginState::Available => "available",
            PluginState::Installed => "installed",
            PluginState::Enabled => "enabled",
            PluginState::Disabled => "disabled",
            PluginState::Updating => "updating",
            PluginState::Quarantined => "quarantined",
            PluginState::Revoked => "revoked",
            PluginState::Uninstalled => "uninstalled",
        }
    }
    /// Whether the host may start/run the plugin now.
    pub fn is_runnable(&self) -> bool {
        matches!(self, PluginState::Enabled)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LifecycleEvent {
    Install,
    Enable,
    Disable,
    BeginUpdate,
    CommitUpdate,
    AbortUpdate,
    Rollback,
    Uninstall,
    Quarantine,
    ReleaseQuarantine,
    Revoke,
}

/// The transition table. Anything not listed is refused with
/// the current state named, so UI bugs surface as errors
/// instead of corrupt registry state.
pub fn transition(state: PluginState, event: LifecycleEvent) -> PluginResult<PluginState> {
    use LifecycleEvent::*;
    use PluginState::*;
    let next = match (state, event) {
        (Available, Install) => Installed,
        (Uninstalled, Install) => Installed,
        (Installed, Enable) => Enabled,
        (Disabled, Enable) => Enabled,
        (Enabled, Disable) => Disabled,
        (Installed, Disable) => Disabled,
        (Enabled, BeginUpdate) => Updating,
        (Disabled, BeginUpdate) => Updating,
        (Installed, BeginUpdate) => Updating,
        // Commit returns to Installed: re-enable is explicit so
        // capability escalation in the new version is approved
        // before code runs again.
        (Updating, CommitUpdate) => Installed,
        (Updating, AbortUpdate) => Disabled,
        (Installed, Rollback) => Installed,
        (Disabled, Rollback) => Disabled,
        (Enabled, Quarantine) => Quarantined,
        (Disabled, Quarantine) => Quarantined,
        (Quarantined, ReleaseQuarantine) => Disabled,
        (_, Revoke) if state != Uninstalled => Revoked,
        (Installed, Uninstall) => Uninstalled,
        (Disabled, Uninstall) => Uninstalled,
        (Quarantined, Uninstall) => Uninstalled,
        (Revoked, Uninstall) => Uninstalled,
        _ => {
            return Err(PluginError::Lifecycle(format!(
                "cannot {:?} a plugin in state '{}'",
                event,
                state.as_str()
            )))
        }
    };
    Ok(next)
}

/// Crash/fault budget (RM-1905): faults inside the window
/// count toward quarantine; a clean run decays the count.
/// Time is injected as monotonic seconds so the model is
/// deterministic and testable.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FaultBudget {
    pub max_faults: u32,
    pub window_secs: u64,
    #[serde(default)]
    pub fault_times: Vec<u64>,
}

impl Default for FaultBudget {
    fn default() -> Self {
        FaultBudget {
            max_faults: 3,
            window_secs: 3600,
            fault_times: Vec::new(),
        }
    }
}

impl FaultBudget {
    /// Record a fault at `now`; returns true when the budget
    /// is exhausted and the plugin must be quarantined.
    pub fn record_fault(&mut self, now: u64) -> bool {
        self.prune(now);
        self.fault_times.push(now);
        self.fault_times.len() as u32 >= self.max_faults
    }
    pub fn record_clean_run(&mut self, now: u64) {
        self.prune(now);
        // One clean run forgives one fault: recovery is
        // possible but a crash loop still trips the budget.
        if !self.fault_times.is_empty() {
            self.fault_times.remove(0);
        }
    }
    fn prune(&mut self, now: u64) {
        self.fault_times
            .retain(|t| now.saturating_sub(*t) < self.window_secs);
    }
    pub fn faults_in_window(&self, now: u64) -> usize {
        self.fault_times
            .iter()
            .filter(|t| now.saturating_sub(**t) < self.window_secs)
            .count()
    }
}

/// One installed plugin's durable record (registry file row).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InstallRecord {
    pub id: String,
    pub version: SemVer,
    pub state: PluginState,
    /// Where it came from: `local:<path>`, `registry:<name>`,
    /// `marketplace:<name>` — provenance for audit (D15).
    pub source: String,
    /// SHA-256 of the package manifest bytes at install time.
    pub manifest_sha256: String,
    /// Previous version kept for rollback (RM-1930).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub previous_version: Option<SemVer>,
    #[serde(default)]
    pub faults: FaultBudget,
    /// Monotonic install/update sequence from the host clock.
    #[serde(default)]
    pub installed_seq: u64,
}

impl InstallRecord {
    pub fn apply(&mut self, event: LifecycleEvent) -> PluginResult<PluginState> {
        self.state = transition(self.state, event)?;
        Ok(self.state)
    }

    /// Record a runtime fault; quarantines when the budget
    /// trips. Returns the resulting state.
    pub fn record_fault(&mut self, now: u64) -> PluginState {
        if self.faults.record_fault(now) && self.state == PluginState::Enabled {
            self.state = PluginState::Quarantined;
        }
        self.state
    }

    /// Plan an update: only forward (or explicit downgrade
    /// via rollback), never same-version reinstall disguised
    /// as update.
    pub fn check_update(&self, target: &SemVer) -> PluginResult<()> {
        if self.state == PluginState::Revoked {
            return Err(PluginError::Revoked(format!(
                "plugin '{}' is revoked; uninstall it",
                self.id
            )));
        }
        if target == &self.version {
            return Err(PluginError::Lifecycle(format!(
                "plugin '{}' is already at {target}",
                self.id
            )));
        }
        if target < &self.version {
            return Err(PluginError::Lifecycle(format!(
                "update of '{}' from {} to older {target} must go through rollback",
                self.id, self.version
            )));
        }
        Ok(())
    }

    pub fn commit_update(&mut self, target: SemVer, manifest_sha256: String) {
        self.previous_version = Some(self.version.clone());
        self.version = target;
        self.manifest_sha256 = manifest_sha256;
        self.faults.fault_times.clear();
    }

    /// Roll back to `previous_version`; swaps current/previous
    /// so a second rollback rolls forward again (redo).
    pub fn rollback(&mut self) -> PluginResult<SemVer> {
        let previous = self.previous_version.take().ok_or_else(|| {
            PluginError::Lifecycle(format!("plugin '{}' has no previous version", self.id))
        })?;
        self.apply(LifecycleEvent::Rollback)?;
        let current = std::mem::replace(&mut self.version, previous);
        self.previous_version = Some(current);
        Ok(self.version.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record() -> InstallRecord {
        InstallRecord {
            id: "acme.lint".into(),
            version: SemVer::new(1, 0, 0),
            state: PluginState::Available,
            source: "local:./acme-lint".into(),
            manifest_sha256: "ab".repeat(32),
            previous_version: None,
            faults: FaultBudget::default(),
            installed_seq: 1,
        }
    }

    #[test]
    fn happy_path_and_illegal_transitions() {
        let mut r = record();
        assert!(r.apply(LifecycleEvent::Enable).is_err()); // not installed
        r.apply(LifecycleEvent::Install).unwrap();
        r.apply(LifecycleEvent::Enable).unwrap();
        assert!(r.state.is_runnable());
        // Enabled plugins must be disabled before uninstall:
        // running code is stopped first, always.
        assert!(r.apply(LifecycleEvent::Uninstall).is_err());
        r.apply(LifecycleEvent::Disable).unwrap();
        r.apply(LifecycleEvent::Uninstall).unwrap();
        assert_eq!(r.state, PluginState::Uninstalled);
    }

    #[test]
    fn update_commit_requires_reenable_and_rollback_swaps() {
        let mut r = record();
        r.apply(LifecycleEvent::Install).unwrap();
        r.apply(LifecycleEvent::Enable).unwrap();
        assert!(r.check_update(&SemVer::new(1, 0, 0)).is_err());
        assert!(r.check_update(&SemVer::new(0, 9, 0)).is_err());
        r.check_update(&SemVer::new(1, 1, 0)).unwrap();
        r.apply(LifecycleEvent::BeginUpdate).unwrap();
        r.commit_update(SemVer::new(1, 1, 0), "cd".repeat(32));
        r.apply(LifecycleEvent::CommitUpdate).unwrap();
        assert_eq!(r.state, PluginState::Installed); // not auto-enabled
        assert_eq!(r.rollback().unwrap(), SemVer::new(1, 0, 0));
        assert_eq!(r.rollback().unwrap(), SemVer::new(1, 1, 0));
    }

    #[test]
    fn fault_budget_quarantines_crash_loops_only() {
        let mut r = record();
        r.apply(LifecycleEvent::Install).unwrap();
        r.apply(LifecycleEvent::Enable).unwrap();
        assert_eq!(r.record_fault(100), PluginState::Enabled);
        r.faults.record_clean_run(200); // forgives one
        assert_eq!(r.record_fault(300), PluginState::Enabled);
        assert_eq!(r.record_fault(400), PluginState::Enabled);
        assert_eq!(r.record_fault(500), PluginState::Quarantined);
        // Old faults fall out of the window.
        let mut budget = FaultBudget::default();
        budget.record_fault(0);
        budget.record_fault(10);
        assert!(!budget.record_fault(7200));
        assert_eq!(budget.faults_in_window(7200), 1);
    }

    #[test]
    fn revoked_plugin_can_only_uninstall() {
        let mut r = record();
        r.apply(LifecycleEvent::Install).unwrap();
        r.apply(LifecycleEvent::Enable).unwrap();
        r.apply(LifecycleEvent::Revoke).unwrap();
        assert!(r.apply(LifecycleEvent::Enable).is_err());
        assert!(r.check_update(&SemVer::new(2, 0, 0)).is_err());
        r.apply(LifecycleEvent::Uninstall).unwrap();
    }
}
