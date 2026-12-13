//! Performance instrumentation hooks model (Phase C;
//! RM-1803/RM-1804/RM-1811/RM-1828 execution leg, Plan 3
//! C19 x D12/D16).
//!
//! The pure core eval/render loops call into: nested spans
//! over an injected clock, counters, gauges, fixed-bucket
//! histograms, deterministic sampling and an overhead guard
//! that disables instrumentation rather than letting the
//! profiler become the bottleneck. No clock reads, no I/O,
//! no fabricated numbers — every value here was measured by
//! the caller and injected (RM-1850 law).

use std::collections::BTreeMap;

pub const MAX_SPAN_DEPTH: usize = 64;
pub const MAX_LABELS_PER_SPAN: usize = 8;
/// Histogram bucket upper bounds in microseconds.
pub const HISTOGRAM_BOUNDS_US: [u64; 8] =
    [100, 500, 1_000, 5_000, 16_700, 33_300, 100_000, u64::MAX];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PerfError {
    Invalid(String),
    UnbalancedSpan(String),
}

impl std::fmt::Display for PerfError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Invalid(m) => write!(f, "invalid: {m}"),
            Self::UnbalancedSpan(m) => write!(f, "unbalanced span: {m}"),
        }
    }
}
impl std::error::Error for PerfError {}
pub type PResult<T> = Result<T, PerfError>;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SpanStats {
    pub count: u64,
    pub total_us: u64,
    pub max_us: u64,
    pub histogram: [u64; 8],
}

impl SpanStats {
    pub fn mean_us(&self) -> u64 {
        self.total_us.checked_div(self.count).unwrap_or(0)
    }
    fn record(&mut self, duration_us: u64) {
        self.count += 1;
        self.total_us = self.total_us.saturating_add(duration_us);
        self.max_us = self.max_us.max(duration_us);
        for (i, bound) in HISTOGRAM_BOUNDS_US.iter().enumerate() {
            if duration_us <= *bound {
                self.histogram[i] += 1;
                break;
            }
        }
    }
}

#[derive(Debug, Clone)]
struct OpenSpan {
    name: String,
    started_us: u64,
    child_us: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FinishedSpan {
    pub name: String,
    pub duration_us: u64,
    /// Duration excluding nested child spans.
    pub self_us: u64,
    pub depth: usize,
}

/// Span recorder with a nesting stack. Unbalanced use
/// (ending a span that is not innermost, exceeding depth)
/// is an error the caller sees in tests, not silent
/// corruption of the profile.
#[derive(Debug, Clone, Default)]
pub struct SpanRecorder {
    stack: Vec<OpenSpan>,
    stats: BTreeMap<String, SpanStats>,
    dropped_unbalanced: u64,
}

impl SpanRecorder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn depth(&self) -> usize {
        self.stack.len()
    }

    pub fn begin(&mut self, name: &str, now_us: u64) -> PResult<()> {
        if name.trim().is_empty() {
            return Err(PerfError::Invalid(
                "span name must not be empty".to_string(),
            ));
        }
        if self.stack.len() >= MAX_SPAN_DEPTH {
            return Err(PerfError::Invalid(format!(
                "span depth exceeds {MAX_SPAN_DEPTH}"
            )));
        }
        self.stack.push(OpenSpan {
            name: name.to_string(),
            started_us: now_us,
            child_us: 0,
        });
        Ok(())
    }

    pub fn end(&mut self, name: &str, now_us: u64) -> PResult<FinishedSpan> {
        let Some(open) = self.stack.pop() else {
            self.dropped_unbalanced += 1;
            return Err(PerfError::UnbalancedSpan(format!(
                "end({name}) with no open span"
            )));
        };
        if open.name != name {
            self.dropped_unbalanced += 1;
            // Restore: the real span is still open.
            self.stack.push(open.clone());
            return Err(PerfError::UnbalancedSpan(format!(
                "end({name}) but innermost open span is {}",
                open.name
            )));
        }
        let duration_us = now_us.saturating_sub(open.started_us);
        let depth = self.stack.len();
        if let Some(parent) = self.stack.last_mut() {
            parent.child_us = parent.child_us.saturating_add(duration_us);
        }
        self.stats
            .entry(open.name.clone())
            .or_default()
            .record(duration_us);
        Ok(FinishedSpan {
            name: open.name,
            duration_us,
            self_us: duration_us.saturating_sub(open.child_us),
            depth,
        })
    }

    /// Spans still open at frame end: a leak the caller must
    /// surface, returned innermost-first.
    pub fn open_spans(&self) -> Vec<String> {
        self.stack.iter().rev().map(|s| s.name.clone()).collect()
    }

