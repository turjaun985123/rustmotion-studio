//! Write-all domain F, part 5: F17 web audio/video, F18 live
//! streaming, F19 web testing/matrix, F20 deployment and
//! observability (RM-7801..8000). New file only, unwired;
//! integrator declares `pub mod write_f_media;`. Pure
//! injected-input logic extending `pack_player` / `pack_xr`
//! / `pack_quality` / `pack_embed`. Code-exists, unverified
//! (write-only phase; no local build, no CI, no counting).
//! Host proof owed: codec matrix + camera in browser,
//! streaming transport prototype, browser/device matrix
//! execution, deployment runbook + real SW registration.

use crate::pack_api::fixture_hash;
use std::collections::BTreeMap;

// ----------------------------------------------------------------
// F17 Web audio/video (RM-7801..7850)
// ----------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CodecSupport {
    pub h264: bool,
    pub vp9: bool,
    pub av1: bool,
    pub hevc: bool,
    pub aac: bool,
    pub opus: bool,
}

/// Codec choice (D30/D35): efficiency order AV1 > VP9 >
/// HEVC > H.264 for video, Opus > AAC for audio, constrained
/// by what the browser can actually decode and by save-data
/// (prefer the smaller file only when decode is hardware-
/// plausible; the model names the reason).
pub fn choose_codecs(support: &CodecSupport, save_data: bool) -> (&'static str, &'static str, &'static str) {
    let video = if support.av1 {
        "av1"
    } else if support.vp9 {
        "vp9"
    } else if support.hevc {
        "hevc"
    } else if support.h264 {
        "h264"
    } else {
        "none_named"
    };
    let audio = if support.opus {
        "opus"
    } else if support.aac {
        "aac"
    } else {
        "none_named"
    };
    let reason = if video == "none_named" || audio == "none_named" {
        "no_decodable_codec_named_fallback_poster_captions"
    } else if save_data {
        "save_data_efficient_codec_preferred"
    } else {
        "most_efficient_decodable_codec"
    };
    (video, audio, reason)
}

/// Audio graph plan (D04): dialogue/music/effects buses with
/// ducking; gains are linear, clamped, and the master has a
/// ceiling so summed buses cannot clip silently.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AudioBusPlan {
    pub dialogue_gain: f32,
    pub music_gain: f32,
    pub effects_gain: f32,
    pub master_ceiling: f32,
}

impl AudioBusPlan {
    pub fn new(dialogue: f32, music: f32, effects: f32) -> AudioBusPlan {
        AudioBusPlan {
            dialogue_gain: dialogue.clamp(0.0, 1.5),
            music_gain: music.clamp(0.0, 1.5),
            effects_gain: effects.clamp(0.0, 1.5),
            master_ceiling: 0.95,
        }
    }

    /// Music gain while dialogue is active (ducking).
    pub fn ducked_music_gain(&self, dialogue_active: bool, duck_db: f32) -> f32 {
        if !dialogue_active {
            return self.music_gain;
        }
        let factor = 10f32.powf(-duck_db.abs() / 20.0);
        self.music_gain * factor
    }

    pub fn worst_case_peak(&self) -> f32 {
        (self.dialogue_gain + self.music_gain + self.effects_gain).min(self.master_ceiling * 3.0)
    }

    pub fn needs_limiter(&self) -> bool {
        self.dialogue_gain + self.music_gain + self.effects_gain > self.master_ceiling
    }
}

/// Caption sync offset estimator (D09): median drift between
/// caption cue times and speech markers; outliers (wrong
/// cue) do not move the estimate.
pub fn caption_offset_estimate(drifts_ms: &[i64]) -> Option<i64> {
    if drifts_ms.is_empty() {
        return None;
    }
    let mut sorted = drifts_ms.to_vec();
    sorted.sort_unstable();
    let mid = sorted.len() / 2;
    if sorted.len() % 2 == 1 {
        Some(sorted[mid])
    } else {
        Some((sorted[mid - 1] + sorted[mid]) / 2)
    }
}

pub fn caption_sync_verdict(offset_ms: i64) -> &'static str {
    match offset_ms.abs() {
        0..=80 => "in_sync",
        81..=250 => "apply_offset_correction",
        _ => "resync_required_named",
    }
}

/// Camera capture constraints negotiation (D14/D30): camera
/// is opt-in per session, resolution caps by tier, and a
/// denied permission is a named state, not an exception.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CapturePlan {
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    pub state: &'static str,
}

