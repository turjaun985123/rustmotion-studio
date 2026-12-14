//! Device-selection overrides + benchmark-derived default
//! adapter choice (RM-0733).
//!
//! Explicit overrides (highest precedence first): adapter
//! index, adapter name substring, backend, power preference,
//! force-fallback — settable in code via [`AdapterOverride`]
//! or by environment (`RUSTMOTION_ADAPTER_INDEX`,
//! `RUSTMOTION_ADAPTER`, `RUSTMOTION_BACKEND`,
//! `RUSTMOTION_POWER`, `RUSTMOTION_FORCE_FALLBACK`).
//! `Renderer::new` already honored name/backend/power via
//! `AdapterPreference::from_env`; index and force-fallback
//! environment overrides complete the set.
//!
//! Without an explicit override, [`Renderer::new_benchmarked`]
//! times a small real render on every enumerated adapter and
//! picks the fastest measured one, with a deterministic
//! tie-break (lowest enumeration index). The benchmark runs
//! on whatever machine executes it — in CI that is llvmpipe,
//! so CI numbers say nothing about the production GPU; the
//! measured table is returned to the caller for logging.

use std::time::Instant;

use serde::Serialize;

use crate::{
    candidate_of, make_instance, AdapterCandidate, AdapterPreference, RenderError, Renderer,
    ScoredAdapter,
};
use rm_core::render_graph::{score_adapter, select_adapter};
use rm_core::{
    Camera, Color, DirectionalLight, Material, PrimitiveKind, Project, SceneObject, Transform, Vec3,
};

/// Explicit adapter-selection override. `None` fields fall
/// through to scoring / benchmark default.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AdapterOverride {
    /// Exact enumeration index (see `enumerate_adapters`).
    pub index: Option<usize>,
    /// Case-insensitive adapter-name substring.
    pub name_contains: Option<String>,
    /// Backend name, e.g. "Vulkan", "Metal", "Gl".
    pub backend: Option<String>,
    /// "high", "low", or "fallback".
    pub power: Option<String>,
    pub force_fallback: bool,
}

impl AdapterOverride {
    /// Overrides from the environment:
    /// `RUSTMOTION_ADAPTER_INDEX`, `RUSTMOTION_ADAPTER`,
    /// `RUSTMOTION_BACKEND`, `RUSTMOTION_POWER`,
    /// `RUSTMOTION_FORCE_FALLBACK` (1/true/yes).
    pub fn from_env() -> AdapterOverride {
        AdapterOverride {
            index: std::env::var("RUSTMOTION_ADAPTER_INDEX")
                .ok()
                .and_then(|value| value.trim().parse::<usize>().ok()),
            name_contains: std::env::var("RUSTMOTION_ADAPTER").ok(),
            backend: std::env::var("RUSTMOTION_BACKEND").ok(),
            power: std::env::var("RUSTMOTION_POWER").ok(),
            force_fallback: std::env::var("RUSTMOTION_FORCE_FALLBACK")
                .map(|value| matches!(value.trim(), "1" | "true" | "TRUE" | "yes"))
                .unwrap_or(false),
        }
    }

    /// True when any explicit override field is set.
    pub fn is_explicit(&self) -> bool {
        self.index.is_some()
            || self.name_contains.is_some()
            || self.backend.is_some()
            || self.power.is_some()
            || self.force_fallback
    }

    pub fn to_preference(&self) -> AdapterPreference {
        AdapterPreference {
            force_fallback: self.force_fallback,
            name_contains: self.name_contains.clone(),
            backend: self.backend.clone(),
            power: self.power.clone(),
        }
    }
}

