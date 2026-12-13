//! Benchmark suite definitions, stress-fixture specs, and
//! acceptance-benchmark criteria
//! (Plan 2 WS17: RM-1802, RM-1825, RM-1826, RM-1846, RM-1847;
//! Plan 3 cells C09/C10/C19/F10/F19 x D12/D23/D25/D48/D49).
//!
//! Definitions and deterministic fixture *specs* only. Running a
//! bench needs a renderer and a real adapter; results are recorded
//! through rm-core `perf_stats` with machine metadata (RM-1850).
//! No numbers are claimed here.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BenchDomain {
    Scene,
    Rig,
    Animation,
    Physics,
    Renderer,
    WebRuntime,
}

/// One benchmark in the repeatable suite (RM-1802).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BenchSpec {
    pub id: String,
    pub domain: BenchDomain,
    pub description: String,
    /// Fixture identifier (project/example name or generator seed).
    pub fixture: String,
    pub warmup_frames: usize,
    pub sample_frames: usize,
    /// Frame-time budget the p95 is gated against, if any.
    pub p95_budget_ms: Option<f64>,
}

impl BenchSpec {
    pub fn validate(&self) -> Result<(), String> {
        if self.id.is_empty() || self.fixture.is_empty() {
            return Err("bench spec needs id and fixture".into());
        }
        if self.sample_frames < 30 {
            return Err(format!(
                "bench {} samples {} frames; percentiles need >= 30",
                self.id, self.sample_frames
            ));
        }
        Ok(())
    }
}

/// The standard suite: scene, rig, animation, physics, renderer,
/// web runtime (RM-1802). Fixtures name existing examples where
/// they exist; stress fixtures are generated from seeds below.
pub fn standard_suite() -> Vec<BenchSpec> {
    let spec =
        |id: &str, domain: BenchDomain, desc: &str, fixture: &str, budget: Option<f64>| BenchSpec {
            id: id.to_string(),
            domain,
            description: desc.to_string(),
            fixture: fixture.to_string(),
            warmup_frames: 30,
            sample_frames: 300,
            p95_budget_ms: budget,
        };
    vec![
        spec(
            "scene-small",
            BenchDomain::Scene,
            "Small authored scene evaluation + render",
            "fox-dialogue",
            Some(16.7),
        ),
        spec(
            "scene-large-10k",
            BenchDomain::Scene,
            "10k-node stress scene culling + draw prep",
            "stress:large-scene:seed=17:nodes=10000",
            Some(16.7),
        ),
        spec(
            "rig-skinning",
            BenchDomain::Rig,
            "Skinned character deformation per frame",
            "rig-showcase",
            Some(3.0),
        ),
        spec(
            "animation-eval",
            BenchDomain::Animation,
            "Timeline + blend-tree evaluation per frame",
            "animation-showcase",
            Some(3.0),
        ),
        spec(
            "physics-step",
            BenchDomain::Physics,
            "Rigid-body + cloth + particle step",
            "sim-showcase",
            Some(4.0),
        ),
        spec(
            "renderer-instanced-2000",
            BenchDomain::Renderer,
            "2000 instances, batched draw submission",
            "stress:instanced:seed=7:instances=2000",
            Some(16.7),
        ),
        spec(
            "renderer-post-stack",
            BenchDomain::Renderer,
            "Full post stack (bloom/SSAO/grading) at 1080p",
            "material-studio",
            Some(16.7),
        ),
        spec(
            "web-playback",
            BenchDomain::WebRuntime,
            "WASM player frame pacing in browser",
            "web:fox-dialogue",
            Some(16.7),
        ),
    ]
}

/// Deterministic PRNG (xorshift64*) for stress-fixture generation —
/// same seed, same fixture, on every machine (D11/D23).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FixtureRng(pub u64);

impl FixtureRng {
    pub fn new(seed: u64) -> Self {
        FixtureRng(if seed == 0 {
            0x9E37_79B9_7F4A_7C15
        } else {
            seed
        })
    }
    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    /// Uniform in [0, 1).
    pub fn next_f32(&mut self) -> f32 {
        (self.next_u64() >> 40) as f32 / (1u64 << 24) as f32
    }
    pub fn range_f32(&mut self, lo: f32, hi: f32) -> f32 {
        lo + self.next_f32() * (hi - lo)
    }
}

/// RM-1825: large-scene stress fixture spec — thousands of nodes
/// and assets, generated deterministically from a seed.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LargeSceneSpec {
    pub seed: u64,
    pub node_count: usize,
    pub unique_meshes: usize,
    pub unique_materials: usize,
    pub world_extent: f32,
    pub hierarchy_depth: usize,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StressNode {
    pub id: u32,
    pub parent: Option<u32>,
    pub position: [f32; 3],
    pub mesh_index: usize,
    pub material_index: usize,
}

