//! Frame-time statistics, per-phase profiling records, benchmark
//! results, regression detection, and evidence discipline
//! (Plan 2 WS17: RM-1802 data model, RM-1803, RM-1804 records,
//! RM-1827, RM-1828, RM-1839, RM-1840, RM-1848, RM-1850;
//! Plan 3 cells C19/F20 x D12/D16/D21/D25/D49).
//!
//! RM-1850 law, encoded: a performance claim without a recorded
//! measurement (machine, adapter, sample count) is rejected by
//! [`BaselineRecord::validate`]. Nothing here fabricates numbers.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// RM-1828: frame-time percentiles, not just averages.
#[derive(Debug, Clone, PartialEq)]
pub struct FrameTimeStats {
    samples_ms: Vec<f64>,
    capacity: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct PercentileSummary {
    pub count: usize,
    pub min_ms: f64,
    pub mean_ms: f64,
    pub p50_ms: f64,
    pub p90_ms: f64,
    pub p95_ms: f64,
    pub p99_ms: f64,
    pub max_ms: f64,
    /// Frames slower than 2x the p50 (visible hitches).
    pub hitch_count: usize,
}

impl FrameTimeStats {
    pub fn new(capacity: usize) -> Self {
        FrameTimeStats {
            samples_ms: Vec::new(),
            capacity: capacity.max(1),
        }
    }
    pub fn push(&mut self, frame_ms: f64) {
        if !frame_ms.is_finite() || frame_ms < 0.0 {
            return;
        }
        if self.samples_ms.len() == self.capacity {
            self.samples_ms.remove(0);
        }
        self.samples_ms.push(frame_ms);
    }
    pub fn len(&self) -> usize {
        self.samples_ms.len()
    }
    pub fn is_empty(&self) -> bool {
        self.samples_ms.is_empty()
    }
    /// Nearest-rank percentile in [0, 100]; `None` when empty.
    pub fn percentile(&self, p: f64) -> Option<f64> {
        if self.samples_ms.is_empty() {
            return None;
        }
        let mut sorted = self.samples_ms.clone();
        sorted.sort_by(|a, b| a.total_cmp(b));
        Some(percentile_sorted(&sorted, p))
    }
    pub fn summary(&self) -> Option<PercentileSummary> {
        if self.samples_ms.is_empty() {
            return None;
        }
        let mut sorted = self.samples_ms.clone();
        sorted.sort_by(|a, b| a.total_cmp(b));
        let mean = sorted.iter().sum::<f64>() / sorted.len() as f64;
        let p50 = percentile_sorted(&sorted, 50.0);
        Some(PercentileSummary {
            count: sorted.len(),
            min_ms: sorted[0],
            mean_ms: mean,
            p50_ms: p50,
            p90_ms: percentile_sorted(&sorted, 90.0),
            p95_ms: percentile_sorted(&sorted, 95.0),
            p99_ms: percentile_sorted(&sorted, 99.0),
            max_ms: sorted[sorted.len() - 1],
            hitch_count: sorted.iter().filter(|&&s| s > p50 * 2.0).count(),
        })
    }
    /// Fraction of frames at or under `budget_ms` (e.g. 16.7).
    pub fn within_budget_fraction(&self, budget_ms: f64) -> f64 {
        if self.samples_ms.is_empty() {
            return 0.0;
        }
        let ok = self.samples_ms.iter().filter(|&&s| s <= budget_ms).count();
        ok as f64 / self.samples_ms.len() as f64
    }
}

fn percentile_sorted(sorted: &[f64], p: f64) -> f64 {
    let p = p.clamp(0.0, 100.0);
    if sorted.len() == 1 {
        return sorted[0];
    }
    // Linear interpolation between closest ranks (numpy 'linear').
    let rank = p / 100.0 * (sorted.len() - 1) as f64;
    let lo = rank.floor() as usize;
    let hi = rank.ceil() as usize;
    if lo == hi {
        return sorted[lo];
    }
    let frac = rank - lo as f64;
    sorted[lo] * (1.0 - frac) + sorted[hi] * frac
}

/// Fixed-bucket histogram for frame times (log-spaced edges, ms).
#[derive(Debug, Clone, PartialEq)]
pub struct FrameHistogram {
    pub edges_ms: Vec<f64>,
    pub counts: Vec<u64>,
    pub overflow: u64,
}

impl FrameHistogram {
    pub fn standard() -> Self {
        let edges = vec![4.0, 8.0, 12.0, 16.7, 25.0, 33.3, 50.0, 100.0];
        FrameHistogram {
            counts: vec![0; edges.len()],
            edges_ms: edges,
            overflow: 0,
        }
    }
    pub fn record(&mut self, frame_ms: f64) {
        if !frame_ms.is_finite() || frame_ms < 0.0 {
            return;
        }
        match self.edges_ms.iter().position(|&e| frame_ms <= e) {
            Some(i) => self.counts[i] += 1,
            None => self.overflow += 1,
        }
    }
    pub fn total(&self) -> u64 {
        self.counts.iter().sum::<u64>() + self.overflow
    }
}

/// RM-1803: per-phase CPU/GPU breakdown for one frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum ProfilePhase {
    Script,
    Animation,
    Physics,
    SceneEval,
    Culling,
    DrawPrep,
    GpuShadow,
    GpuOpaque,
    GpuTransparent,
    GpuPost,
    Present,
    Other,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PhaseBreakdown {
    pub phases_ms: BTreeMap<ProfilePhase, f64>,
}

impl PhaseBreakdown {
    pub fn new() -> Self {
        PhaseBreakdown {
            phases_ms: BTreeMap::new(),
        }
    }
    pub fn add(&mut self, phase: ProfilePhase, ms: f64) {
        if ms.is_finite() && ms >= 0.0 {
            *self.phases_ms.entry(phase).or_insert(0.0) += ms;
        }
    }
    pub fn total_ms(&self) -> f64 {
        self.phases_ms.values().sum()
    }
    /// Phases sorted slowest-first — the optimization backlog seed
    /// (RM-1848).
    pub fn ranked(&self) -> Vec<(ProfilePhase, f64)> {
        let mut v: Vec<(ProfilePhase, f64)> =
            self.phases_ms.iter().map(|(k, v)| (*k, *v)).collect();
        v.sort_by(|a, b| b.1.total_cmp(&a.1));
        v
    }
    pub fn share(&self, phase: ProfilePhase) -> f64 {
        let total = self.total_ms();
        if total <= 0.0 {
            return 0.0;
        }
        self.phases_ms.get(&phase).copied().unwrap_or(0.0) / total
    }
}

impl Default for PhaseBreakdown {
    fn default() -> Self {
        Self::new()
    }
}

/// RM-1804: renderer timestamp-query / pass-timing record. The GPU
/// query itself lives in rm-render; this is the portable record a
/// pass timing is stored and compared as.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PassTimingRecord {
    pub pass: String,
    pub gpu_ms: Option<f64>,
    pub cpu_submit_ms: f64,
    /// True when the adapter lacks timestamp queries and `gpu_ms`
    /// is honestly absent rather than estimated.
    pub timestamps_supported: bool,
}

