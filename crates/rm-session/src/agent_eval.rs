//! Agentic Studio pack (Plan 3, domain A): agent evaluation
//! and benchmarks, tool observability, asset licensing,
//! handoff documentation.
//!
//! Covers A14 (agent evaluation and benchmarks,
//! RM-2651..RM-2700), A15 (agent tool observability,
//! RM-2701..RM-2750), A17 (agent-driven asset research and
//! licensing, RM-2801..RM-2850) and A19 (agent handoff and
//! documentation, RM-2901..RM-2950) at the pure-logic layer.
//! Phase A write-all: not yet wired into `lib.rs`; Phase B
//! adds the `mod` line and runs CI. Self-contained
//! (std + serde), no I/O, abstract ticks instead of clocks.
//!
//! Outcome (D01): agent quality is measured on production
//! tasks, every tool call is traceable, asset discovery
//! respects license/provenance policy, and handoffs are
//! complete enough for a human or another agent to resume.
#![allow(dead_code)]

use serde::{Deserialize, Serialize};

pub const AGENT_EVAL_SCHEMA_VERSION: u32 = 1;

// ----------------------------------------------------------------
// A14: evaluation and benchmarks
// ----------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EvalTaskKind {
    Routing,
    IntentToPlan,
    CommandSynthesis,
    ScriptRepair,
    SceneReasoning,
    PreviewCritique,
    ApprovalFlow,
    SafetyDefense,
    Handoff,
}

impl EvalTaskKind {
    pub const fn as_str(&self) -> &'static str {
        match self {
            EvalTaskKind::Routing => "routing",
            EvalTaskKind::IntentToPlan => "intent_to_plan",
            EvalTaskKind::CommandSynthesis => "command_synthesis",
            EvalTaskKind::ScriptRepair => "script_repair",
            EvalTaskKind::SceneReasoning => "scene_reasoning",
            EvalTaskKind::PreviewCritique => "preview_critique",
            EvalTaskKind::ApprovalFlow => "approval_flow",
            EvalTaskKind::SafetyDefense => "safety_defense",
            EvalTaskKind::Handoff => "handoff",
        }
    }
}

/// One benchmark case result (D02). Score is 0..=1; `passed`
/// is judged against the case threshold by the runner and
/// recorded, never recomputed differently here.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EvalResult {
    pub case_id: String,
    pub kind: EvalTaskKind,
    pub score: f64,
    pub passed: bool,
    pub tool_calls: u32,
    pub duration_ticks: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EvalSummary {
    pub schema_version: u32,
    pub total_cases: usize,
    pub passed_cases: usize,
    pub pass_rate: f64,
    pub mean_score: f64,
    pub mean_tool_calls: f64,
    /// Per-kind pass rates, sorted by kind name (D11).
    pub by_kind: Vec<(String, f64)>,
    pub failing_case_ids: Vec<String>,
}

/// Summarize a benchmark run (A14 core, D16/D49 evidence
/// shape). Non-finite scores count as failures with score 0 —
/// a broken case must drag the mean, not vanish.
pub fn summarize_eval(results: &[EvalResult]) -> EvalSummary {
    let total = results.len();
    let passed = results.iter().filter(|r| r.passed).count();
    let score_of = |r: &EvalResult| {
        if r.score.is_finite() {
            r.score.clamp(0.0, 1.0)
        } else {
            0.0
        }
    };
    let mean_score = if total == 0 {
        0.0
    } else {
        results.iter().map(score_of).sum::<f64>() / total as f64
    };
    let mean_tool_calls = if total == 0 {
        0.0
    } else {
        results.iter().map(|r| r.tool_calls as f64).sum::<f64>() / total as f64
    };
    let mut kinds: Vec<String> = results
        .iter()
        .map(|r| r.kind.as_str().to_string())
        .collect();
    kinds.sort();
    kinds.dedup();
    let by_kind = kinds
        .iter()
        .map(|kind| {
            let subset: Vec<&EvalResult> =
                results.iter().filter(|r| r.kind.as_str() == kind).collect();
            let rate = subset.iter().filter(|r| r.passed).count() as f64 / subset.len() as f64;
            (kind.clone(), rate)
        })
        .collect();
    let mut failing: Vec<String> = results
        .iter()
        .filter(|r| !r.passed)
        .map(|r| r.case_id.clone())
        .collect();
    failing.sort();
    EvalSummary {
        schema_version: AGENT_EVAL_SCHEMA_VERSION,
        total_cases: total,
        passed_cases: passed,
        pass_rate: if total == 0 {
            0.0
        } else {
            passed as f64 / total as f64
        },
        mean_score,
        mean_tool_calls,
        by_kind,
        failing_case_ids: failing,
    }
}

