//! Plan 3 domain G16 (audio half) — audio QA and finishing models
//! (RM-8751..8800).
//!
//! Pure logic over caller-measured facts and sample buffers:
//! platform loudness targets, QA verdicts (loudness, true peak,
//! loudness range, silence, clipping, DC offset, phase), stem
//! completeness, ducking-plan validation, A/V sync drift, and
//! normalization decisions. Measurement itself lives in
//! `finishing.rs`; this module judges. No I/O. Not wired into
//! `lib.rs` yet — Phase B (see `docs/mega/production-cells.md`).

use serde::{Deserialize, Serialize};

// ---------------------------------------------------------------- targets

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct LoudnessTarget {
    pub platform: &'static str,
    pub integrated_lufs: f64,
    pub tolerance_lu: f64,
    pub true_peak_dbtp: f64,
}

/// Published platform loudness targets as planning constants.
/// Platforms change these; treat as defaults to re-verify, and
/// allow caller override via `LoudnessTarget` construction.
pub fn loudness_targets() -> Vec<LoudnessTarget> {
    vec![
        LoudnessTarget {
            platform: "youtube",
            integrated_lufs: -14.0,
            tolerance_lu: 1.0,
            true_peak_dbtp: -1.0,
        },
        LoudnessTarget {
            platform: "spotify",
            integrated_lufs: -14.0,
            tolerance_lu: 1.0,
            true_peak_dbtp: -1.0,
        },
        LoudnessTarget {
            platform: "apple-podcasts",
            integrated_lufs: -16.0,
            tolerance_lu: 1.0,
            true_peak_dbtp: -1.0,
        },
        LoudnessTarget {
            platform: "broadcast-ebu-r128",
            integrated_lufs: -23.0,
            tolerance_lu: 0.5,
            true_peak_dbtp: -1.0,
        },
        LoudnessTarget {
            platform: "broadcast-atsc-a85",
            integrated_lufs: -24.0,
            tolerance_lu: 2.0,
            true_peak_dbtp: -2.0,
        },
        LoudnessTarget {
            platform: "tiktok",
            integrated_lufs: -14.0,
            tolerance_lu: 1.0,
            true_peak_dbtp: -1.0,
        },
    ]
}

pub fn loudness_target(platform: &str) -> Option<LoudnessTarget> {
    loudness_targets()
        .into_iter()
        .find(|t| t.platform == platform)
}

