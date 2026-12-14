//! H15 Training/certification + H16 Accessibility/
//! localization + H17 Data privacy: graded exercise and
//! rubric models, Bangla/RTL/complex-script audit checks,
//! and consent/retention/minimization policy. Complements
//! `trust_privacy` / `trust_governance` rubric shapes.
//! No certification authority, accessibility audit pass or
//! RTL verification is claimed: these are the checklists
//! a human/CI audit would be judged against.

use serde::{Deserialize, Serialize};

// ---------- H15: training & certification ----------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum LearnerKind {
    Human,
    Agent,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Exercise {
    pub id: String,
    pub title: String,
    pub learner: LearnerKind,
    pub fixture: Option<String>,
    pub rubric_items: Vec<String>,
    pub passing_fraction: f64,
}

pub fn exercise_problems(e: &Exercise) -> Vec<String> {
    let mut p = Vec::new();
    if e.fixture.is_none() {
        p.push(format!("{}: exercise without a fixture", e.id));
    }
    if e.rubric_items.is_empty() {
        p.push(format!("{}: exercise without a rubric", e.id));
    }
    if !(0.0..=1.0).contains(&e.passing_fraction) || e.passing_fraction == 0.0 {
        p.push(format!("{}: passing fraction out of range", e.id));
    }
    p
}

/// Grade supplied per-item scores in [0,1]. Passing needs
/// the overall fraction AND at least half on every item,
/// so a zero on a required skill cannot be averaged away.
pub fn grade(e: &Exercise, scores: &[f64]) -> Option<bool> {
    if scores.len() != e.rubric_items.len() || scores.iter().any(|s| !(0.0..=1.0).contains(s)) {
        return None;
    }
    if scores.is_empty() {
        return Some(false);
    }
    let mean = scores.iter().sum::<f64>() / scores.len() as f64;
    Some(mean >= e.passing_fraction && scores.iter().all(|s| *s >= 0.5))
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Course {
    pub id: String,
    pub exercises: Vec<String>,
    pub locales: Vec<String>,
    pub certificate_issuer: Option<String>,
}

pub fn course_problems(c: &Course) -> Vec<String> {
    let mut p = Vec::new();
    if c.exercises.is_empty() {
        p.push(format!("{}: course without exercises", c.id));
    }
    if !c.locales.iter().any(|l| l == "en") || !c.locales.iter().any(|l| l == "bn") {
        p.push(format!("{}: course missing en/bn locales", c.id));
    }
    // A certificate without a named issuer is a badge the
    // project awards itself; say so instead of implying
    // external certification.
    if c.certificate_issuer.is_none() {
        p.push(format!(
            "{}: no certificate issuer named (local rubric only)",
            c.id
        ));
    }
    p
}

// ---------- H16: accessibility & localization ----------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UiSurfaceAudit {
    pub surface: String,
    pub labels_present: bool,
    pub focus_order_defined: bool,
    pub min_contrast_ratio: Option<f64>,
    pub keyboard_only_path: bool,
    pub reduced_motion_respected: bool,
    pub locales: Vec<String>,
    pub rtl_mirrored: Option<bool>,
    pub complex_script_shaping: Option<bool>,
}

pub const MIN_CONTRAST: f64 = 4.5;

pub fn audit_problems(a: &UiSurfaceAudit) -> Vec<String> {
    let mut p = Vec::new();
    if !a.labels_present {
        p.push(format!("{}: unlabeled controls", a.surface));
    }
    if !a.focus_order_defined || !a.keyboard_only_path {
        p.push(format!("{}: keyboard/focus path incomplete", a.surface));
    }
    match a.min_contrast_ratio {
        Some(r) if r >= MIN_CONTRAST => {}
        Some(r) => p.push(format!(
            "{}: contrast {r:.2} below {MIN_CONTRAST}",
            a.surface
        )),
        None => p.push(format!("{}: contrast unmeasured", a.surface)),
    }
    if !a.reduced_motion_respected {
        p.push(format!("{}: reduced-motion preference ignored", a.surface));
    }
    if !a.locales.iter().any(|l| l == "bn") {
        p.push(format!("{}: Bangla locale missing", a.surface));
    }
    // Unknown RTL/shaping blocks an audit pass; it is not
    // silently treated as verified.
    if a.rtl_mirrored != Some(true) {
        p.push(format!("{}: RTL mirroring unverified", a.surface));
    }
    if a.complex_script_shaping != Some(true) {
        p.push(format!("{}: complex-script shaping unverified", a.surface));
    }
    p
}

/// Subtitle localization checks: line length, reading
/// speed and script coverage for Bangla/RTL subtitles.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SubtitleTrack {
    pub locale: String,
    pub max_chars_per_line: usize,
    pub max_chars_per_second: f64,
    pub font_covers_script: Option<bool>,
}

pub fn subtitle_problems(t: &SubtitleTrack) -> Vec<String> {
    let mut p = Vec::new();
    if t.max_chars_per_line == 0 || t.max_chars_per_line > 42 {
        p.push(format!("{}: subtitle line length out of range", t.locale));
    }
    if !(0.0..=25.0).contains(&t.max_chars_per_second) || t.max_chars_per_second == 0.0 {
        p.push(format!("{}: subtitle reading speed out of range", t.locale));
    }
    if t.font_covers_script != Some(true) {
        p.push(format!(
            "{}: subtitle font script coverage unverified",
            t.locale
        ));
    }
    p
}

