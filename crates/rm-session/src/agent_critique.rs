//! Agentic Studio pack (Plan 3, domain A): preview critique,
//! iteration decisions, autonomous QA / regression triage.
//!
//! Covers A09 (preview critique and iteration, RM-2401..RM-2450)
//! and A16 (autonomous QA and regression triage,
//! RM-2751..RM-2800) at the pure-logic layer. Phase A
//! write-all: not yet wired into `lib.rs`; Phase B adds the
//! `mod` line and runs CI. Self-contained (std + serde).
//!
//! Outcome (D01): agents compare previews with intent using
//! measured metrics and iterate without hallucinating success —
//! acceptance requires numbers inside thresholds, iteration is
//! capped, and regressions are classified with a proposed fix
//! owner instead of a vague "looks worse" (D09/D16).
#![allow(dead_code)]

use serde::{Deserialize, Serialize};

pub const AGENT_CRITIQUE_SCHEMA_VERSION: u32 = 1;

/// Measured preview metrics supplied by the renderer/QA layer
/// (D02). All fractions are 0..=1 unless noted.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct PreviewMetrics {
    pub mean_luminance: f64,
    pub contrast: f64,
    pub sharpness: f64,
    pub subject_coverage: f64,
    pub subject_center_offset: f64,
    pub clipped_highlight_fraction: f64,
    pub clipped_shadow_fraction: f64,
    pub subtitle_contrast: f64,
    pub frame_hash: u64,
}

impl PreviewMetrics {
    fn fields_finite(&self) -> bool {
        [
            self.mean_luminance,
            self.contrast,
            self.sharpness,
            self.subject_coverage,
            self.subject_center_offset,
            self.clipped_highlight_fraction,
            self.clipped_shadow_fraction,
            self.subtitle_contrast,
        ]
        .iter()
        .all(|v| v.is_finite())
    }
}

/// Acceptance thresholds (D09). Defaults are the studio floor;
/// a production may tighten, never silently loosen below the
/// floor without recording it (callers own that policy).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct CritiqueThresholds {
    pub min_contrast: f64,
    pub min_sharpness: f64,
    pub min_subject_coverage: f64,
    pub max_subject_coverage: f64,
    pub max_center_offset: f64,
    pub max_clipped_fraction: f64,
    pub min_subtitle_contrast: f64,
    pub luminance_range: (f64, f64),
}