pub fn capture_plan(
    permission: &str,
    want_width: u32,
    want_height: u32,
    max_pixels: u64,
) -> CapturePlan {
    match permission {
        "denied" => CapturePlan {
            width: 0,
            height: 0,
            fps: 0,
            state: "camera_denied_named",
        },
        "prompt" => CapturePlan {
            width: 0,
            height: 0,
            fps: 0,
            state: "camera_prompt_required",
        },
        _ => {
            let pixels = u64::from(want_width) * u64::from(want_height);
            if pixels == 0 || pixels <= max_pixels {
                CapturePlan {
                    width: want_width,
                    height: want_height,
                    fps: 30,
                    state: "camera_ready",
                }
            } else {
                // Scale down preserving aspect, integer math.
                let scale_permille = ((max_pixels as f64 / pixels as f64).sqrt() * 1000.0) as u64;
                CapturePlan {
                    width: (u64::from(want_width) * scale_permille / 1000) as u32,
                    height: (u64::from(want_height) * scale_permille / 1000) as u32,
                    fps: 30,
                    state: "camera_ready_capped_named",
                }
            }
        }
    }
}

/// Media Session metadata + actions (D30): OS-level controls
/// mirror player state; seek actions clamp to duration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MediaSessionState {
    pub title: String,
    pub artist: String,
    pub position_ms: u64,
    pub duration_ms: u64,
    pub playing: bool,
}

impl MediaSessionState {
    pub fn apply_action(&mut self, action: &str, seek_ms: Option<i64>) -> &'static str {
        match action {
            "play" => {
                self.playing = true;
                "playing"
            }
            "pause" => {
                self.playing = false;
                "paused"
            }
            "seekbackward" | "seekforward" => {
                let delta = seek_ms.unwrap_or(10_000);
                let signed = if action == "seekbackward" {
                    -delta.abs()
                } else {
                    delta.abs()
                };
                let next = self.position_ms as i64 + signed;
                self.position_ms = next.clamp(0, self.duration_ms as i64) as u64;
                "seeked"
            }
            "seekto" => {
                if let Some(at) = seek_ms {
                    self.position_ms = at.clamp(0, self.duration_ms as i64) as u64;
                }
                "seeked"
            }
            _ => "unknown_action_ignored_named",
        }
    }
}

// ----------------------------------------------------------------
// F18 Live streaming (RM-7851..7900)
// ----------------------------------------------------------------

/// End-to-end latency budget (D12): capture, encode,
/// network, jitter buffer, decode, present. The budget
/// names which stage eats the allowance.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StreamLatency {
    pub capture_ms: u64,
    pub encode_ms: u64,
    pub network_ms: u64,
    pub jitter_buffer_ms: u64,
    pub decode_ms: u64,
    pub present_ms: u64,
}

impl StreamLatency {
    pub fn total_ms(&self) -> u64 {
        self.capture_ms
            + self.encode_ms
            + self.network_ms
            + self.jitter_buffer_ms
            + self.decode_ms
            + self.present_ms
    }

    pub fn class(&self) -> &'static str {
        match self.total_ms() {
            0..=500 => "interactive",
            501..=2000 => "near_realtime",
            2001..=8000 => "broadcast_delay",
            _ => "too_slow_for_review_named",
        }
    }

    pub fn dominant_stage(&self) -> &'static str {
        let stages = [
            ("capture", self.capture_ms),
            ("encode", self.encode_ms),
            ("network", self.network_ms),
            ("jitter_buffer", self.jitter_buffer_ms),
            ("decode", self.decode_ms),
            ("present", self.present_ms),
        ];
        stages
            .iter()
            .max_by_key(|(_, ms)| *ms)
            .map(|(name, _)| *name)
            .unwrap_or("none")
    }
}

/// Jitter buffer sizing (D33): sized from observed jitter
/// percentiles, bounded so latency cannot grow without cap.
pub fn jitter_buffer_ms(p50_jitter_ms: u64, p95_jitter_ms: u64, cap_ms: u64) -> u64 {
    let want = p95_jitter_ms.saturating_add(p50_jitter_ms / 2);
    want.clamp(40, cap_ms.max(40))
}

/// ABR ladder selection (D35/D37): pick the highest rung
/// the measured throughput sustains with headroom; dropping
/// is immediate, rising requires sustained headroom.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AbrRung {
    pub bitrate_kbps: u32,
    pub width: u32,
    pub height: u32,
}

