//! Audio finishing (Wave 20, RM-1711/1712/1721/1737): mix buses
//! (dialogue/music/effects) with sidechain ducking, EQ /
//! compressor / limiter chain, BS.1770-style gated loudness
//! measurement, true-peak estimation, audio QA (clipping,
//! silence, DC offset, channel layout, sample rate), stems, and
//! WAV export at 16/24-bit PCM or 32-bit float with sample-rate
//! conversion.
//!
//! Honest limits: resampling is linear interpolation (as in the
//! base mixer); true peak is a 4x Catmull-Rom oversampling
//! estimate, not a certified BS.1770 meter; loudness uses the
//! standard 48 kHz K-weighting coefficients with absolute +
//! relative gating and is cross-checked against FFmpeg loudnorm
//! in CI.

use std::path::Path;

use rm_core::{AudioClip, Project};
use serde::Serialize;

use crate::{
    mix_unlimited, prepare_project_buses, AudioError, MixClip, MIX_CHANNELS, MIX_SAMPLE_RATE,
};

/// Mix bus a clip belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Bus {
    Dialogue,
    Music,
    Effects,
}

impl Bus {
    pub fn as_str(self) -> &'static str {
        match self {
            Bus::Dialogue => "dialogue",
            Bus::Music => "music",
            Bus::Effects => "effects",
        }
    }
    pub fn parse(text: &str) -> Result<Bus, AudioError> {
        match text.trim().to_ascii_lowercase().as_str() {
            "dialogue" | "voice" => Ok(Bus::Dialogue),
            "music" => Ok(Bus::Music),
            "effects" | "fx" | "sfx" => Ok(Bus::Effects),
            other => Err(AudioError::Validation(format!(
                "unknown audio bus '{other}' (dialogue|music|effects)"
            ))),
        }
    }
    /// Explicit `role` wins; otherwise infer from the clip id
    /// (music/score/bgm -> music, voice/dialogue/line -> dialogue,
    /// everything else effects).
    pub fn classify(clip: &AudioClip) -> Bus {
        if let Some(role) = &clip.role {
            if let Ok(bus) = Bus::parse(role) {
                return bus;
            }
        }
        let id = clip.id.to_ascii_lowercase();
        if id.contains("music") || id.contains("score") || id.contains("bgm") {
            Bus::Music
        } else if id.contains("voice") || id.contains("dialogue") || id.contains("line") {
            Bus::Dialogue
        } else {
            Bus::Effects
        }
    }
    pub fn all() -> [Bus; 3] {
        [Bus::Dialogue, Bus::Music, Bus::Effects]
    }
}

/// Finishing chain settings. Defaults are a sensible dialogue
/// mix: music ducks 8 dB under dialogue, gentle compression,
/// -1 dBTP ceiling.
#[derive(Debug, Clone, Serialize)]
pub struct FinishSettings {
    pub dialogue_gain_db: f32,
    pub music_gain_db: f32,
    pub effects_gain_db: f32,
    /// How much music/effects duck under dialogue, dB.
    pub duck_db: f32,
    /// Dialogue RMS threshold that engages ducking, dBFS.
    pub duck_threshold_db: f32,
    pub eq_low_shelf_db: f32,
    pub eq_presence_db: f32,
    pub eq_high_shelf_db: f32,
    pub compressor_threshold_db: f32,
    pub compressor_ratio: f32,
    pub compressor_attack_ms: f32,
    pub compressor_release_ms: f32,
    pub makeup_gain_db: f32,
    /// True-peak ceiling, dBTP.
    pub ceiling_dbtp: f32,
}

impl Default for FinishSettings {
    fn default() -> FinishSettings {
        FinishSettings {
            dialogue_gain_db: 0.0,
            music_gain_db: 0.0,
            effects_gain_db: 0.0,
            duck_db: 8.0,
            duck_threshold_db: -40.0,
            eq_low_shelf_db: 0.0,
            eq_presence_db: 0.0,
            eq_high_shelf_db: 0.0,
            compressor_threshold_db: -18.0,
            compressor_ratio: 3.0,
            compressor_attack_ms: 10.0,
            compressor_release_ms: 120.0,
            makeup_gain_db: 0.0,
            ceiling_dbtp: -1.0,
        }
    }
}

