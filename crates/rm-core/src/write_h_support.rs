//! H10 Support/operations + H18 Incident response:
//! support-bundle assembly rules, doctor checks, SLA and
//! escalation evaluation, incident lifecycle with comms
//! cadence, drills and postmortems. Complements
//! `trust_support` with the bundle/doctor/drill registers
//! WS20 left spec-only (RM-1979/1980/1981). SLA values are
//! internal targets, never a promise; no staffing, forum
//! or on-call rota is claimed to exist.

use serde::{Deserialize, Serialize};

// ---------- Support bundle (RM-1893/1979) ----------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SupportBundle {
    pub app_version: String,
    pub os: String,
    pub gpu: Option<String>,
    pub logs_redacted: bool,
    pub consent_given: bool,
    pub includes_project_files: bool,
    pub includes_secrets_scan_passed: bool,
    pub profile_summary: Option<String>,
}

/// A bundle is shareable only with consent, redaction and
/// a passed secret scan. Project files are opt-in twice:
/// consent alone does not include them.
pub fn bundle_problems(b: &SupportBundle, user_opted_into_project: bool) -> Vec<String> {
    let mut p = Vec::new();
    if !b.consent_given {
        p.push("no explicit consent to share diagnostics".into());
    }
    if !b.logs_redacted {
        p.push("logs not redacted".into());
    }
    if !b.includes_secrets_scan_passed {
        p.push("secret scan not passed".into());
    }
    if b.includes_project_files && !user_opted_into_project {
        p.push("project files included without separate opt-in".into());
    }
    if b.app_version.trim().is_empty() || b.os.trim().is_empty() {
        p.push("bundle missing version/OS identity".into());
    }
    p
}

// ---------- Doctor command model (RM-1980) ----------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum DoctorArea {
    Gpu,
    Browser,
    Codec,
    Font,
    Asset,
    Plugin,
    Disk,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Health {
    Ok,
    Degraded,
    Broken,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DoctorCheck {
    pub area: DoctorArea,
    pub health: Health,
    pub detail: String,
    pub remedy: Option<String>,
}

/// Doctor report problems: missing areas, unknown health
/// presented as fine, broken checks without a remedy.
pub fn doctor_problems(checks: &[DoctorCheck]) -> Vec<String> {
    let mut p = Vec::new();
    for area in [
        DoctorArea::Gpu,
        DoctorArea::Browser,
        DoctorArea::Codec,
        DoctorArea::Font,
        DoctorArea::Asset,
    ] {
        if !checks.iter().any(|c| c.area == area) {
            p.push(format!("doctor does not check {area:?}"));
        }
    }
    for c in checks {
        if c.health == Health::Broken && c.remedy.is_none() {
            p.push(format!("{:?} broken without a remedy", c.area));
        }
        if c.detail.trim().is_empty() {
            p.push(format!("{:?} check has no detail", c.area));
        }
    }
    p
}

pub fn doctor_overall(checks: &[DoctorCheck]) -> Health {
    if checks.iter().any(|c| c.health == Health::Broken) {
        Health::Broken
    } else if checks.iter().any(|c| c.health == Health::Unknown) {
        Health::Unknown
    } else if checks.iter().any(|c| c.health == Health::Degraded) {
        Health::Degraded
    } else {
        Health::Ok
    }
}

// ---------- SLA / escalation (H10) ----------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum TicketSeverity {
    Blocker,
    Major,
    Minor,
    Question,
}