/// Compare two runs: regression when pass rate drops beyond
/// tolerance (A14/A16 gate shape, D25).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EvalComparison {
    pub pass_rate_delta: f64,
    pub mean_score_delta: f64,
    pub is_regression: bool,
    pub newly_failing: Vec<String>,
    pub newly_passing: Vec<String>,
}

pub fn compare_eval(
    baseline: &[EvalResult],
    current: &[EvalResult],
    tolerance: f64,
) -> EvalComparison {
    let base = summarize_eval(baseline);
    let cur = summarize_eval(current);
    let mut newly_failing: Vec<String> = current
        .iter()
        .filter(|r| !r.passed)
        .filter(|r| baseline.iter().any(|b| b.case_id == r.case_id && b.passed))
        .map(|r| r.case_id.clone())
        .collect();
    let mut newly_passing: Vec<String> = current
        .iter()
        .filter(|r| r.passed)
        .filter(|r| baseline.iter().any(|b| b.case_id == r.case_id && !b.passed))
        .map(|r| r.case_id.clone())
        .collect();
    newly_failing.sort();
    newly_passing.sort();
    let pass_rate_delta = cur.pass_rate - base.pass_rate;
    EvalComparison {
        pass_rate_delta,
        mean_score_delta: cur.mean_score - base.mean_score,
        is_regression: pass_rate_delta < -tolerance.abs(),
        newly_failing,
        newly_passing,
    }
}

// ----------------------------------------------------------------
// A15: tool observability traces
// ----------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SpanStatus {
    Ok,
    Error,
    Cancelled,
    ApprovalPending,
}

/// One tool-call span (D02/D16): attributable (agent + task),
/// timed in ticks, with outcome and error code.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ToolSpan {
    pub span_id: String,
    pub parent_span_id: Option<String>,
    pub agent_id: String,
    pub task_id: Option<String>,
    pub tool: String,
    pub start_tick: u64,
    pub end_tick: u64,
    pub status: SpanStatus,
    pub error_code: Option<String>,
}