// ---------- H17: data privacy ----------

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum DataCategory {
    SceneContent,
    ScriptContent,
    UsageEvents,
    CrashDiagnostics,
    ReviewComments,
    AccountIdentity,
}

impl DataCategory {
    /// Content never leaves the device, consent or not.
    pub fn never_leaves_device(self) -> bool {
        matches!(self, Self::SceneContent | Self::ScriptContent)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DataFlow {
    pub category: DataCategory,
    pub purpose: String,
    pub consent_opt_in: bool,
    pub retention_days: Option<u32>,
    pub leaves_device: bool,
    pub redacted: bool,
}

pub fn data_flow_problems(f: &DataFlow) -> Vec<String> {
    let mut p = Vec::new();
    if f.purpose.trim().is_empty() {
        p.push("data flow without a stated purpose".into());
    }
    if f.category.never_leaves_device() && f.leaves_device {
        p.push(format!("{:?} must never leave the device", f.category));
    }
    if f.leaves_device && !f.consent_opt_in {
        p.push(format!(
            "{:?} leaves device without opt-in consent",
            f.category
        ));
    }
    if f.leaves_device && f.retention_days.is_none() {
        p.push(format!("{:?} has no retention limit", f.category));
    }
    if f.category == DataCategory::CrashDiagnostics && f.leaves_device && !f.redacted {
        p.push("crash diagnostics leave device unredacted".into());
    }
    p
}

/// Subject export/delete planning: every flow touching a
/// category must appear in the plan, or the plan is
/// incomplete by construction.
pub fn subject_request_problems(
    flows: &[DataFlow],
    planned_categories: &[DataCategory],
) -> Vec<String> {
    let mut p = Vec::new();
    for flow in flows {
        if flow.leaves_device && !planned_categories.contains(&flow.category) {
            p.push(format!(
                "{:?} missing from subject export/delete plan",
                flow.category
            ));
        }
    }
    p
}

/// Privacy impact assessment completeness (H17 proof).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PrivacyAssessment {
    pub flows_reviewed: usize,
    pub minimization_notes: String,
    pub retention_table: bool,
    pub deletion_path_tested: Option<bool>,
    pub reviewer: Option<String>,
}

pub fn assessment_problems(a: &PrivacyAssessment) -> Vec<String> {
    let mut p = Vec::new();
    if a.flows_reviewed == 0 || a.minimization_notes.trim().is_empty() {
        p.push("privacy assessment reviewed no flows".into());
    }
    if !a.retention_table {
        p.push("privacy assessment without a retention table".into());
    }
    if a.deletion_path_tested != Some(true) {
        p.push("deletion path untested".into());
    }
    if a.reviewer.is_none() {
        p.push("privacy assessment without a reviewer".into());
    }
    p
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grading_cannot_average_away_a_zero() {
        let e = Exercise {
            id: "ex1".into(),
            title: "rig".into(),
            learner: LearnerKind::Agent,
            fixture: Some("rig.ron".into()),
            rubric_items: vec!["a".into(), "b".into()],
            passing_fraction: 0.7,
        };
        assert_eq!(grade(&e, &[1.0, 0.4]), Some(false));
        assert_eq!(grade(&e, &[0.8, 0.8]), Some(true));
        assert_eq!(grade(&e, &[0.8]), None);
    }

    #[test]
    fn audit_unknowns_block() {
        let a = UiSurfaceAudit {
            surface: "editor".into(),
            labels_present: true,
            focus_order_defined: true,
            min_contrast_ratio: None,
            keyboard_only_path: true,
            reduced_motion_respected: true,
            locales: vec!["en".into()],
            rtl_mirrored: None,
            complex_script_shaping: None,
        };
        assert_eq!(audit_problems(&a).len(), 4);
    }

    #[test]
    fn content_never_leaves_device() {
        let f = DataFlow {
            category: DataCategory::SceneContent,
            purpose: "telemetry".into(),
            consent_opt_in: true,
            retention_days: Some(30),
            leaves_device: true,
            redacted: true,
        };
        assert_eq!(data_flow_problems(&f).len(), 1);
        let flows = vec![DataFlow {
            category: DataCategory::UsageEvents,
            purpose: "metrics".into(),
            consent_opt_in: true,
            retention_days: Some(90),
            leaves_device: true,
            redacted: true,
        }];
        assert_eq!(subject_request_problems(&flows, &[]).len(), 1);
    }

    #[test]
    fn subtitle_and_course_rules() {
        let t = SubtitleTrack {
            locale: "bn".into(),
            max_chars_per_line: 60,
            max_chars_per_second: 40.0,
            font_covers_script: None,
        };
        assert_eq!(subtitle_problems(&t).len(), 3);
        let c = Course {
            id: "c1".into(),
            exercises: vec!["ex1".into()],
            locales: vec!["en".into()],
            certificate_issuer: None,
        };
        assert_eq!(course_problems(&c).len(), 2);
    }
}