impl TicketSeverity {
    /// Internal first-response target hours.
    pub fn first_response_target_hours(self) -> u32 {
        match self {
            Self::Blocker => 4,
            Self::Major => 24,
            Self::Minor => 72,
            Self::Question => 120,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ticket {
    pub id: String,
    pub severity: TicketSeverity,
    pub opened_hour: u32,
    pub first_response_hour: Option<u32>,
    pub escalated: bool,
    pub supported_version: bool,
}

pub fn ticket_problems(t: &Ticket, now_hour: u32) -> Vec<String> {
    let mut p = Vec::new();
    let target = t.severity.first_response_target_hours();
    match t.first_response_hour {
        Some(h) if h.saturating_sub(t.opened_hour) > target => {
            p.push(format!("{}: first response missed internal target", t.id))
        }
        None if now_hour.saturating_sub(t.opened_hour) > target => {
            p.push(format!("{}: awaiting first response past target", t.id))
        }
        _ => {}
    }
    if t.severity == TicketSeverity::Blocker
        && t.first_response_hour.is_none()
        && !t.escalated
        && now_hour.saturating_sub(t.opened_hour) > target
    {
        p.push(format!("{}: blocker not escalated", t.id));
    }
    if !t.supported_version {
        p.push(format!(
            "{}: reported on an unsupported version; say so plainly",
            t.id
        ));
    }
    p
}

// ---------- H18: incident lifecycle ----------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum IncidentKind {
    Security,
    Corruption,
    Outage,
    BadRelease,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum IncidentState {
    Detected,
    Triaged,
    Mitigating,
    Monitoring,
    Resolved,
    Postmortem,
    Closed,
}

impl IncidentState {
    pub fn can_transition(self, next: IncidentState) -> bool {
        use IncidentState as S;
        matches!(
            (self, next),
            (S::Detected, S::Triaged)
                | (S::Triaged, S::Mitigating)
                | (S::Mitigating, S::Monitoring)
                | (S::Monitoring, S::Resolved)
                | (S::Monitoring, S::Mitigating)
                | (S::Resolved, S::Postmortem)
                | (S::Postmortem, S::Closed)
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Incident {
    pub id: String,
    pub kind: IncidentKind,
    pub state: IncidentState,
    pub commander: Option<String>,
    pub started_hour: u32,
    pub last_update_hour: u32,
    pub user_impact: String,
    pub rollback_considered: bool,
}

/// Comms cadence: an open incident owes an update every
/// `cadence_hours`; silence is a problem, not a state.
pub fn incident_problems(i: &Incident, now_hour: u32, cadence_hours: u32) -> Vec<String> {
    let mut p = Vec::new();
    if i.commander.is_none() && i.state != IncidentState::Closed {
        p.push(format!("{}: no incident commander", i.id));
    }
    if i.user_impact.trim().is_empty() {
        p.push(format!("{}: user impact not stated", i.id));
    }
    let open = !matches!(
        i.state,
        IncidentState::Resolved | IncidentState::Postmortem | IncidentState::Closed
    );
    if open && now_hour.saturating_sub(i.last_update_hour) > cadence_hours {
        p.push(format!("{}: status update overdue", i.id));
    }
    if i.kind == IncidentKind::BadRelease && !i.rollback_considered {
        p.push(format!(
            "{}: bad release without rollback consideration",
            i.id
        ));
    }
    p
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Postmortem {
    pub incident_id: String,
    pub root_cause: String,
    pub timeline: Vec<(u32, String)>,
    pub action_items: Vec<(String, String)>, // (action, owner)
    pub blameless: bool,
}

pub fn postmortem_problems(pm: &Postmortem) -> Vec<String> {
    let mut p = Vec::new();
    if pm.root_cause.trim().is_empty() {
        p.push("postmortem without root cause".into());
    }
    if pm.timeline.is_empty() {
        p.push("postmortem without timeline".into());
    }
    if pm.timeline.windows(2).any(|w| w[0].0 > w[1].0) {
        p.push("postmortem timeline out of order".into());
    }
    if pm.action_items.is_empty() {
        p.push("postmortem without action items".into());
    }
    for (action, owner) in &pm.action_items {
        if action.trim().is_empty() || owner.trim().is_empty() {
            p.push("action item without action or owner".into());
        }
    }
    if !pm.blameless {
        p.push("postmortem is not blameless".into());
    }
    p
}

// ---------- Drills (H10 D48 / H18 D48) ----------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Drill {
    pub id: String,
    pub kind: IncidentKind,
    pub run_day: Option<u32>,
    pub findings: Vec<String>,
    pub actions_closed: usize,
    pub actions_total: usize,
}

pub fn drill_problems(d: &Drill, today: u32, max_age_days: u32) -> Vec<String> {
    let mut p = Vec::new();
    match d.run_day {
        None => p.push(format!("{}: drill never run", d.id)),
        Some(day) if today.saturating_sub(day) > max_age_days => {
            p.push(format!("{}: drill stale", d.id))
        }
        _ => {}
    }
    if d.actions_closed < d.actions_total {
        p.push(format!(
            "{}: {} drill actions still open",
            d.id,
            d.actions_total - d.actions_closed
        ));
    }
    p
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundle_needs_consent_redaction_scan() {
        let b = SupportBundle {
            app_version: "0.2".into(),
            os: "linux".into(),
            gpu: None,
            logs_redacted: false,
            consent_given: false,
            includes_project_files: true,
            includes_secrets_scan_passed: false,
            profile_summary: None,
        };
        assert_eq!(bundle_problems(&b, false).len(), 4);
        assert_eq!(bundle_problems(&b, true).len(), 3);
    }

    #[test]
    fn doctor_unknown_is_not_ok() {
        let checks = vec![DoctorCheck {
            area: DoctorArea::Gpu,
            health: Health::Unknown,
            detail: "no adapter".into(),
            remedy: None,
        }];
        assert_eq!(doctor_overall(&checks), Health::Unknown);
        assert!(!doctor_problems(&checks).is_empty());
    }

    #[test]
    fn incident_lifecycle_and_cadence() {
        assert!(IncidentState::Detected.can_transition(IncidentState::Triaged));
        assert!(!IncidentState::Detected.can_transition(IncidentState::Closed));
        let i = Incident {
            id: "INC-1".into(),
            kind: IncidentKind::BadRelease,
            state: IncidentState::Mitigating,
            commander: None,
            started_hour: 0,
            last_update_hour: 0,
            user_impact: "exports fail".into(),
            rollback_considered: false,
        };
        assert_eq!(incident_problems(&i, 10, 2).len(), 3);
    }

    #[test]
    fn postmortem_and_drill_rules() {
        let pm = Postmortem {
            incident_id: "INC-1".into(),
            root_cause: "".into(),
            timeline: vec![(5, "b".into()), (1, "a".into())],
            action_items: vec![],
            blameless: false,
        };
        assert_eq!(postmortem_problems(&pm).len(), 4);
        let d = Drill {
            id: "drill-1".into(),
            kind: IncidentKind::Security,
            run_day: None,
            findings: vec![],
            actions_closed: 0,
            actions_total: 2,
        };
        assert_eq!(drill_problems(&d, 100, 90).len(), 2);
    }
}
