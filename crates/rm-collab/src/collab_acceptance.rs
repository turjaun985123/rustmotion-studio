//! Operator runbook model (RM-1797), production dashboard
//! model (RM-1798), multi-user/multi-agent acceptance
//! production script (RM-1799) and the pipeline test matrix
//! (RM-1795). Pure data + evaluation; rendering the dashboard
//! and executing the acceptance run are integration.
//! Plan 3: G13/G20 (D16/D21/D26/D47/D48/D49/D50).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum AcceptanceError {
    #[error("invalid: {0}")]
    Invalid(String),
}
pub type AResult<T> = Result<T, AcceptanceError>;
fn invalid(m: impl Into<String>) -> AcceptanceError {
    AcceptanceError::Invalid(m.into())
}

// ---------- RM-1798 dashboard model ----------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HealthBand {
    Ok,
    Warn,
    Critical,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DashboardSnapshot {
    pub at: u64,
    pub queued_jobs: u64,
    pub running_jobs: u64,
    pub failed_jobs_24h: u64,
    pub dead_lettered: u64,
    pub workers_healthy: u64,
    pub workers_total: u64,
    pub gpu_workers: u64,
    pub spend_micro_24h: u64,
    pub budget_cap_micro: u64,
    pub integrity_failures_24h: u64,
    pub oldest_queued_secs: u64,
    pub cache_hit_permille: Option<u32>,
}
impl DashboardSnapshot {
    pub fn budget_used_permille(&self) -> Option<u32> {
        (self.budget_cap_micro > 0).then(|| {
            ((self.spend_micro_24h.min(self.budget_cap_micro) * 1000) / self.budget_cap_micro)
                as u32
        })
    }
    pub fn worker_health_band(&self) -> HealthBand {
        if self.workers_total == 0 {
            return HealthBand::Critical;
        }
        let ratio = self.workers_healthy * 1000 / self.workers_total;
        if ratio >= 800 {
            HealthBand::Ok
        } else if ratio >= 500 {
            HealthBand::Warn
        } else {
            HealthBand::Critical
        }
    }
    pub fn overall_band(&self) -> HealthBand {
        if self.integrity_failures_24h > 0
            || self.worker_health_band() == HealthBand::Critical
            || self
                .budget_used_permille()
                .map(|p| p >= 1000)
                .unwrap_or(false)
        {
            HealthBand::Critical
        } else if self.dead_lettered > 0
            || self.failed_jobs_24h > 0
            || self.oldest_queued_secs > 3600
            || self
                .budget_used_permille()
                .map(|p| p >= 800)
                .unwrap_or(false)
        {
            HealthBand::Warn
        } else {
            HealthBand::Ok
        }
    }
    /// Operator alerts, most severe first.
    pub fn alerts(&self) -> Vec<String> {
        let mut alerts = Vec::new();
        if self.integrity_failures_24h > 0 {
            alerts.push(format!(
                "{} artifact integrity failures in 24h",
                self.integrity_failures_24h
            ));
        }
        if self.workers_total > 0 && self.workers_healthy == 0 {
            alerts.push("no healthy workers".into());
        }
        if let Some(p) = self.budget_used_permille() {
            if p >= 800 {
                alerts.push(format!("budget {p}/1000 used"));
            }
        }
        if self.dead_lettered > 0 {
            alerts.push(format!(
                "{} dead-lettered tasks need triage",
                self.dead_lettered
            ));
        }
        if self.oldest_queued_secs > 3600 {
            alerts.push(format!(
                "oldest queued job waiting {}s",
                self.oldest_queued_secs
            ));
        }
        alerts
    }
}

