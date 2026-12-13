//! Phase D: render-loop instrumentation adapter + bench
//! judging seam (RM-1802/RM-1803/RM-1828/RM-1832 execution
//! leg, C09/C10/C19 x D12/D16/D21).
//!
//! The renderer loop calls [`RenderHooks`] around its real
//! phases (prepare / encode / submit / readback) with an
//! injected microsecond clock; graph diagnostics
//! (`GraphDiagnostics`: pass encode times, draw calls,
//! culled, instances, overdraw estimate) fold into the same
//! report. Bench runs feed caller-measured frame samples
//! through [`judge_bench_samples`], which speaks
//! `perf_bench` suite definitions and `perf_stats`
//! percentiles. Software-adapter runs are labelled llvmpipe
//! and hardware acceptance criteria stay Undecidable on
//! them (`perf_bench::judge_acceptance` law). No number here
//! is measured by this module; all are caller-injected.

use crate::pack_instancing::FrameCostPlan;
use crate::perf_bench::{
    acceptance_criteria, judge_acceptance, standard_suite, AcceptanceEvidence, AcceptanceVerdict,
    BenchSpec,
};
use rm_core::exec_perf::{Metrics, OverheadGuard, PerfError, SpanRecorder};
use rm_core::perf_stats::{
    FrameTimeStats, PassTimingRecord, PercentileSummary, PhaseBreakdown, ProfilePhase,
};
use rm_core::render_graph::{GraphDiagnostics, PassKind};

/// Render-loop phases as stable span names, mapped to
/// `perf_stats::ProfilePhase` for the breakdown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RenderPhase {
    Prepare,
    EncodeShadow,
    EncodeOpaque,
    EncodeTransparent,
    EncodePost,
    Submit,
    Readback,
}