// ---------------------------------------------------------------- QA verdict

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AudioMeasurements {
    pub integrated_lufs: f64,
    pub true_peak_dbtp: f64,
    pub loudness_range_lu: f64,
    pub sample_peak_dbfs: f64,
    /// Longest run of near-silence, seconds.
    pub longest_silence_secs: f64,
    pub clipped_samples: u64,
    pub dc_offset: f64,
    /// Stereo phase correlation in [-1, 1]; 1.0 for mono.
    pub phase_correlation: f64,
    pub duration_secs: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum QaSeverity {
    Pass,
    Warn,
    Fail,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct QaFinding {
    pub check: String,
    pub severity: QaSeverity,
    pub detail: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AudioQaVerdict {
    pub overall: QaSeverity,
    pub findings: Vec<QaFinding>,
}

impl AudioQaVerdict {
    pub fn passed(&self) -> bool {
        self.overall != QaSeverity::Fail
    }
}

fn finding(check: &str, severity: QaSeverity, detail: String) -> QaFinding {
    QaFinding {
        check: check.to_string(),
        severity,
        detail,
    }
}

/// Judge measurements against a platform target (D09). Every check
/// reports, pass or fail, so the report is auditable (D15).
pub fn audio_qa_verdict(m: &AudioMeasurements, target: &LoudnessTarget) -> AudioQaVerdict {
    let mut findings = Vec::new();
    let loud_err = (m.integrated_lufs - target.integrated_lufs).abs();
    findings.push(finding(
        "integrated_loudness",
        if loud_err <= target.tolerance_lu {
            QaSeverity::Pass
        } else if loud_err <= target.tolerance_lu * 2.0 {
            QaSeverity::Warn
        } else {
            QaSeverity::Fail
        },
        format!(
            "{:.1} LUFS vs target {:.1} ±{:.1}",
            m.integrated_lufs, target.integrated_lufs, target.tolerance_lu
        ),
    ));
    findings.push(finding(
        "true_peak",
        if m.true_peak_dbtp <= target.true_peak_dbtp {
            QaSeverity::Pass
        } else {
            QaSeverity::Fail
        },
        format!(
            "{:.2} dBTP vs ceiling {:.1}",
            m.true_peak_dbtp, target.true_peak_dbtp
        ),
    ));
    findings.push(finding(
        "clipping",
        if m.clipped_samples == 0 {
            QaSeverity::Pass
        } else {
            QaSeverity::Fail
        },
        format!("{} clipped sample(s)", m.clipped_samples),
    ));
    findings.push(finding(
        "silence",
        if m.longest_silence_secs <= 2.0 {
            QaSeverity::Pass
        } else if m.longest_silence_secs <= 5.0 {
            QaSeverity::Warn
        } else {
            QaSeverity::Fail
        },
        format!("longest silence {:.1}s", m.longest_silence_secs),
    ));
    findings.push(finding(
        "dc_offset",
        if m.dc_offset.abs() <= 0.001 {
            QaSeverity::Pass
        } else {
            QaSeverity::Warn
        },
        format!("DC offset {:.5}", m.dc_offset),
    ));
    findings.push(finding(
        "phase",
        if m.phase_correlation >= 0.0 {
            QaSeverity::Pass
        } else if m.phase_correlation >= -0.5 {
            QaSeverity::Warn
        } else {
            QaSeverity::Fail
        },
        format!("phase correlation {:.2}", m.phase_correlation),
    ));
    findings.push(finding(
        "loudness_range",
        if m.loudness_range_lu <= 20.0 {
            QaSeverity::Pass
        } else {
            QaSeverity::Warn
        },
        format!("LRA {:.1} LU", m.loudness_range_lu),
    ));
    let overall = if findings.iter().any(|f| f.severity == QaSeverity::Fail) {
        QaSeverity::Fail
    } else if findings.iter().any(|f| f.severity == QaSeverity::Warn) {
        QaSeverity::Warn
    } else {
        QaSeverity::Pass
    };
    AudioQaVerdict { overall, findings }
}

// ---------------------------------------------------------------- sample math

/// Peak, RMS, DC, and clipped count over interleaved samples.
/// Pure and deterministic; used for stems and spot checks.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SampleStats {
    pub peak: f32,
    pub rms_dbfs: f64,
    pub dc_offset: f64,
    pub clipped: u64,
    pub frames: usize,
}

pub fn sample_stats(samples: &[f32], channels: usize) -> SampleStats {
    let channels = channels.max(1);
    let mut peak = 0.0f32;
    let mut sum = 0.0f64;
    let mut sum_sq = 0.0f64;
    let mut clipped = 0u64;
    for &s in samples {
        let a = s.abs();
        if a > peak {
            peak = a;
        }
        if a >= 1.0 {
            clipped += 1;
        }
        sum += s as f64;
        sum_sq += (s as f64) * (s as f64);
    }
    let n = samples.len().max(1) as f64;
    let rms = (sum_sq / n).sqrt();
    SampleStats {
        peak,
        rms_dbfs: if rms > 0.0 {
            20.0 * rms.log10()
        } else {
            f64::NEG_INFINITY
        },
        dc_offset: sum / n,
        clipped,
        frames: samples.len() / channels,
    }
}

/// Longest run below `threshold_dbfs`, in seconds (per-frame max
/// across channels). Silence at the very start/end counts too;
/// callers may trim before judging.
pub fn longest_silence_secs(
    samples: &[f32],
    channels: usize,
    sample_rate: u32,
    threshold_dbfs: f64,
) -> f64 {
    if sample_rate == 0 || channels == 0 {
        return 0.0;
    }
    let threshold = 10f64.powf(threshold_dbfs / 20.0) as f32;
    let mut longest = 0usize;
    let mut run = 0usize;
    for frame in samples.chunks(channels) {
        let peak = frame.iter().fold(0.0f32, |m, s| m.max(s.abs()));
        if peak < threshold {
            run += 1;
            longest = longest.max(run);
        } else {
            run = 0;
        }
    }
    longest as f64 / sample_rate as f64
}

/// Stereo phase correlation; 1.0 when either channel is silent
/// (nothing to be out of phase with) or input is mono.
pub fn phase_correlation(samples: &[f32], channels: usize) -> f64 {
    if channels < 2 {
        return 1.0;
    }
    let (mut ll, mut rr, mut lr) = (0.0f64, 0.0f64, 0.0f64);
    for frame in samples.chunks(channels) {
        if frame.len() < 2 {
            break;
        }
        let (l, r) = (frame[0] as f64, frame[1] as f64);
        ll += l * l;
        rr += r * r;
        lr += l * r;
    }
    if ll == 0.0 || rr == 0.0 {
        return 1.0;
    }
    (lr / (ll.sqrt() * rr.sqrt())).clamp(-1.0, 1.0)
}

// ---------------------------------------------------------------- normalization

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum NormalizeMode {
    /// Single linear gain; preserves dynamics.
    Linear,
    /// Linear gain would breach the peak ceiling: dynamic
    /// (limiter/compressor) processing required, stated openly.
    Dynamic,
    /// Already within tolerance; leave it alone.
    None,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NormalizePlan {
    pub mode: NormalizeMode,
    pub gain_db: f64,
    pub predicted_true_peak_dbtp: f64,
}

pub fn normalize_plan(m: &AudioMeasurements, target: &LoudnessTarget) -> NormalizePlan {
    let gain = target.integrated_lufs - m.integrated_lufs;
    if gain.abs() <= target.tolerance_lu {
        return NormalizePlan {
            mode: NormalizeMode::None,
            gain_db: 0.0,
            predicted_true_peak_dbtp: m.true_peak_dbtp,
        };
    }
    let predicted = m.true_peak_dbtp + gain;
    NormalizePlan {
        mode: if predicted <= target.true_peak_dbtp {
            NormalizeMode::Linear
        } else {
            NormalizeMode::Dynamic
        },
        gain_db: gain,
        predicted_true_peak_dbtp: predicted,
    }
}

// ---------------------------------------------------------------- stems/ducking

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum StemKind {
    Dialogue,
    Music,
    Effects,
    /// Music-and-effects stem for dubbing/localization.
    MusicAndEffects,
    FullMix,
}

impl StemKind {
    pub fn label(&self) -> &'static str {
        match self {
            StemKind::Dialogue => "dialogue",
            StemKind::Music => "music",
            StemKind::Effects => "effects",
            StemKind::MusicAndEffects => "m-and-e",
            StemKind::FullMix => "full-mix",
        }
    }
}

/// Stems a delivery must contain. Dubbed/localized deliveries
/// additionally require M&E so dialogue can be replaced.
pub fn required_stems(localized: bool) -> Vec<StemKind> {
    let mut stems = vec![
        StemKind::Dialogue,
        StemKind::Music,
        StemKind::Effects,
        StemKind::FullMix,
    ];
    if localized {
        stems.push(StemKind::MusicAndEffects);
    }
    stems
}

pub fn missing_stems(present: &[StemKind], localized: bool) -> Vec<StemKind> {
    required_stems(localized)
        .into_iter()
        .filter(|s| !present.contains(s))
        .collect()
}

/// All stems must share duration (within one frame at 48 kHz,
/// modelled as 0.001s) or assembly will drift.
pub fn stem_durations_consistent(durations_secs: &[f64]) -> bool {
    if durations_secs.len() < 2 {
        return true;
    }
    let first = durations_secs[0];
    durations_secs.iter().all(|d| (d - first).abs() <= 0.001)
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DuckingPlan {
    /// How far music drops under dialogue, dB (positive number).
    pub depth_db: f64,
    pub attack_ms: f64,
    pub release_ms: f64,
    /// Dialogue level that triggers ducking, dBFS.
    pub threshold_dbfs: f64,
}

pub fn validate_ducking(plan: &DuckingPlan) -> Vec<String> {
    let mut problems = Vec::new();
    if !(0.0..=24.0).contains(&plan.depth_db) {
        problems.push(format!(
            "ducking depth {:.1} dB outside 0..=24",
            plan.depth_db
        ));
    }
    if plan.attack_ms <= 0.0 || plan.attack_ms > 500.0 {
        problems.push(format!("attack {:.0} ms outside (0, 500]", plan.attack_ms));
    }
    if plan.release_ms < plan.attack_ms {
        problems.push("release shorter than attack causes pumping".to_string());
    }
    if plan.release_ms > 5000.0 {
        problems.push(format!("release {:.0} ms over 5000", plan.release_ms));
    }
    if !(-60.0..=0.0).contains(&plan.threshold_dbfs) {
        problems.push(format!(
            "threshold {:.1} dBFS outside -60..=0",
            plan.threshold_dbfs
        ));
    }
    problems
}

// ---------------------------------------------------------------- sync

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SyncReport {
    pub offset_ms: f64,
    pub drift_ms_per_minute: f64,
    pub end_offset_ms: f64,
    /// Within broadcast lip-sync tolerance (+40/-60 ms modelled
    /// symmetrically as ±40 ms for the whole programme).
    pub within_tolerance: bool,
}

/// A/V sync from two measured anchor points (start/end offsets).
pub fn sync_report(start_offset_ms: f64, end_offset_ms: f64, duration_secs: f64) -> SyncReport {
    let minutes = (duration_secs / 60.0).max(f64::EPSILON);
    let drift = (end_offset_ms - start_offset_ms) / minutes;
    SyncReport {
        offset_ms: start_offset_ms,
        drift_ms_per_minute: drift,
        end_offset_ms,
        within_tolerance: start_offset_ms.abs() <= 40.0 && end_offset_ms.abs() <= 40.0,
    }
}

/// Sample-rate conversion plan: exact ratio reduced, and whether
/// it is an integer ratio (cheap) or needs a polyphase resampler.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ResamplePlan {
    pub from_hz: u32,
    pub to_hz: u32,
    pub ratio_num: u32,
    pub ratio_den: u32,
    pub integer_ratio: bool,
}

pub fn resample_plan(from_hz: u32, to_hz: u32) -> Option<ResamplePlan> {
    if from_hz == 0 || to_hz == 0 {
        return None;
    }
    let g = gcd(from_hz, to_hz);
    Some(ResamplePlan {
        from_hz,
        to_hz,
        ratio_num: to_hz / g,
        ratio_den: from_hz / g,
        integer_ratio: to_hz.is_multiple_of(from_hz) || from_hz.is_multiple_of(to_hz),
    })
}

fn gcd(mut a: u32, mut b: u32) -> u32 {
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a
}

#[cfg(test)]
mod tests {
    use super::*;

    fn good() -> AudioMeasurements {
        AudioMeasurements {
            integrated_lufs: -14.2,
            true_peak_dbtp: -1.5,
            loudness_range_lu: 8.0,
            sample_peak_dbfs: -1.6,
            longest_silence_secs: 0.5,
            clipped_samples: 0,
            dc_offset: 0.0001,
            phase_correlation: 0.8,
            duration_secs: 60.0,
        }
    }

    #[test]
    fn targets_and_verdict_pass_warn_fail() {
        let yt = loudness_target("youtube").unwrap();
        assert_eq!(yt.integrated_lufs, -14.0);
        assert!(loudness_target("nope").is_none());
        let v = audio_qa_verdict(&good(), &yt);
        assert_eq!(v.overall, QaSeverity::Pass);
        assert!(v.passed());
        assert_eq!(v.findings.len(), 7);
        let quiet = AudioMeasurements {
            integrated_lufs: -17.5,
            ..good()
        };
        assert_eq!(audio_qa_verdict(&quiet, &yt).overall, QaSeverity::Fail);
        let hot = AudioMeasurements {
            true_peak_dbtp: -0.2,
            ..good()
        };
        assert_eq!(audio_qa_verdict(&hot, &yt).overall, QaSeverity::Fail);
        let phasey = AudioMeasurements {
            phase_correlation: -0.9,
            ..good()
        };
        assert_eq!(audio_qa_verdict(&phasey, &yt).overall, QaSeverity::Fail);
        let gappy = AudioMeasurements {
            longest_silence_secs: 3.0,
            ..good()
        };
        assert_eq!(audio_qa_verdict(&gappy, &yt).overall, QaSeverity::Warn);
    }

    #[test]
    fn sample_stats_and_silence() {
        let samples = vec![0.5f32, -0.5, 1.0, -1.0, 0.0, 0.0];
        let stats = sample_stats(&samples, 2);
        assert_eq!(stats.peak, 1.0);
        assert_eq!(stats.clipped, 2);
        assert_eq!(stats.frames, 3);
        assert!(stats.dc_offset.abs() < 1e-9);
        let mut buf = vec![0.5f32; 100];
        buf.extend(vec![0.0f32; 480]);
        buf.extend(vec![0.5f32; 100]);
        let silence = longest_silence_secs(&buf, 1, 480, -50.0);
        assert!((silence - 1.0).abs() < 1e-9);
        assert_eq!(longest_silence_secs(&buf, 1, 0, -50.0), 0.0);
    }

    #[test]
    fn phase_correlation_cases() {
        let mono = vec![0.5f32, -0.5, 0.25];
        assert_eq!(phase_correlation(&mono, 1), 1.0);
        let in_phase = vec![0.5f32, 0.5, -0.5, -0.5];
        assert!((phase_correlation(&in_phase, 2) - 1.0).abs() < 1e-9);
        let out_phase = vec![0.5f32, -0.5, -0.5, 0.5];
        assert!((phase_correlation(&out_phase, 2) + 1.0).abs() < 1e-9);
        let silent_right = vec![0.5f32, 0.0, -0.5, 0.0];
        assert_eq!(phase_correlation(&silent_right, 2), 1.0);
    }

    #[test]
    fn normalize_decisions() {
        let yt = loudness_target("youtube").unwrap();
        assert_eq!(normalize_plan(&good(), &yt).mode, NormalizeMode::None);
        let quiet = AudioMeasurements {
            integrated_lufs: -20.0,
            true_peak_dbtp: -9.0,
            ..good()
        };
        let plan = normalize_plan(&quiet, &yt);
        assert_eq!(plan.mode, NormalizeMode::Linear);
        assert_eq!(plan.gain_db, 6.0);
        assert_eq!(plan.predicted_true_peak_dbtp, -3.0);
        let peaky = AudioMeasurements {
            integrated_lufs: -20.0,
            true_peak_dbtp: -1.2,
            ..good()
        };
        assert_eq!(normalize_plan(&peaky, &yt).mode, NormalizeMode::Dynamic);
    }

    #[test]
    fn stems_and_ducking_validation() {
        assert_eq!(required_stems(false).len(), 4);
        assert_eq!(required_stems(true).len(), 5);
        let present = vec![StemKind::Dialogue, StemKind::FullMix];
        assert_eq!(
            missing_stems(&present, true),
            vec![
                StemKind::Music,
                StemKind::Effects,
                StemKind::MusicAndEffects
            ]
        );
        assert!(stem_durations_consistent(&[60.0, 60.0005, 59.9995]));
        assert!(!stem_durations_consistent(&[60.0, 61.0]));
        let ok = DuckingPlan {
            depth_db: 8.0,
            attack_ms: 50.0,
            release_ms: 300.0,
            threshold_dbfs: -30.0,
        };
        assert!(validate_ducking(&ok).is_empty());
        let bad = DuckingPlan {
            depth_db: 40.0,
            attack_ms: 0.0,
            release_ms: 6000.0,
            threshold_dbfs: 5.0,
        };
        assert_eq!(validate_ducking(&bad).len(), 4);
    }

    #[test]
    fn sync_and_resample() {
        let r = sync_report(10.0, 30.0, 600.0);
        assert!(r.within_tolerance);
        assert!((r.drift_ms_per_minute - 2.0).abs() < 1e-9);
        assert!(!sync_report(0.0, 120.0, 600.0).within_tolerance);
        let plan = resample_plan(44_100, 48_000).unwrap();
        assert_eq!((plan.ratio_num, plan.ratio_den), (160, 147));
        assert!(!plan.integer_ratio);
        assert!(resample_plan(24_000, 48_000).unwrap().integer_ratio);
        assert!(resample_plan(0, 48_000).is_none());
    }
}
