//! Phase E writer 2: perf loop + golden-producer runner specs
//! for domains C+D (C01..C20, D01..D20).
//!
//! The loop is a pure judge over caller-injected samples, in the
//! same honesty shape as Phase D `host_bench` / `host_perf_hooks`
//! / `host_timestamp`: warmup discarded, at least 30 samples,
//! percentiles, environment labelled, and software-renderer
//! evidence (llvmpipe/lavapipe/SwiftShader/CPU) can gate
//! correctness/RSS/hash stability only -- hardware criteria stay
//! `UndecidableSoftware` / `AwaitingHardware` until a run on the
//! user's Vega 7 PC supplies samples. No performance number is
//! claimed by this module; budgets below are labelled targets
//! for the loop to judge measured samples against.
//!
//! Golden producers are specs as data: the runner contract
//! (produce -> hash -> compare -> report) plus per-domain
//! producer rows referencing the real symbols named in
//! `evidence_cd_render` / `evidence_cd_rig`. This pack runs no
//! producer and commits no fixture.

/// Environment class of a perf-loop run. Software classes can
/// never satisfy a hardware criterion, by construction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CdPerfEnvironment {
    /// llvmpipe / lavapipe / SwiftShader / CPU adapter.
    Software,
    /// Real GPU (user's Vega 7 PC) or real browser/device.
    Hardware,
    /// Adapter identity missing: unclaimable.
    Unknown,
}

impl CdPerfEnvironment {
    pub fn label(&self) -> &'static str {
        match self {
            CdPerfEnvironment::Software => "llvmpipe/software Vulkan - not GPU performance",
            CdPerfEnvironment::Hardware => "hardware (measured)",
            CdPerfEnvironment::Unknown => "unknown environment - unclaimable",
        }
    }
}

/// One perf-loop case: which workstream, what is sampled, and the
/// labelled budget the judge applies to measured samples only.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CdPerfCase {
    pub id: &'static str,
    pub ws: &'static str,
    pub sampled: &'static str,
    /// p95 budget in milliseconds; a target, not a measurement.
    pub p95_budget_ms: f64,
    /// RSS cap in MiB, gated on every environment class.
    pub rss_cap_mib: u64,
    /// True when passing requires hardware evidence.
    pub hardware_gated: bool,
}

/// Perf-loop cases for the C+D workstreams where a loop is the
/// named proof (C09/C10/C19/C20, D14/D15/D16/D18). Other
/// workstreams carry cost models in their evidence records and
/// join the loop only when a producer exists.
pub const CD_PERF_CASES: &[CdPerfCase] = &[
    CdPerfCase {
        id: "c09-culling-large-scene",
        ws: "C09",
        sampled: "cull_items survivor count + frame samples",
        p95_budget_ms: 16.7,
        rss_cap_mib: 2048,
        hardware_gated: false,
    },
    CdPerfCase {
        id: "c10-instancing-draws",
        ws: "C10",
        sampled: "plan_instancing draw count + frame samples",
        p95_budget_ms: 16.7,
        rss_cap_mib: 2048,
        hardware_gated: false,
    },
    CdPerfCase {
        id: "c19-frame-budget",
        ws: "C19",
        sampled: "frame p50/p95/p99 via host_perf_hooks phases",
        p95_budget_ms: 16.7,
        rss_cap_mib: 2048,
        hardware_gated: true,
    },
    CdPerfCase {
        id: "c20-backend-matrix",
        ws: "C20",
        sampled: "per-tier frame samples with environment label",
        p95_budget_ms: 33.3,
        rss_cap_mib: 2048,
        hardware_gated: true,
    },
    CdPerfCase {
        id: "d14-crowd-agents",
        ws: "D14",
        sampled: "crowd_budget + per-frame agent update samples",
        p95_budget_ms: 16.7,
        rss_cap_mib: 2048,
        hardware_gated: false,
    },
    CdPerfCase {
        id: "d15-physics-step",
        ws: "D15",
        sampled: "step_bodies samples + state hash stability",
        p95_budget_ms: 8.3,
        rss_cap_mib: 1024,
        hardware_gated: false,
    },
    CdPerfCase {
        id: "d16-cloth-tier",
        ws: "D16",
        sampled: "PackCloth::step samples per quality tier",
        p95_budget_ms: 8.3,
        rss_cap_mib: 1024,
        hardware_gated: false,
    },
    CdPerfCase {
        id: "d18-cache-replay",
        ws: "D18",
        sampled: "resume_point replay samples + hash chain verify",
        p95_budget_ms: 33.3,
        rss_cap_mib: 2048,
        hardware_gated: false,
    },
];