impl PassTimingRecord {
    pub fn validate(&self) -> Result<(), String> {
        if self.timestamps_supported && self.gpu_ms.is_none() {
            return Err(format!(
                "pass {} claims timestamp support but has no gpu_ms",
                self.pass
            ));
        }
        if let Some(g) = self.gpu_ms {
            if !g.is_finite() || g < 0.0 {
                return Err(format!("pass {} has invalid gpu_ms", self.pass));
            }
        }
        Ok(())
    }
}

/// Machine metadata every benchmark result must carry (RM-1827).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MachineMetadata {
    pub os: String,
    pub cpu: String,
    pub gpu_adapter: String,
    pub driver: String,
    pub git_commit: String,
    /// True for software rasterizers (llvmpipe/SwiftShader): results
    /// are correctness proof, never performance claims.
    pub software_renderer: bool,
}

impl MachineMetadata {
    pub fn validate(&self) -> Result<(), String> {
        for (field, value) in [
            ("os", &self.os),
            ("cpu", &self.cpu),
            ("gpu_adapter", &self.gpu_adapter),
            ("git_commit", &self.git_commit),
        ] {
            if value.trim().is_empty() {
                return Err(format!("machine metadata missing {}", field));
            }
        }
        Ok(())
    }
}

/// One benchmark result (RM-1802 suite entry outcome).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BenchResult {
    pub bench_id: String,
    pub summary: PercentileSummary,
    pub machine: MachineMetadata,
    /// Warmup frames discarded before sampling.
    pub warmup_frames: usize,
}

impl BenchResult {
    pub fn validate(&self) -> Result<(), String> {
        self.machine.validate()?;
        if self.summary.count == 0 {
            return Err(format!("bench {} has zero samples", self.bench_id));
        }
        Ok(())
    }
}

/// RM-1827: regression gate with meaningful thresholds. A regression
/// needs both a relative and an absolute worsening, so noise on a
/// sub-millisecond bench cannot fail CI, and a real 5 ms hitch on a
/// 16 ms frame cannot hide inside a percentage.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct RegressionGate {
    pub max_relative_worsening: f64,
    pub min_absolute_worsening_ms: f64,
    /// Which percentile is gated (typically 95).
    pub percentile: f64,
}

