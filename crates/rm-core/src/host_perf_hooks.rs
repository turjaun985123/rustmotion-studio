//! Phase D: instrumentation adapter for eval/render loops
//! (RM-1803/RM-1811/RM-1828 execution leg, C19 x D12/D16).
//!
//! Phase C shipped the pure core (`exec_perf`: spans, metrics,
//! sampling, overhead guard) and Phase B the statistics model
//! (`perf_stats`). This adapter is the seam a real loop calls:
//! one [`FrameHooks`] per job, `begin_frame` / `phase` /
//! `end_frame` around the work, injected microsecond clock, and
//! a [`FrameReport`] that already speaks `perf_stats` types.
//! No clock reads, no I/O, no numbers invented: a disabled or
//! sampled-out frame reports that fact instead of timings.
//! Integrator wiring (lib.rs declaration, loop call sites) is
//! the merge step; this file only needs the modules above.

use crate::exec_perf::{
    sanitize_labels, should_sample, FinishedSpan, Metrics, OverheadGuard, PerfError, SpanRecorder,
};
use crate::perf_stats::{PhaseBreakdown, ProfilePhase};
use std::collections::BTreeMap;

/// Canonical loop phases. Names are stable span names; the
/// mapping to `perf_stats::ProfilePhase` is total so a report
/// never invents a bucket at print time.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum LoopPhase {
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
    Readback,
    Present,
}

impl LoopPhase {
    pub const ALL: [LoopPhase; 12] = [
        LoopPhase::Script,
        LoopPhase::Animation,
        LoopPhase::Physics,
        LoopPhase::SceneEval,
        LoopPhase::Culling,
        LoopPhase::DrawPrep,
        LoopPhase::GpuShadow,
        LoopPhase::GpuOpaque,
        LoopPhase::GpuTransparent,
        LoopPhase::GpuPost,
        LoopPhase::Readback,
        LoopPhase::Present,
    ];

