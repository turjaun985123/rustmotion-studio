//! Phase D: measured CI bench harness model (RM-1802/RM-1827/
//! RM-1846/RM-1847/RM-1850 execution leg, C19/F19 x D12/D25/D49).
//!
//! The suite definitions live in rm-render `perf_bench`, the
//! statistics in `perf_stats`. This module is the judging seam
//! a CI step (or the user's PC) feeds measured samples into:
//! warmup discard, percentile summary, RSS budget, hash
//! stability, regression vs a stored baseline, and the
//! environment label that decides what the numbers may claim.
//!
//! Law (RM-1850): llvmpipe/lavapipe/SwiftShader/CPU-adapter
//! runs are labelled software rendering in every report line,
//! can gate correctness/RSS/hash stability, and can never
//! satisfy a hardware criterion or become a baseline. No
//! Vega 7 (or any hardware) number is stated anywhere here;
//! hardware acceptance stays `AwaitingHardware` until a run
//! on that hardware supplies the samples.

use crate::perf_stats::{
    check_regression, BaselineRecord, BenchResult, FrameTimeStats, MachineMetadata,
    PercentileSummary, RegressionGate, RegressionVerdict,
};

/// Adapter/environment class a bench run executed on. The
/// class, not the caller's optimism, decides claimability.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BenchEnvironment {
    /// llvmpipe / lavapipe / SwiftShader / CPU device type.
    SoftwareRenderer,
    /// A named hardware adapter (caller-measured, not claimed).
    HardwareGpu,
    /// Browser runtime (WebGL2/WebGPU tier named by caller).
    Browser,
    /// Adapter identity missing: nothing may be claimed.
    Unknown,
}

impl BenchEnvironment {
    pub fn label(self) -> &'static str {
        match self {
            BenchEnvironment::SoftwareRenderer => "llvmpipe/software Vulkan — not GPU performance",
            BenchEnvironment::HardwareGpu => "hardware GPU (caller-measured)",
            BenchEnvironment::Browser => "browser runtime (caller-measured)",
            BenchEnvironment::Unknown => "unknown adapter — unclaimable",
        }
    }

    pub fn is_software(self) -> bool {
        matches!(self, BenchEnvironment::SoftwareRenderer)
    }
}

/// Classify from the identity strings a renderer reports
/// (`AdapterInfo { name, backend, device_type }` in rm-render).
/// Software markers win over everything; an empty name is
/// Unknown, never silently Hardware.
pub fn classify_environment(name: &str, device_type: &str) -> BenchEnvironment {
    let haystack = format!(
        "{} {}",
        name.to_ascii_lowercase(),
        device_type.to_ascii_lowercase()
    );
    if ["llvmpipe", "lavapipe", "swiftshader", "software", "cpu"]
        .iter()
        .any(|marker| haystack.contains(marker))
    {
        return BenchEnvironment::SoftwareRenderer;
    }
    if name.trim().is_empty() {
        return BenchEnvironment::Unknown;
    }
    BenchEnvironment::HardwareGpu
}

/// One CI bench case as actually run today (ci.yml): the
/// fox-dialogue llvmpipe render and the renderer-bench cases.
/// Definitions are data so the CI step and this judge cannot
/// drift apart silently; budgets gate RSS/hash, not fps, on
/// software rendering.
#[derive(Debug, Clone, PartialEq)]
pub struct CiBenchCase {
    pub id: &'static str,
    pub fixture: &'static str,
    pub frames: usize,
    pub width: u32,
    pub height: u32,
    pub warmup_frames: usize,
    pub rss_budget_mb: Option<u64>,
    /// True only for criteria that need real hardware.
    pub requires_hardware: bool,
}

pub fn ci_bench_cases() -> Vec<CiBenchCase> {
    vec![
        CiBenchCase {
            id: "ci-fox-dialogue-llvmpipe",
            fixture: "projects/examples/fox-dialogue",
            frames: 120,
            width: 640,
            height: 360,
            warmup_frames: 0,
            rss_budget_mb: Some(2048),
            requires_hardware: false,
        },
        CiBenchCase {
            id: "ci-renderer-bench-instanced-2000",
            fixture: "renderer bench: instanced-2000-advanced",
            frames: 30,
            width: 640,
            height: 360,
            warmup_frames: 5,
            rss_budget_mb: Some(2048),
            requires_hardware: false,
        },
        CiBenchCase {
            id: "accept-3d-production",
            fixture: "stress:large-scene:seed=17:nodes=10000",
            frames: 300,
            width: 1920,
            height: 1080,
            warmup_frames: 30,
            rss_budget_mb: None,
            requires_hardware: true,
        },
        CiBenchCase {
            id: "accept-web-playback",
            fixture: "web:fox-dialogue",
            frames: 300,
            width: 1280,
            height: 720,
            warmup_frames: 30,
            rss_budget_mb: None,
            requires_hardware: false,
        },
    ]
}