impl Default for RegressionGate {
    fn default() -> Self {
        RegressionGate {
            max_relative_worsening: 0.10,
            min_absolute_worsening_ms: 0.5,
            percentile: 95.0,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum RegressionVerdict {
    Pass {
        delta_ms: f64,
    },
    Improved {
        delta_ms: f64,
    },
    Regressed {
        delta_ms: f64,
        relative: f64,
    },
    /// Different machine/software-renderer class: comparison refused.
    Incomparable {
        reason: String,
    },
}

fn gated_value(s: &PercentileSummary, percentile: f64) -> f64 {
    match percentile as u32 {
        50 => s.p50_ms,
        90 => s.p90_ms,
        99 => s.p99_ms,
        _ => s.p95_ms,
    }
}

pub fn check_regression(
    baseline: &BenchResult,
    current: &BenchResult,
    gate: &RegressionGate,
) -> RegressionVerdict {
    if baseline.machine.software_renderer != current.machine.software_renderer {
        return RegressionVerdict::Incomparable {
            reason: "software vs hardware renderer results are not comparable".into(),
        };
    }
    if baseline.bench_id != current.bench_id {
        return RegressionVerdict::Incomparable {
            reason: format!(
                "bench id mismatch: {} vs {}",
                baseline.bench_id, current.bench_id
            ),
        };
    }
    let base = gated_value(&baseline.summary, gate.percentile);
    let cur = gated_value(&current.summary, gate.percentile);
    let delta = cur - base;
    if delta < -gate.min_absolute_worsening_ms {
        return RegressionVerdict::Improved { delta_ms: delta };
    }
    let relative = if base > 0.0 { delta / base } else { 0.0 };
    if delta > gate.min_absolute_worsening_ms && relative > gate.max_relative_worsening {
        RegressionVerdict::Regressed {
            delta_ms: delta,
            relative,
        }
    } else {
        RegressionVerdict::Pass { delta_ms: delta }
    }
}

/// RM-1850: a documented measured baseline. Construction is the
/// only way to claim a number, and it demands evidence fields.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BaselineRecord {
    pub subject: String,
    pub result: BenchResult,
    /// How to reproduce: command line / fixture path.
    pub reproduction: String,
}

impl BaselineRecord {
    pub fn validate(&self) -> Result<(), String> {
        self.result.validate()?;
        if self.reproduction.trim().is_empty() {
            return Err("baseline without reproduction steps is not evidence".into());
        }
        if self.result.machine.software_renderer {
            return Err(
                "software-renderer numbers cannot be recorded as a performance baseline".into(),
            );
        }
        Ok(())
    }
    /// One-line honest citation, e.g. for docs/ledger.
    pub fn citation(&self) -> String {
        format!(
            "{}: p50 {:.2}ms p95 {:.2}ms (n={}, {}, commit {})",
            self.subject,
            self.result.summary.p50_ms,
            self.result.summary.p95_ms,
            self.result.summary.count,
            self.result.machine.gpu_adapter,
            self.result.machine.git_commit
        )
    }
}

/// RM-1839: compiler / RMScript build-time tracking.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BuildTimeRecord {
    pub target: String,
    pub clean_ms: f64,
    pub incremental_ms: f64,
    pub script_compile_ms: f64,
    pub machine: MachineMetadata,
}

/// RM-1840: native and WASM binary-size tracking.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BinarySizeRecord {
    pub artifact: String,
    pub bytes: u64,
    pub stripped_bytes: Option<u64>,
    pub git_commit: String,
}

pub fn size_delta(previous: &BinarySizeRecord, current: &BinarySizeRecord) -> Option<(i64, f64)> {
    if previous.artifact != current.artifact || previous.bytes == 0 {
        return None;
    }
    let delta = current.bytes as i64 - previous.bytes as i64;
    Some((delta, delta as f64 / previous.bytes as f64))
}

/// RM-1848: optimization backlog derived from profiles — phases
/// ranked by share, each with the saving if halved.
#[derive(Debug, Clone, PartialEq)]
pub struct BacklogItem {
    pub phase: ProfilePhase,
    pub share: f64,
    pub saving_if_halved_ms: f64,
}

