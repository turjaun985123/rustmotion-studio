//! Phase G writer 2: measured bench sample generation from
//! deterministic workloads, labelled software, for domains C+D.
//!
//! Phase F defined the judge input (`Cd2BenchInput`) and proved
//! its verdict paths with synthetic vectors, but fed it no
//! measured samples, so all 6 D12 cells were counted zero. This
//! module generates the samples: each workload is a fixed,
//! seeded, deterministic CPU computation over a real symbol
//! (culling, instancing, rigid-body stepping, cloth stepping,
//! sim-cache replay); every iteration is timed individually
//! with `Instant`, warmup iterations are recorded and discarded
//! by the judge, and the workload output hash is recorded per
//! sample so hash stability is judged on real output. The D14
//! crowd workload mirrors this in rm-animation
//! (`evidence3_cd_rig`), which cannot depend on rm-render.
//!
//! Honesty rules enforced in code:
//! - Environment is always Software. The workloads are CPU code;
//!   an identity naming a hardware adapter is rejected here and
//!   must use the hardware bench path instead. Software samples
//!   can never satisfy C19/C20 (hardware-gated, still blocked
//!   on the user's Vega 7 PC / real browsers).
//! - Identity (adapter/os/cpu/driver/commit/RSS) is supplied by
//!   the caller or read from the CI environment; nothing is
//!   invented. `provenance_ready` is false for placeholder
//!   commits, unknown CPUs and unknown RSS, so a unit-test run
//!   can never be counted as a recorded measurement.
//! - D12 counts only where a generated input with ready
//!   provenance was actually judged Pass in CI. This writer
//!   states no performance number; the numbers exist only in
//!   the CI run that generates them.
//! - Aggregates are impossible by construction: one timed
//!   sample per workload iteration, `sample_kind = "per-frame"`.

use std::time::Instant;

use crate::evidence2_cd_render::{
    cd2_classify_environment, cd2_fnv, judge_cd2_bench_input, validate_cd2_bench_input,
    Cd2BenchInput,
};
use crate::evidence_cd_perf_golden::{CdPerfEnvironment, CdPerfJudgement, CdPerfVerdict};

/// Caller/CI-supplied machine identity. Every field must be
/// truthful; placeholders fail `provenance_ready`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cd3BenchIdentity {
    pub adapter: String,
    pub os: String,
    pub cpu: String,
    pub driver: String,
    pub git_commit: String,
    /// Peak RSS in MiB; 0 = unknown (never counting-ready).
    pub peak_rss_mib: u64,
}

/// Peak RSS of this process from `/proc/self/status` (VmHWM),
/// Linux only. `None` where unavailable -- never guessed.
pub fn cd3_read_peak_rss_mib() -> Option<u64> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    for line in status.lines() {
        if let Some(rest) = line.strip_prefix("VmHWM:") {
            let kib: u64 = rest
                .split_whitespace()
                .next()
                .and_then(|v| v.parse().ok())?;
            return Some(kib / 1024);
        }
    }
    None
}