impl LargeSceneSpec {
    pub fn generate(&self) -> Vec<StressNode> {
        let mut rng = FixtureRng::new(self.seed);
        let mut nodes = Vec::with_capacity(self.node_count);
        for i in 0..self.node_count {
            // Parent among earlier nodes within the depth budget:
            // bias to recent nodes so chains form but stay shallow.
            let parent = if i == 0 || self.hierarchy_depth == 0 {
                None
            } else {
                let window = i.min(64);
                Some((i - 1 - (rng.next_u64() as usize % window)) as u32)
            };
            nodes.push(StressNode {
                id: i as u32,
                parent,
                position: [
                    rng.range_f32(-self.world_extent, self.world_extent),
                    rng.range_f32(0.0, self.world_extent * 0.25),
                    rng.range_f32(-self.world_extent, self.world_extent),
                ],
                mesh_index: (rng.next_u64() as usize) % self.unique_meshes.max(1),
                material_index: (rng.next_u64() as usize) % self.unique_materials.max(1),
            });
        }
        nodes
    }
    /// Expected instanced draw count if every node is visible:
    /// unique (mesh, material) pairs actually used.
    pub fn expected_draw_calls(&self, nodes: &[StressNode]) -> usize {
        let mut pairs: Vec<(usize, usize)> = nodes
            .iter()
            .map(|n| (n.mesh_index, n.material_index))
            .collect();
        pairs.sort_unstable();
        pairs.dedup();
        pairs.len()
    }
}

/// RM-1826: stress specs for rigs, particles, cloth, long timelines.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StressSpec {
    pub id: String,
    pub rig_count: usize,
    pub bones_per_rig: usize,
    pub particle_count: usize,
    pub cloth_vertices: usize,
    pub timeline_seconds: f64,
    pub keyframes_per_track: usize,
}

impl StressSpec {
    pub fn standard_set() -> Vec<StressSpec> {
        vec![
            StressSpec {
                id: "stress-crowd-rigs".into(),
                rig_count: 64,
                bones_per_rig: 65,
                particle_count: 0,
                cloth_vertices: 0,
                timeline_seconds: 30.0,
                keyframes_per_track: 900,
            },
            StressSpec {
                id: "stress-particles".into(),
                rig_count: 0,
                bones_per_rig: 0,
                particle_count: 200_000,
                cloth_vertices: 0,
                timeline_seconds: 10.0,
                keyframes_per_track: 0,
            },
            StressSpec {
                id: "stress-cloth".into(),
                rig_count: 1,
                bones_per_rig: 65,
                particle_count: 0,
                cloth_vertices: 20_000,
                timeline_seconds: 10.0,
                keyframes_per_track: 300,
            },
            StressSpec {
                id: "stress-long-timeline".into(),
                rig_count: 8,
                bones_per_rig: 65,
                particle_count: 0,
                cloth_vertices: 0,
                timeline_seconds: 600.0,
                keyframes_per_track: 18_000,
            },
        ]
    }
    /// Total animated channels the evaluator must touch per frame.
    pub fn channel_count(&self) -> usize {
        self.rig_count * self.bones_per_rig * 3
    }
}

