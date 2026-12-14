//! H11 Licensing/business + H12 Benchmarking/showcases +
//! H19 Adoption metrics + H20 Long-horizon research:
//! license-boundary matrix, benchmark claim verification,
//! task-success metric definitions and bounded research
//! portfolio rules. Complements `trust_license` /
//! `trust_metrics` / `trust_governance` with the boundary
//! and portfolio registers. Invariants: the MIT core is
//! never gated, no payment/hosting is claimed, no metric
//! is invented — supplied numbers are judged, not made.

use serde::{Deserialize, Serialize};

// ---------- H11: licensing boundary matrix ----------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Offering {
    OpenCore,
    CommercialAddon,
    Hosted,
    TemplateAsset,
    PluginPackage,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LicenseRow {
    pub offering: Offering,
    pub license: String,
    pub gated: bool,
    pub attribution_required: bool,
    pub redistribution_allowed: bool,
}

pub fn license_matrix_problems(rows: &[LicenseRow]) -> Vec<String> {
    let mut p = Vec::new();
    for row in rows {
        if row.license.trim().is_empty() {
            p.push(format!("{:?} row has no license", row.offering));
        }
        if row.offering == Offering::OpenCore && row.gated {
            p.push("open core must never be gated".into());
        }
        if row.offering == Offering::OpenCore && !row.redistribution_allowed {
            p.push("open core must allow redistribution".into());
        }
        let upper = row.license.to_ascii_uppercase();
        if (upper.contains("GPL") || upper.contains("AGPL"))
            && row.offering == Offering::CommercialAddon
        {
            p.push("copyleft license on a commercial addon needs legal review".into());
        }
    }
    for offering in [
        Offering::OpenCore,
        Offering::TemplateAsset,
        Offering::PluginPackage,
    ] {
        if !rows.iter().any(|r| r.offering == offering) {
            p.push(format!("license matrix missing {offering:?}"));
        }
    }
    p
}

/// Attribution bundle completeness for shipped assets.
pub fn attribution_problems(required: &[String], shipped: &[String]) -> Vec<String> {
    required
        .iter()
        .filter(|r| !shipped.contains(r))
        .map(|r| format!("missing attribution for {r}"))
        .collect()
}

// ---------- H12: benchmark claims ----------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BenchmarkClaim {
    pub id: String,
    pub statement: String,
    pub scene: String,
    pub hardware: String,
    pub runs: usize,
    pub median_ms: Option<f64>,
    pub spread_ratio: Option<f64>,
    pub compared_against: Option<String>,
    pub reproducible_command: Option<String>,
}

/// A claim is earned only with a named scene/hardware,
/// enough runs, low spread and a reproducible command.
/// Comparison claims must name the other side and its
/// configuration honestly (tradeoffs, RM-1991).
pub fn benchmark_claim_problems(c: &BenchmarkClaim) -> Vec<String> {
    let mut p = Vec::new();
    if c.scene.trim().is_empty() || c.hardware.trim().is_empty() {
        p.push(format!("{}: claim without scene/hardware", c.id));
    }
    if c.runs < 5 {
        p.push(format!("{}: only {} runs", c.id, c.runs));
    }
    match c.median_ms {
        Some(ms) if ms > 0.0 && ms.is_finite() => {}
        _ => p.push(format!("{}: no valid median", c.id)),
    }
    match c.spread_ratio {
        Some(s) if s <= 0.25 => {}
        Some(_) => p.push(format!("{}: run spread too wide to claim", c.id)),
        None => p.push(format!("{}: spread unreported", c.id)),
    }
    if c.reproducible_command.is_none() {
        p.push(format!("{}: no reproducible command", c.id));
    }
    let lower = c.statement.to_ascii_lowercase();
    if (lower.contains("faster than") || lower.contains("vs")) && c.compared_against.is_none() {
        p.push(format!(
            "{}: comparison claim without the other side named",
            c.id
        ));
    }
    if lower.contains("fastest") || lower.contains("best") {
        p.push(format!("{}: superlative claims are refused", c.id));
    }
    p
}

pub fn median(samples: &[f64]) -> Option<f64> {
    if samples.is_empty() || samples.iter().any(|s| !s.is_finite()) {
        return None;
    }
    let mut sorted = samples.to_vec();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let mid = sorted.len() / 2;
    if sorted.len() % 2 == 1 {
        Some(sorted[mid])
    } else {
        Some((sorted[mid - 1] + sorted[mid]) / 2.0)
    }
}

// ---------- H19: adoption metrics ----------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum AdoptionMetric {
    TimeToFirstRender,
    AgentTaskSuccess,
    CrashFreeSessions,
    TemplateCompletion,
    Downloads,
    Stars,
}

