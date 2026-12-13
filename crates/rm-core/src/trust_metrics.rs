//! Trust pack (Plan 3 domain H, H12 benchmarking &
//! showcases / H19 adoption metrics / H14 migration
//! evidence): metric-definition validation (task success,
//! not vanity), benchmark statistics and claim
//! verification, showcase-claim honesty checks,
//! k-anonymous aggregate rollups and migration comparison
//! scoring. Pure logic over supplied measurements — this
//! module measures nothing and invents no numbers.
//!
//! Complement, not duplicate: product slice wrote metric
//! definitions and showcase honesty *docs* (RM-9576/9598/
//! 9599, RM-9926/9949), security slice modelled the
//! determinism matrix (H12 x D11/D23). This module is the
//! evaluable check: given runs and a claim, is the claim
//! earned?

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum MetricKind {
    /// Did the user finish the job? The only kind that
    /// belongs on an adoption dashboard headline.
    TaskSuccess,
    Retention,
    Performance,
    /// Downloads, stars, page views: context, never proof.
    Vanity,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MetricDef {
    pub id: String,
    pub kind: MetricKind,
    pub numerator: String,
    pub denominator: Option<String>,
    pub window_days: u32,
}

impl MetricDef {
    pub fn problems(&self) -> Vec<String> {
        let mut problems = Vec::new();
        if self.id.trim().is_empty() {
            problems.push("metric has no id".to_string());
        }
        if self.numerator.trim().is_empty() {
            problems.push(format!("{}: numerator not defined", self.id));
        }
        if self.kind == MetricKind::TaskSuccess && self.denominator.is_none() {
            problems.push(format!(
                "{}: task-success metric needs a denominator (attempts)",
                self.id
            ));
        }
        if self.window_days == 0 {
            problems.push(format!("{}: zero-day window", self.id));
        }
        problems
    }

    pub fn dashboard_headline_eligible(&self) -> bool {
        self.kind != MetricKind::Vanity && self.problems().is_empty()
    }
}

/// Minimum attempts before a task-success rate may be
/// reported as a rate rather than "insufficient data".
pub const MIN_RATE_SAMPLE: u64 = 30;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Rate {
    pub value: f64,
    pub successes: u64,
    pub attempts: u64,
    pub sufficient_sample: bool,
}

pub fn task_success_rate(successes: u64, attempts: u64) -> Option<Rate> {
    if attempts == 0 || successes > attempts {
        return None;
    }
    Some(Rate {
        value: successes as f64 / attempts as f64,
        successes,
        attempts,
        sufficient_sample: attempts >= MIN_RATE_SAMPLE,
    })
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BenchmarkRun {
    pub name: String,
    /// Hardware/driver/OS fingerprint; runs from different
    /// environments are not comparable and must not be pooled.
    pub environment: String,
    pub seed: u64,
    pub samples: Vec<f64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SampleStats {
    pub count: usize,
    pub mean: f64,
    pub median: f64,
    pub p95: f64,
    /// std-dev / mean; high variation = unreliable claim base.
    pub coefficient_of_variation: f64,
}

pub fn sample_stats(samples: &[f64]) -> Option<SampleStats> {
    if samples.is_empty() || samples.iter().any(|s| !s.is_finite()) {
        return None;
    }
    let mut sorted = samples.to_vec();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let count = sorted.len();
    let mean = sorted.iter().sum::<f64>() / count as f64;
    let median = if count % 2 == 1 {
        sorted[count / 2]
    } else {
        (sorted[count / 2 - 1] + sorted[count / 2]) / 2.0
    };
    let p95_index = ((count as f64 * 0.95).ceil() as usize).clamp(1, count) - 1;
    let variance = sorted.iter().map(|s| (s - mean).powi(2)).sum::<f64>() / count as f64;
    let coefficient_of_variation = if mean == 0.0 {
        f64::INFINITY
    } else {
        variance.sqrt() / mean.abs()
    };
    Some(SampleStats {
        count,
        mean,
        median,
        p95: sorted[p95_index],
        coefficient_of_variation,
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Direction {
    LowerBetter,
    HigherBetter,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BenchmarkClaim {
    pub metric: String,
    pub claimed_value: f64,
    pub tolerance_percent: f64,
    pub direction: Direction,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ClaimVerdict {
    Verified,
    /// Not enough trustworthy evidence either way.
    Unverified,
    Refuted,
}

/// Minimum independent runs (distinct seeds) behind a
/// public benchmark claim.
pub const MIN_CLAIM_RUNS: usize = 3;
/// Maximum coefficient of variation for a claim base.
pub const MAX_CLAIM_CV: f64 = 0.10;

/// Verify a public claim against runs. Mixed environments,
/// too few runs, repeated seeds or noisy samples yield
/// `Unverified` — never a charitable `Verified`.
pub fn verify_claim(claim: &BenchmarkClaim, runs: &[BenchmarkRun]) -> ClaimVerdict {
    if runs.len() < MIN_CLAIM_RUNS {
        return ClaimVerdict::Unverified;
    }
    let environment = &runs[0].environment;
    if runs.iter().any(|run| &run.environment != environment) {
        return ClaimVerdict::Unverified;
    }
    let mut seeds: Vec<u64> = runs.iter().map(|run| run.seed).collect();
    seeds.sort_unstable();
    seeds.dedup();
    if seeds.len() < MIN_CLAIM_RUNS {
        return ClaimVerdict::Unverified;
    }
    let pooled: Vec<f64> = runs
        .iter()
        .flat_map(|run| run.samples.iter().copied())
        .collect();
    let Some(stats) = sample_stats(&pooled) else {
        return ClaimVerdict::Unverified;
    };
    if stats.coefficient_of_variation > MAX_CLAIM_CV {
        return ClaimVerdict::Unverified;
    }
    let tolerance = claim.claimed_value.abs() * claim.tolerance_percent / 100.0;
    let within = match claim.direction {
        // Claim "renders in 10s": measured mean must not
        // exceed claim + tolerance.
        Direction::LowerBetter => stats.mean <= claim.claimed_value + tolerance,
        Direction::HigherBetter => stats.mean >= claim.claimed_value - tolerance,
    };
    if within {
        ClaimVerdict::Verified
    } else {
        ClaimVerdict::Refuted
    }
}

/// Superlatives that require attached evidence in any
/// showcase/marketing text.
pub const SUPERLATIVE_MARKERS: &[&str] = &[
    "fastest",
    "best-in-class",
    "pixar-quality",
    "studio-quality",
    "production-proven",
    "industry-leading",
];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShowcaseClaim {
    pub text: String,
    pub evidence_ref: Option<String>,
    pub measured: bool,
}

pub fn showcase_problems(claim: &ShowcaseClaim) -> Vec<String> {
    let mut problems = Vec::new();
    let lowered = claim.text.to_ascii_lowercase();
    for marker in SUPERLATIVE_MARKERS {
        if lowered.contains(marker)
            && claim
                .evidence_ref
                .as_deref()
                .is_none_or(|e| e.trim().is_empty())
        {
            problems.push(format!(
                "superlative '{marker}' without an evidence reference"
            ));
        }
    }
    if claim.measured
        && claim
            .evidence_ref
            .as_deref()
            .is_none_or(|e| e.trim().is_empty())
    {
        problems.push("claim says 'measured' but cites no measurement".to_string());
    }
    problems
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AggregateRollup {
    pub published: BTreeMap<String, u64>,
    pub suppressed_buckets: usize,
    pub published_total: u64,
}

/// k-anonymous rollup: buckets smaller than `k` are
/// suppressed (counted, not published), so aggregate
/// telemetry cannot single out a tiny cohort.
pub fn aggregate_rollup(buckets: &BTreeMap<String, u64>, k: u64) -> AggregateRollup {
    let mut published = BTreeMap::new();
    let mut suppressed_buckets = 0usize;
    let mut published_total = 0u64;
    for (bucket, count) in buckets {
        if *count >= k {
            published.insert(bucket.clone(), *count);
            published_total += count;
        } else {
            suppressed_buckets += 1;
        }
    }
    AggregateRollup {
        published,
        suppressed_buckets,
        published_total,
    }
}

/// Migration comparison (H14): how a migrated project
/// scored against its source, per checked property.
/// `losses` must be named — a migration that silently
/// drops features is a failed migration with good PR.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MigrationReport {
    pub source_tool: String,
    pub properties_checked: u32,
    pub properties_matched: u32,
    pub losses: Vec<String>,
    pub reversible: bool,
}

impl MigrationReport {
    pub fn problems(&self) -> Vec<String> {
        let mut problems = Vec::new();
        if self.properties_checked == 0 {
            problems.push("migration checked no properties".to_string());
        }
        if self.properties_matched > self.properties_checked {
            problems.push("matched exceeds checked".to_string());
        }
        let unmatched =
            self.properties_checked - self.properties_matched.min(self.properties_checked);
        if unmatched > 0 && self.losses.is_empty() {
            problems.push(format!(
                "{unmatched} propert(ies) unmatched but no losses named"
            ));
        }
        if !self.reversible {
            problems.push("migration is not reversible".to_string());
        }
        problems
    }

    pub fn fidelity_percent(&self) -> Option<f64> {
        if self.properties_checked == 0 {
            return None;
        }
        Some(
            f64::from(self.properties_matched.min(self.properties_checked)) * 100.0
                / f64::from(self.properties_checked),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(seed: u64, samples: Vec<f64>) -> BenchmarkRun {
        BenchmarkRun {
            name: "fox-render".into(),
            environment: "vega7-linux".into(),
            seed,
            samples,
        }
    }

    #[test]
    fn metric_definition_rules() {
        let good = MetricDef {
            id: "first-render-success".into(),
            kind: MetricKind::TaskSuccess,
            numerator: "users completing first render".into(),
            denominator: Some("users attempting first render".into()),
            window_days: 28,
        };
        assert!(good.dashboard_headline_eligible());
        let vanity = MetricDef {
            kind: MetricKind::Vanity,
            ..good.clone()
        };
        assert!(!vanity.dashboard_headline_eligible());
        let no_denominator = MetricDef {
            denominator: None,
            ..good
        };
        assert_eq!(no_denominator.problems().len(), 1);
    }

    #[test]
    fn task_success_rate_sample_adequacy() {
        let rate = task_success_rate(27, 30).unwrap();
        assert!(rate.sufficient_sample);
        assert!((rate.value - 0.9).abs() < 1e-9);
        assert!(!task_success_rate(3, 3).unwrap().sufficient_sample);
        assert!(task_success_rate(0, 0).is_none());
        assert!(task_success_rate(5, 4).is_none());
    }

    #[test]
    fn sample_statistics() {
        let stats = sample_stats(&[1.0, 2.0, 3.0, 4.0, 100.0]).unwrap();
        assert_eq!(stats.median, 3.0);
        assert_eq!(stats.p95, 100.0);
        assert!(stats.coefficient_of_variation > MAX_CLAIM_CV);
        assert!(sample_stats(&[]).is_none());
        assert!(sample_stats(&[f64::NAN]).is_none());
    }

    #[test]
    fn claim_verification_discipline() {
        let claim = BenchmarkClaim {
            metric: "render-seconds".into(),
            claimed_value: 10.0,
            tolerance_percent: 10.0,
            direction: Direction::LowerBetter,
        };
        let runs = vec![
            run(1, vec![9.8, 10.1]),
            run(2, vec![10.0, 9.9]),
            run(3, vec![10.2, 10.0]),
        ];
        assert_eq!(verify_claim(&claim, &runs), ClaimVerdict::Verified);
        assert_eq!(verify_claim(&claim, &runs[..2]), ClaimVerdict::Unverified);
        let mut mixed = runs.clone();
        mixed[2].environment = "other-machine".into();
        assert_eq!(verify_claim(&claim, &mixed), ClaimVerdict::Unverified);
        let slow = vec![run(1, vec![20.0]), run(2, vec![20.1]), run(3, vec![19.9])];
        assert_eq!(verify_claim(&claim, &slow), ClaimVerdict::Refuted);
    }

    #[test]
    fn showcase_superlatives_need_evidence() {
        let bare = ShowcaseClaim {
            text: "The fastest stickman renderer".into(),
            evidence_ref: None,
            measured: false,
        };
        assert_eq!(showcase_problems(&bare).len(), 1);
        let backed = ShowcaseClaim {
            evidence_ref: Some("bench/fox-render.json".into()),
            measured: true,
            ..bare
        };
        assert!(showcase_problems(&backed).is_empty());
    }

    #[test]
    fn aggregate_rollup_suppresses_small_buckets() {
        let buckets = BTreeMap::from([
            ("linux".to_string(), 120u64),
            ("windows".to_string(), 80u64),
            ("rare-os".to_string(), 2u64),
        ]);
        let rollup = aggregate_rollup(&buckets, 5);
        assert_eq!(rollup.published.len(), 2);
        assert_eq!(rollup.suppressed_buckets, 1);
        assert_eq!(rollup.published_total, 200);
    }

    #[test]
    fn migration_report_names_losses() {
        let report = MigrationReport {
            source_tool: "three.js".into(),
            properties_checked: 40,
            properties_matched: 38,
            losses: vec!["custom shader chunk".into()],
            reversible: true,
        };
        assert!(report.problems().is_empty());
        assert_eq!(report.fidelity_percent(), Some(95.0));
        let silent = MigrationReport {
            losses: vec![],
            reversible: false,
            ..report
        };
        assert_eq!(silent.problems().len(), 2);
    }
}