/// Resolve an override against enumerated candidates.
/// Index wins outright (bounds-checked); otherwise the
/// existing deterministic scoring picks the best match.
/// `Ok(None)` means no explicit override was given.
pub fn select_override_index(
    candidates: &[AdapterCandidate],
    adapter_override: &AdapterOverride,
) -> Result<Option<usize>, RenderError> {
    if let Some(index) = adapter_override.index {
        if index >= candidates.len() {
            return Err(RenderError::NoMatchingAdapter(format!(
                "adapter index {index} out of range; {} adapter(s) enumerated: {}",
                candidates.len(),
                candidates
                    .iter()
                    .enumerate()
                    .map(|(i, c)| format!("{i}: {} ({}/{})", c.name, c.backend, c.device_type))
                    .collect::<Vec<_>>()
                    .join(", ")
            )));
        }
        return Ok(Some(index));
    }
    if !adapter_override.is_explicit() {
        return Ok(None);
    }
    let preference = adapter_override.to_preference();
    match select_adapter(candidates, &preference) {
        Some(index) => Ok(Some(index)),
        None => Err(RenderError::NoMatchingAdapter(format!(
            "name={:?} backend={:?} power={:?} force_fallback={}; enumerated: {}",
            adapter_override.name_contains,
            adapter_override.backend,
            adapter_override.power,
            adapter_override.force_fallback,
            candidates
                .iter()
                .map(|c| format!("{} ({}/{})", c.name, c.backend, c.device_type))
                .collect::<Vec<_>>()
                .join(", ")
        ))),
    }
}

/// One adapter's benchmark measurement. `ms_per_frame` is
/// `None` (with `error` set) when the adapter could not be
/// created or rendered — such adapters never win.
#[derive(Debug, Clone, Serialize)]
pub struct AdapterBenchmark {
    pub index: usize,
    pub candidate: AdapterCandidate,
    pub ms_per_frame: Option<f64>,
    pub error: Option<String>,
}

/// Pure benchmark-default choice: fastest measured adapter,
/// deterministic tie-break by lowest index. Unmeasured,
/// non-finite, or negative entries never win.
pub fn choose_benchmark_default(measurements: &[(usize, Option<f64>)]) -> Option<usize> {
    let mut best: Option<(usize, f64)> = None;
    for (index, ms) in measurements {
        let Some(ms) = ms else { continue };
        if !ms.is_finite() || *ms < 0.0 {
            continue;
        }
        match best {
            None => best = Some((*index, *ms)),
            Some((best_index, best_ms)) => {
                if *ms < best_ms || (*ms == best_ms && *index < best_index) {
                    best = Some((*index, *ms));
                }
            }
        }
    }
    best.map(|(index, _)| index)
}

fn benchmark_scene() -> Project {
    let mut project = Project::from_ron(
        "(format_version: 4, name: \"adapter-benchmark\", width: 128, height: 128, fps: 30, duration_frames: 30)",
    )
    .expect("benchmark project");
    project.background = Color::new(0.0, 0.0, 0.0, 1.0);
    project.camera = Camera {
        position: Vec3::new(0.0, 1.2, 5.0),
        look_at: Vec3::new(0.0, 0.0, 0.0),
        ..Camera::default()
    };
    project.lights.directional = Some(DirectionalLight {
        direction: Vec3::new(0.5, 1.0, 0.3),
        color: Color::new(1.0, 1.0, 1.0, 1.0),
        intensity: 2.0,
        ..Default::default()
    });
    project.lights.ambient.intensity = 0.35;
    for i in 0..24 {
        project.objects.push(SceneObject {
            uid: String::new(),
            id: format!("bench-cube-{i}"),
            parent: None,
            visible: true,
            locked: false,
            kind: PrimitiveKind::Cube,
            transform: Transform {
                position: Vec3::new((i % 6) as f32 * 0.7 - 1.75, (i / 6) as f32 * 0.7 - 1.0, 0.0),
                rotation_euler_deg: Vec3::new(0.0, (i * 15) as f32, 0.0),
                scale: Vec3::new(0.55, 0.55, 0.55),
            },
            material: Material {
                base_color: Color::new(0.35, 0.55, 0.85, 1.0),
                ..Material::default()
            },
            material_instance: None,
        });
    }
    project
}

