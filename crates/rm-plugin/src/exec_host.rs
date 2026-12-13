//! Plugin host lifecycle enforcement (Phase C; RM-1904/
//! RM-1905/RM-1927 execution leg, Plan 3 H06 x D14/D15/D40).
//!
//! The pure decision core a host process consults before,
//! during and after every plugin call: session state,
//! capability gate, call/output/time budgets, fault budget
//! with quarantine, and a bounded audit trail. It executes
//! nothing itself — WASM/subprocess/native execution stays
//! the host's job — but no call is admitted, and no fault
//! is forgiven, except through these rules. Deny by default:
//! an undeclared capability, a suspended session and a
//! revoked plugin all refuse identically.

use std::collections::BTreeSet;

pub const DEFAULT_MAX_CALLS_PER_SESSION: u64 = 10_000;
pub const DEFAULT_FAULT_BUDGET: u32 = 3;
pub const AUDIT_CAPACITY: usize = 512;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionState {
    Loaded,
    Active,
    Suspended,
    Quarantined,
    Revoked,
    Terminated,
}

impl SessionState {
    pub fn admits_calls(self) -> bool {
        matches!(self, Self::Active)
    }
    pub fn is_terminal(self) -> bool {
        matches!(self, Self::Revoked | Self::Terminated)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HostError {
    Invalid(String),
    Denied(String),
    BadState(String),
    BudgetExceeded(String),
}

impl std::fmt::Display for HostError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Invalid(m) => write!(f, "invalid: {m}"),
            Self::Denied(m) => write!(f, "denied: {m}"),
            Self::BadState(m) => write!(f, "bad state: {m}"),
            Self::BudgetExceeded(m) => write!(f, "budget exceeded: {m}"),
        }
    }
}
impl std::error::Error for HostError {}
pub type HResult<T> = Result<T, HostError>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HostBudgets {
    pub max_calls: u64,
    pub max_total_wall_ms: u64,
    pub max_single_call_ms: u64,
    pub max_output_bytes: u64,
    pub fault_budget: u32,
}