impl AdoptionMetric {
    pub fn is_vanity(self) -> bool {
        matches!(self, Self::Downloads | Self::Stars)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MetricReport {
    pub metric: AdoptionMetric,
    pub successes: u64,
    pub attempts: u64,
    pub window_days: u32,
    pub opt_in_only: bool,
    pub headline: bool,
}

pub const MIN_ADOPTION_SAMPLE: u64 = 30;

pub fn metric_problems(m: &MetricReport) -> Vec<String> {
    let mut p = Vec::new();
    if m.headline && m.metric.is_vanity() {
        p.push("vanity metric cannot headline adoption".into());
    }
    if m.attempts == 0 || m.successes > m.attempts {
        p.push("metric counts are impossible".into());
    }
    if m.attempts < MIN_ADOPTION_SAMPLE && m.headline {
        p.push("headline rate below minimum sample".into());
    }
    if !m.opt_in_only {
        p.push("adoption data must be opt-in only".into());
    }
    if m.window_days == 0 {
        p.push("metric window is zero days".into());
    }
    p
}

pub fn success_rate(m: &MetricReport) -> Option<f64> {
    if m.attempts < MIN_ADOPTION_SAMPLE || m.successes > m.attempts {
        return None;
    }
    Some(m.successes as f64 / m.attempts as f64)
}

// ---------- H20: research portfolio ----------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ResearchDecision {
    Continue,
    Ship,
    Kill,
    Park,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Experiment {
    pub id: String,
    pub hypothesis: String,
    pub metric: String,
    pub budget_days: u32,
    pub spent_days: u32,
    pub exit_criteria: String,
    pub target_met: Option<bool>,
    pub decision: Option<ResearchDecision>,
}

pub fn experiment_problems(e: &Experiment) -> Vec<String> {
    let mut p = Vec::new();
    if e.hypothesis.trim().is_empty() || e.metric.trim().is_empty() {
        p.push(format!("{}: experiment without hypothesis/metric", e.id));
    }
    if e.budget_days == 0 || e.exit_criteria.trim().is_empty() {
        p.push(format!(
            "{}: unbounded experiment (no budget/exit criteria)",
            e.id
        ));
    }
    if e.spent_days >= e.budget_days && e.decision.is_none() {
        p.push(format!("{}: budget spent without a decision", e.id));
    }
    if e.decision == Some(ResearchDecision::Ship) && e.target_met != Some(true) {
        p.push(format!("{}: ship decision without target met", e.id));
    }
    p
}

/// Deterministic decision suggestion: target met ships,
/// budget spent kills, otherwise continue. A human may
/// override; the override belongs in the decision log.
pub fn suggested_decision(e: &Experiment) -> ResearchDecision {
    if e.target_met == Some(true) {
        ResearchDecision::Ship
    } else if e.spent_days >= e.budget_days {
        ResearchDecision::Kill
    } else {
        ResearchDecision::Continue
    }
}

pub fn portfolio_problems(experiments: &[Experiment], max_active: usize) -> Vec<String> {
    let mut p = Vec::new();
    let active = experiments
        .iter()
        .filter(|e| matches!(e.decision, None | Some(ResearchDecision::Continue)))
        .count();
    if active > max_active {
        p.push(format!(
            "{active} active experiments exceed portfolio cap {max_active}"
        ));
    }
    for e in experiments {
        p.extend(experiment_problems(e));
    }
    p
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn core_never_gated() {
        let rows = vec![LicenseRow {
            offering: Offering::OpenCore,
            license: "MIT".into(),
            gated: true,
            attribution_required: true,
            redistribution_allowed: true,
        }];
        assert!(license_matrix_problems(&rows)
            .iter()
            .any(|p| p.contains("never be gated")));
    }

    #[test]
    fn benchmark_claim_rules() {
        let c = BenchmarkClaim {
            id: "b1".into(),
            statement: "fastest renderer".into(),
            scene: "".into(),
            hardware: "".into(),
            runs: 2,
            median_ms: None,
            spread_ratio: None,
            compared_against: None,
            reproducible_command: None,
        };
        assert!(benchmark_claim_problems(&c).len() >= 6);
        assert_eq!(median(&[3.0, 1.0, 2.0]), Some(2.0));
        assert_eq!(median(&[1.0, 3.0]), Some(2.0));
        assert_eq!(median(&[]), None);
    }

    #[test]
    fn vanity_cannot_headline() {
        let m = MetricReport {
            metric: AdoptionMetric::Downloads,
            successes: 10,
            attempts: 10,
            window_days: 30,
            opt_in_only: true,
            headline: true,
        };
        assert_eq!(metric_problems(&m).len(), 2);
        assert!(success_rate(&m).is_none());
    }

    #[test]
    fn research_decisions() {
        let mut e = Experiment {
            id: "r1".into(),
            hypothesis: "h".into(),
            metric: "ms".into(),
            budget_days: 10,
            spent_days: 10,
            exit_criteria: "ship or kill".into(),
            target_met: Some(false),
            decision: None,
        };
        assert_eq!(suggested_decision(&e), ResearchDecision::Kill);
        assert_eq!(experiment_problems(&e).len(), 1);
        e.target_met = Some(true);
        assert_eq!(suggested_decision(&e), ResearchDecision::Ship);
    }
}