/// Caller-measured inputs for one case run. Every number was
/// measured by the caller; this module only judges.
#[derive(Debug, Clone, PartialEq)]
pub struct BenchRunInput {
    pub case_id: String,
    pub environment: BenchEnvironment,
    pub machine: MachineMetadata,
    /// Per-frame milliseconds including warmup frames first.
    pub frame_ms: Vec<f64>,
    pub peak_rss_mb: Option<u64>,
    /// Frame hashes of repeated/parallel-vs-sequential runs.
    pub frame_hashes: Vec<String>,
    pub p95_budget_ms: Option<f64>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum BenchVerdict {
    /// Correctness/RSS/hash gates passed. On software
    /// rendering this is explicitly not a performance claim.
    Pass {
        label: String,
    },
    Fail {
        reasons: Vec<String>,
    },
    /// Hardware criterion, non-hardware evidence: the honest
    /// state until the user's PC runs it.
    AwaitingHardware {
        reason: String,
    },
    Invalid {
        reasons: Vec<String>,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct JudgedBench {
    pub case_id: String,
    pub environment: BenchEnvironment,
    pub summary: Option<PercentileSummary>,
    pub within_budget_fraction: Option<f64>,
    pub verdict: BenchVerdict,
}

impl JudgedBench {
    pub fn report_lines(&self) -> Vec<String> {
        let mut lines = vec![format!(
            "bench {} [{}]",
            self.case_id,
            self.environment.label()
        )];
        if let Some(summary) = &self.summary {
            lines.push(format!(
                "samples={} p50={:.2}ms p95={:.2}ms max={:.2}ms hitches={}",
                summary.count, summary.p50_ms, summary.p95_ms, summary.max_ms, summary.hitch_count
            ));
        }
        lines.push(format!("verdict {:?}", self.verdict));
        lines
    }

    /// A `BenchResult` for regression comparison, only when the
    /// run is claimable in its class. Software results compare
    /// only against software results (`check_regression`
    /// enforces); Unknown never produces a result.
    pub fn bench_result(
        &self,
        machine: &MachineMetadata,
        warmup_frames: usize,
    ) -> Option<BenchResult> {
        if self.environment == BenchEnvironment::Unknown {
            return None;
        }
        self.summary.map(|summary| BenchResult {
            bench_id: self.case_id.clone(),
            summary,
            machine: machine.clone(),
            warmup_frames,
        })
    }
}

/// Judge one measured run against its case definition.
pub fn judge_bench_run(case: &CiBenchCase, input: &BenchRunInput) -> JudgedBench {
    let mut invalid = Vec::new();
    if input.case_id != case.id {
        invalid.push(format!(
            "case id mismatch: {} vs {}",
            input.case_id, case.id
        ));
    }
    if let Err(error) = input.machine.validate() {
        invalid.push(error);
    }
    if input.machine.software_renderer != input.environment.is_software()
        && input.environment != BenchEnvironment::Unknown
    {
        invalid.push("machine.software_renderer disagrees with classified environment".to_string());
    }
    if input.frame_ms.iter().any(|ms| !ms.is_finite() || *ms < 0.0) {
        invalid.push("frame samples contain negative or non-finite values".to_string());
    }
    if !invalid.is_empty() {
        return JudgedBench {
            case_id: case.id.to_string(),
            environment: input.environment,
            summary: None,
            within_budget_fraction: None,
            verdict: BenchVerdict::Invalid { reasons: invalid },
        };
    }
    if case.requires_hardware && input.environment != BenchEnvironment::HardwareGpu {
        return JudgedBench {
            case_id: case.id.to_string(),
            environment: input.environment,
            summary: None,
            within_budget_fraction: None,
            verdict: BenchVerdict::AwaitingHardware {
                reason: format!(
                    "{} needs a hardware-GPU run; {} evidence cannot decide it",
                    case.id,
                    input.environment.label()
                ),
            },
        };
    }
    let samples: Vec<f64> = input
        .frame_ms
        .iter()
        .skip(case.warmup_frames)
        .copied()
        .collect();
    if samples.len() < 30 {
        return JudgedBench {
            case_id: case.id.to_string(),
            environment: input.environment,
            summary: None,
            within_budget_fraction: None,
            verdict: BenchVerdict::Invalid {
                reasons: vec![format!(
                    "only {} post-warmup samples; percentiles need >= 30",
                    samples.len()
                )],
            },
        };
    }
    let mut stats = FrameTimeStats::new(samples.len());
    for ms in &samples {
        stats.push(*ms);
    }
    let summary = stats.summary();
    let within = input
        .p95_budget_ms
        .map(|budget| stats.within_budget_fraction(budget));
    let mut reasons = Vec::new();
    if let (Some(budget), Some(summary)) = (input.p95_budget_ms, summary) {
        // A p95 budget gates only claimable classes; on
        // software rendering it is reported, never gated,
        // because llvmpipe speed says nothing about the GPU.
        if !input.environment.is_software() && summary.p95_ms > budget {
            reasons.push(format!(
                "p95 {:.2}ms > budget {:.2}ms",
                summary.p95_ms, budget
            ));
        }
    }
    if let (Some(budget_mb), Some(rss_mb)) = (case.rss_budget_mb, input.peak_rss_mb) {
        if rss_mb > budget_mb {
            reasons.push(format!("peak RSS {rss_mb} MiB > budget {budget_mb} MiB"));
        }
    }
    if input.frame_hashes.len() > 1
        && input
            .frame_hashes
            .iter()
            .any(|hash| hash != &input.frame_hashes[0])
    {
        reasons.push("frame hashes differ across repeated runs".to_string());
    }
    if input.frame_hashes.iter().any(|hash| hash.trim().is_empty()) {
        reasons.push("empty frame hash in evidence".to_string());
    }
    let verdict = if reasons.is_empty() {
        BenchVerdict::Pass {
            label: input.environment.label().to_string(),
        }
    } else {
        BenchVerdict::Fail { reasons }
    };
    JudgedBench {
        case_id: case.id.to_string(),
        environment: input.environment,
        summary,
        within_budget_fraction: within,
        verdict,
    }
}

/// Regression judging with the class law on top of
/// `perf_stats::check_regression`: a software current run can
/// regress against a software baseline (CI noise gate) but
/// the verdict is labelled; cross-class is Incomparable.
pub fn judge_regression(
    baseline: &BenchResult,
    current: &JudgedBench,
    machine: &MachineMetadata,
    warmup_frames: usize,
) -> RegressionVerdict {
    let Some(current_result) = current.bench_result(machine, warmup_frames) else {
        return RegressionVerdict::Incomparable {
            reason: "current run is unclaimable (unknown adapter or no samples)".to_string(),
        };
    };
    check_regression(baseline, &current_result, &RegressionGate::default())
}

/// Baseline admission: delegates to `BaselineRecord::validate`
/// (software baselines refused there) and additionally
/// refuses Unknown/Browser evidence as a native baseline.
pub fn admit_baseline(
    record: &BaselineRecord,
    environment: BenchEnvironment,
) -> Result<String, String> {
    if environment != BenchEnvironment::HardwareGpu {
        return Err(format!(
            "baseline needs hardware-GPU evidence; got {}",
            environment.label()
        ));
    }
    record.validate()?;
    Ok(record.citation())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn machine(software: bool) -> MachineMetadata {
        MachineMetadata {
            os: "linux".to_string(),
            cpu: "ci-runner".to_string(),
            gpu_adapter: if software { "llvmpipe" } else { "named-gpu" }.to_string(),
            driver: "mesa".to_string(),
            git_commit: "8cdb630".to_string(),
            software_renderer: software,
        }
    }

    fn input(case: &CiBenchCase, environment: BenchEnvironment, ms: f64) -> BenchRunInput {
        BenchRunInput {
            case_id: case.id.to_string(),
            environment,
            machine: machine(environment.is_software()),
            frame_ms: vec![ms; case.warmup_frames + 60],
            peak_rss_mb: Some(512),
            frame_hashes: vec!["abc".to_string(), "abc".to_string()],
            p95_budget_ms: Some(16.7),
        }
    }

    #[test]
    fn classification_software_markers_win() {
        assert_eq!(
            classify_environment("llvmpipe (LLVM 17)", "Cpu"),
            BenchEnvironment::SoftwareRenderer
        );
        assert_eq!(
            classify_environment("Mesa lavapipe", "Cpu"),
            BenchEnvironment::SoftwareRenderer
        );
        assert_eq!(
            classify_environment("", "DiscreteGpu"),
            BenchEnvironment::Unknown
        );
        assert_eq!(
            classify_environment("Some GPU", "IntegratedGpu"),
            BenchEnvironment::HardwareGpu
        );
    }

    #[test]
    fn ci_cases_cover_llvmpipe_and_acceptance() {
        let cases = ci_bench_cases();
        assert_eq!(cases.len(), 4);
        assert!(cases.iter().any(|c| c.id.contains("llvmpipe")));
        assert_eq!(cases.iter().filter(|c| c.requires_hardware).count(), 1);
    }

    #[test]
    fn software_run_passes_correctness_but_labelled() {
        let case = &ci_bench_cases()[0];
        // Deliberately slow samples: p95 budget must not gate
        // software rendering, RSS/hash still do.
        let judged = judge_bench_run(case, &input(case, BenchEnvironment::SoftwareRenderer, 90.0));
        assert!(matches!(judged.verdict, BenchVerdict::Pass { .. }));
        assert!(judged.report_lines()[0].contains("not GPU performance"));
        assert_eq!(judged.summary.map(|s| s.count), Some(60));
    }

    #[test]
    fn hardware_criterion_on_software_awaits_hardware() {
        let case = ci_bench_cases()
            .into_iter()
            .find(|c| c.requires_hardware)
            .unwrap();
        let judged = judge_bench_run(
            &case,
            &input(&case, BenchEnvironment::SoftwareRenderer, 5.0),
        );
        assert!(matches!(
            judged.verdict,
            BenchVerdict::AwaitingHardware { .. }
        ));
        assert!(judged.summary.is_none());
    }

    #[test]
    fn rss_and_hash_failures_gate_even_on_software() {
        let case = &ci_bench_cases()[0];
        let mut run = input(case, BenchEnvironment::SoftwareRenderer, 5.0);
        run.peak_rss_mb = Some(4096);
        run.frame_hashes = vec!["a".to_string(), "b".to_string()];
        let judged = judge_bench_run(case, &run);
        match judged.verdict {
            BenchVerdict::Fail { reasons } => assert_eq!(reasons.len(), 2),
            other => panic!("expected Fail, got {other:?}"),
        }
    }

    #[test]
    fn too_few_samples_and_bad_values_are_invalid() {
        let case = &ci_bench_cases()[1];
        let mut run = input(case, BenchEnvironment::SoftwareRenderer, 5.0);
        run.frame_ms.truncate(10);
        assert!(matches!(
            judge_bench_run(case, &run).verdict,
            BenchVerdict::Invalid { .. }
        ));
        let mut run = input(case, BenchEnvironment::SoftwareRenderer, f64::NAN);
        run.frame_ms = vec![f64::NAN; 60];
        assert!(matches!(
            judge_bench_run(case, &run).verdict,
            BenchVerdict::Invalid { .. }
        ));
    }

    #[test]
    fn regression_cross_class_incomparable_same_class_judged() {
        let case = &ci_bench_cases()[0];
        let judged = judge_bench_run(case, &input(case, BenchEnvironment::SoftwareRenderer, 20.0));
        let baseline = BenchResult {
            bench_id: case.id.to_string(),
            summary: PercentileSummary {
                count: 60,
                min_ms: 10.0,
                mean_ms: 10.0,
                p50_ms: 10.0,
                p90_ms: 10.0,
                p95_ms: 10.0,
                p99_ms: 10.0,
                max_ms: 10.0,
                hitch_count: 0,
            },
            machine: machine(true),
            warmup_frames: 0,
        };
        assert!(matches!(
            judge_regression(&baseline, &judged, &machine(true), 0),
            RegressionVerdict::Regressed { .. }
        ));
        let hardware_baseline = BenchResult {
            machine: machine(false),
            ..baseline
        };
        assert!(matches!(
            judge_regression(&hardware_baseline, &judged, &machine(true), 0),
            RegressionVerdict::Incomparable { .. }
        ));
    }

    #[test]
    fn baseline_admission_refuses_software() {
        let case = &ci_bench_cases()[0];
        let judged = judge_bench_run(case, &input(case, BenchEnvironment::SoftwareRenderer, 5.0));
        let result = judged.bench_result(&machine(true), 0).unwrap();
        let record = BaselineRecord {
            subject: case.id.to_string(),
            result,
            reproduction: "cargo test".to_string(),
        };
        assert!(admit_baseline(&record, BenchEnvironment::SoftwareRenderer).is_err());
        assert!(admit_baseline(&record, BenchEnvironment::HardwareGpu).is_err());
    }
}