/// Time a small render (128x128, 24 cubes, one warm-up frame
/// plus `frames` measured frames) on every enumerated
/// adapter. Adapters that fail creation/render are recorded
/// with their error instead of aborting the sweep.
pub fn benchmark_adapters(frames: u32) -> Vec<AdapterBenchmark> {
    let frames = frames.max(1);
    let project = benchmark_scene();
    pollster::block_on(async {
        let instance = make_instance();
        let adapters = instance.enumerate_adapters(wgpu::Backends::all()).await;
        let mut results = Vec::with_capacity(adapters.len());
        for (index, adapter) in adapters.into_iter().enumerate() {
            let candidate = candidate_of(&adapter);
            let preference = AdapterPreference::default();
            let scored = vec![ScoredAdapter {
                candidate: candidate.clone(),
                score: score_adapter(&candidate, &preference),
            }];
            let measurement = match Renderer::from_adapter(adapter, preference, scored).await {
                Ok(renderer) => {
                    let warm = renderer.render_frame(&project, 0, 128, 128);
                    match warm {
                        Ok(_) => {
                            let start = Instant::now();
                            let mut failure = None;
                            for frame in 0..frames {
                                if let Err(error) =
                                    renderer.render_frame(&project, frame as u64, 128, 128)
                                {
                                    failure = Some(error.to_string());
                                    break;
                                }
                            }
                            match failure {
                                Some(error) => (None, Some(error)),
                                None => (
                                    Some(start.elapsed().as_secs_f64() * 1000.0 / frames as f64),
                                    None,
                                ),
                            }
                        }
                        Err(error) => (None, Some(error.to_string())),
                    }
                }
                Err(error) => (None, Some(error.to_string())),
            };
            results.push(AdapterBenchmark {
                index,
                candidate,
                ms_per_frame: measurement.0,
                error: measurement.1,
            });
        }
        results
    })
}

impl Renderer {
    /// Create a renderer honoring an explicit override
    /// (RM-0733). With no explicit fields this is the scored
    /// default selection.
    pub fn new_with_override(adapter_override: AdapterOverride) -> Result<Renderer, RenderError> {
        pollster::block_on(async {
            let instance = make_instance();
            let adapters = instance.enumerate_adapters(wgpu::Backends::all()).await;
            let candidates: Vec<AdapterCandidate> = adapters.iter().map(candidate_of).collect();
            if candidates.is_empty() {
                return Err(RenderError::NoAdapter);
            }
            let preference = adapter_override.to_preference();
            let scored: Vec<ScoredAdapter> = candidates
                .iter()
                .map(|candidate| ScoredAdapter {
                    candidate: candidate.clone(),
                    score: score_adapter(candidate, &preference),
                })
                .collect();
            let index = match select_override_index(&candidates, &adapter_override)? {
                Some(index) => index,
                None => select_adapter(&candidates, &preference).ok_or(RenderError::NoAdapter)?,
            };
            let adapter = adapters
                .into_iter()
                .nth(index)
                .ok_or(RenderError::NoAdapter)?;
            Renderer::from_adapter(adapter, preference, scored).await
        })
    }