// ---------- RM-1797 operator runbook ----------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RunbookEntry {
    pub id: String,
    pub title: String,
    pub symptom: String,
    pub checks: Vec<String>,
    pub actions: Vec<String>,
    pub escalation: String,
}
/// The scaling/recovery/security runbook as structured data so
/// docs, dashboard help and agent tools render the same text.
pub fn operator_runbook() -> Vec<RunbookEntry> {
    vec![
        RunbookEntry {
            id: "queue-backlog".into(),
            title: "Queue backlog growing".into(),
            symptom: "oldest queued age rising, projected drain over target".into(),
            checks: vec![
                "dashboard: queued by priority class".into(),
                "worker pool capacity and stale heartbeats".into(),
                "quota blocks per project/user/pool".into(),
            ],
            actions: vec![
                "scale pool per autoscale advice".into(),
                "drain degraded workers".into(),
                "raise batch quota only with budget headroom".into(),
            ],
            escalation: "production owner".into(),
        },
        RunbookEntry {
            id: "worker-loss".into(),
            title: "Worker loss mid-render".into(),
            symptom: "leases expiring, tasks re-leased".into(),
            checks: vec![
                "stale lease list".into(),
                "worker heartbeat and failure rate".into(),
            ],
            actions: vec![
                "let visibility timeout reclaim; do not force-commit".into(),
                "dead-letter triage after attempt budget".into(),
            ],
            escalation: "fleet owner".into(),
        },
        RunbookEntry {
            id: "integrity-failure".into(),
            title: "Artifact integrity failure".into(),
            symptom: "digest mismatch on verify or reconciliation".into(),
            checks: vec![
                "quarantined artifacts list".into(),
                "reconciliation report: missing/corrupt/orphaned".into(),
            ],
            actions: vec![
                "never assemble from quarantined artifacts".into(),
                "re-render repair set from checkpoint resume plan".into(),
            ],
            escalation: "production owner + security if tampering suspected".into(),
        },
        RunbookEntry {
            id: "budget-stop".into(),
            title: "Budget hard stop".into(),
            symptom: "reservations refused, jobs held".into(),
            checks: vec!["spend vs cap, reserved vs settled".into()],
            actions: vec![
                "approve cap raise explicitly or shrink job".into(),
                "verified artifacts are preserved; resume after raise".into(),
            ],
            escalation: "budget approver".into(),
        },
        RunbookEntry {
            id: "secret-leak".into(),
            title: "Suspected secret leak".into(),
            symptom: "credential shape found in logs or manifest".into(),
            checks: vec!["redaction scan over logs/manifests".into()],
            actions: vec![
                "revoke and rotate the secret reference".into(),
                "audit log review for access events".into(),
            ],
            escalation: "security owner".into(),
        },
        RunbookEntry {
            id: "tenant-isolation".into(),
            title: "Cross-tenant access attempt".into(),
            symptom: "denied key/share/audit events".into(),
            checks: vec![
                "audit chain verification".into(),
                "share link scopes".into(),
            ],
            actions: vec!["revoke share links", "review tenant scopes on workers"]
                .into_iter()
                .map(String::from)
                .collect(),
            escalation: "security owner".into(),
        },
    ]
}

// ---------- RM-1795 test matrix ----------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TestCase {
    pub id: String,
    pub area: String,
    pub scenario: String,
    pub invariant: String,
    pub module: String,
}
/// Queue/lease/retry/cancel/verification test matrix. Each row
/// names the module whose unit tests cover it in Phase A; the
/// integration harness adds end-to-end rows in Phase B.
pub fn pipeline_test_matrix() -> Vec<TestCase> {
    let rows = [
        (
            "queue",
            "priority + aging order",
            "interactive first, batch cannot starve",
            "pipeline_queue",
        ),
        (
            "queue",
            "tenant fairness",
            "busy tenant penalized",
            "pipeline_queue",
        ),
        (
            "leases",
            "expiry reclaim + fencing",
            "stale worker cannot commit",
            "pipeline_queue",
        ),
        (
            "leases",
            "heartbeat extension",
            "live lease not reclaimed",
            "pipeline_queue",
        ),
        (
            "retries",
            "bounded backoff + classification",
            "invalid input never retries",
            "pipeline_queue",
        ),
        (
            "retries",
            "dead-letter after budget",
            "poison task isolated",
            "pipeline_queue",
        ),
        (
            "cancellation",
            "cancel revokes leases",
            "verified artifacts preserved",
            "pipeline_queue",
        ),
        (
            "verification",
            "partial upload invisible",
            "unverified cannot commit/assemble",
            "pipeline_artifacts",
        ),
        (
            "verification",
            "idempotent commit",
            "same digest no-op, different conflict",
            "pipeline_artifacts",
        ),
        (
            "verification",
            "reconciliation categories",
            "missing/corrupt/orphan reported",
            "pipeline_artifacts",
        ),
        (
            "verification",
            "checkpoint resume",
            "only verified units reused",
            "pipeline_artifacts",
        ),
        (
            "chaos",
            "worker loss / duplicate commit / partition",
            "exactly-one commit wins",
            "pipeline_queue",
        ),
        (
            "collab",
            "three-way merge conflicts explicit",
            "no silent overwrite or loss",
            "collab_merge",
        ),
        (
            "collab",
            "approval stale revision",
            "changed content needs re-review",
            "collab_review",
        ),
        (
            "collab",
            "lock fencing",
            "expired holder cannot commit edit",
            "collab_presence",
        ),
    ];
    rows.iter()
        .enumerate()
        .map(|(i, (area, scenario, invariant, module))| TestCase {
            id: format!("PT-{:02}", i + 1),
            area: area.to_string(),
            scenario: scenario.to_string(),
            invariant: invariant.to_string(),
            module: module.to_string(),
        })
        .collect()
}