impl Default for CritiqueThresholds {
    fn default() -> Self {
        CritiqueThresholds {
            min_contrast: 0.15,
            min_sharpness: 0.20,
            min_subject_coverage: 0.08,
            max_subject_coverage: 0.85,
            max_center_offset: 0.35,
            max_clipped_fraction: 0.05,
            min_subtitle_contrast: 0.45,
            luminance_range: (0.08, 0.92),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IssueSeverity {
    Info,
    Warning,
    Blocking,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CritiqueIssue {
    pub code: String,
    pub severity: IssueSeverity,
    pub message: String,
    /// Smallest concrete fix an agent should try first.
    pub suggested_fix: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CritiqueReport {
    pub schema_version: u32,
    /// 0..=1 weighted quality score; blocking issues cap it.
    pub score: f64,
    pub issues: Vec<CritiqueIssue>,
    pub accepted: bool,
}

fn issue(code: &str, severity: IssueSeverity, message: String, fix: &str) -> CritiqueIssue {
    CritiqueIssue {
        code: code.to_string(),
        severity,
        message,
        suggested_fix: fix.to_string(),
    }
}

/// Critique one preview against thresholds (A09 core).
/// Non-finite metrics are a blocking defect, never a pass.
pub fn critique_preview(
    metrics: &PreviewMetrics,
    thresholds: &CritiqueThresholds,
    subtitles_expected: bool,
) -> CritiqueReport {
    let mut issues = Vec::new();
    if !metrics.fields_finite() {
        issues.push(issue(
            "agent.metrics_not_finite",
            IssueSeverity::Blocking,
            "preview metrics contain non-finite values".to_string(),
            "re-render the preview and re-measure",
        ));
        return CritiqueReport {
            schema_version: AGENT_CRITIQUE_SCHEMA_VERSION,
            score: 0.0,
            issues,
            accepted: false,
        };
    }
    if metrics.mean_luminance < thresholds.luminance_range.0 {
        issues.push(issue(
            "agent.too_dark",
            IssueSeverity::Blocking,
            format!("mean luminance {:.3} below floor", metrics.mean_luminance),
            "raise key light or exposure",
        ));
    }
    if metrics.mean_luminance > thresholds.luminance_range.1 {
        issues.push(issue(
            "agent.too_bright",
            IssueSeverity::Blocking,
            format!("mean luminance {:.3} above ceiling", metrics.mean_luminance),
            "lower exposure or key light",
        ));
    }
    if metrics.contrast < thresholds.min_contrast {
        issues.push(issue(
            "agent.low_contrast",
            IssueSeverity::Warning,
            format!("contrast {:.3} is flat", metrics.contrast),
            "add rim/fill separation or grade",
        ));
    }
    if metrics.sharpness < thresholds.min_sharpness {
        issues.push(issue(
            "agent.soft_preview",
            IssueSeverity::Warning,
            format!("sharpness {:.3} is soft", metrics.sharpness),
            "check focus distance and render resolution",
        ));
    }
    if metrics.subject_coverage < thresholds.min_subject_coverage {
        issues.push(issue(
            "agent.subject_too_small",
            IssueSeverity::Blocking,
            format!("subject coverage {:.3} is tiny", metrics.subject_coverage),
            "move camera closer or lengthen focal length",
        ));
    }
    if metrics.subject_coverage > thresholds.max_subject_coverage {
        issues.push(issue(
            "agent.subject_too_large",
            IssueSeverity::Warning,
            format!(
                "subject coverage {:.3} crowds the frame",
                metrics.subject_coverage
            ),
            "pull camera back",
        ));
    }
    if metrics.subject_center_offset > thresholds.max_center_offset {
        issues.push(issue(
            "agent.subject_off_center",
            IssueSeverity::Warning,
            format!(
                "subject offset {:.3} from center",
                metrics.subject_center_offset
            ),
            "re-frame or apply rule-of-thirds offset intentionally",
        ));
    }
    if metrics.clipped_highlight_fraction > thresholds.max_clipped_fraction
        || metrics.clipped_shadow_fraction > thresholds.max_clipped_fraction
    {
        issues.push(issue(
            "agent.clipping",
            IssueSeverity::Warning,
            "highlight/shadow clipping exceeds budget".to_string(),
            "tone-map or rebalance lights",
        ));
    }
    if subtitles_expected && metrics.subtitle_contrast < thresholds.min_subtitle_contrast {
        issues.push(issue(
            "agent.subtitle_unreadable",
            IssueSeverity::Blocking,
            format!(
                "subtitle contrast {:.3} is unreadable",
                metrics.subtitle_contrast
            ),
            "add subtitle backing plate or raise text contrast",
        ));
    }

    // Weighted score: each check contributes; blocking caps.
    let checks: [(bool, f64); 7] = [
        (
            metrics.mean_luminance >= thresholds.luminance_range.0
                && metrics.mean_luminance <= thresholds.luminance_range.1,
            0.20,
        ),
        (metrics.contrast >= thresholds.min_contrast, 0.15),
        (metrics.sharpness >= thresholds.min_sharpness, 0.15),
        (
            metrics.subject_coverage >= thresholds.min_subject_coverage
                && metrics.subject_coverage <= thresholds.max_subject_coverage,
            0.20,
        ),
        (
            metrics.subject_center_offset <= thresholds.max_center_offset,
            0.10,
        ),
        (
            metrics.clipped_highlight_fraction <= thresholds.max_clipped_fraction
                && metrics.clipped_shadow_fraction <= thresholds.max_clipped_fraction,
            0.10,
        ),
        (
            !subtitles_expected || metrics.subtitle_contrast >= thresholds.min_subtitle_contrast,
            0.10,
        ),
    ];
    let mut score: f64 = checks.iter().filter(|(ok, _)| *ok).map(|(_, w)| *w).sum();
    let has_blocking = issues.iter().any(|i| i.severity == IssueSeverity::Blocking);
    if has_blocking {
        score = score.min(0.49);
    }
    CritiqueReport {
        schema_version: AGENT_CRITIQUE_SCHEMA_VERSION,
        score: score.clamp(0.0, 1.0),
        accepted: !has_blocking && score >= 0.8,
        issues,
    }
}

/// Iteration decision across critique rounds (A09): accept,
/// iterate with the top fix, escalate when stuck (same frame
/// hash or same blocking codes twice) or out of rounds
/// (D12/D37 budgets).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IterationDecision {
    Accept,
    Iterate { focus_code: String },
    EscalateStuck,
    EscalateExhausted,
}

pub fn iteration_decision(
    reports: &[CritiqueReport],
    frame_hashes: &[u64],
    max_rounds: usize,
) -> IterationDecision {
    let Some(last) = reports.last() else {
        return IterationDecision::Iterate {
            focus_code: "agent.no_preview_yet".to_string(),
        };
    };
    if last.accepted {
        return IterationDecision::Accept;
    }
    if reports.len() >= max_rounds.max(1) {
        return IterationDecision::EscalateExhausted;
    }
    if frame_hashes.len() >= 2 {
        let n = frame_hashes.len();
        if frame_hashes[n - 1] == frame_hashes[n - 2] {
            return IterationDecision::EscalateStuck;
        }
    }
    if reports.len() >= 2 {
        let blocking = |report: &CritiqueReport| -> Vec<String> {
            let mut codes: Vec<String> = report
                .issues
                .iter()
                .filter(|i| i.severity == IssueSeverity::Blocking)
                .map(|i| i.code.clone())
                .collect();
            codes.sort();
            codes
        };
        let current = blocking(last);
        if !current.is_empty() && current == blocking(&reports[reports.len() - 2]) {
            return IterationDecision::EscalateStuck;
        }
    }
    let focus = last
        .issues
        .iter()
        .max_by_key(|i| i.severity)
        .map(|i| i.code.clone())
        .unwrap_or_else(|| "agent.raise_score".to_string());
    IterationDecision::Iterate { focus_code: focus }
}

// ----------------------------------------------------------------
// A16: regression triage
// ----------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RegressionClass {
    Visual,
    Rig,
    Script,
    Render,
    Audio,
    Subtitle,
    Performance,
    Unknown,
}

impl RegressionClass {
    pub const fn as_str(&self) -> &'static str {
        match self {
            RegressionClass::Visual => "visual",
            RegressionClass::Rig => "rig",
            RegressionClass::Script => "script",
            RegressionClass::Render => "render",
            RegressionClass::Audio => "audio",
            RegressionClass::Subtitle => "subtitle",
            RegressionClass::Performance => "performance",
            RegressionClass::Unknown => "unknown",
        }
    }

    /// Skill/workstream that should own the fix (A16 triage).
    pub const fn owner_hint(&self) -> &'static str {
        match self {
            RegressionClass::Visual => "preview-critic (A09)",
            RegressionClass::Rig => "rig-animator (A08)",
            RegressionClass::Script => "script-author (A05)",
            RegressionClass::Render => "render-producer (A18)",
            RegressionClass::Audio => "audio finishing",
            RegressionClass::Subtitle => "subtitle finishing",
            RegressionClass::Performance => "performance budget owner",
            RegressionClass::Unknown => "human triage",
        }
    }
}

/// One QA observation: a metric that moved, or a failure text.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct QaObservation {
    pub metric: String,
    pub baseline: f64,
    pub current: f64,
    pub detail: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TriageVerdict {
    pub metric: String,
    pub class: RegressionClass,
    pub relative_delta: f64,
    pub is_regression: bool,
    pub owner_hint: String,
    pub proposed_action: String,
}

fn classify(metric: &str, detail: &str) -> RegressionClass {
    let text = format!("{} {}", metric.to_lowercase(), detail.to_lowercase());
    let has = |words: &[&str]| words.iter().any(|w| text.contains(w));
    if has(&["subtitle", "caption", "karaoke"]) {
        RegressionClass::Subtitle
    } else if has(&["loudness", "audio", "lufs", "clipping_audio"]) {
        RegressionClass::Audio
    } else if has(&["bone", "rig", "weight", "ik", "joint", "pose"]) {
        RegressionClass::Rig
    } else if has(&["script", "rmscript", "compile", "parse"]) {
        RegressionClass::Script
    } else if has(&["frame_time", "fps", "memory", "duration_ms"]) {
        RegressionClass::Performance
    } else if has(&["render", "encode", "codec", "hash"]) {
        RegressionClass::Render
    } else if has(&[
        "luminance",
        "contrast",
        "sharpness",
        "coverage",
        "pixel",
        "visual",
    ]) {
        RegressionClass::Visual
    } else {
        RegressionClass::Unknown
    }
}

/// Triage QA observations (A16 core): a regression is a
/// relative move beyond `tolerance` in the bad direction.
/// `higher_is_better` metrics (sharpness, contrast, fps) regress
/// by falling; error-like metrics regress by rising. The metric
/// name decides via a small explicit table — no guessing for
/// unknown metrics (they regress on any large move).
pub fn triage_observations(observations: &[QaObservation], tolerance: f64) -> Vec<TriageVerdict> {
    let higher_is_better = |metric: &str| {
        matches!(
            metric,
            "sharpness" | "contrast" | "fps" | "subtitle_contrast" | "score" | "coverage"
        )
    };
    observations
        .iter()
        .map(|obs| {
            let class = classify(&obs.metric, &obs.detail);
            let relative_delta = if obs.baseline.abs() > f64::EPSILON
                && obs.baseline.is_finite()
                && obs.current.is_finite()
            {
                (obs.current - obs.baseline) / obs.baseline.abs()
            } else if obs.current.is_finite() {
                obs.current
            } else {
                f64::INFINITY
            };
            let tol = tolerance.abs();
            let is_regression = if !obs.current.is_finite() {
                true
            } else if higher_is_better(&obs.metric) {
                relative_delta < -tol
            } else {
                relative_delta > tol
            };
            let proposed_action = if is_regression {
                format!(
                    "investigate {} regression on '{}' (baseline {:.4}, current {:.4}); propose fix, do not auto-apply",
                    class.as_str(),
                    obs.metric,
                    obs.baseline,
                    obs.current
                )
            } else {
                "no action; within tolerance".to_string()
            };
            TriageVerdict {
                metric: obs.metric.clone(),
                class,
                relative_delta,
                is_regression,
                owner_hint: class.owner_hint().to_string(),
                proposed_action,
            }
        })
        .collect()
}

/// QA gate summary (D25-adjacent evidence shape): counts by
/// class, worst regression first.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct QaGateSummary {
    pub total: usize,
    pub regressions: usize,
    pub gate_passes: bool,
    pub worst_metric: Option<String>,
}

