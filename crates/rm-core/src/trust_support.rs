//! Trust pack (Plan 3 domain H, H10 support/operations /
//! H18 incident response): severity classification, SLA
//! target evaluation, escalation, support-bundle manifest
//! completeness, incident state machine, communication
//! cadence and postmortem completeness. Pure logic over
//! caller-supplied hour counters.
//!
//! Honesty note: SLA values here are *internal targets as
//! data*. The project promises no SLA today (see
//! `docs/mega/product-support-runbook.md`); encoding targets
//! does not create a promise. Complement, not duplicate:
//! product slice wrote the support runbook docs
//! (RM-9476/9500), security slice modelled the bundle
//! redaction gate (H10 x D44) and audit evidence for
//! incidents (H18 x D15). Procedures were explicitly owed
//! (security RM-1888); this module encodes their checkable
//! parts.

use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Severity {
    /// S1: data loss, security exposure, total outage.
    Critical,
    /// S2: major feature broken, no workaround.
    Major,
    /// S3: degraded, workaround exists.
    Minor,
    /// S4: question / cosmetic.
    Low,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Signals {
    pub data_loss: bool,
    pub security_exposure: bool,
    pub crash: bool,
    pub workaround_exists: bool,
    pub users_affected: u32,
}

/// Deterministic severity from observable signals, so
/// triage does not depend on who is on duty.
pub fn classify(signals: &Signals) -> Severity {
    if signals.data_loss || signals.security_exposure {
        return Severity::Critical;
    }
    if signals.crash && !signals.workaround_exists {
        return Severity::Major;
    }
    if signals.users_affected >= 100 && !signals.workaround_exists {
        return Severity::Major;
    }
    if signals.crash || signals.users_affected > 0 {
        return Severity::Minor;
    }
    Severity::Low
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SlaTargets {
    pub first_response_hours: u32,
    pub resolution_hours: u32,
}

/// Internal targets only — not a customer promise.
pub fn sla_targets(severity: Severity) -> SlaTargets {
    match severity {
        Severity::Critical => SlaTargets {
            first_response_hours: 4,
            resolution_hours: 24,
        },
        Severity::Major => SlaTargets {
            first_response_hours: 24,
            resolution_hours: 168,
        },
        Severity::Minor => SlaTargets {
            first_response_hours: 72,
            resolution_hours: 720,
        },
        Severity::Low => SlaTargets {
            first_response_hours: 168,
            resolution_hours: 2160,
        },
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ticket {
    pub id: String,
    pub severity: Severity,
    pub created_hour: i64,
    pub first_response_hour: Option<i64>,
    pub resolved_hour: Option<i64>,
}

impl Ticket {
    /// Breached targets at `now_hour`, named so a dashboard
    /// (or a human) sees exactly what slipped.
    pub fn breaches(&self, now_hour: i64) -> Vec<String> {
        let targets = sla_targets(self.severity);
        let mut breaches = Vec::new();
        let response_at = self.first_response_hour.unwrap_or(now_hour);
        if response_at - self.created_hour > i64::from(targets.first_response_hours) {
            breaches.push(format!("{}: first-response target breached", self.id));
        }
        let resolved_at = self.resolved_hour.unwrap_or(now_hour);
        if resolved_at - self.created_hour > i64::from(targets.resolution_hours) {
            breaches.push(format!("{}: resolution target breached", self.id));
        }
        breaches
    }

    pub fn is_open(&self) -> bool {
        self.resolved_hour.is_none()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum EscalationLevel {
    Triage,
    Maintainer,
    IncidentCommander,
}

/// Escalation from severity + age + breach state. Critical
/// goes straight to an incident commander; anything that
/// breached its resolution target escalates one level.
pub fn escalation_level(ticket: &Ticket, now_hour: i64) -> EscalationLevel {
    if ticket.severity == Severity::Critical {
        return EscalationLevel::IncidentCommander;
    }
    let breached = !ticket.breaches(now_hour).is_empty();
    match (ticket.severity, breached) {
        (Severity::Major, _) => EscalationLevel::Maintainer,
        (_, true) => EscalationLevel::Maintainer,
        _ => EscalationLevel::Triage,
    }
}

/// Sections a shareable support bundle must contain.
pub const REQUIRED_BUNDLE_SECTIONS: &[&str] = &[
    "version",
    "os",
    "adapter",
    "exit-codes",
    "redacted-log-tail",
    "error-codes",
];

/// Sections that must never be in a support bundle, however
/// helpful they look. (Redaction itself: security slice.)
pub const FORBIDDEN_BUNDLE_SECTIONS: &[&str] = &[
    "scene-content",
    "project-file",
    "secrets",
    "environment-variables",
    "home-directory-listing",
];

pub fn bundle_problems(sections: &BTreeSet<String>) -> Vec<String> {
    let mut problems = Vec::new();
    for required in REQUIRED_BUNDLE_SECTIONS {
        if !sections.contains(*required) {
            problems.push(format!("support bundle missing '{required}'"));
        }
    }
    for forbidden in FORBIDDEN_BUNDLE_SECTIONS {
        if sections.contains(*forbidden) {
            problems.push(format!("support bundle must not contain '{forbidden}'"));
        }
    }
    problems
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum IncidentState {
    Detected,
    Triaged,
    Mitigating,
    Resolved,
    Postmortem,
    Closed,
}

pub fn incident_transition_allowed(from: IncidentState, to: IncidentState) -> bool {
    use IncidentState::*;
    matches!(
        (from, to),
        (Detected, Triaged)
            | (Triaged, Mitigating)
            | (Mitigating, Resolved)
            | (Mitigating, Triaged) // mitigation failed; re-triage
            | (Resolved, Postmortem)
            | (Resolved, Mitigating) // regression after resolve
            | (Postmortem, Closed)
    )
}

/// Hours between public updates during an incident.
pub fn comms_cadence_hours(severity: Severity) -> u32 {
    match severity {
        Severity::Critical => 2,
        Severity::Major => 8,
        Severity::Minor => 24,
        Severity::Low => 72,
    }
}

pub fn comms_due(severity: Severity, last_update_hour: i64, now_hour: i64) -> bool {
    now_hour - last_update_hour >= i64::from(comms_cadence_hours(severity))
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActionItem {
    pub title: String,
    pub owner: String,
    pub due_day: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Postmortem {
    pub incident_id: String,
    pub root_cause: String,
    /// (hour offset, what happened) — must be ordered.
    pub timeline: Vec<(i64, String)>,
    pub action_items: Vec<ActionItem>,
    pub resolved_day: i64,
}

impl Postmortem {
    /// A postmortem without a root cause, an ordered
    /// timeline and owned, dated follow-ups is a story,
    /// not a postmortem.
    pub fn problems(&self) -> Vec<String> {
        let mut problems = Vec::new();
        if self.root_cause.trim().is_empty() {
            problems.push(format!("{}: no root cause stated", self.incident_id));
        }
        if self.timeline.is_empty() {
            problems.push(format!("{}: empty timeline", self.incident_id));
        }
        for pair in self.timeline.windows(2) {
            if pair[1].0 < pair[0].0 {
                problems.push(format!("{}: timeline out of order", self.incident_id));
                break;
            }
        }
        if self.action_items.is_empty() {
            problems.push(format!(
                "{}: no action items — nothing will change",
                self.incident_id
            ));
        }
        for item in &self.action_items {
            if item.owner.trim().is_empty() {
                problems.push(format!("action '{}' has no owner", item.title));
            }
            if item.due_day <= self.resolved_day {
                problems.push(format!(
                    "action '{}' is due before the incident resolved",
                    item.title
                ));
            }
        }
        problems
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn signals() -> Signals {
        Signals {
            data_loss: false,
            security_exposure: false,
            crash: false,
            workaround_exists: false,
            users_affected: 0,
        }
    }

    #[test]
    fn severity_classification() {
        assert_eq!(
            classify(&Signals {
                data_loss: true,
                ..signals()
            }),
            Severity::Critical
        );
        assert_eq!(
            classify(&Signals {
                security_exposure: true,
                ..signals()
            }),
            Severity::Critical
        );
        assert_eq!(
            classify(&Signals {
                crash: true,
                ..signals()
            }),
            Severity::Major
        );
        assert_eq!(
            classify(&Signals {
                crash: true,
                workaround_exists: true,
                ..signals()
            }),
            Severity::Minor
        );
        assert_eq!(classify(&signals()), Severity::Low);
    }

    #[test]
    fn sla_breaches_are_named() {
        let ticket = Ticket {
            id: "t-1".into(),
            severity: Severity::Major,
            created_hour: 0,
            first_response_hour: Some(30),
            resolved_hour: None,
        };
        let breaches = ticket.breaches(100);
        assert_eq!(breaches.len(), 1); // response only; resolution target 168h
        assert_eq!(ticket.breaches(200).len(), 2);
        let healthy = Ticket {
            first_response_hour: Some(2),
            resolved_hour: Some(50),
            ..ticket.clone()
        };
        assert!(healthy.breaches(10_000).is_empty());
        assert!(!healthy.is_open());
    }

    #[test]
    fn escalation_ladder() {
        let critical = Ticket {
            id: "t-2".into(),
            severity: Severity::Critical,
            created_hour: 0,
            first_response_hour: None,
            resolved_hour: None,
        };
        assert_eq!(
            escalation_level(&critical, 0),
            EscalationLevel::IncidentCommander
        );
        let minor = Ticket {
            severity: Severity::Minor,
            ..critical.clone()
        };
        assert_eq!(escalation_level(&minor, 1), EscalationLevel::Triage);
        assert_eq!(
            escalation_level(&minor, 10_000),
            EscalationLevel::Maintainer
        );
    }

    #[test]
    fn bundle_manifest_completeness() {
        let full: BTreeSet<String> = REQUIRED_BUNDLE_SECTIONS
            .iter()
            .map(|s| s.to_string())
            .collect();
        assert!(bundle_problems(&full).is_empty());
        let mut bad = full.clone();
        bad.remove("adapter");
        bad.insert("scene-content".to_string());
        assert_eq!(bundle_problems(&bad).len(), 2);
    }

    #[test]
    fn incident_lifecycle_and_comms() {
        assert!(incident_transition_allowed(
            IncidentState::Detected,
            IncidentState::Triaged
        ));
        assert!(!incident_transition_allowed(
            IncidentState::Detected,
            IncidentState::Closed
        ));
        assert!(incident_transition_allowed(
            IncidentState::Resolved,
            IncidentState::Mitigating
        ));
        assert!(comms_due(Severity::Critical, 0, 2));
        assert!(!comms_due(Severity::Critical, 0, 1));
    }

    #[test]
    fn postmortem_completeness() {
        let good = Postmortem {
            incident_id: "inc-1".into(),
            root_cause: "cache key omitted scene version".into(),
            timeline: vec![(0, "detected".into()), (3, "mitigated".into())],
            action_items: vec![ActionItem {
                title: "add cache-key regression test".into(),
                owner: "maintainer".into(),
                due_day: 120,
            }],
            resolved_day: 100,
        };
        assert!(good.problems().is_empty());
        let mut bad = good.clone();
        bad.root_cause = String::new();
        bad.timeline = vec![(3, "mitigated".into()), (0, "detected".into())];
        bad.action_items[0].owner = String::new();
        assert_eq!(bad.problems().len(), 3);
    }
}