pub const ABR_LADDER: &[AbrRung] = &[
    AbrRung {
        bitrate_kbps: 400,
        width: 640,
        height: 360,
    },
    AbrRung {
        bitrate_kbps: 900,
        width: 854,
        height: 480,
    },
    AbrRung {
        bitrate_kbps: 1800,
        width: 1280,
        height: 720,
    },
    AbrRung {
        bitrate_kbps: 3500,
        width: 1920,
        height: 1080,
    },
    AbrRung {
        bitrate_kbps: 7000,
        width: 2560,
        height: 1440,
    },
];

pub fn abr_select(
    throughput_kbps: u32,
    current: usize,
    sustained_samples: u32,
) -> usize {
    // Headroom: use at most 80% of measured throughput.
    let usable = throughput_kbps * 4 / 5;
    let best = ABR_LADDER
        .iter()
        .rposition(|rung| rung.bitrate_kbps <= usable)
        .unwrap_or(0);
    if best < current {
        best // drop immediately
    } else if best > current && sustained_samples >= 3 {
        current + 1 // rise one rung at a time
    } else {
        current.min(ABR_LADDER.len() - 1)
    }
}

/// Viewer access token (D14/D38): scoped, expiring,
/// single-stream; a review link cannot become a publish key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StreamToken {
    pub stream_id: String,
    pub scope: &'static str, // "view" | "comment" | "publish"
    pub expires_at_ms: u64,
}

pub fn stream_token_allows(
    token: &StreamToken,
    stream_id: &str,
    action: &str,
    now_ms: u64,
) -> Result<(), &'static str> {
    if token.stream_id != stream_id {
        return Err("wf_stream_token_wrong_stream");
    }
    if now_ms >= token.expires_at_ms {
        return Err("wf_stream_token_expired");
    }
    let allowed = match (token.scope, action) {
        ("publish", _) => true,
        ("comment", "view" | "comment") => true,
        ("view", "view") => true,
        _ => false,
    };
    if allowed {
        Ok(())
    } else {
        Err("wf_stream_token_scope_denied")
    }
}

/// Reconnect policy (D18): bounded attempts with backoff,
/// session resume token preserved; after the cap the viewer
/// gets a named offline state with the recording link slot.
pub fn reconnect_decision(attempts: u32, session_resumable: bool) -> &'static str {
    if attempts >= 5 {
        "offline_named_offer_recording"
    } else if session_resumable {
        "reconnect_resume_session"
    } else {
        "reconnect_fresh_join"
    }
}

pub fn reconnect_backoff_ms(attempt: u32, seed: u64) -> u64 {
    let base = 500u64 << attempt.min(5);
    let jitter = seed % 250;
    (base + jitter).min(16_000)
}

/// Stream health alerts (D16): rules over dropped frames,
/// bitrate collapse, and audio silence; each alert names
/// the metric and threshold crossed.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StreamHealthSample {
    pub dropped_frame_ratio: f32,
    pub bitrate_kbps: u32,
    pub target_bitrate_kbps: u32,
    pub audio_silent_ms: u64,
    pub buffer_ms: u64,
}

pub fn stream_health_alerts(sample: &StreamHealthSample) -> Vec<&'static str> {
    let mut alerts = Vec::new();
    if sample.dropped_frame_ratio > 0.05 {
        alerts.push("dropped_frames_over_5pct");
    }
    if sample.target_bitrate_kbps > 0
        && sample.bitrate_kbps * 2 < sample.target_bitrate_kbps
    {
        alerts.push("bitrate_below_half_target");
    }
    if sample.audio_silent_ms > 5_000 {
        alerts.push("audio_silent_over_5s");
    }
    if sample.buffer_ms < 200 {
        alerts.push("buffer_under_200ms_stall_risk");
    }
    alerts
}

// ----------------------------------------------------------------
// F19 Web testing and matrix (RM-7901..7950)
// ----------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MatrixTarget {
    pub browser: String,
    pub tier: String,
    pub device_class: String,
    pub required: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MatrixRun {
    pub target: MatrixTarget,
    pub passed: bool,
    pub ran_at_ms: u64,
}

/// Matrix coverage (D22/D25): required targets with no run,
/// stale runs, and failing runs are separate lists — a green
/// summary can never hide a missing required target.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MatrixCoverage {
    pub missing_required: Vec<String>,
    pub stale: Vec<String>,
    pub failing: Vec<String>,
    pub passing: u32,
}

