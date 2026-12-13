//! Trust pack (Plan 3 domain H, H17 data privacy):
//! consent, purpose limitation, retention/disposition,
//! minimization checks, data-subject request planning and
//! a privacy-impact scoring model. Pure logic over
//! caller-supplied day numbers; nothing here collects,
//! transmits or deletes anything — enforcement wiring is
//! fix-phase work.
//!
//! Complement, not duplicate: security slice modelled
//! redaction/auth scopes (H17 x D14/D44), product slice
//! wrote privacy docs (RM-9826/9836/9844), plugin slice
//! modelled telemetry allowlists (RM-9286/9344). This
//! module adds the lifecycle: what may be collected, for
//! what purpose, kept how long, and what happens on an
//! export/delete request.

use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum DataCategory {
    SceneContent,
    ProjectFile,
    RenderArtifact,
    TelemetryEvent,
    CrashReport,
    SupportBundle,
    AccountContact,
}

impl DataCategory {
    /// 0 = public-ish aggregate, 3 = user creative work.
    pub fn sensitivity(self) -> u8 {
        match self {
            DataCategory::SceneContent | DataCategory::ProjectFile => 3,
            DataCategory::RenderArtifact | DataCategory::AccountContact => 2,
            DataCategory::CrashReport | DataCategory::SupportBundle => 1,
            DataCategory::TelemetryEvent => 0,
        }
    }

    /// Creative work never leaves the device as telemetry,
    /// crash data or analytics — regardless of consent.
    /// (Explicit user-initiated sharing is a different path,
    /// gated by approval, not by this consent model.)
    pub fn never_leaves_device(self) -> bool {
        matches!(self, DataCategory::SceneContent | DataCategory::ProjectFile)
    }