// ---------- RM-1799 acceptance production ----------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AcceptanceActor {
    HumanDirector,
    HumanReviewer,
    AgentBuilder,
    AgentRenderer,
    ClientViewer,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AcceptanceStep {
    pub id: String,
    pub actor: AcceptanceActor,
    pub action: String,
    pub expects: String,
    pub depends_on: Vec<String>,
}
/// Scripted multi-user/multi-agent production: director +
/// reviewer + two agents + client share link, from branch to
/// approved delivery with a worker-loss fault injected.
pub fn acceptance_production_script() -> Vec<AcceptanceStep> {
    let step = |id: &str, actor, action: &str, expects: &str, deps: &[&str]| AcceptanceStep {
        id: id.into(),
        actor,
        action: action.into(),
        expects: expects.into(),
        depends_on: deps.iter().map(|s| s.to_string()).collect(),
    };
    vec![
        step(
            "A01",
            AcceptanceActor::HumanDirector,
            "create project + snapshot v1",
            "snapshot digest recorded",
            &[],
        ),
        step(
            "A02",
            AcceptanceActor::AgentBuilder,
            "announce intent, lock fox rig, pose",
            "lock granted, presence visible",
            &["A01"],
        ),
        step(
            "A03",
            AcceptanceActor::HumanDirector,
            "branch client-cut from v1",
            "branch head = v1",
            &["A01"],
        ),
        step(
            "A04",
            AcceptanceActor::AgentRenderer,
            "submit render job (batch) + review job",
            "review leases before batch",
            &["A02"],
        ),
        step(
            "A05",
            AcceptanceActor::AgentRenderer,
            "worker killed mid-chunk",
            "lease expires, chunk re-leased, one commit",
            &["A04"],
        ),
        step(
            "A06",
            AcceptanceActor::HumanReviewer,
            "frame annotation at shot-3 f135 with camera meta",
            "comment anchored, director notified",
            &["A04"],
        ),
        step(
            "A07",
            AcceptanceActor::AgentBuilder,
            "fix tail, new snapshot, request approval",
            "approval pending on new revision",
            &["A06"],
        ),
        step(
            "A08",
            AcceptanceActor::HumanReviewer,
            "approve stale revision attempt",
            "conflict: re-review required",
            &["A07"],
        ),
        step(
            "A09",
            AcceptanceActor::HumanReviewer,
            "approve current revision (quorum)",
            "shot approved",
            &["A08"],
        ),
        step(
            "A10",
            AcceptanceActor::HumanDirector,
            "merge client-cut",
            "clean merge or explicit conflicts",
            &["A03", "A09"],
        ),
        step(
            "A11",
            AcceptanceActor::HumanDirector,
            "share review package link (view+comment, watermark)",
            "client can view, cannot download",
            &["A09"],
        ),
        step(
            "A12",
            AcceptanceActor::ClientViewer,
            "comment via share link",
            "comment recorded, team notified",
            &["A11"],
        ),
        step(
            "A13",
            AcceptanceActor::HumanDirector,
            "final delivery approval + package",
            "delivery gate open, manifest verified",
            &["A10", "A12"],
        ),
        step(
            "A14",
            AcceptanceActor::HumanDirector,
            "revoke share link, audit review",
            "link denied, audit chain verifies",
            &["A13"],
        ),
    ]
}
pub fn validate_acceptance_script(steps: &[AcceptanceStep]) -> AResult<()> {
    let mut seen: BTreeMap<&str, usize> = BTreeMap::new();
    for (i, step) in steps.iter().enumerate() {
        if seen.insert(step.id.as_str(), i).is_some() {
            return Err(invalid(format!("duplicate step {}", step.id)));
        }
        for dep in &step.depends_on {
            match seen.get(dep.as_str()) {
                Some(&pos) if pos < i => {}
                _ => {
                    return Err(invalid(format!(
                        "step {} depends on later/unknown {dep}",
                        step.id
                    )))
                }
            }
        }
        if step.action.is_empty() || step.expects.is_empty() {
            return Err(invalid(format!("step {} needs action + expects", step.id)));
        }
    }
    // Must actually be multi-user AND multi-agent.
    let humans = steps
        .iter()
        .filter(|s| {
            matches!(
                s.actor,
                AcceptanceActor::HumanDirector | AcceptanceActor::HumanReviewer
            )
        })
        .count();
    let agents = steps
        .iter()
        .filter(|s| {
            matches!(
                s.actor,
                AcceptanceActor::AgentBuilder | AcceptanceActor::AgentRenderer
            )
        })
        .count();
    if humans < 2 || agents < 2 {
        return Err(invalid(
            "acceptance must involve >=2 human and >=2 agent steps",
        ));
    }
    Ok(())
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct AcceptanceResult {
    pub passed: Vec<String>,
    pub failed: Vec<(String, String)>,
}
impl AcceptanceResult {
    pub fn is_green(&self, script: &[AcceptanceStep]) -> bool {
        self.failed.is_empty() && self.passed.len() == script.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn snapshot() -> DashboardSnapshot {
        DashboardSnapshot {
            at: 1000,
            queued_jobs: 3,
            running_jobs: 2,
            failed_jobs_24h: 0,
            dead_lettered: 0,
            workers_healthy: 4,
            workers_total: 4,
            gpu_workers: 2,
            spend_micro_24h: 100,
            budget_cap_micro: 1000,
            integrity_failures_24h: 0,
            oldest_queued_secs: 60,
            cache_hit_permille: Some(750),
        }
    }
    #[test]
    fn dashboard_bands_and_alerts() {
        let ok = snapshot();
        assert_eq!(ok.overall_band(), HealthBand::Ok);
        assert!(ok.alerts().is_empty());
        let mut bad = snapshot();
        bad.integrity_failures_24h = 1;
        bad.dead_lettered = 2;
        bad.spend_micro_24h = 900;
        assert_eq!(bad.overall_band(), HealthBand::Critical);
        assert_eq!(bad.alerts().len(), 3);
        let mut warn = snapshot();
        warn.oldest_queued_secs = 7200;
        assert_eq!(warn.overall_band(), HealthBand::Warn);
        let mut empty = snapshot();
        empty.workers_total = 0;
        empty.workers_healthy = 0;
        assert_eq!(empty.worker_health_band(), HealthBand::Critical);
    }
    #[test]
    fn runbook_covers_scaling_recovery_security() {
        let book = operator_runbook();
        assert!(book.len() >= 6);
        for entry in &book {
            assert!(!entry.checks.is_empty() && !entry.actions.is_empty());
            assert!(!entry.escalation.is_empty());
        }
        let ids: Vec<&str> = book.iter().map(|e| e.id.as_str()).collect();
        assert!(ids.contains(&"queue-backlog"));
        assert!(ids.contains(&"secret-leak"));
        assert!(ids.contains(&"integrity-failure"));
    }
    #[test]
    fn test_matrix_areas() {
        let matrix = pipeline_test_matrix();
        for area in [
            "queue",
            "leases",
            "retries",
            "cancellation",
            "verification",
            "chaos",
        ] {
            assert!(matrix.iter().any(|t| t.area == area), "missing {area}");
        }
    }
    #[test]
    fn acceptance_script_valid_and_ordered() {
        let script = acceptance_production_script();
        validate_acceptance_script(&script).unwrap();
        assert_eq!(script.len(), 14);
        let mut broken = script.clone();
        broken[0].depends_on = vec!["A14".into()];
        assert!(validate_acceptance_script(&broken).is_err());
        let result = AcceptanceResult {
            passed: script.iter().map(|s| s.id.clone()).collect(),
            failed: vec![],
        };
        assert!(result.is_green(&script));
    }
}