pub fn matrix_coverage(
    targets: &[MatrixTarget],
    runs: &[MatrixRun],
    now_ms: u64,
    max_age_ms: u64,
) -> MatrixCoverage {
    let key = |t: &MatrixTarget| format!("{}/{}/{}", t.browser, t.tier, t.device_class);
    let mut coverage = MatrixCoverage {
        missing_required: Vec::new(),
        stale: Vec::new(),
        failing: Vec::new(),
        passing: 0,
    };
    for target in targets {
        let latest = runs
            .iter()
            .filter(|r| key(&r.target) == key(target))
            .max_by_key(|r| r.ran_at_ms);
        match latest {
            None => {
                if target.required {
                    coverage.missing_required.push(key(target));
                }
            }
            Some(run) => {
                if now_ms.saturating_sub(run.ran_at_ms) > max_age_ms {
                    coverage.stale.push(key(target));
                } else if run.passed {
                    coverage.passing += 1;
                } else {
                    coverage.failing.push(key(target));
                }
            }
        }
    }
    coverage
}

impl MatrixCoverage {
    pub fn gate_green(&self) -> bool {
        self.missing_required.is_empty() && self.failing.is_empty() && self.stale.is_empty()
    }
}

/// Visual diff judge (D23): pixel-difference statistics
/// against a threshold; the judge reports, humans decide
/// golden updates (never auto-accept).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VisualDiff {
    pub differing_pixels: u64,
    pub total_pixels: u64,
    pub max_channel_delta: u32,
}

impl VisualDiff {
    pub fn ratio(&self) -> f64 {
        if self.total_pixels == 0 {
            return 0.0;
        }
        self.differing_pixels as f64 / self.total_pixels as f64
    }

    pub fn verdict(&self, ratio_threshold: f64, delta_threshold: u32) -> &'static str {
        if self.ratio() <= ratio_threshold && self.max_channel_delta <= delta_threshold {
            "match"
        } else if self.ratio() <= ratio_threshold * 4.0 {
            "review_human_decides"
        } else {
            "mismatch"
        }
    }
}

/// Flake detector (D22): a test that flips pass/fail across
/// recent runs is quarantined with its history, not retried
/// into green.
pub fn flake_verdict(recent_results: &[bool]) -> &'static str {
    if recent_results.len() < 4 {
        return "insufficient_history";
    }
    let flips = recent_results
        .windows(2)
        .filter(|pair| pair[0] != pair[1])
        .count();
    let passes = recent_results.iter().filter(|r| **r).count();
    if flips >= 2 && passes > 0 && passes < recent_results.len() {
        "flaky_quarantine_named"
    } else if passes == recent_results.len() {
        "stable_pass"
    } else if passes == 0 {
        "stable_fail_real_bug"
    } else {
        "watch"
    }
}

/// Fixture registry (D23/D49): named fixtures with content
/// hash; a changed fixture without a version bump is an
/// audit failure.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FixtureRegistry {
    pub entries: BTreeMap<String, (u32, String)>, // name -> (version, hash_hex)
}

impl FixtureRegistry {
    pub fn register(
        &mut self,
        name: &str,
        version: u32,
        bytes: &[u8],
    ) -> Result<String, &'static str> {
        let hash_hex = format!("{:016x}", fixture_hash(bytes));
        if let Some((old_version, old_hash)) = self.entries.get(name) {
            if *old_hash != hash_hex && version <= *old_version {
                return Err("wf_fixture_changed_without_version_bump");
            }
        }
        self.entries
            .insert(name.to_string(), (version, hash_hex.clone()));
        Ok(hash_hex)
    }
}

/// Perf regression judge (D12): p95 comparison with a noise
/// band; small samples are labelled insufficient, never
/// judged as regressions or improvements.
pub fn perf_regression_verdict(
    baseline_p95_ms: f64,
    candidate_p95_ms: f64,
    samples: u32,
) -> &'static str {
    if samples < 30 {
        return "insufficient_samples_named";
    }
    if baseline_p95_ms <= 0.0 {
        return "no_baseline_named";
    }
    let ratio = candidate_p95_ms / baseline_p95_ms;
    if ratio > 1.10 {
        "regression_over_10pct"
    } else if ratio < 0.90 {
        "improvement_over_10pct"
    } else {
        "within_noise_band"
    }
}

pub fn percentile_ms(samples: &mut [u64], percentile: u32) -> Option<u64> {
    if samples.is_empty() {
        return None;
    }
    samples.sort_unstable();
    let rank = ((percentile as usize * samples.len()).div_ceil(100)).clamp(1, samples.len());
    Some(samples[rank - 1])
}