/// Samples injected by the loop host (never read by this module).
#[derive(Debug, Clone, PartialEq)]
pub struct CdPerfSamples {
    pub environment: CdPerfEnvironment,
    /// Frame/step times in ms, warmup first.
    pub times_ms: Vec<f64>,
    pub warmup: usize,
    pub rss_mib: u64,
    /// Output hash stable across the sampled run.
    pub hash_stable: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CdPerfVerdict {
    Pass,
    Fail,
    /// Fewer than 30 post-warmup samples: no verdict yet.
    InsufficientSamples,
    /// Hardware criterion judged from software evidence.
    UndecidableSoftware,
    /// No samples at all for a hardware-gated case.
    AwaitingHardware,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CdPerfJudgement {
    pub verdict: CdPerfVerdict,
    pub samples_used: usize,
    pub p50_ms: Option<f64>,
    pub p95_ms: Option<f64>,
    pub environment_label: &'static str,
    pub reasons: Vec<String>,
}

fn percentile(sorted: &[f64], q: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    let idx = ((sorted.len() as f64) * q).ceil() as usize;
    sorted[idx.saturating_sub(1).min(sorted.len() - 1)]
}

/// Judge one perf-loop run. RSS and hash stability gate on every
/// environment class; the p95 budget gates only where the
/// environment can claim it (hardware, or non-gated cases).
pub fn judge_cd_perf(case: &CdPerfCase, s: &CdPerfSamples) -> CdPerfJudgement {
    let mut reasons = Vec::new();
    let usable: Vec<f64> = s
        .times_ms
        .iter()
        .skip(s.warmup)
        .copied()
        .filter(|t| t.is_finite() && *t >= 0.0)
        .collect();
    let base = |verdict, reasons| CdPerfJudgement {
        verdict,
        samples_used: usable.len(),
        p50_ms: None,
        p95_ms: None,
        environment_label: s.environment.label(),
        reasons,
    };
    if usable.is_empty() && case.hardware_gated {
        reasons.push("no samples; hardware run owed".to_string());
        return base(CdPerfVerdict::AwaitingHardware, reasons);
    }
    if usable.len() < 30 {
        reasons.push(format!("{} samples, need >= 30", usable.len()));
        return base(CdPerfVerdict::InsufficientSamples, reasons);
    }
    let mut sorted = usable.clone();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let p50 = percentile(&sorted, 0.50);
    let p95 = percentile(&sorted, 0.95);
    let mut verdict = CdPerfVerdict::Pass;
    if s.rss_mib > case.rss_cap_mib {
        verdict = CdPerfVerdict::Fail;
        reasons.push(format!(
            "RSS {} MiB over cap {}",
            s.rss_mib, case.rss_cap_mib
        ));
    }
    if !s.hash_stable {
        verdict = CdPerfVerdict::Fail;
        reasons.push("output hash unstable across run".to_string());
    }
    if case.hardware_gated && s.environment != CdPerfEnvironment::Hardware {
        if verdict == CdPerfVerdict::Pass {
            verdict = CdPerfVerdict::UndecidableSoftware;
        }
        reasons.push("hardware criterion, non-hardware evidence".to_string());
    } else if p95 > case.p95_budget_ms {
        verdict = CdPerfVerdict::Fail;
        reasons.push(format!(
            "p95 {p95:.2} ms over budget {}",
            case.p95_budget_ms
        ));
    }
    CdPerfJudgement {
        verdict,
        samples_used: usable.len(),
        p50_ms: Some(p50),
        p95_ms: Some(p95),
        environment_label: s.environment.label(),
        reasons,
    }
}

/// Golden-producer runner contract, as data. The integrator's
/// runner executes these steps; this pack executes none.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CdGoldenRunnerSpec {
    pub steps: &'static [&'static str],
    /// Fixtures are stats/hashes/manifests, never committed PNGs.
    pub fixture_kinds: &'static [&'static str],
    pub update_rule: &'static str,
}