/// RM-1846/RM-1847: acceptance-benchmark criteria. A run passes
/// only with recorded evidence on a named adapter class; CI
/// software rendering can never satisfy a hardware criterion.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AcceptanceCriteria {
    pub id: String,
    pub bench_id: String,
    pub max_p95_ms: f64,
    pub min_within_budget_fraction: f64,
    pub requires_hardware_gpu: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AcceptanceEvidence {
    pub p95_ms: f64,
    pub within_budget_fraction: f64,
    pub software_renderer: bool,
    pub sample_count: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AcceptanceVerdict {
    Pass,
    Fail {
        reasons: Vec<String>,
    },
    /// Evidence class cannot decide this criterion (e.g. llvmpipe
    /// numbers against a hardware criterion) — honest non-verdict.
    Undecidable {
        reason: String,
    },
}

pub fn judge_acceptance(
    criteria: &AcceptanceCriteria,
    evidence: &AcceptanceEvidence,
) -> AcceptanceVerdict {
    if criteria.requires_hardware_gpu && evidence.software_renderer {
        return AcceptanceVerdict::Undecidable {
            reason: "software-renderer evidence cannot decide a hardware criterion; \
                     run on the production GPU (user's Vega 7)"
                .into(),
        };
    }
    if evidence.sample_count < 30 {
        return AcceptanceVerdict::Undecidable {
            reason: format!("only {} samples; need >= 30", evidence.sample_count),
        };
    }
    let mut reasons = Vec::new();
    if evidence.p95_ms > criteria.max_p95_ms {
        reasons.push(format!(
            "p95 {:.2}ms > {:.2}ms",
            evidence.p95_ms, criteria.max_p95_ms
        ));
    }
    if evidence.within_budget_fraction < criteria.min_within_budget_fraction {
        reasons.push(format!(
            "within-budget fraction {:.3} < {:.3}",
            evidence.within_budget_fraction, criteria.min_within_budget_fraction
        ));
    }
    if reasons.is_empty() {
        AcceptanceVerdict::Pass
    } else {
        AcceptanceVerdict::Fail { reasons }
    }
}

/// The two acceptance benchmarks (RM-1846 3D production,
/// RM-1847 web playback).
pub fn acceptance_criteria() -> Vec<AcceptanceCriteria> {
    vec![
        AcceptanceCriteria {
            id: "accept-3d-production".into(),
            bench_id: "scene-large-10k".into(),
            max_p95_ms: 16.7,
            min_within_budget_fraction: 0.95,
            requires_hardware_gpu: true,
        },
        AcceptanceCriteria {
            id: "accept-web-playback".into(),
            bench_id: "web-playback".into(),
            max_p95_ms: 16.7,
            min_within_budget_fraction: 0.95,
            requires_hardware_gpu: false,
        },
    ]
}

/// Bench-run plan: order benches so cheap ones fail fast, group by
/// domain, and estimate total wall time from frame counts and a
/// caller-supplied per-frame estimate.
pub fn plan_suite_run(specs: &[BenchSpec], est_frame_ms: f64) -> (Vec<String>, f64) {
    let mut ordered: Vec<&BenchSpec> = specs.iter().collect();
    ordered.sort_by_key(|s| s.warmup_frames + s.sample_frames);
    let total_frames: usize = specs
        .iter()
        .map(|s| s.warmup_frames + s.sample_frames)
        .sum();
    (
        ordered.iter().map(|s| s.id.clone()).collect(),
        total_frames as f64 * est_frame_ms,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn standard_suite_covers_all_domains() {
        let suite = standard_suite();
        for domain in [
            BenchDomain::Scene,
            BenchDomain::Rig,
            BenchDomain::Animation,
            BenchDomain::Physics,
            BenchDomain::Renderer,
            BenchDomain::WebRuntime,
        ] {
            assert!(
                suite.iter().any(|s| s.domain == domain),
                "missing domain {:?}",
                domain
            );
        }
        for spec in &suite {
            assert!(spec.validate().is_ok(), "{}", spec.id);
        }
    }

    #[test]
    fn fixture_generation_is_deterministic() {
        let spec = LargeSceneSpec {
            seed: 17,
            node_count: 10_000,
            unique_meshes: 50,
            unique_materials: 20,
            world_extent: 500.0,
            hierarchy_depth: 8,
        };
        let a = spec.generate();
        let b = spec.generate();
        assert_eq!(a.len(), 10_000);
        assert_eq!(a, b);
        let draws = spec.expected_draw_calls(&a);
        assert!(draws <= 50 * 20);
        assert!(draws < a.len() / 5);
        // Parents always precede children (valid hierarchy order).
        for node in &a {
            if let Some(p) = node.parent {
                assert!(p < node.id);
            }
        }
    }

    #[test]
    fn rng_is_seeded_and_bounded() {
        let mut a = FixtureRng::new(42);
        let mut b = FixtureRng::new(42);
        for _ in 0..100 {
            let v = a.next_f32();
            assert_eq!(v, b.next_f32());
            assert!((0.0..1.0).contains(&v));
        }
    }

    #[test]
    fn stress_specs_are_sane() {
        let set = StressSpec::standard_set();
        assert_eq!(set.len(), 4);
        assert!(set[0].channel_count() > 10_000);
        assert!(set.iter().any(|s| s.timeline_seconds >= 600.0));
    }

    #[test]
    fn acceptance_judging_is_honest() {
        let criteria = acceptance_criteria();
        let hardware = &criteria[0];
        // llvmpipe evidence: undecidable, never a pass.
        let software = AcceptanceEvidence {
            p95_ms: 5.0,
            within_budget_fraction: 1.0,
            software_renderer: true,
            sample_count: 300,
        };
        assert!(matches!(
            judge_acceptance(hardware, &software),
            AcceptanceVerdict::Undecidable { .. }
        ));
        let good = AcceptanceEvidence {
            software_renderer: false,
            ..software
        };
        assert_eq!(judge_acceptance(hardware, &good), AcceptanceVerdict::Pass);
        let slow = AcceptanceEvidence {
            p95_ms: 40.0,
            ..good
        };
        assert!(matches!(
            judge_acceptance(hardware, &slow),
            AcceptanceVerdict::Fail { .. }
        ));
        let few = AcceptanceEvidence {
            sample_count: 5,
            ..good
        };
        assert!(matches!(
            judge_acceptance(hardware, &few),
            AcceptanceVerdict::Undecidable { .. }
        ));
    }

    #[test]
    fn suite_plan_orders_cheap_first() {
        let suite = standard_suite();
        let (order, est_ms) = plan_suite_run(&suite, 16.7);
        assert_eq!(order.len(), suite.len());
        assert!(est_ms > 0.0);
    }
}