// ----------------------------------------------------------------
// F20 Deployment and observability (RM-7951..8000)
// ----------------------------------------------------------------

/// Cache-header policy per asset class (D33): fingerprinted
/// assets immutable, HTML revalidated, API never stored,
/// service worker script always revalidated.
pub fn deployment_cache_header(path: &str, fingerprinted: bool) -> &'static str {
    if path.ends_with("sw.js") || path.ends_with("service-worker.js") {
        "no-cache"
    } else if fingerprinted {
        "public, max-age=31536000, immutable"
    } else if path.ends_with(".html") || path.ends_with('/') {
        "no-cache"
    } else if path.starts_with("/api/") {
        "no-store"
    } else if path.ends_with(".wasm") {
        "public, max-age=86400, stale-while-revalidate=604800"
    } else {
        "public, max-age=3600"
    }
}

/// Precache manifest diff (D33/D20): what the new service
/// worker must fetch, what it can reuse, what it deletes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrecacheDiff {
    pub fetch: Vec<String>,
    pub reuse: Vec<String>,
    pub delete: Vec<String>,
}

pub fn precache_diff(
    old: &BTreeMap<String, String>,
    new: &BTreeMap<String, String>,
) -> PrecacheDiff {
    let mut diff = PrecacheDiff {
        fetch: Vec::new(),
        reuse: Vec::new(),
        delete: Vec::new(),
    };
    for (path, hash) in new {
        match old.get(path) {
            Some(old_hash) if old_hash == hash => diff.reuse.push(path.clone()),
            _ => diff.fetch.push(path.clone()),
        }
    }
    for path in old.keys() {
        if !new.contains_key(path) {
            diff.delete.push(path.clone());
        }
    }
    diff
}

/// Error-budget / SLO tracker (D16): burn rate over the
/// window decides whether releases freeze.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SloWindow {
    pub total_events: u64,
    pub bad_events: u64,
    pub target_ratio: f64, // e.g. 0.999
}

impl SloWindow {
    pub fn bad_ratio(&self) -> f64 {
        if self.total_events == 0 {
            return 0.0;
        }
        self.bad_events as f64 / self.total_events as f64
    }

    pub fn budget_remaining_ratio(&self) -> f64 {
        let allowed = 1.0 - self.target_ratio;
        if allowed <= 0.0 {
            return 0.0;
        }
        (1.0 - self.bad_ratio() / allowed).clamp(0.0, 1.0)
    }

    pub fn release_decision(&self) -> &'static str {
        let remaining = self.budget_remaining_ratio();
        if remaining <= 0.0 {
            "freeze_releases_budget_exhausted"
        } else if remaining < 0.25 {
            "canary_only_budget_low"
        } else {
            "normal_rollout"
        }
    }
}

/// Canary rollout plan (D47): staged percentages with a
/// health gate between stages; rollback is one step back,
/// never a rebuild.
pub fn rollout_stages() -> Vec<u32> {
    vec![1, 5, 25, 50, 100]
}

pub fn rollout_decision(
    current_percent: u32,
    error_ratio: f64,
    baseline_error_ratio: f64,
) -> &'static str {
    if error_ratio > baseline_error_ratio * 2.0 + 0.001 {
        "rollback_previous_version"
    } else if current_percent >= 100 {
        "fully_rolled_out"
    } else {
        "advance_next_stage"
    }
}

/// Observability event schema validation (D16/D36/D44):
/// allowlisted fields only, no scene content, no free-text
/// user data, durations bucketed.
pub const ALLOWED_EVENT_FIELDS: &[&str] = &[
    "event",
    "tier",
    "quality",
    "duration_bucket_ms",
    "error_code",
    "browser_family",
    "device_class",
    "version",
];

pub fn validate_observability_event(fields: &BTreeMap<String, String>) -> Vec<String> {
    let mut problems = Vec::new();
    for key in fields.keys() {
        if !ALLOWED_EVENT_FIELDS.contains(&key.as_str()) {
            problems.push(format!("field_not_allowlisted:{key}"));
        }
    }
    if !fields.contains_key("event") {
        problems.push("missing_event_name".to_string());
    }
    if let Some(duration) = fields.get("duration_bucket_ms") {
        if duration.parse::<u64>().is_err() {
            problems.push("duration_not_bucketed_number".to_string());
        }
    }
    problems
}