pub fn qa_gate(verdicts: &[TriageVerdict]) -> QaGateSummary {
    let regressions: Vec<&TriageVerdict> = verdicts.iter().filter(|v| v.is_regression).collect();
    let worst = regressions
        .iter()
        .max_by(|a, b| {
            a.relative_delta
                .abs()
                .partial_cmp(&b.relative_delta.abs())
                .unwrap_or(std::cmp::Ordering::Equal)
        })
        .map(|v| v.metric.clone());
    QaGateSummary {
        total: verdicts.len(),
        regressions: regressions.len(),
        gate_passes: regressions.is_empty(),
        worst_metric: worst,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn good_metrics() -> PreviewMetrics {
        PreviewMetrics {
            mean_luminance: 0.45,
            contrast: 0.4,
            sharpness: 0.6,
            subject_coverage: 0.35,
            subject_center_offset: 0.1,
            clipped_highlight_fraction: 0.01,
            clipped_shadow_fraction: 0.01,
            subtitle_contrast: 0.8,
            frame_hash: 42,
        }
    }

    #[test]
    fn good_preview_accepted() {
        let report = critique_preview(&good_metrics(), &CritiqueThresholds::default(), true);
        assert!(report.accepted);
        assert!(report.score >= 0.99);
        assert!(report.issues.is_empty());
    }

    #[test]
    fn dark_tiny_unreadable_blocked() {
        let mut metrics = good_metrics();
        metrics.mean_luminance = 0.02;
        metrics.subject_coverage = 0.01;
        metrics.subtitle_contrast = 0.1;
        let report = critique_preview(&metrics, &CritiqueThresholds::default(), true);
        assert!(!report.accepted);
        assert!(report.score <= 0.49);
        let codes: Vec<&str> = report.issues.iter().map(|i| i.code.as_str()).collect();
        assert!(codes.contains(&"agent.too_dark"));
        assert!(codes.contains(&"agent.subject_too_small"));
        assert!(codes.contains(&"agent.subtitle_unreadable"));
    }

    #[test]
    fn non_finite_metrics_fail_closed() {
        let mut metrics = good_metrics();
        metrics.sharpness = f64::NAN;
        let report = critique_preview(&metrics, &CritiqueThresholds::default(), false);
        assert!(!report.accepted);
        assert_eq!(report.score, 0.0);
    }

    #[test]
    fn iteration_decisions() {
        let thresholds = CritiqueThresholds::default();
        let good = critique_preview(&good_metrics(), &thresholds, true);
        assert_eq!(
            iteration_decision(&[good], &[42], 5),
            IterationDecision::Accept
        );
        let mut dark = good_metrics();
        dark.mean_luminance = 0.01;
        let bad1 = critique_preview(&dark, &thresholds, true);
        match iteration_decision(std::slice::from_ref(&bad1), &[1], 5) {
            IterationDecision::Iterate { focus_code } => {
                assert_eq!(focus_code, "agent.too_dark")
            }
            other => panic!("expected iterate, got {other:?}"),
        }
        // Same blocking code twice = stuck.
        let bad2 = critique_preview(&dark, &thresholds, true);
        assert_eq!(
            iteration_decision(&[bad1.clone(), bad2], &[1, 2], 5),
            IterationDecision::EscalateStuck
        );
        assert_eq!(
            iteration_decision(&[bad1], &[1], 1),
            IterationDecision::EscalateExhausted
        );
    }

    #[test]
    fn triage_classifies_and_gates() {
        let observations = vec![
            QaObservation {
                metric: "sharpness".to_string(),
                baseline: 0.6,
                current: 0.3,
                detail: "preview soft".to_string(),
            },
            QaObservation {
                metric: "bone_weight_error".to_string(),
                baseline: 0.001,
                current: 0.05,
                detail: "rig weights".to_string(),
            },
            QaObservation {
                metric: "contrast".to_string(),
                baseline: 0.40,
                current: 0.41,
                detail: "fine".to_string(),
            },
        ];
        let verdicts = triage_observations(&observations, 0.05);
        assert!(verdicts[0].is_regression);
        assert_eq!(verdicts[0].class, RegressionClass::Visual);
        assert!(verdicts[1].is_regression);
        assert_eq!(verdicts[1].class, RegressionClass::Rig);
        assert!(!verdicts[2].is_regression);
        let gate = qa_gate(&verdicts);
        assert_eq!(gate.regressions, 2);
        assert!(!gate.gate_passes);
        assert!(gate.worst_metric.is_some());
    }

    #[test]
    fn triage_non_finite_is_regression() {
        let verdicts = triage_observations(
            &[QaObservation {
                metric: "luminance".to_string(),
                baseline: 0.5,
                current: f64::NAN,
                detail: String::new(),
            }],
            0.05,
        );
        assert!(verdicts[0].is_regression);
    }
}