pub fn optimization_backlog(breakdown: &PhaseBreakdown, min_share: f64) -> Vec<BacklogItem> {
    breakdown
        .ranked()
        .into_iter()
        .filter_map(|(phase, ms)| {
            let share = breakdown.share(phase);
            if share >= min_share {
                Some(BacklogItem {
                    phase,
                    share,
                    saving_if_halved_ms: ms / 2.0,
                })
            } else {
                None
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn machine(software: bool) -> MachineMetadata {
        MachineMetadata {
            os: "linux".into(),
            cpu: "test-cpu".into(),
            gpu_adapter: if software { "llvmpipe" } else { "test-gpu" }.into(),
            driver: "test".into(),
            git_commit: "abc1234".into(),
            software_renderer: software,
        }
    }

    fn result(id: &str, p95: f64, software: bool) -> BenchResult {
        BenchResult {
            bench_id: id.into(),
            summary: PercentileSummary {
                count: 100,
                min_ms: p95 * 0.5,
                mean_ms: p95 * 0.8,
                p50_ms: p95 * 0.7,
                p90_ms: p95 * 0.9,
                p95_ms: p95,
                p99_ms: p95 * 1.2,
                max_ms: p95 * 1.5,
                hitch_count: 0,
            },
            machine: machine(software),
            warmup_frames: 10,
        }
    }

    #[test]
    fn percentiles_interpolate() {
        let mut s = FrameTimeStats::new(1000);
        for i in 1..=100 {
            s.push(i as f64);
        }
        assert_eq!(s.percentile(50.0), Some(50.5));
        assert_eq!(s.percentile(0.0), Some(1.0));
        assert_eq!(s.percentile(100.0), Some(100.0));
        let sum = s.summary().unwrap();
        assert_eq!(sum.count, 100);
        assert!((sum.mean_ms - 50.5).abs() < 1e-9);
        assert!(FrameTimeStats::new(10).summary().is_none());
    }

    #[test]
    fn ring_capacity_and_invalid_samples() {
        let mut s = FrameTimeStats::new(3);
        for v in [1.0, 2.0, 3.0, 4.0, f64::NAN, -1.0] {
            s.push(v);
        }
        assert_eq!(s.len(), 3);
        assert_eq!(s.percentile(0.0), Some(2.0));
        assert!((s.within_budget_fraction(3.0) - 2.0 / 3.0).abs() < 1e-9);
    }

    #[test]
    fn histogram_buckets() {
        let mut h = FrameHistogram::standard();
        h.record(1.0);
        h.record(16.7);
        h.record(500.0);
        h.record(f64::NAN);
        assert_eq!(h.total(), 3);
        assert_eq!(h.overflow, 1);
    }

    #[test]
    fn phase_breakdown_ranking_and_backlog() {
        let mut b = PhaseBreakdown::new();
        b.add(ProfilePhase::GpuOpaque, 8.0);
        b.add(ProfilePhase::Animation, 2.0);
        b.add(ProfilePhase::Animation, 1.0);
        assert_eq!(b.total_ms(), 11.0);
        assert_eq!(b.ranked()[0].0, ProfilePhase::GpuOpaque);
        let backlog = optimization_backlog(&b, 0.2);
        assert_eq!(backlog.len(), 2);
        assert!((backlog[0].saving_if_halved_ms - 4.0).abs() < 1e-9);
    }

    #[test]
    fn regression_gate_needs_both_thresholds() {
        let gate = RegressionGate::default();
        let base = result("scene", 16.0, false);
        // +0.4ms (+2.5%): noise, pass.
        assert!(matches!(
            check_regression(&base, &result("scene", 16.4, false), &gate),
            RegressionVerdict::Pass { .. }
        ));
        // +4ms (+25%): regression.
        assert!(matches!(
            check_regression(&base, &result("scene", 20.0, false), &gate),
            RegressionVerdict::Regressed { .. }
        ));
        // Faster: improved.
        assert!(matches!(
            check_regression(&base, &result("scene", 12.0, false), &gate),
            RegressionVerdict::Improved { .. }
        ));
        // Software vs hardware: refused.
        assert!(matches!(
            check_regression(&base, &result("scene", 20.0, true), &gate),
            RegressionVerdict::Incomparable { .. }
        ));
    }

    #[test]
    fn baseline_requires_evidence() {
        let good = BaselineRecord {
            subject: "viewport".into(),
            result: result("scene", 16.0, false),
            reproduction: "cargo run -- bench scene".into(),
        };
        assert!(good.validate().is_ok());
        assert!(good.citation().contains("p95 16.00ms"));
        let software = BaselineRecord {
            result: result("scene", 16.0, true),
            ..good.clone()
        };
        assert!(software.validate().is_err());
        let no_repro = BaselineRecord {
            reproduction: " ".into(),
            ..good
        };
        assert!(no_repro.validate().is_err());
    }

    #[test]
    fn pass_timing_and_size_records() {
        let p = PassTimingRecord {
            pass: "opaque".into(),
            gpu_ms: None,
            cpu_submit_ms: 0.3,
            timestamps_supported: true,
        };
        assert!(p.validate().is_err());
        let a = BinarySizeRecord {
            artifact: "rustmotion".into(),
            bytes: 1000,
            stripped_bytes: None,
            git_commit: "a".into(),
        };
        let b = BinarySizeRecord {
            bytes: 1100,
            ..a.clone()
        };
        assert_eq!(size_delta(&a, &b), Some((100, 0.1)));
    }
}