pub fn bucket_duration_ms(ms: u64) -> u64 {
    match ms {
        0..=10 => 10,
        11..=50 => 50,
        51..=100 => 100,
        101..=250 => 250,
        251..=500 => 500,
        501..=1000 => 1000,
        1001..=2500 => 2500,
        2501..=5000 => 5000,
        _ => 10_000,
    }
}

/// Deployment proof bundle (D49): version, asset hashes,
/// matrix summary, and rollback target in one record the
/// release gate checks before promotion.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeploymentProof {
    pub version: String,
    pub asset_hashes: BTreeMap<String, String>,
    pub matrix_passing: u32,
    pub matrix_required: u32,
    pub rollback_version: Option<String>,
}

impl DeploymentProof {
    pub fn gate_issues(&self) -> Vec<&'static str> {
        let mut issues = Vec::new();
        if self.version.is_empty() {
            issues.push("wf_deploy_no_version");
        }
        if self.asset_hashes.is_empty() {
            issues.push("wf_deploy_no_asset_hashes");
        }
        if self.matrix_passing < self.matrix_required {
            issues.push("wf_deploy_matrix_incomplete");
        }
        if self.rollback_version.is_none() {
            issues.push("wf_deploy_no_rollback_target");
        }
        issues
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codec_and_caption_choices() {
        let support = CodecSupport {
            h264: true,
            vp9: true,
            av1: false,
            hevc: false,
            aac: true,
            opus: true,
        };
        assert_eq!(choose_codecs(&support, false).0, "vp9");
        assert_eq!(caption_offset_estimate(&[100, 110, 900, 105]), Some(107));
        assert_eq!(caption_sync_verdict(120), "apply_offset_correction");
    }

    #[test]
    fn audio_ducking_and_capture_cap() {
        let plan = AudioBusPlan::new(1.0, 0.8, 0.5);
        assert!(plan.needs_limiter());
        assert!(plan.ducked_music_gain(true, 12.0) < 0.25);
        let capture = capture_plan("granted", 3840, 2160, 1920 * 1080);
        assert_eq!(capture.state, "camera_ready_capped_named");
        assert!(capture.width <= 1920);
    }

    #[test]
    fn stream_latency_abr_and_tokens() {
        let latency = StreamLatency {
            capture_ms: 33,
            encode_ms: 40,
            network_ms: 80,
            jitter_buffer_ms: 120,
            decode_ms: 20,
            present_ms: 16,
        };
        assert_eq!(latency.class(), "interactive");
        assert_eq!(latency.dominant_stage(), "jitter_buffer");
        assert_eq!(abr_select(500, 3, 0), 0);
        assert_eq!(abr_select(10_000, 0, 5), 1);
        let token = StreamToken {
            stream_id: "s1".into(),
            scope: "view",
            expires_at_ms: 1000,
        };
        assert!(stream_token_allows(&token, "s1", "view", 10).is_ok());
        assert!(stream_token_allows(&token, "s1", "publish", 10).is_err());
    }

    #[test]
    fn matrix_flake_and_perf_judges() {
        let targets = vec![MatrixTarget {
            browser: "chrome".into(),
            tier: "webgl2".into(),
            device_class: "desktop".into(),
            required: true,
        }];
        let coverage = matrix_coverage(&targets, &[], 0, 1000);
        assert!(!coverage.gate_green());
        assert_eq!(coverage.missing_required.len(), 1);
        assert_eq!(
            flake_verdict(&[true, false, true, false, true]),
            "flaky_quarantine_named"
        );
        assert_eq!(
            perf_regression_verdict(10.0, 12.0, 100),
            "regression_over_10pct"
        );
        assert_eq!(percentile_ms(&mut [1, 2, 3, 4, 100], 95), Some(100));
    }

    #[test]
    fn deployment_policies() {
        assert_eq!(deployment_cache_header("/sw.js", false), "no-cache");
        assert_eq!(
            deployment_cache_header("/assets/app.abc.js", true),
            "public, max-age=31536000, immutable"
        );
        let slo = SloWindow {
            total_events: 100_000,
            bad_events: 200,
            target_ratio: 0.999,
        };
        assert_eq!(slo.release_decision(), "freeze_releases_budget_exhausted");
        assert_eq!(bucket_duration_ms(123), 250);
        assert_eq!(
            rollout_decision(5, 0.01, 0.001),
            "rollback_previous_version"
        );
    }
}