    pub fn span_name(self) -> &'static str {
        match self {
            LoopPhase::Script => "loop.script",
            LoopPhase::Animation => "loop.animation",
            LoopPhase::Physics => "loop.physics",
            LoopPhase::SceneEval => "loop.scene_eval",
            LoopPhase::Culling => "loop.culling",
            LoopPhase::DrawPrep => "loop.draw_prep",
            LoopPhase::GpuShadow => "loop.gpu_shadow",
            LoopPhase::GpuOpaque => "loop.gpu_opaque",
            LoopPhase::GpuTransparent => "loop.gpu_transparent",
            LoopPhase::GpuPost => "loop.gpu_post",
            LoopPhase::Readback => "loop.readback",
            LoopPhase::Present => "loop.present",
        }
    }

    pub fn profile_phase(self) -> ProfilePhase {
        match self {
            LoopPhase::Script => ProfilePhase::Script,
            LoopPhase::Animation => ProfilePhase::Animation,
            LoopPhase::Physics => ProfilePhase::Physics,
            LoopPhase::SceneEval => ProfilePhase::SceneEval,
            LoopPhase::Culling => ProfilePhase::Culling,
            LoopPhase::DrawPrep => ProfilePhase::DrawPrep,
            LoopPhase::GpuShadow => ProfilePhase::GpuShadow,
            LoopPhase::GpuOpaque => ProfilePhase::GpuOpaque,
            LoopPhase::GpuTransparent => ProfilePhase::GpuTransparent,
            LoopPhase::GpuPost => ProfilePhase::GpuPost,
            // Readback has no perf_stats bucket of its own; it is
            // CPU-visible wait, reported as Other, never hidden
            // inside Present.
            LoopPhase::Readback => ProfilePhase::Other,
            LoopPhase::Present => ProfilePhase::Present,
        }
    }

    pub fn from_span_name(name: &str) -> Option<LoopPhase> {
        LoopPhase::ALL
            .into_iter()
            .find(|phase| phase.span_name() == name)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HookConfig {
    /// 1000 = instrument every frame, 0 = none. Sampling is the
    /// deterministic `exec_perf::should_sample` decision.
    pub sample_rate_permille: u16,
    /// Overhead share (permille of frame time) that trips the
    /// guard and disables instrumentation until re-enabled.
    pub max_overhead_permille: u16,
    pub overhead_window_frames: u64,
}

impl Default for HookConfig {
    fn default() -> Self {
        HookConfig {
            sample_rate_permille: 1000,
            max_overhead_permille: 20,
            overhead_window_frames: 60,
        }
    }
}

/// What one frame's instrumentation produced. `instrumented`
/// false means sampled out or guard-disabled: `breakdown` is
/// empty by construction, not zero-filled fake timings.
#[derive(Debug, Clone, PartialEq)]
pub struct FrameReport {
    pub frame_index: u64,
    pub instrumented: bool,
    pub frame_us: u64,
    pub breakdown: PhaseBreakdown,
    pub finished: Vec<FinishedSpan>,
    /// Spans left open at frame end (a loop bug, surfaced).
    pub leaked_spans: Vec<String>,
    pub counters: BTreeMap<String, u64>,
}

impl FrameReport {
    /// Stable report lines for logs/manifests. The instrumented
    /// flag is always printed so a reader cannot mistake an
    /// unmeasured frame for a fast one.
    pub fn report_lines(&self) -> Vec<String> {
        let mut lines = vec![format!(
            "frame {} instrumented={} frame_us={}",
            self.frame_index, self.instrumented, self.frame_us
        )];
        for (phase, ms) in self.breakdown.ranked() {
            lines.push(format!("phase {phase:?} {ms:.3}ms"));
        }
        for (name, value) in &self.counters {
            lines.push(format!("counter {name}={value}"));
        }
        for leaked in &self.leaked_spans {
            lines.push(format!("leaked_span {leaked}"));
        }
        lines
    }
}

/// Per-job hook state. The loop owns one; phases nest inside
/// the implicit `loop.frame` span opened by `begin_frame`.
#[derive(Debug, Clone)]
pub struct FrameHooks {
    config: HookConfig,
    recorder: SpanRecorder,
    metrics: Metrics,
    guard: OverheadGuard,
    frame_index: u64,
    frame_started_us: Option<u64>,
    frame_instrumented: bool,
    finished: Vec<FinishedSpan>,
    labels: Vec<(String, String)>,
}

impl FrameHooks {
    pub fn new(config: HookConfig) -> Self {
        FrameHooks {
            guard: OverheadGuard::new(config.max_overhead_permille, config.overhead_window_frames),
            config,
            recorder: SpanRecorder::new(),
            metrics: Metrics::new(),
            frame_index: 0,
            frame_started_us: None,
            frame_instrumented: false,
            finished: Vec::new(),
            labels: Vec::new(),
        }
    }

    pub fn enabled(&self) -> bool {
        self.guard.enabled()
    }

    pub fn reenable(&mut self) {
        self.guard.reenable();
    }

    /// Sanitized job labels (adapter class, profile name).
    /// Path/secret-shaped values are dropped by `exec_perf`.
    pub fn set_labels(&mut self, labels: &[(String, String)]) {
        self.labels = sanitize_labels(labels);
    }

    pub fn labels(&self) -> &[(String, String)] {
        &self.labels
    }

    pub fn begin_frame(&mut self, now_us: u64) -> Result<bool, PerfError> {
        if self.frame_started_us.is_some() {
            return Err(PerfError::UnbalancedSpan(
                "begin_frame while a frame is open".to_string(),
            ));
        }
        self.frame_instrumented = self.guard.enabled()
            && should_sample(
                "loop.frame",
                self.frame_index,
                self.config.sample_rate_permille,
            );
        self.frame_started_us = Some(now_us);
        self.finished.clear();
        if self.frame_instrumented {
            self.recorder.begin("loop.frame", now_us)?;
        }
        Ok(self.frame_instrumented)
    }

    pub fn begin_phase(&mut self, phase: LoopPhase, now_us: u64) -> Result<(), PerfError> {
        if self.frame_instrumented {
            self.recorder.begin(phase.span_name(), now_us)?;
        }
        Ok(())
    }

    pub fn end_phase(&mut self, phase: LoopPhase, now_us: u64) -> Result<(), PerfError> {
        if self.frame_instrumented {
            let span = self.recorder.end(phase.span_name(), now_us)?;
            self.finished.push(span);
        }
        Ok(())
    }

    /// Convenience for a phase measured as a duration by the
    /// caller (e.g. a GPU timestamp delta converted to us):
    /// records it as a span starting at `now_us`.
    pub fn record_phase_us(
        &mut self,
        phase: LoopPhase,
        now_us: u64,
        duration_us: u64,
    ) -> Result<(), PerfError> {
        self.begin_phase(phase, now_us)?;
        self.end_phase(phase, now_us.saturating_add(duration_us))
    }

    pub fn count(&mut self, name: &str, by: u64) {
        self.metrics.increment(name, by);
    }

    pub fn gauge(&mut self, name: &str, value: i64) {
        self.metrics.set_gauge(name, value);
    }

    /// Close the frame. `instrumentation_us` is the caller's
    /// measured hook cost, fed to the overhead guard; pass 0
    /// only when genuinely unmeasured (guard then never trips,
    /// which the report consumer must not read as "free").
    pub fn end_frame(
        &mut self,
        now_us: u64,
        instrumentation_us: u64,
    ) -> Result<FrameReport, PerfError> {
        let Some(started) = self.frame_started_us.take() else {
            return Err(PerfError::UnbalancedSpan(
                "end_frame with no open frame".to_string(),
            ));
        };
        let frame_us = now_us.saturating_sub(started);
        let mut leaked = Vec::new();
        if self.frame_instrumented {
            leaked = self
                .recorder
                .open_spans()
                .into_iter()
                .filter(|name| name != "loop.frame")
                .collect();
            if leaked.is_empty() {
                let frame_span = self.recorder.end("loop.frame", now_us)?;
                self.finished.push(frame_span);
            }
        }
        let mut breakdown = PhaseBreakdown::new();
        for span in &self.finished {
            if let Some(phase) = LoopPhase::from_span_name(&span.name) {
                breakdown.add(phase.profile_phase(), span.self_us as f64 / 1000.0);
            }
        }
        let counters: BTreeMap<String, u64> = self
            .metrics
            .snapshot_lines()
            .iter()
            .filter_map(|line| line.strip_prefix("counter."))
            .filter_map(|rest| rest.split_once('='))
            .filter_map(|(name, value)| value.parse::<u64>().ok().map(|v| (name.to_string(), v)))
            .collect();
        let report = FrameReport {
            frame_index: self.frame_index,
            instrumented: self.frame_instrumented,
            frame_us,
            breakdown,
            finished: std::mem::take(&mut self.finished),
            leaked_spans: leaked,
            counters,
        };
        self.frame_index += 1;
        self.frame_instrumented = false;
        self.guard.observe_frame(frame_us, instrumentation_us);
        Ok(report)
    }

    /// Hottest spans across the job so far (exec_perf stats).
    pub fn hottest(&self, limit: usize) -> Vec<(String, u64, u64)> {
        self.recorder
            .hottest(limit)
            .into_iter()
            .map(|(name, stats)| (name, stats.count, stats.total_us))
            .collect()
    }

    pub fn dropped_unbalanced(&self) -> u64 {
        self.recorder.dropped_unbalanced()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phase_names_round_trip_and_map_totally() {
        for phase in LoopPhase::ALL {
            assert_eq!(LoopPhase::from_span_name(phase.span_name()), Some(phase));
            let _ = phase.profile_phase();
        }
        assert_eq!(LoopPhase::Readback.profile_phase(), ProfilePhase::Other);
        assert_eq!(LoopPhase::from_span_name("loop.nope"), None);
    }

    #[test]
    fn instrumented_frame_breakdown_uses_self_time() {
        let mut hooks = FrameHooks::new(HookConfig::default());
        assert!(hooks.begin_frame(0).unwrap());
        hooks.begin_phase(LoopPhase::SceneEval, 0).unwrap();
        hooks.begin_phase(LoopPhase::Culling, 100).unwrap();
        hooks.end_phase(LoopPhase::Culling, 300).unwrap();
        hooks.end_phase(LoopPhase::SceneEval, 600).unwrap();
        hooks.count("draw_calls", 42);
        let report = hooks.end_frame(1000, 5).unwrap();
        assert!(report.instrumented);
        assert_eq!(report.frame_us, 1000);
        assert!(report.leaked_spans.is_empty());
        // SceneEval self time excludes nested Culling: 400us.
        assert!((report.breakdown.share(ProfilePhase::SceneEval) - 0.4 / 0.6).abs() < 1e-9);
        assert_eq!(report.counters.get("draw_calls"), Some(&42));
        assert!(report.report_lines()[0].contains("instrumented=true"));
    }

    #[test]
    fn sampled_out_frame_reports_unmeasured_not_zero() {
        let config = HookConfig {
            sample_rate_permille: 0,
            ..HookConfig::default()
        };
        let mut hooks = FrameHooks::new(config);
        assert!(!hooks.begin_frame(0).unwrap());
        hooks.begin_phase(LoopPhase::GpuOpaque, 0).unwrap();
        hooks.end_phase(LoopPhase::GpuOpaque, 500).unwrap();
        let report = hooks.end_frame(500, 0).unwrap();
        assert!(!report.instrumented);
        assert_eq!(report.breakdown.total_ms(), 0.0);
        assert!(report.finished.is_empty());
    }

    #[test]
    fn leaked_phase_span_is_surfaced() {
        let mut hooks = FrameHooks::new(HookConfig::default());
        hooks.begin_frame(0).unwrap();
        hooks.begin_phase(LoopPhase::DrawPrep, 10).unwrap();
        let report = hooks.end_frame(100, 0).unwrap();
        assert_eq!(report.leaked_spans, vec!["loop.draw_prep".to_string()]);
    }

    #[test]
    fn unbalanced_frame_calls_error() {
        let mut hooks = FrameHooks::new(HookConfig::default());
        assert!(hooks.end_frame(0, 0).is_err());
        hooks.begin_frame(0).unwrap();
        assert!(hooks.begin_frame(1).is_err());
        hooks.end_frame(2, 0).unwrap();
    }

    #[test]
    fn overhead_guard_disables_then_reenable_restores() {
        let config = HookConfig {
            max_overhead_permille: 10,
            overhead_window_frames: 2,
            ..HookConfig::default()
        };
        let mut hooks = FrameHooks::new(config);
        for start in [0u64, 1000] {
            hooks.begin_frame(start).unwrap();
            hooks.end_frame(start + 1000, 500).unwrap();
        }
        assert!(!hooks.enabled());
        assert!(!hooks.begin_frame(2000).unwrap());
        hooks.end_frame(3000, 0).unwrap();
        hooks.reenable();
        assert!(hooks.begin_frame(4000).unwrap());
        hooks.end_frame(5000, 0).unwrap();
    }

    #[test]
    fn labels_are_sanitized() {
        let mut hooks = FrameHooks::new(HookConfig::default());
        hooks.set_labels(&[
            ("adapter".to_string(), "llvmpipe".to_string()),
            ("path".to_string(), "/home/user/secret".to_string()),
        ]);
        assert_eq!(hooks.labels().len(), 1);
        assert_eq!(hooks.labels()[0].0, "adapter");
    }

    #[test]
    fn record_phase_us_and_hottest() {
        let mut hooks = FrameHooks::new(HookConfig::default());
        hooks.begin_frame(0).unwrap();
        hooks.record_phase_us(LoopPhase::GpuPost, 0, 250).unwrap();
        hooks
            .record_phase_us(LoopPhase::GpuOpaque, 250, 750)
            .unwrap();
        hooks.end_frame(1000, 0).unwrap();
        let hottest = hooks.hottest(1);
        assert_eq!(hottest[0].0, "loop.frame");
        assert_eq!(hooks.dropped_unbalanced(), 0);
    }
}