    /// Categories that must have a finite retention period.
    pub fn requires_finite_retention(self) -> bool {
        matches!(
            self,
            DataCategory::TelemetryEvent | DataCategory::CrashReport | DataCategory::SupportBundle
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Purpose {
    ProductImprovement,
    CrashDiagnosis,
    Support,
    SecurityAudit,
    BillingContact,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ConsentState {
    NotAsked,
    Granted,
    Denied,
    Revoked,
}

/// Opt-in consent, scoped by purpose. Default (`NotAsked`)
/// collects nothing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Consent {
    pub state: ConsentState,
    pub purposes: BTreeSet<Purpose>,
    pub decided_day: Option<i64>,
}

impl Consent {
    pub fn not_asked() -> Self {
        Consent {
            state: ConsentState::NotAsked,
            purposes: BTreeSet::new(),
            decided_day: None,
        }
    }

    pub fn can_collect(&self, category: DataCategory, purpose: Purpose) -> bool {
        if category.never_leaves_device() {
            return false;
        }
        self.state == ConsentState::Granted && self.purposes.contains(&purpose)
    }

    /// Revocation takes effect immediately and clears scope;
    /// already-collected records fall under retention rules
    /// (see `disposition`), they are not silently kept.
    pub fn revoke(&mut self, day: i64) {
        self.state = ConsentState::Revoked;
        self.purposes.clear();
        self.decided_day = Some(day);
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RetentionPolicy {
    pub category: DataCategory,
    /// `None` = keep indefinitely (local creative work only).
    pub retain_days: Option<u32>,
    /// After retention, anonymize instead of delete (only
    /// meaningful for aggregate-able categories).
    pub anonymize_after: bool,
}

/// Hard ceiling for telemetry/crash/support retention.
pub const MAX_TELEMETRY_RETENTION_DAYS: u32 = 365;

impl RetentionPolicy {
    pub fn validate(&self) -> Result<(), String> {
        if self.category.requires_finite_retention() {
            match self.retain_days {
                None => {
                    return Err(format!(
                        "{:?} must have a finite retention period",
                        self.category
                    ))
                }
                Some(days) if days > MAX_TELEMETRY_RETENTION_DAYS => {
                    return Err(format!(
                        "{:?} retention {days}d exceeds {MAX_TELEMETRY_RETENTION_DAYS}d ceiling",
                        self.category
                    ))
                }
                Some(0) => return Err("retention of 0 days is a deletion policy, say so".into()),
                _ => {}
            }
        }
        if self.anonymize_after && self.category.sensitivity() >= 2 {
            return Err(format!(
                "{:?} is too sensitive to anonymize-and-keep; delete instead",
                self.category
            ));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecordMeta {
    pub id: String,
    pub category: DataCategory,
    pub created_day: i64,
    pub legal_hold: bool,
    pub anonymized: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Disposition {
    Retain,
    DeleteDue,
    AnonymizeDue,
    BlockedByLegalHold,
}

pub fn disposition(
    record: &RecordMeta,
    policy: &RetentionPolicy,
    now_day: i64,
) -> Result<Disposition, String> {
    if record.category != policy.category {
        return Err(format!(
            "policy for {:?} applied to {:?} record {}",
            policy.category, record.category, record.id
        ));
    }
    let Some(retain_days) = policy.retain_days else {
        return Ok(Disposition::Retain);
    };
    let age = now_day - record.created_day;
    if age < i64::from(retain_days) {
        return Ok(Disposition::Retain);
    }
    if record.legal_hold {
        return Ok(Disposition::BlockedByLegalHold);
    }
    if policy.anonymize_after && !record.anonymized {
        return Ok(Disposition::AnonymizeDue);
    }
    Ok(Disposition::DeleteDue)
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FieldSpec {
    pub name: String,
    pub category: DataCategory,
    pub purpose: Purpose,
    pub required: bool,
}

/// Minimization check for a proposed telemetry/crash field
/// set: content fields, purpose drift and optional-but-
/// collected fields are all violations.
pub fn minimization_violations(fields: &[FieldSpec], purpose: Purpose) -> Vec<String> {
    let mut violations = Vec::new();
    for field in fields {
        if field.category.never_leaves_device() {
            violations.push(format!(
                "field '{}' carries {:?}, which never leaves the device",
                field.name, field.category
            ));
        }
        if field.purpose != purpose {
            violations.push(format!(
                "field '{}' is for {:?}, not the declared purpose {:?}",
                field.name, field.purpose, purpose
            ));
        }
        if !field.required {
            violations.push(format!(
                "field '{}' is optional; minimization says do not collect it",
                field.name
            ));
        }
    }
    violations
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SubjectRequest {
    Export,
    Delete,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SubjectPlanEntry {
    pub record_id: String,
    pub action: String,
}

/// Plan (never execute) a data-subject export/delete over
/// known records. Legal holds block deletion and are named
/// in the plan, not silently skipped.
pub fn subject_request_plan(
    request: SubjectRequest,
    records: &[RecordMeta],
) -> Vec<SubjectPlanEntry> {
    let mut plan: Vec<SubjectPlanEntry> = records
        .iter()
        .map(|record| {
            let action = match request {
                SubjectRequest::Export => "include-in-export",
                SubjectRequest::Delete if record.legal_hold => "blocked-legal-hold",
                SubjectRequest::Delete => "delete",
            };
            SubjectPlanEntry {
                record_id: record.id.clone(),
                action: action.to_string(),
            }
        })
        .collect();
    plan.sort_by(|a, b| a.record_id.cmp(&b.record_id));
    plan
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PiaInput {
    pub categories: BTreeSet<DataCategory>,
    pub purposes: BTreeSet<Purpose>,
    pub leaves_device: bool,
    pub third_parties: u32,
    pub finite_retention: bool,
    pub opt_in_consent: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PiaAssessment {
    /// 0 (no concern) .. 100 (do not ship as designed).
    pub risk_score: u32,
    pub required_mitigations: Vec<String>,
    pub blocked: bool,
}

/// Deterministic privacy-impact scoring. Scene/project
/// content leaving the device is a hard block, not a score.
pub fn assess_pia(input: &PiaInput) -> PiaAssessment {
    let mut mitigations = Vec::new();
    let mut blocked = false;
    let mut score: u32 = 0;
    for category in &input.categories {
        score += u32::from(category.sensitivity()) * 10;
        if input.leaves_device && category.never_leaves_device() {
            blocked = true;
            mitigations.push(format!(
                "{category:?} must not leave the device; redesign the data flow"
            ));
        }
    }
    if input.leaves_device && !input.opt_in_consent {
        score += 25;
        mitigations.push("off-device data requires opt-in consent".to_string());
    }
    if !input.finite_retention {
        score += 15;
        mitigations.push("set a finite retention period".to_string());
    }
    if input.third_parties > 0 {
        score += input.third_parties.min(3) * 10;
        mitigations.push("name every third party and its purpose".to_string());
    }
    if input.purposes.len() > 1 {
        score += 10;
        mitigations.push("split multi-purpose collection into scoped consents".to_string());
    }
    PiaAssessment {
        risk_score: score.min(100),
        required_mitigations: mitigations,
        blocked,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn consent_defaults_off_and_never_covers_content() {
        let consent = Consent::not_asked();
        assert!(!consent.can_collect(DataCategory::TelemetryEvent, Purpose::ProductImprovement));
        let granted = Consent {
            state: ConsentState::Granted,
            purposes: BTreeSet::from([Purpose::CrashDiagnosis]),
            decided_day: Some(10),
        };
        assert!(granted.can_collect(DataCategory::CrashReport, Purpose::CrashDiagnosis));
        assert!(!granted.can_collect(DataCategory::CrashReport, Purpose::Support));
        assert!(!granted.can_collect(DataCategory::SceneContent, Purpose::CrashDiagnosis));
    }

    #[test]
    fn revocation_clears_scope_immediately() {
        let mut consent = Consent {
            state: ConsentState::Granted,
            purposes: BTreeSet::from([Purpose::ProductImprovement]),
            decided_day: Some(1),
        };
        consent.revoke(50);
        assert!(!consent.can_collect(DataCategory::TelemetryEvent, Purpose::ProductImprovement));
        assert_eq!(consent.decided_day, Some(50));
    }

    #[test]
    fn retention_policy_validation() {
        let indefinite_telemetry = RetentionPolicy {
            category: DataCategory::TelemetryEvent,
            retain_days: None,
            anonymize_after: false,
        };
        assert!(indefinite_telemetry.validate().is_err());
        let too_long = RetentionPolicy {
            retain_days: Some(400),
            ..indefinite_telemetry.clone()
        };
        assert!(too_long.validate().is_err());
        let local_work = RetentionPolicy {
            category: DataCategory::ProjectFile,
            retain_days: None,
            anonymize_after: false,
        };
        assert!(local_work.validate().is_ok());
        let anonymize_sensitive = RetentionPolicy {
            category: DataCategory::RenderArtifact,
            retain_days: Some(90),
            anonymize_after: true,
        };
        assert!(anonymize_sensitive.validate().is_err());
    }

    #[test]
    fn disposition_lifecycle_and_legal_hold() {
        let policy = RetentionPolicy {
            category: DataCategory::CrashReport,
            retain_days: Some(90),
            anonymize_after: false,
        };
        let record = RecordMeta {
            id: "crash-1".into(),
            category: DataCategory::CrashReport,
            created_day: 0,
            legal_hold: false,
            anonymized: false,
        };
        assert_eq!(
            disposition(&record, &policy, 89).unwrap(),
            Disposition::Retain
        );
        assert_eq!(
            disposition(&record, &policy, 90).unwrap(),
            Disposition::DeleteDue
        );
        let held = RecordMeta {
            legal_hold: true,
            ..record.clone()
        };
        assert_eq!(
            disposition(&held, &policy, 500).unwrap(),
            Disposition::BlockedByLegalHold
        );
        let wrong = RetentionPolicy {
            category: DataCategory::TelemetryEvent,
            retain_days: Some(30),
            anonymize_after: false,
        };
        assert!(disposition(&record, &wrong, 500).is_err());
    }

    #[test]
    fn minimization_flags_content_and_purpose_drift() {
        let fields = vec![
            FieldSpec {
                name: "scene_name".into(),
                category: DataCategory::SceneContent,
                purpose: Purpose::ProductImprovement,
                required: true,
            },
            FieldSpec {
                name: "feature_id".into(),
                category: DataCategory::TelemetryEvent,
                purpose: Purpose::ProductImprovement,
                required: true,
            },
            FieldSpec {
                name: "email".into(),
                category: DataCategory::AccountContact,
                purpose: Purpose::BillingContact,
                required: false,
            },
        ];
        let violations = minimization_violations(&fields, Purpose::ProductImprovement);
        assert_eq!(violations.len(), 3); // content, purpose drift, optional
    }

    #[test]
    fn subject_plan_names_legal_holds() {
        let records = vec![
            RecordMeta {
                id: "b".into(),
                category: DataCategory::TelemetryEvent,
                created_day: 0,
                legal_hold: true,
                anonymized: false,
            },
            RecordMeta {
                id: "a".into(),
                category: DataCategory::TelemetryEvent,
                created_day: 0,
                legal_hold: false,
                anonymized: false,
            },
        ];
        let plan = subject_request_plan(SubjectRequest::Delete, &records);
        assert_eq!(plan[0].record_id, "a");
        assert_eq!(plan[0].action, "delete");
        assert_eq!(plan[1].action, "blocked-legal-hold");
        let export = subject_request_plan(SubjectRequest::Export, &records);
        assert!(export.iter().all(|e| e.action == "include-in-export"));
    }

    #[test]
    fn pia_blocks_content_leaving_device() {
        let input = PiaInput {
            categories: BTreeSet::from([DataCategory::SceneContent]),
            purposes: BTreeSet::from([Purpose::ProductImprovement]),
            leaves_device: true,
            third_parties: 1,
            finite_retention: false,
            opt_in_consent: false,
        };
        let assessment = assess_pia(&input);
        assert!(assessment.blocked);
        assert!(assessment.risk_score >= 50);
        let clean = PiaInput {
            categories: BTreeSet::from([DataCategory::TelemetryEvent]),
            purposes: BTreeSet::from([Purpose::ProductImprovement]),
            leaves_device: true,
            third_parties: 0,
            finite_retention: true,
            opt_in_consent: true,
        };
        let clean_assessment = assess_pia(&clean);
        assert!(!clean_assessment.blocked);
        assert_eq!(clean_assessment.risk_score, 0);
    }
}