impl FinishSettings {
    pub fn validate(&self) -> Result<(), AudioError> {
        let ranges = [
            ("duck_db", self.duck_db, 0.0, 24.0),
            ("compressor_ratio", self.compressor_ratio, 1.0, 20.0),
            ("ceiling_dbtp", self.ceiling_dbtp, -12.0, 0.0),
            ("eq_low_shelf_db", self.eq_low_shelf_db, -15.0, 15.0),
            ("eq_presence_db", self.eq_presence_db, -15.0, 15.0),
            ("eq_high_shelf_db", self.eq_high_shelf_db, -15.0, 15.0),
        ];
        for (name, value, min, max) in ranges {
            if !value.is_finite() || !(min..=max).contains(&value) {
                return Err(AudioError::Validation(format!(
                    "{name} {value} out of range {min}..={max}"
                )));
            }
        }
        Ok(())
    }
    fn bus_gain_db(&self, bus: Bus) -> f32 {
        match bus {
            Bus::Dialogue => self.dialogue_gain_db,
            Bus::Music => self.music_gain_db,
            Bus::Effects => self.effects_gain_db,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct AudioQa {
    pub sample_rate: u32,
    pub channels: usize,
    pub duration_seconds: f64,
    pub peak_dbfs: f64,
    pub true_peak_dbtp: f64,
    pub rms_dbfs: f64,
    /// BS.1770-style gated integrated loudness, LUFS
    /// (None for silence).
    pub integrated_lufs: Option<f64>,
    pub loudness_range_lu: Option<f64>,
    pub clipping_samples: usize,
    pub dc_offset: f64,
    pub silence_spans: Vec<(f64, f64)>,
    pub longest_silence_seconds: f64,
    pub issues: Vec<String>,
}

fn dbfs(amplitude: f64) -> f64 {
    if amplitude <= 0.0 {
        -120.0
    } else {
        20.0 * amplitude.log10()
    }
}

/// True-peak estimate: 4x Catmull-Rom oversampling.
pub fn true_peak(samples: &[f32], channels: usize) -> f32 {
    if channels == 0 || samples.is_empty() {
        return 0.0;
    }
    let frames = samples.len() / channels;
    let at = |frame: i64, channel: usize| -> f32 {
        if frame < 0 || frame as usize >= frames {
            0.0
        } else {
            samples[frame as usize * channels + channel]
        }
    };
    let mut peak = 0.0f32;
    for frame in 0..frames as i64 {
        for channel in 0..channels {
            let p0 = at(frame - 1, channel);
            let p1 = at(frame, channel);
            let p2 = at(frame + 1, channel);
            let p3 = at(frame + 2, channel);
            peak = peak.max(p1.abs());
            for step in 1..4 {
                let t = step as f32 / 4.0;
                let value = 0.5
                    * ((2.0 * p1)
                        + (-p0 + p2) * t
                        + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * t * t
                        + (-p0 + 3.0 * p1 - 3.0 * p2 + p3) * t * t * t);
                peak = peak.max(value.abs());
            }
        }
    }
    peak
}

struct Biquad {
    b: [f64; 3],
    a: [f64; 3],
    x: [f64; 2],
    y: [f64; 2],
}

impl Biquad {
    fn new(b: [f64; 3], a: [f64; 3]) -> Biquad {
        Biquad {
            b,
            a,
            x: [0.0; 2],
            y: [0.0; 2],
        }
    }
    fn process(&mut self, input: f64) -> f64 {
        let output = self.b[0] * input + self.b[1] * self.x[0] + self.b[2] * self.x[1]
            - self.a[1] * self.y[0]
            - self.a[2] * self.y[1];
        self.x = [input, self.x[0]];
        self.y = [output, self.y[0]];
        output
    }
    /// RBJ peaking/shelf design.
    fn peaking(sample_rate: f64, freq: f64, q: f64, gain_db: f64) -> Biquad {
        let a = 10f64.powf(gain_db / 40.0);
        let w = 2.0 * std::f64::consts::PI * freq / sample_rate;
        let alpha = w.sin() / (2.0 * q);
        let cos = w.cos();
        let b = [1.0 + alpha * a, -2.0 * cos, 1.0 - alpha * a];
        let acoef = [1.0 + alpha / a, -2.0 * cos, 1.0 - alpha / a];
        Biquad::normalized(b, acoef)
    }
    fn low_shelf(sample_rate: f64, freq: f64, gain_db: f64) -> Biquad {
        let a = 10f64.powf(gain_db / 40.0);
        let w = 2.0 * std::f64::consts::PI * freq / sample_rate;
        let alpha = w.sin() / 2.0 * ((2.0f64).sqrt());
        let cos = w.cos();
        let sqrt_a = a.sqrt();
        let b = [
            a * ((a + 1.0) - (a - 1.0) * cos + 2.0 * sqrt_a * alpha),
            2.0 * a * ((a - 1.0) - (a + 1.0) * cos),
            a * ((a + 1.0) - (a - 1.0) * cos - 2.0 * sqrt_a * alpha),
        ];
        let acoef = [
            (a + 1.0) + (a - 1.0) * cos + 2.0 * sqrt_a * alpha,
            -2.0 * ((a - 1.0) + (a + 1.0) * cos),
            (a + 1.0) + (a - 1.0) * cos - 2.0 * sqrt_a * alpha,
        ];
        Biquad::normalized(b, acoef)
    }
    fn high_shelf(sample_rate: f64, freq: f64, gain_db: f64) -> Biquad {
        let a = 10f64.powf(gain_db / 40.0);
        let w = 2.0 * std::f64::consts::PI * freq / sample_rate;
        let alpha = w.sin() / 2.0 * ((2.0f64).sqrt());
        let cos = w.cos();
        let sqrt_a = a.sqrt();
        let b = [
            a * ((a + 1.0) + (a - 1.0) * cos + 2.0 * sqrt_a * alpha),
            -2.0 * a * ((a - 1.0) + (a + 1.0) * cos),
            a * ((a + 1.0) + (a - 1.0) * cos - 2.0 * sqrt_a * alpha),
        ];
        let acoef = [
            (a + 1.0) - (a - 1.0) * cos + 2.0 * sqrt_a * alpha,
            2.0 * ((a - 1.0) - (a + 1.0) * cos),
            (a + 1.0) - (a - 1.0) * cos - 2.0 * sqrt_a * alpha,
        ];
        Biquad::normalized(b, acoef)
    }
    fn normalized(b: [f64; 3], a: [f64; 3]) -> Biquad {
        Biquad::new(
            [b[0] / a[0], b[1] / a[0], b[2] / a[0]],
            [1.0, a[1] / a[0], a[2] / a[0]],
        )
    }
}

/// K-weighted gated integrated loudness (BS.1770 style).
/// Returns (integrated LUFS, loudness range LU) or None for
/// silence. Coefficients are the standard 48 kHz pair.
pub fn integrated_loudness(
    samples: &[f32],
    sample_rate: u32,
    channels: usize,
) -> Option<(f64, f64)> {
    if channels == 0 || samples.is_empty() || sample_rate == 0 {
        return None;
    }
    let frames = samples.len() / channels;
    // K-weighting per channel.
    let mut weighted = vec![0.0f64; frames];
    for channel in 0..channels {
        let mut shelf = Biquad::new(
            [1.53512485958697, -2.69169618940638, 1.19839281085285],
            [1.0, -1.69065929318241, 0.73248077421585],
        );
        let mut highpass =
            Biquad::new([1.0, -2.0, 1.0], [1.0, -1.99004745483398, 0.99007225036621]);
        for frame in 0..frames {
            let input = samples[frame * channels + channel] as f64;
            let value = highpass.process(shelf.process(input));
            weighted[frame] += value * value;
        }
    }
    // 400 ms blocks, 75% overlap (100 ms hop).
    let block = (sample_rate as usize * 4 / 10).max(1);
    let hop = (sample_rate as usize / 10).max(1);
    let mut block_loudness: Vec<f64> = Vec::new();
    let mut start = 0usize;
    while start + block <= frames {
        let mean_square: f64 = weighted[start..start + block].iter().sum::<f64>() / block as f64;
        if mean_square > 0.0 {
            block_loudness.push(-0.691 + 10.0 * mean_square.log10());
        }
        start += hop;
    }
    if block_loudness.is_empty() {
        // Shorter than one block: measure whole signal.
        let mean_square: f64 = weighted.iter().sum::<f64>() / frames.max(1) as f64;
        if mean_square <= 0.0 {
            return None;
        }
        return Some((-0.691 + 10.0 * mean_square.log10(), 0.0));
    }
    // Absolute gate -70 LUFS, then relative gate -10 LU.
    let gated: Vec<f64> = block_loudness
        .iter()
        .copied()
        .filter(|l| *l > -70.0)
        .collect();
    if gated.is_empty() {
        return None;
    }
    let mean_energy = |values: &[f64]| -> f64 {
        values
            .iter()
            .map(|l| 10f64.powf((l + 0.691) / 10.0))
            .sum::<f64>()
            / values.len() as f64
    };
    let preliminary = -0.691 + 10.0 * mean_energy(&gated).log10();
    let relative: Vec<f64> = gated
        .iter()
        .copied()
        .filter(|l| *l > preliminary - 10.0)
        .collect();
    if relative.is_empty() {
        return None;
    }
    let integrated = -0.691 + 10.0 * mean_energy(&relative).log10();
    // LRA: 10th..95th percentile of gated short-term loudness.
    let mut sorted = gated.clone();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let percentile = |p: f64| -> f64 {
        let index = ((sorted.len() as f64 - 1.0) * p).round() as usize;
        sorted[index.min(sorted.len() - 1)]
    };
    let lra = (percentile(0.95) - percentile(0.10)).max(0.0);
    Some((integrated, lra))
}

/// Full audio QA over interleaved samples (RM-1712/1721).
pub fn audio_qa(samples: &[f32], sample_rate: u32, channels: usize) -> AudioQa {
    let frames = samples.len().checked_div(channels).unwrap_or(0);
    let duration = if sample_rate == 0 {
        0.0
    } else {
        frames as f64 / sample_rate as f64
    };
    let peak = samples.iter().fold(0.0f32, |p, s| p.max(s.abs()));
    let rms = if samples.is_empty() {
        0.0
    } else {
        (samples.iter().map(|s| (*s as f64).powi(2)).sum::<f64>() / samples.len() as f64).sqrt()
    };
    let dc = if samples.is_empty() {
        0.0
    } else {
        samples.iter().map(|s| *s as f64).sum::<f64>() / samples.len() as f64
    };
    let clipping = samples.iter().filter(|s| s.abs() >= 0.999).count();
    // Silence spans: 100 ms windows below -60 dBFS RMS.
    let window = (sample_rate as usize / 10).max(1);
    let mut spans: Vec<(f64, f64)> = Vec::new();
    let mut silent_start: Option<usize> = None;
    let mut frame = 0usize;
    while frame < frames {
        let end = (frame + window).min(frames);
        let mut sum = 0.0f64;
        for f in frame..end {
            for c in 0..channels {
                sum += (samples[f * channels + c] as f64).powi(2);
            }
        }
        let window_rms = (sum / ((end - frame) * channels.max(1)) as f64).sqrt();
        let silent = window_rms < 0.001;
        match (silent, silent_start) {
            (true, None) => silent_start = Some(frame),
            (false, Some(start)) => {
                spans.push((
                    start as f64 / sample_rate as f64,
                    frame as f64 / sample_rate as f64,
                ));
                silent_start = None;
            }
            _ => {}
        }
        frame = end;
    }
    if let Some(start) = silent_start {
        spans.push((start as f64 / sample_rate as f64, duration));
    }
    let longest = spans.iter().map(|(a, b)| b - a).fold(0.0, f64::max);
    let loudness = integrated_loudness(samples, sample_rate, channels);
    let mut issues = Vec::new();
    if clipping > 0 {
        issues.push(format!("{clipping} clipping samples at/above 0.999"));
    }
    if dc.abs() > 0.01 {
        issues.push(format!("DC offset {dc:.4} exceeds 0.01"));
    }
    if peak == 0.0 {
        issues.push("audio is silent".into());
    }
    if longest > 2.0 {
        issues.push(format!("longest silence {longest:.2}s exceeds 2s"));
    }
    if ![44_100, 48_000, 96_000].contains(&sample_rate) {
        issues.push(format!("unusual sample rate {sample_rate} Hz"));
    }
    if channels != 1 && channels != 2 {
        issues.push(format!("channel layout {channels}ch is not mono/stereo"));
    }
    AudioQa {
        sample_rate,
        channels,
        duration_seconds: duration,
        peak_dbfs: dbfs(peak as f64),
        true_peak_dbtp: dbfs(true_peak(samples, channels) as f64),
        rms_dbfs: dbfs(rms),
        integrated_lufs: loudness.map(|(i, _)| i),
        loudness_range_lu: loudness.map(|(_, l)| l),
        clipping_samples: clipping,
        dc_offset: dc,
        silence_spans: spans,
        longest_silence_seconds: longest,
        issues,
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct StemReport {
    pub bus: Bus,
    pub clips: usize,
    pub qa: AudioQa,
}

#[derive(Debug, Clone)]
pub struct FinishedMix {
    pub samples: Vec<f32>,
    pub sample_rate: u32,
    pub channels: usize,
    pub stems: Vec<(Bus, Vec<f32>)>,
    pub stem_reports: Vec<StemReport>,
    pub qa: AudioQa,
    pub ducked_seconds: f64,
}

/// Ducking envelope: gain (linear, <=1) per sample frame for
/// non-dialogue buses, driven by dialogue RMS in 10 ms windows
/// with attack/release smoothing.
fn duck_envelope(dialogue: &[f32], settings: &FinishSettings) -> (Vec<f32>, f64) {
    let frames = dialogue.len() / MIX_CHANNELS;
    let window = (MIX_SAMPLE_RATE as usize / 100).max(1);
    let threshold = 10f32.powf(settings.duck_threshold_db / 20.0);
    let duck_gain = 10f32.powf(-settings.duck_db / 20.0);
    let mut envelope = vec![1.0f32; frames];
    let mut current = 1.0f32;
    let attack = 0.35f32;
    let release = 0.05f32;
    let mut ducked_frames = 0usize;
    let mut frame = 0usize;
    while frame < frames {
        let end = (frame + window).min(frames);
        let mut sum = 0.0f64;
        for f in frame..end {
            for c in 0..MIX_CHANNELS {
                sum += (dialogue[f * MIX_CHANNELS + c] as f64).powi(2);
            }
        }
        let rms = (sum / ((end - frame) * MIX_CHANNELS) as f64).sqrt() as f32;
        let target = if rms > threshold { duck_gain } else { 1.0 };
        let coefficient = if target < current { attack } else { release };
        current += (target - current) * coefficient;
        if current < 0.99 {
            ducked_frames += end - frame;
        }
        for slot in &mut envelope[frame..end] {
            *slot = current;
        }
        frame = end;
    }
    (envelope, ducked_frames as f64 / MIX_SAMPLE_RATE as f64)
}

fn apply_eq(samples: &mut [f32], settings: &FinishSettings) {
    if settings.eq_low_shelf_db == 0.0
        && settings.eq_presence_db == 0.0
        && settings.eq_high_shelf_db == 0.0
    {
        return;
    }
    let rate = MIX_SAMPLE_RATE as f64;
    for channel in 0..MIX_CHANNELS {
        let mut low = Biquad::low_shelf(rate, 120.0, settings.eq_low_shelf_db as f64);
        let mut presence = Biquad::peaking(rate, 3_000.0, 0.9, settings.eq_presence_db as f64);
        let mut high = Biquad::high_shelf(rate, 8_000.0, settings.eq_high_shelf_db as f64);
        let mut index = channel;
        while index < samples.len() {
            let value = high.process(presence.process(low.process(samples[index] as f64)));
            samples[index] = value as f32;
            index += MIX_CHANNELS;
        }
    }
}

fn apply_compressor(samples: &mut [f32], settings: &FinishSettings) {
    let threshold = 10f32.powf(settings.compressor_threshold_db / 20.0);
    let makeup = 10f32.powf(settings.makeup_gain_db / 20.0);
    let attack_coeff =
        (-1.0 / (settings.compressor_attack_ms.max(0.1) / 1000.0 * MIX_SAMPLE_RATE as f32)).exp();
    let release_coeff =
        (-1.0 / (settings.compressor_release_ms.max(1.0) / 1000.0 * MIX_SAMPLE_RATE as f32)).exp();
    let mut envelope = 0.0f32;
    let frames = samples.len() / MIX_CHANNELS;
    for frame in 0..frames {
        let level = (0..MIX_CHANNELS)
            .map(|c| samples[frame * MIX_CHANNELS + c].abs())
            .fold(0.0f32, f32::max);
        let coefficient = if level > envelope {
            attack_coeff
        } else {
            release_coeff
        };
        envelope = coefficient * envelope + (1.0 - coefficient) * level;
        let gain = if envelope > threshold && settings.compressor_ratio > 1.0 {
            let over_db = 20.0 * (envelope / threshold).log10();
            let reduction_db = over_db * (1.0 - 1.0 / settings.compressor_ratio);
            10f32.powf(-reduction_db / 20.0)
        } else {
            1.0
        };
        for c in 0..MIX_CHANNELS {
            samples[frame * MIX_CHANNELS + c] *= gain * makeup;
        }
    }
}

/// Ceiling limiter: lookahead-free gain ride to the true-peak
/// ceiling (measured with the oversampling estimate, two
/// iterations so inter-sample peaks respect the ceiling).
fn apply_ceiling(samples: &mut [f32], ceiling_dbtp: f32) {
    let ceiling = 10f32.powf(ceiling_dbtp / 20.0);
    for _ in 0..2 {
        let peak = true_peak(samples, MIX_CHANNELS);
        if peak <= ceiling || peak == 0.0 {
            break;
        }
        let gain = ceiling / peak;
        for sample in samples.iter_mut() {
            *sample *= gain;
        }
    }
}

/// Finish a project mix: buses -> ducking -> EQ -> compressor ->
/// ceiling. Stems are the per-bus signals after bus gain and
/// ducking (pre master chain), so they sum to the pre-master mix.
pub fn finish_project(
    project: &Project,
    project_dir: &Path,
    settings: &FinishSettings,
) -> Result<FinishedMix, AudioError> {
    settings.validate()?;
    let buses = prepare_project_buses(project, project_dir)?;
    finish_buses(&buses, project.fps, project.duration_frames, settings)
}

pub fn finish_buses(
    buses: &[(Bus, MixClip)],
    fps: u32,
    total_frames: u64,
    settings: &FinishSettings,
) -> Result<FinishedMix, AudioError> {
    settings.validate()?;
    let mut stems: Vec<(Bus, Vec<f32>)> = Vec::new();
    let mut stem_reports = Vec::new();
    let mut raw: Vec<(Bus, Vec<f32>, usize)> = Vec::new();
    for bus in Bus::all() {
        let clips: Vec<MixClip> = buses
            .iter()
            .filter(|(b, _)| *b == bus)
            .map(|(_, clip)| clip.clone())
            .collect();
        let count = clips.len();
        let mut samples = mix_unlimited(&clips, fps, total_frames);
        let gain = 10f32.powf(settings.bus_gain_db(bus) / 20.0);
        for sample in samples.iter_mut() {
            *sample *= gain;
        }
        raw.push((bus, samples, count));
    }
    let dialogue = raw
        .iter()
        .find(|(bus, _, _)| *bus == Bus::Dialogue)
        .map(|(_, samples, _)| samples.clone())
        .unwrap_or_default();
    let (envelope, ducked_seconds) = duck_envelope(&dialogue, settings);
    let frames = dialogue.len() / MIX_CHANNELS;
    let mut mix = vec![0.0f32; dialogue.len()];
    for (bus, samples, count) in raw {
        let mut stem = samples;
        if bus != Bus::Dialogue {
            for frame in 0..frames.min(stem.len() / MIX_CHANNELS) {
                for c in 0..MIX_CHANNELS {
                    stem[frame * MIX_CHANNELS + c] *= envelope[frame];
                }
            }
        }
        for (slot, value) in mix.iter_mut().zip(stem.iter()) {
            *slot += value;
        }
        stem_reports.push(StemReport {
            bus,
            clips: count,
            qa: audio_qa(&stem, MIX_SAMPLE_RATE, MIX_CHANNELS),
        });
        stems.push((bus, stem));
    }
    apply_eq(&mut mix, settings);
    apply_compressor(&mut mix, settings);
    apply_ceiling(&mut mix, settings.ceiling_dbtp);
    let qa = audio_qa(&mix, MIX_SAMPLE_RATE, MIX_CHANNELS);
    Ok(FinishedMix {
        samples: mix,
        sample_rate: MIX_SAMPLE_RATE,
        channels: MIX_CHANNELS,
        stems,
        stem_reports,
        qa,
        ducked_seconds,
    })
}

// ---- WAV export depths / rates (RM-1711) ----

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum WavDepth {
    Pcm16,
    Pcm24,
    Float32,
}

impl WavDepth {
    pub fn parse(text: &str) -> Result<WavDepth, AudioError> {
        match text.trim().to_ascii_lowercase().as_str() {
            "16" | "pcm16" => Ok(WavDepth::Pcm16),
            "24" | "pcm24" => Ok(WavDepth::Pcm24),
            "32" | "float32" | "f32" => Ok(WavDepth::Float32),
            other => Err(AudioError::Validation(format!(
                "unknown WAV bit depth '{other}' (16|24|32)"
            ))),
        }
    }
    pub fn bits(&self) -> u16 {
        match self {
            WavDepth::Pcm16 => 16,
            WavDepth::Pcm24 => 24,
            WavDepth::Float32 => 32,
        }
    }
}

/// Linear-interpolation sample-rate / channel conversion
/// (documented quality limit, same as the base mixer).
pub fn convert_rate_channels(
    samples: &[f32],
    from_rate: u32,
    from_channels: usize,
    to_rate: u32,
    to_channels: usize,
) -> Vec<f32> {
    if from_channels == 0 || to_channels == 0 || from_rate == 0 || to_rate == 0 {
        return Vec::new();
    }
    let from_frames = samples.len() / from_channels;
    let to_frames = ((from_frames as f64) * to_rate as f64 / from_rate as f64).round() as usize;
    let mut out = vec![0.0f32; to_frames * to_channels];
    for frame in 0..to_frames {
        let position = frame as f64 * from_rate as f64 / to_rate as f64;
        let index = position.floor() as usize;
        let fraction = (position - index as f64) as f32;
        for channel in 0..to_channels {
            let source_channel = if from_channels == 1 {
                0
            } else if to_channels == 1 {
                // Mono downmix averages in the caller loop below.
                channel
            } else {
                channel.min(from_channels - 1)
            };
            let sample_at = |f: usize, c: usize| -> f32 {
                if f >= from_frames {
                    0.0
                } else {
                    samples[f * from_channels + c]
                }
            };
            let value = if to_channels == 1 && from_channels > 1 {
                let mut sum = 0.0f32;
                for c in 0..from_channels {
                    let a = sample_at(index, c);
                    let b = sample_at(index + 1, c);
                    sum += a + (b - a) * fraction;
                }
                sum / from_channels as f32
            } else {
                let a = sample_at(index, source_channel);
                let b = sample_at(index + 1, source_channel);
                a + (b - a) * fraction
            };
            out[frame * to_channels + channel] = value;
        }
    }
    out
}

pub fn wav_bytes_depth(
    samples: &[f32],
    sample_rate: u32,
    channels: usize,
    depth: WavDepth,
) -> Vec<u8> {
    let channels = channels.max(1) as u16;
    let bits = depth.bits();
    let bytes_per_sample = (bits / 8) as u32;
    let block_align = channels as u32 * bytes_per_sample;
    let byte_rate = sample_rate * block_align;
    let data_len = samples.len() as u32 * bytes_per_sample;
    let format_tag: u16 = if depth == WavDepth::Float32 { 3 } else { 1 };
    let mut out = Vec::with_capacity(44 + data_len as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_len).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&format_tag.to_le_bytes());
    out.extend_from_slice(&channels.to_le_bytes());
    out.extend_from_slice(&sample_rate.to_le_bytes());
    out.extend_from_slice(&byte_rate.to_le_bytes());
    out.extend_from_slice(&(block_align as u16).to_le_bytes());
    out.extend_from_slice(&bits.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_len.to_le_bytes());
    for sample in samples {
        match depth {
            WavDepth::Pcm16 => {
                let value = (sample.clamp(-1.0, 1.0) * i16::MAX as f32).round() as i16;
                out.extend_from_slice(&value.to_le_bytes());
            }
            WavDepth::Pcm24 => {
                let value = (sample.clamp(-1.0, 1.0) * 8_388_607.0).round() as i32;
                out.extend_from_slice(&value.to_le_bytes()[..3]);
            }
            WavDepth::Float32 => {
                out.extend_from_slice(&sample.to_le_bytes());
            }
        }
    }
    out
}

pub fn write_wav_depth(
    path: &Path,
    samples: &[f32],
    sample_rate: u32,
    channels: usize,
    depth: WavDepth,
) -> Result<(), AudioError> {
    std::fs::write(path, wav_bytes_depth(samples, sample_rate, channels, depth)).map_err(|source| {
        AudioError::Io {
            path: path.to_path_buf(),
            source,
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::DecodedAudio;

    fn tone(freq: f32, seconds: f32, amplitude: f32) -> Vec<f32> {
        let frames = (MIX_SAMPLE_RATE as f32 * seconds) as usize;
        let mut out = Vec::with_capacity(frames * 2);
        for i in 0..frames {
            let value = (i as f32 / MIX_SAMPLE_RATE as f32 * freq * std::f32::consts::TAU).sin()
                * amplitude;
            out.push(value);
            out.push(value);
        }
        out
    }

    #[test]
    fn loudness_of_full_scale_sine_is_sane() {
        // 1 kHz sine at -3 dBFS peak, stereo: BS.1770 integrated
        // lands near -3 LUFS (K-weighting ~0 dB at 1 kHz, sine
        // RMS -3 dB below peak, two channels sum +3 dB).
        let samples = tone(1000.0, 2.0, std::f32::consts::FRAC_1_SQRT_2);
        let (integrated, lra) = integrated_loudness(&samples, MIX_SAMPLE_RATE, 2).unwrap();
        assert!(
            (-4.5..=-1.5).contains(&integrated),
            "integrated {integrated}"
        );
        assert!(lra < 2.0, "steady tone LRA {lra}");
        assert!(integrated_loudness(&[0.0; 4800], MIX_SAMPLE_RATE, 2).is_none());
        // 20 dB quieter measures ~20 LU lower.
        let quiet = tone(1000.0, 2.0, 0.07071);
        let (quiet_lufs, _) = integrated_loudness(&quiet, MIX_SAMPLE_RATE, 2).unwrap();
        assert!((integrated - quiet_lufs - 20.0).abs() < 0.5);
    }

    #[test]
    fn qa_detects_clipping_dc_silence() {
        let mut samples = tone(440.0, 1.0, 1.0);
        for sample in samples.iter_mut() {
            *sample += 0.05;
        }
        samples.extend(std::iter::repeat_n(
            0.0f32,
            MIX_SAMPLE_RATE as usize * 2 * 3,
        ));
        let qa = audio_qa(&samples, MIX_SAMPLE_RATE, 2);
        assert!(qa.clipping_samples > 0);
        assert!(qa.dc_offset.abs() > 0.01);
        assert!(qa.longest_silence_seconds > 2.5);
        assert!(!qa.issues.is_empty());
        assert!(qa.true_peak_dbtp >= qa.peak_dbfs - 0.01);
    }

    #[test]
    fn ducking_eq_compressor_ceiling() {
        let dialogue_audio = DecodedAudio {
            sample_rate: MIX_SAMPLE_RATE,
            channels: 1,
            samples: (0..MIX_SAMPLE_RATE as usize)
                .map(|i| (i as f32 * 0.1).sin() * 0.5)
                .collect(),
        };
        let music_audio = DecodedAudio {
            sample_rate: MIX_SAMPLE_RATE,
            channels: 1,
            samples: vec![0.5; MIX_SAMPLE_RATE as usize],
        };
        let clip = |audio: DecodedAudio| MixClip {
            audio,
            start_frame: 0,
            trim_start_seconds: 0.0,
            duration_frames: Some(30),
            gain_db: 0.0,
            fade_in_frames: 0,
            fade_out_frames: 0,
            loop_clip: false,
        };
        let buses = vec![
            (Bus::Dialogue, clip(dialogue_audio)),
            (Bus::Music, clip(music_audio)),
        ];
        let settings = FinishSettings {
            eq_presence_db: 3.0,
            ceiling_dbtp: -1.0,
            ..Default::default()
        };
        let finished = finish_buses(&buses, 30, 30, &settings).unwrap();
        assert!(
            finished.ducked_seconds > 0.5,
            "ducked {}",
            finished.ducked_seconds
        );
        let music_stem = &finished
            .stems
            .iter()
            .find(|(bus, _)| *bus == Bus::Music)
            .unwrap()
            .1;
        // Music stem ducked well below its raw 0.5 level once the
        // sidechain envelope has engaged (attack window excluded).
        let music_peak = music_stem[music_stem.len() / 2..]
            .iter()
            .fold(0.0f32, |p, s| p.max(s.abs()));
        assert!(music_peak < 0.3, "music peak {music_peak}");
        assert!(
            finished.qa.true_peak_dbtp <= -0.9,
            "ceiling respected: {}",
            finished.qa.true_peak_dbtp
        );
        assert_eq!(finished.stem_reports.len(), 3);
    }

    #[test]
    fn wav_depths_and_rate_conversion() {
        let samples = tone(440.0, 0.1, 0.5);
        for depth in [WavDepth::Pcm16, WavDepth::Pcm24, WavDepth::Float32] {
            let bytes = wav_bytes_depth(&samples, MIX_SAMPLE_RATE, 2, depth);
            assert_eq!(&bytes[..4], b"RIFF");
            let expected = 44 + samples.len() * (depth.bits() / 8) as usize;
            assert_eq!(bytes.len(), expected);
        }
        let converted = convert_rate_channels(&samples, MIX_SAMPLE_RATE, 2, 44_100, 1);
        assert_eq!(converted.len(), 4410);
        assert!(WavDepth::parse("24").is_ok());
        assert!(WavDepth::parse("12").is_err());
    }

    #[test]
    fn bus_classification() {
        let mut clip = AudioClip {
            uid: String::new(),
            id: "background-music".into(),
            file: "music.wav".into(),
            start_frame: 0,
            trim_start_seconds: 0.0,
            duration_frames: None,
            gain_db: 0.0,
            fade_in_frames: 0,
            fade_out_frames: 0,
            loop_clip: false,
            role: None,
        };
        assert_eq!(Bus::classify(&clip), Bus::Music);
        clip.role = Some("effects".into());
        assert_eq!(Bus::classify(&clip), Bus::Effects);
        clip.role = None;
        clip.id = "rain".into();
        assert_eq!(Bus::classify(&clip), Bus::Effects);
    }
}