    pub fn stats(&self) -> &BTreeMap<String, SpanStats> {
        &self.stats
    }

    pub fn dropped_unbalanced(&self) -> u64 {
        self.dropped_unbalanced
    }

    /// Hottest spans by total time, deterministic tie-break
    /// by name so reports diff cleanly.
    pub fn hottest(&self, limit: usize) -> Vec<(String, SpanStats)> {
        let mut rows: Vec<(String, SpanStats)> = self
            .stats
            .iter()
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();
        rows.sort_by(|a, b| b.1.total_us.cmp(&a.1.total_us).then_with(|| a.0.cmp(&b.0)));
        rows.truncate(limit);
        rows
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Metrics {
    counters: BTreeMap<String, u64>,
    gauges: BTreeMap<String, i64>,
}

impl Metrics {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn increment(&mut self, name: &str, by: u64) {
        let entry = self.counters.entry(name.to_string()).or_insert(0);
        *entry = entry.saturating_add(by);
    }
    pub fn set_gauge(&mut self, name: &str, value: i64) {
        self.gauges.insert(name.to_string(), value);
    }
    pub fn counter(&self, name: &str) -> u64 {
        self.counters.get(name).copied().unwrap_or(0)
    }
    pub fn gauge(&self, name: &str) -> Option<i64> {
        self.gauges.get(name).copied()
    }
    /// Sorted snapshot lines `name=value`, counters first —
    /// stable bytes for golden/report diffing.
    pub fn snapshot_lines(&self) -> Vec<String> {
        let mut lines: Vec<String> = self
            .counters
            .iter()
            .map(|(k, v)| format!("counter.{k}={v}"))
            .collect();
        lines.extend(self.gauges.iter().map(|(k, v)| format!("gauge.{k}={v}")));
        lines
    }
}

/// Deterministic sampling: same (name, sequence) always makes
/// the same decision, so a sampled profile is reproducible
/// and no RNG state leaks into render determinism.
/// `rate_permille` 1000 = sample everything, 0 = nothing.
pub fn should_sample(name: &str, sequence: u64, rate_permille: u16) -> bool {
    if rate_permille >= 1000 {
        return true;
    }
    if rate_permille == 0 {
        return false;
    }
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in name.as_bytes() {
        hash ^= u64::from(b);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash ^= sequence.wrapping_mul(0x9e37_79b9_7f4a_7c15);
    (hash % 1000) < u64::from(rate_permille)
}

/// Overhead guard: if instrumentation itself consumes more
/// than the allowed share of frame time over a window, it
/// disables itself and says so, instead of distorting the
/// very numbers it reports.
#[derive(Debug, Clone)]
pub struct OverheadGuard {
    max_share_permille: u16,
    window_frames: u64,
    frames_seen: u64,
    frame_total_us: u64,
    instrumentation_us: u64,
    enabled: bool,
}

impl OverheadGuard {
    pub fn new(max_share_permille: u16, window_frames: u64) -> Self {
        Self {
            max_share_permille: max_share_permille.min(1000),
            window_frames: window_frames.max(1),
            frames_seen: 0,
            frame_total_us: 0,
            instrumentation_us: 0,
            enabled: true,
        }
    }

    pub fn enabled(&self) -> bool {
        self.enabled
    }

    /// Feed one frame's measured totals. Returns whether
    /// instrumentation stays enabled for the next frame.
    pub fn observe_frame(&mut self, frame_us: u64, instrumentation_us: u64) -> bool {
        if !self.enabled {
            return false;
        }
        self.frames_seen += 1;
        self.frame_total_us = self.frame_total_us.saturating_add(frame_us);
        self.instrumentation_us = self.instrumentation_us.saturating_add(instrumentation_us);
        if self.frames_seen >= self.window_frames {
            let share = if self.frame_total_us == 0 {
                0
            } else {
                self.instrumentation_us.saturating_mul(1000) / self.frame_total_us
            };
            if share > u64::from(self.max_share_permille) {
                self.enabled = false;
            }
            self.frames_seen = 0;
            self.frame_total_us = 0;
            self.instrumentation_us = 0;
        }
        self.enabled
    }

    /// Manual re-enable (operator action); the guard will
    /// trip again if overhead is still over budget.
    pub fn reenable(&mut self) {
        self.enabled = true;
        self.frames_seen = 0;
        self.frame_total_us = 0;
        self.instrumentation_us = 0;
    }
}

/// Label hygiene for exported spans/metrics: bounded count,
/// bounded length, no values that look like paths or
/// secrets. Instrumentation must never become a leak.
pub fn sanitize_labels(labels: &[(String, String)]) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for (key, value) in labels.iter().take(MAX_LABELS_PER_SPAN) {
        let key_ok = !key.is_empty()
            && key.len() <= 32
            && key
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '.');
        let value_lower = value.to_ascii_lowercase();
        let value_ok = value.len() <= 64
            && !value.contains('/')
            && !value.contains('\\')
            && !value_lower.contains("token")
            && !value_lower.contains("secret")
            && !value_lower.contains("password");
        if key_ok && value_ok {
            out.push((key.clone(), value.clone()));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nested_spans_self_time_and_stats() {
        let mut rec = SpanRecorder::new();
        rec.begin("frame", 0).unwrap();
        rec.begin("eval", 100).unwrap();
        let eval = rec.end("eval", 600).unwrap();
        assert_eq!(eval.duration_us, 500);
        assert_eq!(eval.depth, 1);
        rec.begin("render", 600).unwrap();
        rec.end("render", 1_600).unwrap();
        let frame = rec.end("frame", 1_700).unwrap();
        assert_eq!(frame.duration_us, 1_700);
        assert_eq!(frame.self_us, 200);
        assert_eq!(rec.stats()["eval"].count, 1);
        assert_eq!(rec.stats()["eval"].mean_us(), 500);
        assert_eq!(rec.hottest(1)[0].0, "frame");
        assert!(rec.open_spans().is_empty());
    }

    #[test]
    fn unbalanced_spans_error_and_recover() {
        let mut rec = SpanRecorder::new();
        assert!(rec.end("nope", 0).is_err());
        rec.begin("frame", 0).unwrap();
        assert!(rec.end("eval", 10).is_err());
        assert_eq!(rec.open_spans(), vec!["frame".to_string()]);
        assert_eq!(rec.dropped_unbalanced(), 2);
        rec.end("frame", 20).unwrap();
        assert!(rec.begin(" ", 0).is_err());
    }

    #[test]
    fn histogram_buckets_by_bound() {
        let mut rec = SpanRecorder::new();
        for (i, dur) in [50u64, 400, 900, 20_000].iter().enumerate() {
            let start = (i as u64) * 100_000;
            rec.begin("pass", start).unwrap();
            rec.end("pass", start + dur).unwrap();
        }
        let stats = &rec.stats()["pass"];
        assert_eq!(stats.count, 4);
        assert_eq!(stats.histogram[0], 1);
        assert_eq!(stats.histogram[1], 1);
        assert_eq!(stats.histogram[2], 1);
        assert_eq!(stats.histogram[5], 1);
        assert_eq!(stats.max_us, 20_000);
    }

    #[test]
    fn metrics_snapshot_is_sorted_and_stable() {
        let mut m = Metrics::new();
        m.increment("draw_calls", 10);
        m.increment("draw_calls", 5);
        m.set_gauge("vram_bytes", 1234);
        assert_eq!(m.counter("draw_calls"), 15);
        assert_eq!(m.counter("missing"), 0);
        assert_eq!(m.gauge("vram_bytes"), Some(1234));
        assert_eq!(
            m.snapshot_lines(),
            vec![
                "counter.draw_calls=15".to_string(),
                "gauge.vram_bytes=1234".to_string()
            ]
        );
    }

    #[test]
    fn sampling_is_deterministic_and_rate_bounded() {
        assert!(should_sample("eval", 0, 1000));
        assert!(!should_sample("eval", 0, 0));
        let sampled = (0..1000)
            .filter(|seq| should_sample("eval", *seq, 100))
            .count();
        assert!((50..=150).contains(&sampled), "sampled {sampled}");
        assert_eq!(
            should_sample("eval", 42, 500),
            should_sample("eval", 42, 500)
        );
    }

    #[test]
    fn overhead_guard_trips_and_reenables() {
        let mut guard = OverheadGuard::new(50, 10); // 5% share
        for _ in 0..9 {
            assert!(guard.observe_frame(16_700, 100));
        }
        assert!(guard.observe_frame(16_700, 100));
        // Now instrumentation eats half the frame.
        let mut enabled = true;
        for _ in 0..10 {
            enabled = guard.observe_frame(16_700, 8_000);
        }
        assert!(!enabled);
        assert!(!guard.enabled());
        guard.reenable();
        assert!(guard.enabled());
    }

    #[test]
    fn labels_sanitized() {
        let labels = vec![
            ("pass".to_string(), "shadow".to_string()),
            ("path".to_string(), "/home/user/secret".to_string()),
            ("auth".to_string(), "token-abc".to_string()),
            ("bad key!".to_string(), "x".to_string()),
        ];
        let clean = sanitize_labels(&labels);
        assert_eq!(clean, vec![("pass".to_string(), "shadow".to_string())]);
    }
}