impl RenderPhase {
    pub fn span_name(self) -> &'static str {
        match self {
            RenderPhase::Prepare => "render.prepare",
            RenderPhase::EncodeShadow => "render.encode_shadow",
            RenderPhase::EncodeOpaque => "render.encode_opaque",
            RenderPhase::EncodeTransparent => "render.encode_transparent",
            RenderPhase::EncodePost => "render.encode_post",
            RenderPhase::Submit => "render.submit",
            RenderPhase::Readback => "render.readback",
        }
    }

    pub fn profile_phase(self) -> ProfilePhase {
        match self {
            RenderPhase::Prepare => ProfilePhase::DrawPrep,
            RenderPhase::EncodeShadow => ProfilePhase::GpuShadow,
            RenderPhase::EncodeOpaque => ProfilePhase::GpuOpaque,
            RenderPhase::EncodeTransparent => ProfilePhase::GpuTransparent,
            RenderPhase::EncodePost => ProfilePhase::GpuPost,
            RenderPhase::Submit => ProfilePhase::Present,
            RenderPhase::Readback => ProfilePhase::Other,
        }
    }

    pub fn from_pass_kind(kind: PassKind) -> RenderPhase {
        match kind {
            PassKind::Shadow => RenderPhase::EncodeShadow,
            PassKind::Opaque | PassKind::AlphaTested => RenderPhase::EncodeOpaque,
            PassKind::Transparent | PassKind::Overlay => RenderPhase::EncodeTransparent,
            PassKind::Post | PassKind::Composite => RenderPhase::EncodePost,
            PassKind::Readback => RenderPhase::Readback,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct RenderFrameReport {
    pub frame_index: u64,
    pub frame_us: u64,
    pub breakdown: PhaseBreakdown,
    pub draw_calls: u64,
    pub instances_drawn: u64,
    pub culled_total: u64,
    pub triangles_drawn: u64,
    /// Estimate, labelled as such (diagnostics law).
    pub overdraw_estimate: f64,
    pub leaked_spans: Vec<String>,
    pub cost_violations: Vec<String>,
}

impl RenderFrameReport {
    pub fn report_lines(&self, software_adapter: bool) -> Vec<String> {
        let label = if software_adapter {
            "llvmpipe/software Vulkan — not GPU performance"
        } else {
            "hardware GPU (caller-measured)"
        };
        let mut lines = vec![format!(
            "render frame {} [{label}] frame_us={} draws={} instances={} culled={} \
             triangles={} overdraw_estimate={:.2}",
            self.frame_index,
            self.frame_us,
            self.draw_calls,
            self.instances_drawn,
            self.culled_total,
            self.triangles_drawn,
            self.overdraw_estimate
        )];
        for (phase, ms) in self.breakdown.ranked() {
            lines.push(format!("phase {phase:?} {ms:.3}ms"));
        }
        for violation in &self.cost_violations {
            lines.push(format!("cost_violation {violation}"));
        }
        lines
    }
}

/// Per-renderer hook state: spans + counters + overhead
/// guard, same discipline as rm-core `host_perf_hooks`.
#[derive(Debug, Clone)]
pub struct RenderHooks {
    recorder: SpanRecorder,
    metrics: Metrics,
    guard: OverheadGuard,
    frame_index: u64,
    frame_started_us: Option<u64>,
    finished: Vec<(RenderPhase, u64)>,
}

impl Default for RenderHooks {
    fn default() -> Self {
        Self::new()
    }
}

impl RenderHooks {
    pub fn new() -> Self {
        RenderHooks {
            recorder: SpanRecorder::new(),
            metrics: Metrics::new(),
            guard: OverheadGuard::new(20, 60),
            frame_index: 0,
            frame_started_us: None,
            finished: Vec::new(),
        }
    }

    pub fn enabled(&self) -> bool {
        self.guard.enabled()
    }

    pub fn begin_frame(&mut self, now_us: u64) -> Result<bool, PerfError> {
        if self.frame_started_us.is_some() {
            return Err(PerfError::UnbalancedSpan(
                "begin_frame while a frame is open".to_string(),
            ));
        }
        self.frame_started_us = Some(now_us);
        self.finished.clear();
        if self.guard.enabled() {
            self.recorder.begin("render.frame", now_us)?;
        }
        Ok(self.guard.enabled())
    }

    pub fn begin_phase(&mut self, phase: RenderPhase, now_us: u64) -> Result<(), PerfError> {
        if self.guard.enabled() && self.frame_started_us.is_some() {
            self.recorder.begin(phase.span_name(), now_us)?;
        }
        Ok(())
    }

    pub fn end_phase(&mut self, phase: RenderPhase, now_us: u64) -> Result<(), PerfError> {
        if self.guard.enabled() && self.frame_started_us.is_some() {
            let span = self.recorder.end(phase.span_name(), now_us)?;
            self.finished.push((phase, span.self_us));
        }
        Ok(())
    }

    /// Fold one frame's graph diagnostics into counters and
    /// the cost plan (render-pack adoption: `FrameCostPlan`
    /// budget violations over measured counts).
    pub fn observe_diagnostics(
        &mut self,
        diagnostics: &GraphDiagnostics,
        max_draw_calls: u32,
        max_triangles: u64,
        max_overdraw: f32,
    ) -> Vec<String> {
        self.metrics
            .increment("draw_calls", u64::from(diagnostics.total_draw_calls));
        self.metrics
            .increment("instances_drawn", u64::from(diagnostics.instances_drawn));
        let culled: u64 = diagnostics
            .culled
            .values()
            .map(|count| u64::from(*count))
            .sum();
        self.metrics.increment("culled", culled);
        let cost = FrameCostPlan {
            draw_calls: diagnostics.total_draw_calls,
            triangles: diagnostics.triangles_drawn,
            overdraw: diagnostics.overdraw_estimate as f32,
            texture_bytes: 0,
            shadow_map_bytes: 0,
        };
        cost.budget_violations(max_draw_calls, max_triangles, max_overdraw)
    }

    pub fn end_frame(
        &mut self,
        now_us: u64,
        diagnostics: Option<&GraphDiagnostics>,
        cost_violations: Vec<String>,
        instrumentation_us: u64,
    ) -> Result<RenderFrameReport, PerfError> {
        let Some(started) = self.frame_started_us.take() else {
            return Err(PerfError::UnbalancedSpan(
                "end_frame with no open frame".to_string(),
            ));
        };
        let frame_us = now_us.saturating_sub(started);
        let mut leaked = Vec::new();
        if self.guard.enabled() {
            leaked = self
                .recorder
                .open_spans()
                .into_iter()
                .filter(|name| name != "render.frame")
                .collect();
            if leaked.is_empty() {
                self.recorder.end("render.frame", now_us)?;
            }
        }
        let mut breakdown = PhaseBreakdown::new();
        for (phase, self_us) in &self.finished {
            breakdown.add(phase.profile_phase(), *self_us as f64 / 1000.0);
        }
        // Pass encode times from diagnostics fill phases the
        // span hooks did not cover, labelled encode (CPU),
        // never GPU time.
        if let Some(diagnostics) = diagnostics {
            for timing in &diagnostics.timings {
                let phase = RenderPhase::from_pass_kind(timing.kind);
                if !self.finished.iter().any(|(seen, _)| *seen == phase) {
                    breakdown.add(phase.profile_phase(), timing.encode_ms);
                }
            }
        }
        let report = RenderFrameReport {
            frame_index: self.frame_index,
            frame_us,
            breakdown,
            draw_calls: diagnostics
                .map(|d| u64::from(d.total_draw_calls))
                .unwrap_or(0),
            instances_drawn: diagnostics
                .map(|d| u64::from(d.instances_drawn))
                .unwrap_or(0),
            culled_total: diagnostics
                .map(|d| d.culled.values().map(|count| u64::from(*count)).sum())
                .unwrap_or(0),
            triangles_drawn: diagnostics.map(|d| d.triangles_drawn).unwrap_or(0),
            overdraw_estimate: diagnostics.map(|d| d.overdraw_estimate).unwrap_or(0.0),
            leaked_spans: leaked,
            cost_violations,
        };
        self.frame_index += 1;
        self.guard.observe_frame(frame_us, instrumentation_us);
        Ok(report)
    }

    pub fn counter(&self, name: &str) -> u64 {
        self.metrics.counter(name)
    }
}

/// Pass timing records from diagnostics alone: CPU encode
/// times with GPU honestly absent (timestamps unsupported
/// until `host_timestamp` decode supplies them).
pub fn encode_timing_records(diagnostics: &GraphDiagnostics) -> Vec<PassTimingRecord> {
    diagnostics
        .timings
        .iter()
        .map(|timing| PassTimingRecord {
            pass: timing.pass.clone(),
            gpu_ms: None,
            cpu_submit_ms: timing.encode_ms,
            timestamps_supported: false,
        })
        .collect()
}

#[derive(Debug, Clone, PartialEq)]
pub struct JudgedBenchSamples {
    pub spec: BenchSpec,
    pub summary: Option<PercentileSummary>,
    pub within_budget_fraction: Option<f64>,
    pub acceptance: Option<AcceptanceVerdict>,
    pub problems: Vec<String>,
}

/// Judge caller-measured frame samples against a standard
/// suite spec by id: warmup discard, percentile summary,
/// p95-budget fraction, and acceptance verdict when the
/// bench has criteria. Unknown bench id is a problem, not a
/// silent pass.
pub fn judge_bench_samples(
    bench_id: &str,
    frame_ms: &[f64],
    software_renderer: bool,
) -> JudgedBenchSamples {
    let suite = standard_suite();
    let Some(spec) = suite.into_iter().find(|spec| spec.id == bench_id) else {
        return JudgedBenchSamples {
            spec: BenchSpec {
                id: bench_id.to_string(),
                domain: crate::perf_bench::BenchDomain::Renderer,
                description: String::new(),
                fixture: String::new(),
                warmup_frames: 0,
                sample_frames: 0,
                p95_budget_ms: None,
            },
            summary: None,
            within_budget_fraction: None,
            acceptance: None,
            problems: vec![format!("unknown bench id {bench_id}")],
        };
    };
    let mut problems = Vec::new();
    if let Err(error) = spec.validate() {
        problems.push(error);
    }
    if frame_ms.iter().any(|ms| !ms.is_finite() || *ms < 0.0) {
        problems.push("frame samples contain negative or non-finite values".to_string());
    }
    let samples: Vec<f64> = frame_ms.iter().skip(spec.warmup_frames).copied().collect();
    if samples.len() < 30 {
        problems.push(format!(
            "only {} post-warmup samples; percentiles need >= 30",
            samples.len()
        ));
    }
    if !problems.is_empty() {
        return JudgedBenchSamples {
            spec,
            summary: None,
            within_budget_fraction: None,
            acceptance: None,
            problems,
        };
    }
    let mut stats = FrameTimeStats::new(samples.len());
    for ms in &samples {
        stats.push(*ms);
    }
    let summary = stats.summary();
    let within = spec
        .p95_budget_ms
        .map(|budget| stats.within_budget_fraction(budget));
    let acceptance = acceptance_criteria()
        .into_iter()
        .find(|criteria| criteria.bench_id == spec.id)
        .map(|criteria| {
            judge_acceptance(
                &criteria,
                &AcceptanceEvidence {
                    p95_ms: summary
                        .map(|summary| summary.p95_ms)
                        .unwrap_or(f64::INFINITY),
                    within_budget_fraction: within.unwrap_or(0.0),
                    software_renderer,
                    sample_count: samples.len(),
                },
            )
        });
    JudgedBenchSamples {
        spec,
        summary,
        within_budget_fraction: within,
        acceptance,
        problems,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rm_core::render_graph::PassTiming;
    use std::collections::BTreeMap;

    fn diagnostics() -> GraphDiagnostics {
        GraphDiagnostics {
            timings: vec![
                PassTiming {
                    pass: "shadow".to_string(),
                    kind: PassKind::Shadow,
                    draw_calls: 40,
                    encode_ms: 0.4,
                },
                PassTiming {
                    pass: "main".to_string(),
                    kind: PassKind::Opaque,
                    draw_calls: 120,
                    encode_ms: 1.2,
                },
            ],
            total_draw_calls: 160,
            culled: BTreeMap::from([("frustum".to_string(), 12)]),
            instances_drawn: 2000,
            notes: Vec::new(),
            shader_variants: 3,
            overdraw_estimate: 1.8,
            shadow_draw_calls: 40,
            triangles_drawn: 500_000,
        }
    }

    #[test]
    fn frame_report_folds_spans_and_diagnostics() {
        let mut hooks = RenderHooks::new();
        assert!(hooks.begin_frame(0).unwrap());
        hooks.begin_phase(RenderPhase::Prepare, 0).unwrap();
        hooks.end_phase(RenderPhase::Prepare, 300).unwrap();
        hooks.begin_phase(RenderPhase::EncodeOpaque, 300).unwrap();
        hooks.end_phase(RenderPhase::EncodeOpaque, 900).unwrap();
        let diag = diagnostics();
        let violations = hooks.observe_diagnostics(&diag, 1000, 1_000_000, 4.0);
        assert!(violations.is_empty());
        let report = hooks.end_frame(1000, Some(&diag), violations, 5).unwrap();
        assert_eq!(report.draw_calls, 160);
        assert_eq!(report.culled_total, 12);
        assert!(report.leaked_spans.is_empty());
        // Shadow encode filled from diagnostics (0.4ms).
        assert!(report.breakdown.share(ProfilePhase::GpuShadow) > 0.0);
        assert_eq!(hooks.counter("draw_calls"), 160);
        assert!(report.report_lines(true)[0].contains("not GPU performance"));
    }

    #[test]
    fn cost_violations_from_frame_cost_plan() {
        let mut hooks = RenderHooks::new();
        let violations = hooks.observe_diagnostics(&diagnostics(), 100, 1000, 1.0);
        assert_eq!(violations.len(), 3);
    }

    #[test]
    fn leaked_phase_and_unbalanced_frame() {
        let mut hooks = RenderHooks::new();
        assert!(hooks.end_frame(0, None, Vec::new(), 0).is_err());
        hooks.begin_frame(0).unwrap();
        hooks.begin_phase(RenderPhase::Readback, 0).unwrap();
        let report = hooks.end_frame(100, None, Vec::new(), 0).unwrap();
        assert_eq!(report.leaked_spans, vec!["render.readback".to_string()]);
    }

    #[test]
    fn encode_records_honest_gpu_absent() {
        let records = encode_timing_records(&diagnostics());
        assert_eq!(records.len(), 2);
        assert!(records.iter().all(|record| record.gpu_ms.is_none()));
        assert!(records.iter().all(|record| record.validate().is_ok()));
    }

    #[test]
    fn bench_samples_judged_with_warmup_discard() {
        // scene-small: warmup 30, then 60 samples at 10ms.
        let mut samples = vec![100.0; 30];
        samples.extend(vec![10.0; 60]);
        let judged = judge_bench_samples("scene-small", &samples, true);
        assert!(judged.problems.is_empty());
        assert_eq!(judged.summary.map(|summary| summary.count), Some(60));
        assert_eq!(judged.within_budget_fraction, Some(1.0));
    }

    #[test]
    fn hardware_acceptance_undecidable_on_software() {
        let samples = vec![5.0; 330];
        let judged = judge_bench_samples("scene-large-10k", &samples, true);
        assert!(matches!(
            judged.acceptance,
            Some(AcceptanceVerdict::Undecidable { .. })
        ));
        let hardware = judge_bench_samples("scene-large-10k", &samples, false);
        assert_eq!(hardware.acceptance, Some(AcceptanceVerdict::Pass));
    }

    #[test]
    fn unknown_bench_and_short_samples_are_problems() {
        assert!(!judge_bench_samples("nope", &[1.0; 60], true)
            .problems
            .is_empty());
        assert!(!judge_bench_samples("scene-small", &[1.0; 40], true)
            .problems
            .is_empty());
    }
}