    /// Benchmark-derived default (RM-0733): an explicit
    /// environment override wins without benchmarking;
    /// otherwise every enumerated adapter is timed on a small
    /// render and the fastest measured one is created. The
    /// measurement table is returned for logging. If no
    /// adapter could be measured, falls back to the scored
    /// default selection (which errors loudly if no adapter
    /// exists at all).
    pub fn new_benchmarked(frames: u32) -> Result<(Renderer, Vec<AdapterBenchmark>), RenderError> {
        let env_override = AdapterOverride::from_env();
        if env_override.is_explicit() {
            let renderer = Renderer::new_with_override(env_override)?;
            return Ok((renderer, Vec::new()));
        }
        let benchmarks = benchmark_adapters(frames);
        let measurements: Vec<(usize, Option<f64>)> = benchmarks
            .iter()
            .map(|bench| (bench.index, bench.ms_per_frame))
            .collect();
        match choose_benchmark_default(&measurements) {
            Some(index) => {
                let renderer = Renderer::new_with_override(AdapterOverride {
                    index: Some(index),
                    ..AdapterOverride::default()
                })?;
                Ok((renderer, benchmarks))
            }
            None => {
                let renderer = Renderer::new(false)?;
                Ok((renderer, benchmarks))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rm_core::render_graph::AdapterLimits;

    fn candidate(name: &str, backend: &str, device_type: &str) -> AdapterCandidate {
        AdapterCandidate {
            name: name.into(),
            backend: backend.into(),
            device_type: device_type.into(),
            driver: String::new(),
            driver_info: String::new(),
            limits: AdapterLimits::default(),
            features: Vec::new(),
        }
    }

    #[test]
    fn override_selection_index_name_backend_and_errors() {
        let candidates = vec![
            candidate("llvmpipe (LLVM)", "Vulkan", "Cpu"),
            candidate("AMD Radeon Vega 7", "Vulkan", "IntegratedGpu"),
            candidate("Metal GPU", "Metal", "DiscreteGpu"),
        ];
        // Index wins outright.
        assert_eq!(
            select_override_index(
                &candidates,
                &AdapterOverride {
                    index: Some(0),
                    ..AdapterOverride::default()
                }
            )
            .expect("index override"),
            Some(0)
        );
        // Out-of-range index is a typed error naming the range.
        assert!(select_override_index(
            &candidates,
            &AdapterOverride {
                index: Some(9),
                ..AdapterOverride::default()
            }
        )
        .is_err());
        // Name substring (case-insensitive).
        assert_eq!(
            select_override_index(
                &candidates,
                &AdapterOverride {
                    name_contains: Some("vega".into()),
                    ..AdapterOverride::default()
                }
            )
            .expect("name override"),
            Some(1)
        );
        // Backend filter.
        assert_eq!(
            select_override_index(
                &candidates,
                &AdapterOverride {
                    backend: Some("metal".into()),
                    ..AdapterOverride::default()
                }
            )
            .expect("backend override"),
            Some(2)
        );
        // Force fallback picks the CPU adapter.
        assert_eq!(
            select_override_index(
                &candidates,
                &AdapterOverride {
                    force_fallback: true,
                    ..AdapterOverride::default()
                }
            )
            .expect("fallback override"),
            Some(0)
        );
        // No override -> None (benchmark/scored default decides).
        assert_eq!(
            select_override_index(&candidates, &AdapterOverride::default()).expect("no override"),
            None
        );
        // Unmatchable name -> typed error.
        assert!(select_override_index(
            &candidates,
            &AdapterOverride {
                name_contains: Some("nonexistent".into()),
                ..AdapterOverride::default()
            }
        )
        .is_err());
    }

    #[test]
    fn benchmark_default_picks_fastest_with_deterministic_tiebreak() {
        // Fake measurements: fastest wins.
        assert_eq!(
            choose_benchmark_default(&[(0, Some(12.0)), (1, Some(3.5)), (2, Some(9.0))]),
            Some(1)
        );
        // Tie -> lowest index, regardless of input order.
        assert_eq!(
            choose_benchmark_default(&[(2, Some(3.5)), (1, Some(3.5)), (0, Some(8.0))]),
            Some(1)
        );
        // Unmeasured / NaN / negative never win.
        assert_eq!(
            choose_benchmark_default(&[(0, None), (1, Some(f64::NAN)), (2, Some(-1.0))]),
            None
        );
        assert_eq!(choose_benchmark_default(&[]), None);
    }

    #[test]
    fn enumerate_and_benchmark_real_adapters() {
        let benchmarks = benchmark_adapters(2);
        if benchmarks.is_empty() {
            eprintln!("skipping adapter benchmark test: no adapters enumerated");
            return;
        }
        // At least one adapter (llvmpipe in CI) must produce a
        // real measurement; failures carry their error.
        assert!(
            benchmarks.iter().any(|b| b.ms_per_frame.is_some()),
            "{benchmarks:?}"
        );
        for bench in &benchmarks {
            assert!(bench.ms_per_frame.is_some() || bench.error.is_some());
        }
        let measurements: Vec<(usize, Option<f64>)> = benchmarks
            .iter()
            .map(|b| (b.index, b.ms_per_frame))
            .collect();
        let chosen = choose_benchmark_default(&measurements).expect("a measured adapter");
        let renderer = Renderer::new_with_override(AdapterOverride {
            index: Some(chosen),
            ..AdapterOverride::default()
        })
        .expect("create renderer on benchmark winner");
        assert_eq!(
            renderer.adapter_info().name,
            benchmarks[chosen].candidate.name
        );
    }
}