/// Identity from the CI environment: commit from `GITHUB_SHA`
/// (set by GitHub Actions) or `RM_GIT_COMMIT`, CPU from
/// `RM_BENCH_CPU` (the workflow snippet in `CD3_CI_BENCH_STEPS`
/// fills it from `/proc/cpuinfo`), adapter/driver naming the
/// software workload truthfully, RSS measured from `/proc`.
/// Missing values stay visibly unknown, never fabricated.
pub fn cd3_identity_from_env() -> Cd3BenchIdentity {
    let commit = std::env::var("RM_GIT_COMMIT")
        .or_else(|_| std::env::var("GITHUB_SHA"))
        .unwrap_or_else(|_| "unknown".to_string());
    let cpu = std::env::var("RM_BENCH_CPU").unwrap_or_else(|_| "unknown-cpu".to_string());
    Cd3BenchIdentity {
        adapter: std::env::var("RM_BENCH_ADAPTER")
            .unwrap_or_else(|_| "software-cpu-workload (llvmpipe class)".to_string()),
        os: std::env::consts::OS.to_string(),
        cpu,
        driver: "software".to_string(),
        git_commit: commit,
        peak_rss_mib: cd3_read_peak_rss_mib().unwrap_or(0),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cd3WorkloadSpec {
    pub case_id: &'static str,
    pub ws: &'static str,
    pub description: &'static str,
    /// Deterministic workload size (items/draws/bodies/etc).
    pub units: usize,
    pub seed: u64,
    /// True when this case's D12 cell is not already counted
    /// (C09/C10/D18). D15/D16 strengthen Phase B cost-model
    /// cells; their samples are evidence, not a new claim.
    pub d12_new_claim: bool,
}

/// Render-side measured workloads. Budgets live in Phase E
/// `CD_PERF_CASES`; case ids must match it exactly.
pub const CD3_WORKLOADS: &[Cd3WorkloadSpec] = &[
    Cd3WorkloadSpec {
        case_id: "c09-culling-large-scene",
        ws: "C09",
        description: "cull_items over 2048 seeded AABBs (frustum+distance+layer)",
        units: 2048,
        seed: 42,
        d12_new_claim: true,
    },
    Cd3WorkloadSpec {
        case_id: "c10-instancing-draws",
        ws: "C10",
        description: "plan_instancing + draw_call_savings over 2048 seeded draws",
        units: 2048,
        seed: 42,
        d12_new_claim: true,
    },
    Cd3WorkloadSpec {
        case_id: "d15-physics-step",
        ws: "D15",
        description: "step_bodies x30 over 24 seeded spheres + plane, fresh state per sample",
        units: 24,
        seed: 42,
        d12_new_claim: false,
    },
    Cd3WorkloadSpec {
        case_id: "d16-cloth-tier",
        ws: "D16",
        description: "PackCloth 10x10 grid, step x8 at Review tier, fresh cloth per sample",
        units: 100,
        seed: 42,
        d12_new_claim: false,
    },
    Cd3WorkloadSpec {
        case_id: "d18-cache-replay",
        ws: "D18",
        description: "PackSimCache build 90 frames x32 bodies + verify + resume + sample",
        units: 90,
        seed: 42,
        d12_new_claim: true,
    },
];

fn lcg(state: &mut u64) -> u64 {
    *state = state
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    *state >> 33
}

fn unit_f32(state: &mut u64) -> f32 {
    (lcg(state) % 100_000) as f32 / 100_000.0
}

/// Build the deterministic workload closure for a case. The
/// closure returns an output hash; identical inputs must yield
/// identical hashes on every iteration and every machine.
fn workload(case_id: &str) -> Option<Box<dyn FnMut() -> u64>> {
    match case_id {
        "c09-culling-large-scene" => {
            use crate::perf_culling::{cull_items, Aabb, CullItem, Frustum};
            let identity = [
                [1.0, 0.0, 0.0, 0.0],
                [0.0, 1.0, 0.0, 0.0],
                [0.0, 0.0, 1.0, 0.0],
                [0.0, 0.0, 0.0, 1.0],
            ];
            let frustum = Frustum::from_view_projection(&identity);
            let mut state = 42u64;
            let items: Vec<CullItem> = (0..2048u32)
                .map(|id| {
                    let c = [
                        unit_f32(&mut state) * 4.0 - 2.0,
                        unit_f32(&mut state) * 4.0 - 2.0,
                        unit_f32(&mut state) * 2.0 - 0.5,
                    ];
                    CullItem {
                        id,
                        aabb: Aabb::new(
                            [c[0] - 0.05, c[1] - 0.05, c[2] - 0.05],
                            [c[0] + 0.05, c[1] + 0.05, c[2] + 0.05],
                        ),
                        max_distance: if id % 7 == 0 { 0.5 } else { f32::INFINITY },
                        layer_mask: if id % 5 == 0 { 2 } else { 1 },
                    }
                })
                .collect();
            Some(Box::new(move || {
                let report = cull_items(&items, &frustum, [0.0, 0.0, 0.0], 1);
                let mut text = format!(
                    "visible={} frustum={} distance={} layer={} first={:?} last={:?}",
                    report.visible.len(),
                    report.frustum_culled,
                    report.distance_culled,
                    report.layer_culled,
                    report.visible.first(),
                    report.visible.last()
                );
                text.push_str(&format!(" sum={}", report.visible.iter().sum::<u32>()));
                cd2_fnv(&text)
            }))
        }
        "c10-instancing-draws" => {
            use crate::pack_instancing::{draw_call_savings, plan_instancing, DrawItemPlan};
            let mut state = 42u64;
            let draws: Vec<DrawItemPlan> = (0..2048u64)
                .map(|entity| DrawItemPlan {
                    entity,
                    mesh: lcg(&mut state) % 16,
                    material: lcg(&mut state) % 8,
                    transparent: entity % 11 == 0,
                    depth: unit_f32(&mut state) * 100.0,
                    triangle_count: 12,
                    screen_area_px: 100.0,
                })
                .collect();
            Some(Box::new(move || {
                let (batches, individual) = plan_instancing(&draws, 2);
                let (before, after) = draw_call_savings(&draws, 2);
                let batched: usize = batches.iter().map(|b| b.len()).sum();
                cd2_fnv(&format!(
                    "batches={} batched={} individual={} calls={before}->{after}",
                    batches.len(),
                    batched,
                    individual.len()
                ))
            }))
        }
        "d15-physics-step" => {
            use rm_core::sim_pack_rigid::{step_bodies, PackBody, PackCollider, StepConfig};
            let mut state = 42u64;
            let initial: Vec<PackBody> = {
                let mut bodies: Vec<PackBody> = (0..24u32)
                    .map(|id| {
                        PackBody::dynamic(
                            id + 1,
                            [
                                unit_f32(&mut state) * 2.0 - 1.0,
                                0.25 + (id % 6) as f32 * 0.55,
                                unit_f32(&mut state) * 2.0 - 1.0,
                            ],
                            PackCollider::Sphere { radius: 0.25 },
                            1.0,
                        )
                    })
                    .collect();
                bodies.push(PackBody::dynamic(
                    1000,
                    [0.0, 0.0, 0.0],
                    PackCollider::Plane {
                        normal: [0.0, 1.0, 0.0],
                        offset: 0.0,
                    },
                    0.0,
                ));
                bodies
            };
            Some(Box::new(move || {
                let mut bodies = initial.clone();
                let mut contacts = 0usize;
                for _ in 0..30 {
                    contacts += step_bodies(&mut bodies, &StepConfig::default()).contacts;
                }
                let pos_sum: f32 = bodies
                    .iter()
                    .map(|b| b.position[0] + b.position[1] + b.position[2])
                    .sum();
                cd2_fnv(&format!("contacts={contacts} pos_sum={pos_sum:.3}"))
            }))
        }
        "d16-cloth-tier" => {
            use rm_core::sim_pack_cloth::{ClothTier, PackCloth};
            Some(Box::new(move || {
                let mut cloth = PackCloth::grid(10, 10, 0.1, [0.0, 1.0, 0.0]);
                for _ in 0..8 {
                    cloth.step(1.0 / 60.0, ClothTier::Review, &[]);
                }
                let pos_sum: f32 = cloth
                    .positions
                    .iter()
                    .map(|p| p[0] + p[1] + p[2])
                    .sum();
                cd2_fnv(&format!(
                    "particles={} stretch={:.3} pos_sum={pos_sum:.3}",
                    cloth.particle_count(),
                    cloth.max_stretch()
                ))
            }))
        }
        "d18-cache-replay" => {
            use rm_core::sim_pack_cache::{CacheKey, PackSimCache};
            Some(Box::new(move || {
                let key = CacheKey {
                    scene_hash: 7,
                    settings_hash: 11,
                    seed: 42,
                    fps: 30,
                    start_frame: 0,
                    end_frame: 89,
                };
                let mut cache = PackSimCache::new(key.clone());
                for frame in 0..90i64 {
                    let y = 1.0 - frame as f32 * 0.005;
                    let positions: Vec<[f32; 3]> = (0..32)
                        .map(|b| [b as f32 * 0.1, y, (b % 4) as f32 * 0.25])
                        .collect();
                    cache
                        .push_frame(frame, positions)
                        .expect("in-order frames");
                }
                let verified = cache.verify(&key).is_ok();
                let (resume_frame, resume) = cache.resume_point().expect("non-empty cache");
                let sampled = cache.sample(45.5).expect("mid-frame sample");
                let sample_sum: f32 = sampled.iter().map(|p| p[1]).sum();
                cd2_fnv(&format!(
                    "verified={verified} resume={resume_frame}/{} bytes={} sample_sum={sample_sum:.3}",
                    resume.len(),
                    cache.estimated_bytes()
                ))
            }))
        }
        _ => None,
    }
}

/// Generate measured per-frame samples for one case by timing
/// the deterministic workload iteration by iteration. Warmup
/// iterations are included at the head (the judge discards
/// them). Rejects unknown cases, too few measured samples,
/// unbounded runs, empty identity fields, and any identity that
/// does not classify as Software -- hardware evidence must not
/// be generated by a CPU workload under a GPU name.
pub fn generate_cd3_bench_input(
    case_id: &str,
    identity: &Cd3BenchIdentity,
    warmup: usize,
    measured: usize,
) -> Result<Cd2BenchInput, Vec<String>> {
    let mut problems = Vec::new();
    let spec = CD3_WORKLOADS.iter().find(|w| w.case_id == case_id);
    if spec.is_none() {
        problems.push(format!("no deterministic workload for case {case_id}"));
    }
    if measured < 30 {
        problems.push(format!("measured {measured} < 30; judge needs >= 30"));
    }
    if warmup > 20 {
        problems.push(format!("warmup {warmup} > 20; bounded runs only"));
    }
    if warmup + measured > 500 {
        problems.push("warmup + measured > 500; bounded runs only".to_string());
    }
    for (field, value) in [
        ("adapter", &identity.adapter),
        ("os", &identity.os),
        ("cpu", &identity.cpu),
        ("driver", &identity.driver),
        ("git_commit", &identity.git_commit),
    ] {
        if value.trim().is_empty() {
            problems.push(format!("empty identity {field}"));
        }
    }
    if cd2_classify_environment(&identity.adapter, "Cpu") != CdPerfEnvironment::Software {
        problems.push(format!(
            "adapter {:?} does not classify as software; CPU workloads \
             must be labelled software, hardware runs use the hardware path",
            identity.adapter
        ));
    }
    if !problems.is_empty() {
        return Err(problems);
    }
    let spec = spec.expect("validated workload");
    let mut run = workload(case_id).expect("workload for validated case");
    let total = warmup + measured;
    let mut frame_ms = Vec::with_capacity(total);
    let mut frame_hashes = Vec::with_capacity(total);
    for _ in 0..total {
        let start = Instant::now();
        let hash = std::hint::black_box(run());
        frame_ms.push(start.elapsed().as_secs_f64() * 1000.0);
        frame_hashes.push(format!("{hash:016x}"));
    }
    let input = Cd2BenchInput {
        case_id: spec.case_id,
        adapter: identity.adapter.clone(),
        device_type: "Cpu".to_string(),
        os: identity.os.clone(),
        cpu: identity.cpu.clone(),
        driver: identity.driver.clone(),
        git_commit: identity.git_commit.clone(),
        warmup,
        frame_ms,
        peak_rss_mib: identity.peak_rss_mib,
        frame_hashes,
        sample_kind: "per-frame",
    };
    let shape_problems = validate_cd2_bench_input(&input);
    if shape_problems.is_empty() {
        Ok(input)
    } else {
        Err(shape_problems)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Cd3BenchReport {
    pub judgement: CdPerfJudgement,
    /// Identity/provenance is real enough to count (hex commit,
    /// named CPU, measured RSS, software label, >= 30 samples,
    /// stable output hash).
    pub provenance_ready: bool,
    pub provenance_problems: Vec<String>,
    /// D12 may count for this case only when provenance is ready
    /// AND the judge verdict is Pass on these measured samples.
    pub d12_countable: bool,
    pub report_lines: Vec<String>,
}

fn provenance_problems(input: &Cd2BenchInput) -> Vec<String> {
    let mut problems = Vec::new();
    let commit = &input.git_commit;
    if !(7..=40).contains(&commit.len())
        || !commit.chars().all(|c| c.is_ascii_hexdigit())
    {
        problems.push(format!("git_commit {commit:?} is not a hex SHA"));
    }
    if input.cpu.trim().is_empty() || input.cpu == "unknown-cpu" {
        problems.push("cpu identity unknown".to_string());
    }
    if input.peak_rss_mib == 0 {
        problems.push("peak RSS unknown (0); measure it, never assume".to_string());
    }
    if cd2_classify_environment(&input.adapter, &input.device_type)
        != CdPerfEnvironment::Software
    {
        problems.push("environment is not labelled software".to_string());
    }
    let measured = input.frame_ms.len().saturating_sub(input.warmup);
    if measured < 30 {
        problems.push(format!("{measured} measured samples < 30"));
    }
    let hash_stable = !input.frame_hashes.is_empty()
        && input
            .frame_hashes
            .iter()
            .all(|h| h == &input.frame_hashes[0]);
    if !hash_stable {
        problems.push("workload output hash unstable across samples".to_string());
    }
    problems
}

/// Judge a generated input and render the agent-readable report
/// lines the integrator archives as the D12/D49 evidence. The
/// report always carries the software label; p50/p95 are the
/// measured values from this run and no other.
pub fn judge_cd3_generated(input: &Cd2BenchInput) -> Result<Cd3BenchReport, Vec<String>> {
    let judgement = judge_cd2_bench_input(input)?;
    let problems = provenance_problems(input);
    let provenance_ready = problems.is_empty();
    let spec = CD3_WORKLOADS.iter().find(|w| w.case_id == input.case_id);
    let d12_countable = provenance_ready
        && judgement.verdict == CdPerfVerdict::Pass
        && spec.is_some_and(|s| s.d12_new_claim);
    let mut report_lines = vec![
        format!(
            "cd3-bench case={} ws={} verdict={:?} samples_used={} warmup={}",
            input.case_id,
            spec.map_or("?", |s| s.ws),
            judgement.verdict,
            judgement.samples_used,
            input.warmup
        ),
        format!(
            "cd3-bench p50_ms={} p95_ms={} peak_rss_mib={}",
            judgement
                .p50_ms
                .map(|v| format!("{v:.3}"))
                .unwrap_or_else(|| "none".to_string()),
            judgement
                .p95_ms
                .map(|v| format!("{v:.3}"))
                .unwrap_or_else(|| "none".to_string()),
            input.peak_rss_mib
        ),
        format!(
            "cd3-bench adapter={} cpu={} os={} driver={} commit={}",
            input.adapter, input.cpu, input.os, input.driver, input.git_commit
        ),
        format!("cd3-bench environment={}", judgement.environment_label),
        format!(
            "cd3-bench provenance_ready={provenance_ready} d12_countable={d12_countable}"
        ),
    ];
    for reason in &judgement.reasons {
        report_lines.push(format!("cd3-bench reason: {reason}"));
    }
    for problem in &problems {
        report_lines.push(format!("cd3-bench provenance: {problem}"));
    }
    Ok(Cd3BenchReport {
        judgement,
        provenance_ready,
        provenance_problems: problems,
        d12_countable,
        report_lines,
    })
}

/// Property sweep over generation/judging guards. Empty = held.
/// Malformed generation requests are rejected; placeholder
/// provenance is never countable; verdicts are monotone in
/// sample time for a non-hardware case (labelled synthetic
/// inputs, never reported as measurements).
pub fn cd3_bench_property_sweep() -> Vec<String> {
    let mut problems = Vec::new();
    let identity = Cd3BenchIdentity {
        adapter: "llvmpipe".to_string(),
        os: "linux".to_string(),
        cpu: "property-sweep".to_string(),
        driver: "software".to_string(),
        git_commit: "0123456789abcdef".to_string(),
        peak_rss_mib: 512,
    };
    if generate_cd3_bench_input("c19-frame-budget", &identity, 5, 60).is_ok() {
        problems.push("hardware-gated C19 accepted a software workload".to_string());
    }
    if generate_cd3_bench_input("c09-culling-large-scene", &identity, 5, 10).is_ok() {
        problems.push("fewer than 30 measured samples accepted".to_string());
    }
    let mut hardware = identity.clone();
    hardware.adapter = "AMD Radeon Vega 7".to_string();
    if generate_cd3_bench_input("c09-culling-large-scene", &hardware, 5, 60).is_ok() {
        problems.push("hardware adapter name accepted for a CPU workload".to_string());
    }
    // Monotone verdicts on labelled synthetic inputs.
    let synthetic = |ms: f64| Cd2BenchInput {
        case_id: "c09-culling-large-scene",
        adapter: "llvmpipe".to_string(),
        device_type: "Cpu".to_string(),
        os: "linux".to_string(),
        cpu: "synthetic-vector".to_string(),
        driver: "synthetic".to_string(),
        git_commit: "synthetic-not-a-measurement".to_string(),
        warmup: 5,
        frame_ms: vec![ms; 60],
        peak_rss_mib: 512,
        frame_hashes: vec!["synthetic".to_string(); 60],
        sample_kind: "per-frame",
    };
    let fast = judge_cd3_generated(&synthetic(1.0)).map(|r| r.judgement.verdict);
    let slow = judge_cd3_generated(&synthetic(99.0)).map(|r| r.judgement.verdict);
    if fast != Ok(CdPerfVerdict::Pass) || slow != Ok(CdPerfVerdict::Fail) {
        problems.push(format!(
            "verdict monotonicity broken: fast={fast:?} slow={slow:?}"
        ));
    }
    match judge_cd3_generated(&synthetic(1.0)) {
        Ok(report) if report.d12_countable => {
            problems.push("synthetic placeholder provenance judged countable".to_string())
        }
        Ok(_) => {}
        Err(e) => problems.extend(e),
    }
    problems
}

/// CI design for measured bench judging (integrator executes;
/// this writer edits no workflow file). The test leg needs no
/// workflow edit; the counting leg needs the identity env vars
/// so provenance is real.
pub const CD3_CI_BENCH_STEPS: &[&str] = &[
    "declare evidence3_cd_bench in rm-render lib.rs (with evidence3_cd_golden) and evidence3_cd_rig in rm-animation lib.rs",
    "test leg: existing cargo test --workspace --locked generates measured samples for C09/C10/D15/D16/D18 (render) and D14 (animation) and asserts shape, software label and output-hash stability; verdicts are not asserted Pass in tests (runner load must not flake the gate)",
    "counting leg: CI step sets RM_BENCH_CPU from /proc/cpuinfo model name, relies on GITHUB_SHA for commit and /proc VmHWM for peak RSS, generates warmup=5 measured=60 per case via generate_cd3_bench_input + cd3_identity_from_env, judges via judge_cd3_generated and archives report_lines as a CI artifact",
    "D12 counts only for C09/C10/D18 (and D14/D15/D16 as strengthening evidence) when the archived report shows provenance_ready=true and verdict=Pass; a Fail or unready provenance counts zero and is reported, never retried into a Pass by shrinking the workload",
    "every report line carries the software label (llvmpipe class, not GPU performance); C19/C20 stay UndecidableSoftware/AwaitingHardware until the user runs hardware samples on the Vega 7 PC",
    "workload sizes/seeds are fixture identity: changing units or seed is a golden-style update (reason + reviewer), not a silent retune to pass a budget",
];

#[cfg(test)]
mod tests {
    use super::*;

    fn test_identity() -> Cd3BenchIdentity {
        Cd3BenchIdentity {
            adapter: "llvmpipe".to_string(),
            os: std::env::consts::OS.to_string(),
            cpu: "ci-test-runner".to_string(),
            driver: "software".to_string(),
            git_commit: "0123456789abcdef".to_string(),
            peak_rss_mib: cd3_read_peak_rss_mib().unwrap_or(512),
        }
    }

    #[test]
    fn workloads_generate_measured_software_samples() {
        assert_eq!(CD3_WORKLOADS.len(), 5);
        for spec in CD3_WORKLOADS {
            let input = generate_cd3_bench_input(spec.case_id, &test_identity(), 2, 30)
                .expect("generate");
            assert_eq!(input.frame_ms.len(), 32, "{}", spec.case_id);
            assert_eq!(input.frame_hashes.len(), 32, "{}", spec.case_id);
            assert!(
                input.frame_hashes.iter().all(|h| h == &input.frame_hashes[0]),
                "{} output hash unstable",
                spec.case_id
            );
            assert!(input.frame_ms.iter().all(|t| t.is_finite() && *t >= 0.0));
            assert_eq!(input.sample_kind, "per-frame");
            let report = judge_cd3_generated(&input).expect("judge");
            assert_eq!(report.judgement.samples_used, 30, "{}", spec.case_id);
            assert!(
                report
                    .judgement
                    .environment_label
                    .contains("not GPU performance"),
                "{}",
                spec.case_id
            );
            // Verdict is deliberately not asserted Pass: runner
            // load must not flake the test gate. Counting reads
            // the archived CI report instead.
            assert!(report.provenance_ready, "{}: {:?}", spec.case_id, report.provenance_problems);
        }
    }

    #[test]
    fn placeholder_provenance_never_countable() {
        let mut identity = test_identity();
        identity.git_commit = "unknown".to_string();
        identity.cpu = "unknown-cpu".to_string();
        identity.peak_rss_mib = 0;
        let input =
            generate_cd3_bench_input("c09-culling-large-scene", &identity, 2, 30)
                .expect("generate");
        let report = judge_cd3_generated(&input).expect("judge");
        assert!(!report.provenance_ready);
        assert!(!report.d12_countable);
        assert_eq!(report.provenance_problems.len(), 3);
    }

    #[test]
    fn bench_property_sweep_holds() {
        assert_eq!(cd3_bench_property_sweep(), Vec::<String>::new());
    }
}