impl Default for HostBudgets {
    fn default() -> Self {
        Self {
            max_calls: DEFAULT_MAX_CALLS_PER_SESSION,
            max_total_wall_ms: 300_000,
            max_single_call_ms: 30_000,
            max_output_bytes: 16 * 1024 * 1024,
            fault_budget: DEFAULT_FAULT_BUDGET,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FaultKind {
    /// Plugin returned an error: counts against the budget.
    ReturnedError,
    /// Plugin exceeded its single-call wall budget.
    Timeout,
    /// Plugin trapped/crashed its sandbox instance.
    Trap,
    /// Plugin attempted a denied action. Heaviest: a probe
    /// is not an accident, so it counts double.
    DeniedAction,
}

impl FaultKind {
    pub fn weight(self) -> u32 {
        match self {
            Self::DeniedAction => 2,
            _ => 1,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuditEvent {
    pub at_ms: u64,
    pub event: String,
    pub detail: String,
}

#[derive(Debug, Clone)]
pub struct PluginSession {
    plugin_id: String,
    state: SessionState,
    granted: BTreeSet<String>,
    budgets: HostBudgets,
    calls: u64,
    total_wall_ms: u64,
    output_bytes: u64,
    faults: u32,
    in_flight: bool,
    audit: Vec<AuditEvent>,
}

impl PluginSession {
    pub fn new(
        plugin_id: &str,
        granted_capabilities: BTreeSet<String>,
        budgets: HostBudgets,
    ) -> HResult<Self> {
        if plugin_id.trim().is_empty() || !plugin_id.contains('.') {
            return Err(HostError::Invalid(format!(
                "plugin id must be publisher.name, got {plugin_id:?}"
            )));
        }
        if budgets.fault_budget == 0 {
            return Err(HostError::Invalid(
                "fault budget must be at least 1".to_string(),
            ));
        }
        Ok(Self {
            plugin_id: plugin_id.to_string(),
            state: SessionState::Loaded,
            granted: granted_capabilities,
            budgets,
            calls: 0,
            total_wall_ms: 0,
            output_bytes: 0,
            faults: 0,
            in_flight: false,
            audit: Vec::new(),
        })
    }

    pub fn plugin_id(&self) -> &str {
        &self.plugin_id
    }
    pub fn state(&self) -> SessionState {
        self.state
    }
    pub fn faults(&self) -> u32 {
        self.faults
    }
    pub fn calls(&self) -> u64 {
        self.calls
    }
    pub fn audit(&self) -> &[AuditEvent] {
        &self.audit
    }

    fn log(&mut self, at_ms: u64, event: &str, detail: &str) {
        if self.audit.len() == AUDIT_CAPACITY {
            self.audit.remove(0);
        }
        self.audit.push(AuditEvent {
            at_ms,
            event: event.to_string(),
            detail: detail.to_string(),
        });
    }

    pub fn activate(&mut self, now_ms: u64) -> HResult<()> {
        match self.state {
            SessionState::Loaded | SessionState::Suspended => {
                self.state = SessionState::Active;
                self.log(now_ms, "activate", "");
                Ok(())
            }
            other => Err(HostError::BadState(format!(
                "cannot activate from {other:?}"
            ))),
        }
    }

    pub fn suspend(&mut self, now_ms: u64, reason: &str) {
        if self.state == SessionState::Active {
            self.state = SessionState::Suspended;
            self.log(now_ms, "suspend", reason);
        }
    }

    /// Revocation is immediate and terminal, including
    /// mid-call: the host kills the instance, and the next
    /// admission check refuses. Grants are dropped so a
    /// stale session object can never be reactivated.
    pub fn revoke(&mut self, now_ms: u64, reason: &str) {
        self.state = SessionState::Revoked;
        self.granted.clear();
        self.in_flight = false;
        self.log(now_ms, "revoke", reason);
    }

    pub fn terminate(&mut self, now_ms: u64) {
        if !self.state.is_terminal() {
            self.state = SessionState::Terminated;
            self.in_flight = false;
            self.log(now_ms, "terminate", "");
        }
    }

    /// Gate checked before every call. `capability` is the
    /// scoped grant the call needs (e.g. `fs.read:assets/`);
    /// exact match only — prefix widening is a grant-time
    /// decision, never an admission-time surprise.
    pub fn admit_call(&mut self, capability: &str, now_ms: u64) -> HResult<()> {
        if !self.state.admits_calls() {
            self.log(now_ms, "call_refused_state", capability);
            return Err(HostError::Denied(format!(
                "session is {:?}, not Active",
                self.state
            )));
        }
        if self.in_flight {
            return Err(HostError::BadState(
                "re-entrant call while one is in flight".to_string(),
            ));
        }
        if !self.granted.contains(capability) {
            self.log(now_ms, "call_refused_capability", capability);
            self.record_fault(FaultKind::DeniedAction, now_ms, capability);
            return Err(HostError::Denied(format!(
                "capability not granted: {capability}"
            )));
        }
        if self.calls >= self.budgets.max_calls {
            return Err(HostError::BudgetExceeded(format!(
                "call budget {} exhausted",
                self.budgets.max_calls
            )));
        }
        if self.total_wall_ms >= self.budgets.max_total_wall_ms {
            return Err(HostError::BudgetExceeded(
                "total wall-time budget exhausted".to_string(),
            ));
        }
        self.calls += 1;
        self.in_flight = true;
        Ok(())
    }

    /// Settle a finished call. Returns a fault when the call
    /// itself broke a budget (timeout/output), so the host
    /// can surface it; the fault is already recorded.
    pub fn finish_call(
        &mut self,
        wall_ms: u64,
        output_bytes: u64,
        now_ms: u64,
    ) -> Option<FaultKind> {
        self.in_flight = false;
        self.total_wall_ms = self.total_wall_ms.saturating_add(wall_ms);
        self.output_bytes = self.output_bytes.saturating_add(output_bytes);
        if wall_ms > self.budgets.max_single_call_ms {
            self.record_fault(FaultKind::Timeout, now_ms, "single-call wall budget");
            return Some(FaultKind::Timeout);
        }
        if self.output_bytes > self.budgets.max_output_bytes {
            self.record_fault(FaultKind::ReturnedError, now_ms, "output budget");
            self.suspend(now_ms, "output budget exceeded");
            return Some(FaultKind::ReturnedError);
        }
        None
    }

    pub fn record_fault(&mut self, kind: FaultKind, now_ms: u64, detail: &str) {
        self.in_flight = false;
        self.faults = self.faults.saturating_add(kind.weight());
        self.log(now_ms, "fault", detail);
        if self.faults >= self.budgets.fault_budget
            && !self.state.is_terminal()
            && self.state != SessionState::Quarantined
        {
            self.state = SessionState::Quarantined;
            self.log(now_ms, "quarantine", "fault budget exhausted");
        }
    }

    /// Operator-only recovery from quarantine: clears the
    /// fault count but lands in Suspended, so reactivation
    /// is a separate, deliberate step.
    pub fn release_quarantine(&mut self, now_ms: u64) -> HResult<()> {
        if self.state != SessionState::Quarantined {
            return Err(HostError::BadState(format!(
                "not quarantined (state {:?})",
                self.state
            )));
        }
        self.faults = 0;
        self.state = SessionState::Suspended;
        self.log(now_ms, "quarantine_released", "");
        Ok(())
    }

    pub fn remaining(&self) -> (u64, u64, u32) {
        (
            self.budgets.max_calls.saturating_sub(self.calls),
            self.budgets
                .max_total_wall_ms
                .saturating_sub(self.total_wall_ms),
            self.budgets.fault_budget.saturating_sub(self.faults),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn session() -> PluginSession {
        let mut granted = BTreeSet::new();
        granted.insert("fs.read:assets/".to_string());
        granted.insert("render.pass".to_string());
        let mut s = PluginSession::new("acme.glow", granted, HostBudgets::default()).unwrap();
        s.activate(0).unwrap();
        s
    }

    #[test]
    fn admitted_call_lifecycle_and_reentrancy() {
        let mut s = session();
        s.admit_call("render.pass", 0).unwrap();
        assert!(s.admit_call("render.pass", 0).is_err());
        assert_eq!(s.finish_call(10, 100, 10), None);
        s.admit_call("fs.read:assets/", 20).unwrap();
        assert_eq!(s.finish_call(10, 0, 30), None);
        assert_eq!(s.calls(), 2);
    }

    #[test]
    fn ungranted_capability_denied_and_counts_double() {
        let mut s = session();
        let err = s.admit_call("net.fetch:example.com", 0).unwrap_err();
        assert!(matches!(err, HostError::Denied(_)));
        assert_eq!(s.faults(), 2);
        // Second probe exhausts the default budget of 3.
        assert!(s.admit_call("spawn.process", 1).is_err());
        assert_eq!(s.state(), SessionState::Quarantined);
        assert!(s.admit_call("render.pass", 2).is_err());
    }

    #[test]
    fn quarantine_release_lands_suspended() {
        let mut s = session();
        for i in 0..3 {
            s.record_fault(FaultKind::Trap, i, "trap");
        }
        assert_eq!(s.state(), SessionState::Quarantined);
        s.release_quarantine(10).unwrap();
        assert_eq!(s.state(), SessionState::Suspended);
        assert_eq!(s.faults(), 0);
        assert!(s.admit_call("render.pass", 11).is_err());
        s.activate(12).unwrap();
        s.admit_call("render.pass", 13).unwrap();
    }

    #[test]
    fn timeout_and_output_budgets_fault() {
        let mut s = session();
        s.admit_call("render.pass", 0).unwrap();
        assert_eq!(
            s.finish_call(60_000, 0, 60_000),
            Some(FaultKind::Timeout)
        );
        assert_eq!(s.faults(), 1);
        let mut small = PluginSession::new(
            "acme.tiny",
            ["render.pass".to_string()].into_iter().collect(),
            HostBudgets {
                max_output_bytes: 10,
                ..HostBudgets::default()
            },
        )
        .unwrap();
        small.activate(0).unwrap();
        small.admit_call("render.pass", 0).unwrap();
        assert_eq!(
            small.finish_call(1, 11, 1),
            Some(FaultKind::ReturnedError)
        );
        assert_eq!(small.state(), SessionState::Suspended);
    }

    #[test]
    fn revoke_is_terminal_and_drops_grants() {
        let mut s = session();
        s.admit_call("render.pass", 0).unwrap();
        s.revoke(1, "publisher key compromised");
        assert_eq!(s.state(), SessionState::Revoked);
        assert!(s.activate(2).is_err());
        assert!(s.admit_call("render.pass", 3).is_err());
        assert!(s.audit().iter().any(|e| e.event == "revoke"));
    }

    #[test]
    fn call_budget_and_validation() {
        assert!(
            PluginSession::new("nopublisher", BTreeSet::new(), HostBudgets::default()).is_err()
        );
        let mut s = PluginSession::new(
            "acme.once",
            ["render.pass".to_string()].into_iter().collect(),
            HostBudgets {
                max_calls: 1,
                ..HostBudgets::default()
            },
        )
        .unwrap();
        s.activate(0).unwrap();
        s.admit_call("render.pass", 0).unwrap();
        s.finish_call(1, 0, 1);
        assert!(matches!(
            s.admit_call("render.pass", 2),
            Err(HostError::BudgetExceeded(_))
        ));
        assert_eq!(s.remaining().0, 0);
    }
}