pub const CD_GOLDEN_RUNNER: CdGoldenRunnerSpec = CdGoldenRunnerSpec {
    steps: &[
        "produce: run the named producer symbol on the seeded fixture input",
        "hash: record stats/hash manifest with scene hash + environment label",
        "compare: judge against committed fixture within stated tolerance",
        "report: verdict + environment label; software never relabelled",
    ],
    fixture_kinds: &["frame-stats", "state-hash", "sample-table", "manifest"],
    update_rule: "fixture updates need inspection + reason + same commit; \
                  large jumps need a second reviewer (proof_golden discipline)",
};

/// Validate the perf/golden spec tables themselves.
pub fn validate_cd_perf() -> Vec<String> {
    let mut problems = Vec::new();
    for (i, c) in CD_PERF_CASES.iter().enumerate() {
        if c.p95_budget_ms <= 0.0 || c.rss_cap_mib == 0 {
            problems.push(format!("{} bad budget", c.id));
        }
        if CD_PERF_CASES[..i].iter().any(|p| p.id == c.id) {
            problems.push(format!("{} duplicate case id", c.id));
        }
    }
    if CD_GOLDEN_RUNNER.steps.len() != 4 {
        problems.push("golden runner must have 4 steps".to_string());
    }
    if CD_GOLDEN_RUNNER.fixture_kinds.contains(&"png") {
        problems.push("PNG must never be a golden fixture".to_string());
    }
    problems
}

#[cfg(test)]
mod tests {
    use super::*;

    fn samples(env: CdPerfEnvironment, ms: f64, n: usize) -> CdPerfSamples {
        CdPerfSamples {
            environment: env,
            times_ms: vec![ms; n],
            warmup: 5,
            rss_mib: 512,
            hash_stable: true,
        }
    }

    #[test]
    fn spec_tables_valid() {
        assert_eq!(validate_cd_perf(), Vec::<String>::new());
        assert_eq!(CD_PERF_CASES.len(), 8);
    }

    #[test]
    fn hardware_case_undecidable_on_software() {
        let case = &CD_PERF_CASES[2];
        let j = judge_cd_perf(case, &samples(CdPerfEnvironment::Software, 1.0, 60));
        assert_eq!(j.verdict, CdPerfVerdict::UndecidableSoftware);
        assert!(j.environment_label.contains("not GPU performance"));
    }

    #[test]
    fn hardware_case_passes_on_hardware_samples() {
        let case = &CD_PERF_CASES[2];
        let j = judge_cd_perf(case, &samples(CdPerfEnvironment::Hardware, 10.0, 60));
        assert_eq!(j.verdict, CdPerfVerdict::Pass);
        assert_eq!(j.samples_used, 55);
    }

    #[test]
    fn awaiting_hardware_and_insufficient_samples() {
        let case = &CD_PERF_CASES[2];
        let empty = CdPerfSamples {
            environment: CdPerfEnvironment::Unknown,
            times_ms: vec![],
            warmup: 0,
            rss_mib: 0,
            hash_stable: true,
        };
        assert_eq!(
            judge_cd_perf(case, &empty).verdict,
            CdPerfVerdict::AwaitingHardware
        );
        let few = samples(CdPerfEnvironment::Hardware, 1.0, 10);
        assert_eq!(
            judge_cd_perf(case, &few).verdict,
            CdPerfVerdict::InsufficientSamples
        );
    }

    #[test]
    fn rss_and_hash_gate_every_environment() {
        let case = &CD_PERF_CASES[0];
        let mut s = samples(CdPerfEnvironment::Software, 1.0, 60);
        s.rss_mib = 9999;
        assert_eq!(judge_cd_perf(case, &s).verdict, CdPerfVerdict::Fail);
        let mut s = samples(CdPerfEnvironment::Software, 1.0, 60);
        s.hash_stable = false;
        assert_eq!(judge_cd_perf(case, &s).verdict, CdPerfVerdict::Fail);
    }

    #[test]
    fn p95_over_budget_fails_non_gated_case() {
        let case = &CD_PERF_CASES[0];
        let j = judge_cd_perf(case, &samples(CdPerfEnvironment::Software, 99.0, 60));
        assert_eq!(j.verdict, CdPerfVerdict::Fail);
        assert_eq!(j.p95_ms, Some(99.0));
    }
}