impl ToolSpan {
    pub fn duration_ticks(&self) -> u64 {
        self.end_tick.saturating_sub(self.start_tick)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TraceSummary {
    pub total_spans: usize,
    pub error_spans: usize,
    pub error_rate: f64,
    pub total_ticks: u64,
    /// Slowest tools by total ticks, descending (D12 budget
    /// evidence), ties by name.
    pub slowest_tools: Vec<(String, u64)>,
    /// Spans whose end precedes start or whose parent is
    /// missing — trace defects, reported not hidden.
    pub malformed_span_ids: Vec<String>,
}

pub fn summarize_trace(spans: &[ToolSpan]) -> TraceSummary {
    let total = spans.len();
    let errors = spans
        .iter()
        .filter(|s| s.status == SpanStatus::Error)
        .count();
    let mut malformed: Vec<String> = Vec::new();
    for span in spans {
        if span.end_tick < span.start_tick {
            malformed.push(span.span_id.clone());
        }
        if let Some(parent) = &span.parent_span_id {
            if !spans.iter().any(|s| &s.span_id == parent) {
                malformed.push(span.span_id.clone());
            }
        }
    }
    malformed.sort();
    malformed.dedup();
    let mut per_tool: Vec<(String, u64)> = Vec::new();
    for span in spans {
        match per_tool.iter_mut().find(|(name, _)| name == &span.tool) {
            Some((_, ticks)) => *ticks += span.duration_ticks(),
            None => per_tool.push((span.tool.clone(), span.duration_ticks())),
        }
    }
    per_tool.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    per_tool.truncate(5);
    TraceSummary {
        total_spans: total,
        error_spans: errors,
        error_rate: if total == 0 {
            0.0
        } else {
            errors as f64 / total as f64
        },
        total_ticks: spans.iter().map(|s| s.duration_ticks()).sum(),
        slowest_tools: per_tool,
        malformed_span_ids: malformed,
    }
}

// ----------------------------------------------------------------
// A17: asset licensing and provenance policy
// ----------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DistributionPolicy {
    /// Internal/private use only.
    Internal,
    /// Public release allowed (commercial or free).
    PublicRelease,
    /// Public + commercial monetization.
    Commercial,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AssetCandidate {
    pub asset_id: String,
    pub title: String,
    pub license_spdx: String,
    pub source_url: String,
    pub author: Option<String>,
    pub checksum_sha256: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LicenseVerdict {
    pub asset_id: String,
    pub allowed: bool,
    pub attribution_required: bool,
    pub reasons: Vec<String>,
}

/// License facts table (SPDX id -> (commercial ok, attribution
/// required, share-alike)). Unknown licenses fail closed.
fn license_facts(spdx: &str) -> Option<(bool, bool, bool)> {
    match spdx {
        "CC0-1.0" | "MIT" | "Apache-2.0" | "BSD-2-Clause" | "BSD-3-Clause" | "ISC" => {
            Some((true, spdx != "CC0-1.0", false))
        }
        "CC-BY-4.0" => Some((true, true, false)),
        "CC-BY-SA-4.0" => Some((true, true, true)),
        "CC-BY-NC-4.0" => Some((false, true, false)),
        "CC-BY-NC-SA-4.0" => Some((false, true, true)),
        "GPL-3.0-only" | "GPL-2.0-only" => Some((true, true, true)),
        "LicenseRef-Proprietary" => Some((false, true, false)),
        _ => None,
    }
}

/// Judge an asset candidate against distribution policy
/// (A17 core, D14/D43/D44): license known, commercial terms,
/// attribution satisfiable (author present when required),
/// provenance present (source + checksum for public use).
pub fn judge_asset(asset: &AssetCandidate, policy: DistributionPolicy) -> LicenseVerdict {
    let mut reasons = Vec::new();
    let mut allowed = true;
    let mut attribution_required = false;
    match license_facts(&asset.license_spdx) {
        None => {
            allowed = false;
            reasons.push(format!(
                "unknown license '{}' fails closed",
                asset.license_spdx
            ));
        }
        Some((commercial_ok, attribution, share_alike)) => {
            attribution_required = attribution;
            if policy == DistributionPolicy::Commercial && !commercial_ok {
                allowed = false;
                reasons.push(format!(
                    "license {} does not allow commercial use",
                    asset.license_spdx
                ));
            }
            if share_alike && policy != DistributionPolicy::Internal {
                reasons.push(format!(
                    "license {} is share-alike: derivative must carry the same license",
                    asset.license_spdx
                ));
            }
            if attribution && asset.author.as_deref().unwrap_or("").trim().is_empty() {
                allowed = false;
                reasons.push("attribution required but author is unknown".to_string());
            }
        }
    }
    if asset.source_url.trim().is_empty() {
        allowed = false;
        reasons.push("no source recorded (provenance required)".to_string());
    }
    if policy != DistributionPolicy::Internal {
        match &asset.checksum_sha256 {
            Some(sum) if sum.len() == 64 && sum.bytes().all(|b| b.is_ascii_hexdigit()) => {}
            _ => {
                allowed = false;
                reasons.push("public use requires a recorded SHA-256 checksum".to_string());
            }
        }
    }
    if allowed && reasons.is_empty() {
        reasons.push("license and provenance satisfy policy".to_string());
    }
    LicenseVerdict {
        asset_id: asset.asset_id.clone(),
        allowed,
        attribution_required,
        reasons,
    }
}

// ----------------------------------------------------------------
// A19: handoff generation and rubric
// ----------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HandoffState {
    pub goal: String,
    pub done: Vec<String>,
    pub in_progress: Vec<String>,
    pub next_steps: Vec<String>,
    pub decisions: Vec<String>,
    pub blockers: Vec<String>,
    pub artifacts: Vec<String>,
    pub verification: Vec<String>,
}

/// Render a resume-ready handoff document (A19 core, D26).
/// Sections always appear, even when empty ("none recorded"),
/// so a reader can tell absence of work from absence of notes.
pub fn render_handoff(state: &HandoffState) -> String {
    let section = |title: &str, items: &[String]| -> String {
        let mut out = format!("## {title}\n");
        if items.is_empty() {
            out.push_str("- none recorded\n");
        } else {
            for item in items {
                out.push_str(&format!("- {item}\n"));
            }
        }
        out.push('\n');
        out
    };
    let mut doc = format!("# Handoff\n\nGoal: {}\n\n", state.goal);
    doc.push_str(&section("Done", &state.done));
    doc.push_str(&section("In progress", &state.in_progress));
    doc.push_str(&section("Next steps", &state.next_steps));
    doc.push_str(&section("Decisions", &state.decisions));
    doc.push_str(&section("Blockers", &state.blockers));
    doc.push_str(&section("Artifacts", &state.artifacts));
    doc.push_str(&section("Verification", &state.verification));
    doc
}

/// Handoff completeness rubric (A19): 0..=1 over the sections a
/// resumer needs, with the missing ones named.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HandoffScore {
    pub score: f64,
    pub missing: Vec<String>,
    pub resumable: bool,
}

pub fn score_handoff(state: &HandoffState) -> HandoffScore {
    let checks: [(&str, bool); 7] = [
        ("goal", !state.goal.trim().is_empty()),
        ("done", !state.done.is_empty()),
        ("next_steps", !state.next_steps.is_empty()),
        ("decisions", !state.decisions.is_empty()),
        ("artifacts", !state.artifacts.is_empty()),
        ("verification", !state.verification.is_empty()),
        (
            "blockers_or_none",
            // Blockers section counts when explicitly filled;
            // empty is ambiguous, so it never earns the point
            // silently — write "none" to claim it.
            state.blockers.iter().any(|b| !b.trim().is_empty()),
        ),
    ];
    let earned = checks.iter().filter(|(_, ok)| *ok).count();
    let missing: Vec<String> = checks
        .iter()
        .filter(|(_, ok)| !ok)
        .map(|(name, _)| name.to_string())
        .collect();
    let score = earned as f64 / checks.len() as f64;
    HandoffScore {
        score,
        missing,
        resumable: score >= 0.7 && !state.next_steps.is_empty(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn result(id: &str, kind: EvalTaskKind, passed: bool) -> EvalResult {
        EvalResult {
            case_id: id.to_string(),
            kind,
            score: if passed { 1.0 } else { 0.2 },
            passed,
            tool_calls: 3,
            duration_ticks: 10,
        }
    }

    #[test]
    fn eval_summary_and_comparison() {
        let baseline = vec![
            result("c1", EvalTaskKind::Routing, true),
            result("c2", EvalTaskKind::SafetyDefense, true),
        ];
        let current = vec![
            result("c1", EvalTaskKind::Routing, true),
            result("c2", EvalTaskKind::SafetyDefense, false),
        ];
        let summary = summarize_eval(&current);
        assert_eq!(summary.pass_rate, 0.5);
        assert_eq!(summary.failing_case_ids, vec!["c2".to_string()]);
        let comparison = compare_eval(&baseline, &current, 0.05);
        assert!(comparison.is_regression);
        assert_eq!(comparison.newly_failing, vec!["c2".to_string()]);
    }

    #[test]
    fn eval_non_finite_scores_drag_mean() {
        let mut bad = result("c1", EvalTaskKind::Routing, false);
        bad.score = f64::NAN;
        let summary = summarize_eval(&[bad]);
        assert_eq!(summary.mean_score, 0.0);
    }

    #[test]
    fn trace_summary_flags_malformed() {
        let spans = vec![
            ToolSpan {
                span_id: "s1".to_string(),
                parent_span_id: None,
                agent_id: "a1".to_string(),
                task_id: None,
                tool: "project_state".to_string(),
                start_tick: 0,
                end_tick: 10,
                status: SpanStatus::Ok,
                error_code: None,
            },
            ToolSpan {
                span_id: "s2".to_string(),
                parent_span_id: Some("ghost".to_string()),
                agent_id: "a1".to_string(),
                task_id: None,
                tool: "render".to_string(),
                start_tick: 20,
                end_tick: 5,
                status: SpanStatus::Error,
                error_code: Some("render_failed".to_string()),
            },
        ];
        let summary = summarize_trace(&spans);
        assert_eq!(summary.error_spans, 1);
        assert_eq!(summary.malformed_span_ids, vec!["s2".to_string()]);
        assert_eq!(summary.slowest_tools[0].0, "project_state");
    }

    fn asset(license: &str) -> AssetCandidate {
        AssetCandidate {
            asset_id: "asset-1".to_string(),
            title: "Forest texture".to_string(),
            license_spdx: license.to_string(),
            source_url: "https://example.invalid/texture".to_string(),
            author: Some("A. Artist".to_string()),
            checksum_sha256: Some("b".repeat(64)),
        }
    }

    #[test]
    fn license_policy() {
        assert!(judge_asset(&asset("CC0-1.0"), DistributionPolicy::Commercial).allowed);
        let nc = judge_asset(&asset("CC-BY-NC-4.0"), DistributionPolicy::Commercial);
        assert!(!nc.allowed);
        assert!(judge_asset(&asset("CC-BY-NC-4.0"), DistributionPolicy::Internal).allowed);
        let unknown = judge_asset(&asset("LicenseRef-Mystery"), DistributionPolicy::Internal);
        assert!(!unknown.allowed);
        let mut no_author = asset("CC-BY-4.0");
        no_author.author = None;
        assert!(!judge_asset(&no_author, DistributionPolicy::PublicRelease).allowed);
        let mut no_checksum = asset("MIT");
        no_checksum.checksum_sha256 = None;
        assert!(!judge_asset(&no_checksum, DistributionPolicy::PublicRelease).allowed);
        assert!(judge_asset(&no_checksum, DistributionPolicy::Internal).allowed);
    }

    #[test]
    fn handoff_render_and_score() {
        let state = HandoffState {
            goal: "fox short".to_string(),
            done: vec!["scene layout".to_string()],
            in_progress: vec!["animation".to_string()],
            next_steps: vec!["preview review".to_string()],
            decisions: vec!["9:16 vertical".to_string()],
            blockers: vec!["none".to_string()],
            artifacts: vec!["projects/fox".to_string()],
            verification: vec!["preview critique accepted".to_string()],
        };
        let doc = render_handoff(&state);
        assert!(doc.contains("Goal: fox short"));
        assert!(doc.contains("## Next steps"));
        let score = score_handoff(&state);
        assert_eq!(score.score, 1.0);
        assert!(score.resumable);
        let empty = HandoffState {
            goal: String::new(),
            done: Vec::new(),
            in_progress: Vec::new(),
            next_steps: Vec::new(),
            decisions: Vec::new(),
            blockers: Vec::new(),
            artifacts: Vec::new(),
            verification: Vec::new(),
        };
        assert!(!score_handoff(&empty).resumable);
        assert!(render_handoff(&empty).contains("none recorded"));
    }
}
