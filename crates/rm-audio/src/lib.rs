//! Audio decoding, deterministic timeline mixing, and WAV export.
//!
//! Decoding uses Symphonia (pure Rust): WAV, MP3, OGG/Vorbis, and
//! FLAC are enabled. A file in any other format, or a codec Symphonia
//! cannot decode, is a typed error — never silently treated as
//! silence.
//!
//! Mixing is a pure function of the project timeline: clips are
//! trimmed, gained (dB), faded, optionally looped, resampled to
//! 48 kHz stereo, and summed. Resampling is linear interpolation —
//! simple and deterministic, with audible aliasing on large rate
//! ratios; a windowed-sinc resampler is future work, stated here
//! rather than hidden. Clipping protection is a soft-knee limiter
//! above |x| = 0.9 (asymptote 1.0); the pre-limiter peak is always
//! reported so authors can fix gain staging instead of relying on it.
#![forbid(unsafe_code)]

use std::path::{Path, PathBuf};

use rm_core::{AudioClip, Project};
use serde::Serialize;
use symphonia::core::codecs::audio::AudioDecoderOptions;
use symphonia::core::errors::Error as SymphoniaError;
use symphonia::core::formats::probe::Hint;
use symphonia::core::formats::{FormatOptions, TrackType};
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;

pub mod finishing;

// Phase B wiring: mega write-all modules (docs/mega/*-cells.md).
pub mod pack_audio_qa;
pub mod pack_localization;

/// Mix output sample rate (Hz) and channel count, always.
pub const MIX_SAMPLE_RATE: u32 = 48_000;
pub const MIX_CHANNELS: usize = 2;

#[derive(Debug, thiserror::Error)]
pub enum AudioError {
    #[error("cannot open audio file {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("unsupported or undecodable audio file {path}: {message}")]
    Decode { path: PathBuf, message: String },
    #[error("audio file {path} decoded to zero samples")]
    Empty { path: PathBuf },
    #[error("{0}")]
    Validation(String),
}

/// Decoded audio: interleaved f32 samples in [-1, 1] nominal.
#[derive(Debug, Clone, PartialEq)]
pub struct DecodedAudio {
    pub sample_rate: u32,
    pub channels: usize,
    pub samples: Vec<f32>,
}

impl DecodedAudio {
    pub fn frames(&self) -> usize {
        self.samples.len().checked_div(self.channels).unwrap_or(0)
    }
    pub fn duration_seconds(&self) -> f64 {
        if self.sample_rate == 0 {
            0.0
        } else {
            self.frames() as f64 / self.sample_rate as f64
        }
    }
    /// Sample of one channel at a frame index (0 outside range).
    fn channel_sample(&self, frame: usize, channel: usize) -> f32 {
        if frame >= self.frames() || self.channels == 0 {
            return 0.0;
        }
        // Mono duplicates to both channels; >2 channels use the
        // first two (documented; surround downmix is future work).
        let source_channel = if self.channels == 1 {
            0
        } else {
            channel.min(self.channels - 1)
        };
        self.samples[frame * self.channels + source_channel]
    }
}

/// Decode an audio file (WAV/MP3/OGG/FLAC) to interleaved f32.
pub fn decode_file(path: &Path) -> Result<DecodedAudio, AudioError> {
    let file = std::fs::File::open(path).map_err(|source| AudioError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    let mss = MediaSourceStream::new(Box::new(file), Default::default());
    let mut hint = Hint::new();
    if let Some(extension) = path.extension().and_then(|e| e.to_str()) {
        hint.with_extension(extension);
    }
    let decode_err = |message: String| AudioError::Decode {
        path: path.to_path_buf(),
        message,
    };
    let mut format = symphonia::default::get_probe()
        .probe(
            &hint,
            mss,
            FormatOptions::default(),
            MetadataOptions::default(),
        )
        .map_err(|e| decode_err(format!("probe failed: {e}")))?;
    let track = format
        .default_track(TrackType::Audio)
        .ok_or_else(|| decode_err("no audio track".into()))?;
    let track_id = track.id;
    let codec_params = track
        .codec_params
        .as_ref()
        .and_then(|params| params.audio())
        .ok_or_else(|| decode_err("missing audio codec parameters".into()))?
        .clone();
    let mut decoder = symphonia::default::get_codecs()
        .make_audio_decoder(&codec_params, &AudioDecoderOptions::default())
        .map_err(|e| decode_err(format!("unsupported codec: {e}")))?;

    let mut samples: Vec<f32> = Vec::new();
    let mut sample_rate = 0u32;
    let mut channels = 0usize;
    loop {
        let packet = match format.next_packet() {
            Ok(Some(packet)) => packet,
            Ok(None) => break,
            Err(SymphoniaError::ResetRequired) => {
                return Err(decode_err(
                    "chained stream reset required (unsupported)".into(),
                ));
            }
            Err(e) => return Err(decode_err(format!("read failed: {e}"))),
        };
        while !format.metadata().is_latest() {
            format.metadata().pop();
        }
        if packet.track_id != track_id {
            continue;
        }
        match decoder.decode(&packet) {
            Ok(buffer) => {
                let spec = buffer.spec();
                if sample_rate == 0 {
                    sample_rate = spec.rate();
                    channels = spec.channels().count();
                } else if spec.rate() != sample_rate || spec.channels().count() != channels {
                    return Err(decode_err(
                        "sample rate/channel count changes mid-stream (unsupported)".into(),
                    ));
                }
                let mut interleaved = vec![0.0f32; buffer.samples_interleaved()];
                buffer.copy_to_slice_interleaved(&mut interleaved);
                samples.extend_from_slice(&interleaved);
            }
            // A single bad packet must not kill the whole file;
            // Symphonia documents skipping decode errors.
            Err(SymphoniaError::DecodeError(_)) | Err(SymphoniaError::IoError(_)) => continue,
            Err(e) => return Err(decode_err(format!("decode failed: {e}"))),
        }
    }
    if samples.is_empty() || sample_rate == 0 || channels == 0 {
        return Err(AudioError::Empty {
            path: path.to_path_buf(),
        });
    }
    Ok(DecodedAudio {
        sample_rate,
        channels,
        samples,
    })
}

/// One clip prepared for mixing: decoded source plus timeline
/// placement. Built from project clips/dialogue by
/// [`prepare_project_mix`], or directly in tests.
#[derive(Debug, Clone)]
pub struct MixClip {
    pub audio: DecodedAudio,
    pub start_frame: u64,
    pub trim_start_seconds: f64,
    pub duration_frames: Option<u64>,
    pub gain_db: f32,
    pub fade_in_frames: u64,
    pub fade_out_frames: u64,
    pub loop_clip: bool,
}

impl MixClip {
    pub fn from_project_clip(clip: &AudioClip, audio: DecodedAudio) -> MixClip {
        MixClip {
            audio,
            start_frame: clip.start_frame,
            trim_start_seconds: clip.trim_start_seconds,
            duration_frames: clip.duration_frames,
            gain_db: clip.gain_db,
            fade_in_frames: clip.fade_in_frames,
            fade_out_frames: clip.fade_out_frames,
            loop_clip: clip.loop_clip,
        }
    }
}

/// Result of a mix: 48 kHz stereo interleaved f32 plus statistics.
#[derive(Debug, Clone, Serialize)]
pub struct MixStats {
    pub sample_rate: u32,
    pub channels: usize,
    pub frames: usize,
    pub duration_seconds: f64,
    /// Peak absolute sample before the soft limiter.
    pub peak_before_limiter: f32,
    /// Peak absolute sample in the delivered mix (<= 1.0).
    pub peak: f32,
    pub rms: f32,
    /// Samples the limiter had to pull down (|x| > 0.9 pre-limit).
    pub limited_samples: usize,
    pub clips_mixed: usize,
}

#[derive(Debug, Clone)]
pub struct MixResult {
    pub samples: Vec<f32>,
    pub stats: MixStats,
}

/// Soft-knee limiter: linear to 0.9, then a tanh knee asymptoting
/// to 1.0. Deterministic and memoryless.
pub fn soft_limit(x: f32) -> f32 {
    let magnitude = x.abs();
    if magnitude <= 0.9 {
        x
    } else {
        x.signum() * (0.9 + 0.1 * ((magnitude - 0.9) / 0.1).tanh())
    }
}

/// Linear-interpolation resample of one channel. `position` is in
/// source frames (fractional). Documented quality limit: linear.
fn resampled(audio: &DecodedAudio, position: f64, channel: usize) -> f32 {
    if position < 0.0 {
        return 0.0;
    }
    let index = position.floor() as usize;
    let fraction = (position - index as f64) as f32;
    let a = audio.channel_sample(index, channel);
    let b = audio.channel_sample(index + 1, channel);
    a + (b - a) * fraction
}

/// Mix clips onto a timeline of `total_frames` video frames at
/// `fps`. Output length is exactly
/// `round(total_frames / fps * 48000)` sample frames, so audio and
/// video durations agree to the sample.
/// Mix without the soft limiter (bus stems / finishing chain
/// input). Same placement/fade/resample math as [`mix`].
pub fn mix_unlimited(clips: &[MixClip], fps: u32, total_frames: u64) -> Vec<f32> {
    let total_samples =
        ((total_frames as f64 / fps.max(1) as f64) * MIX_SAMPLE_RATE as f64).round() as usize;
    let mut out = vec![0.0f32; total_samples * MIX_CHANNELS];
    let samples_per_frame = MIX_SAMPLE_RATE as f64 / fps.max(1) as f64;

    for clip in clips {
        let gain = 10f32.powf(clip.gain_db / 20.0);
        let start_sample = (clip.start_frame as f64 * samples_per_frame).round() as usize;
        let source_frames = clip.audio.frames();
        let trim_frames = (clip.trim_start_seconds * clip.audio.sample_rate as f64).round();
        let available_source = (source_frames as f64 - trim_frames).max(0.0);
        let available_seconds = if clip.audio.sample_rate > 0 {
            available_source / clip.audio.sample_rate as f64
        } else {
            0.0
        };
        let clip_samples = match clip.duration_frames {
            Some(frames) => (frames as f64 * samples_per_frame).round() as usize,
            None => (available_seconds * MIX_SAMPLE_RATE as f64).round() as usize,
        };
        let fade_in = (clip.fade_in_frames as f64 * samples_per_frame).round() as usize;
        let fade_out = (clip.fade_out_frames as f64 * samples_per_frame).round() as usize;
        let rate_ratio = clip.audio.sample_rate as f64 / MIX_SAMPLE_RATE as f64;

        for i in 0..clip_samples {
            let target = start_sample + i;
            if target >= total_samples {
                break;
            }
            let mut source_position = trim_frames + i as f64 * rate_ratio;
            if clip.loop_clip {
                if available_source <= 0.0 {
                    break;
                }
                source_position = trim_frames + (source_position - trim_frames) % available_source;
            } else if source_position >= source_frames as f64 {
                break;
            }
            let mut envelope = gain;
            if fade_in > 0 && i < fade_in {
                envelope *= i as f32 / fade_in as f32;
            }
            if fade_out > 0 && i + fade_out >= clip_samples {
                envelope *= (clip_samples - i) as f32 / fade_out as f32;
            }
            for channel in 0..MIX_CHANNELS {
                out[target * MIX_CHANNELS + channel] +=
                    resampled(&clip.audio, source_position, channel) * envelope;
            }
        }
    }

    out
}

pub fn mix(clips: &[MixClip], fps: u32, total_frames: u64) -> MixResult {
    let mut out = mix_unlimited(clips, fps, total_frames);
    let total_samples = out.len() / MIX_CHANNELS;
    let peak_before = out.iter().fold(0.0f32, |peak, s| peak.max(s.abs()));
    let limited = out.iter().filter(|s| s.abs() > 0.9).count();
    for sample in out.iter_mut() {
        *sample = soft_limit(*sample);
    }
    let peak = out.iter().fold(0.0f32, |peak, s| peak.max(s.abs()));
    let rms = if out.is_empty() {
        0.0
    } else {
        (out.iter().map(|s| (*s as f64).powi(2)).sum::<f64>() / out.len() as f64).sqrt() as f32
    };
    MixResult {
        stats: MixStats {
            sample_rate: MIX_SAMPLE_RATE,
            channels: MIX_CHANNELS,
            frames: total_samples,
            duration_seconds: total_samples as f64 / MIX_SAMPLE_RATE as f64,
            peak_before_limiter: peak_before,
            peak,
            rms,
            limited_samples: limited,
            clips_mixed: clips.len(),
        },
        samples: out,
    }
}

/// Load every audio asset a project references (clips + dialogue
/// voice files) and prepare the mix inputs. Missing/undecodable
/// files are errors naming the clip/line.
pub fn prepare_project_mix(
    project: &Project,
    project_dir: &Path,
) -> Result<Vec<MixClip>, AudioError> {
    Ok(prepare_project_buses(project, project_dir)?
        .into_iter()
        .map(|(_, clip)| clip)
        .collect())
}

/// Like [`prepare_project_mix`] but each clip carries its mix
/// bus (dialogue/music/effects) for stems and ducking.
pub fn prepare_project_buses(
    project: &Project,
    project_dir: &Path,
) -> Result<Vec<(finishing::Bus, MixClip)>, AudioError> {
    let mut clips = Vec::new();
    // Multi-scene: each scene's clips/dialogue offset by the
    // scene's global start (transition overlaps included).
    let scene_views: Vec<(u64, Project)> = if project.is_multi_scene() {
        let starts = project.scene_starts();
        (0..project.scenes.len())
            .map(|i| (starts[i], project.materialize_scene(i)))
            .collect()
    } else {
        vec![(0, project.clone())]
    };
    for (offset, scene_project) in &scene_views {
        for clip in &scene_project.audio_clips {
            let path = rm_core::resolve_asset_path(project_dir, &clip.file)
                .map_err(|e| AudioError::Validation(e.to_string()))?;
            let audio = decode_file(&path)
                .map_err(|e| AudioError::Validation(format!("audio clip '{}': {e}", clip.id)))?;
            let mut mix_clip = MixClip::from_project_clip(clip, audio);
            mix_clip.start_frame += offset;
            clips.push((finishing::Bus::classify(clip), mix_clip));
        }
        for (index, line) in scene_project.dialogue.iter().enumerate() {
            if let Some(file) = &line.audio {
                let path = rm_core::resolve_asset_path(project_dir, file)
                    .map_err(|e| AudioError::Validation(e.to_string()))?;
                let audio = decode_file(&path).map_err(|e| {
                    AudioError::Validation(format!("dialogue line {index} audio: {e}"))
                })?;
                clips.push((
                    finishing::Bus::Dialogue,
                    MixClip {
                        audio,
                        start_frame: line.start_frame + offset,
                        trim_start_seconds: 0.0,
                        duration_frames: Some(line.duration_frames),
                        gain_db: line.gain_db,
                        fade_in_frames: 0,
                        fade_out_frames: 0,
                        loop_clip: false,
                    },
                ));
            }
        }
    }
    Ok(clips)
}

/// Mix a whole project (clips + dialogue) to 48 kHz stereo.
pub fn mix_project(project: &Project, project_dir: &Path) -> Result<MixResult, AudioError> {
    let clips = prepare_project_mix(project, project_dir)?;
    Ok(mix(&clips, project.fps, project.duration_frames))
}

/// Write interleaved f32 samples as 16-bit PCM WAV.
pub fn write_wav(
    path: &Path,
    samples: &[f32],
    sample_rate: u32,
    channels: usize,
) -> Result<(), AudioError> {
    let bytes = wav_bytes(samples, sample_rate, channels);
    std::fs::write(path, bytes).map_err(|source| AudioError::Io {
        path: path.to_path_buf(),
        source,
    })
}

/// Encode 16-bit PCM WAV bytes (also used by tests).
pub fn wav_bytes(samples: &[f32], sample_rate: u32, channels: usize) -> Vec<u8> {
    let channels = channels.max(1) as u16;
    let bits_per_sample: u16 = 16;
    let block_align = channels * bits_per_sample / 8;
    let byte_rate = sample_rate * block_align as u32;
    let data_len = (samples.len() * 2) as u32;
    let mut out = Vec::with_capacity(44 + samples.len() * 2);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_len).to_le_bytes());
    out.extend_from_slice(b"WAVE");
    out.extend_from_slice(b"fmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM
    out.extend_from_slice(&channels.to_le_bytes());
    out.extend_from_slice(&sample_rate.to_le_bytes());
    out.extend_from_slice(&byte_rate.to_le_bytes());
    out.extend_from_slice(&block_align.to_le_bytes());
    out.extend_from_slice(&bits_per_sample.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_len.to_le_bytes());
    for sample in samples {
        let clamped = sample.clamp(-1.0, 1.0);
        let value = (clamped * i16::MAX as f32).round() as i16;
        out.extend_from_slice(&value.to_le_bytes());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone(sample_rate: u32, channels: usize, frames: usize, amplitude: f32) -> DecodedAudio {
        DecodedAudio {
            sample_rate,
            channels,
            samples: vec![amplitude; frames * channels],
        }
    }

    fn clip(audio: DecodedAudio, start_frame: u64) -> MixClip {
        MixClip {
            audio,
            start_frame,
            trim_start_seconds: 0.0,
            duration_frames: None,
            gain_db: 0.0,
            fade_in_frames: 0,
            fade_out_frames: 0,
            loop_clip: false,
        }
    }

    #[test]
    fn mix_places_clip_at_frame_and_applies_gain() {
        // 30fps: frame 30 = 1.0s = sample 48000. -6.02dB ~ half.
        let mut c = clip(tone(48_000, 1, 48_000, 0.8), 30);
        c.gain_db = -6.0206;
        let result = mix(&[c], 30, 90);
        assert_eq!(result.stats.frames, 144_000);
        assert_eq!(result.samples[0], 0.0);
        let at_start = result.samples[48_000 * 2];
        assert!((at_start - 0.4).abs() < 0.01, "got {at_start}");
        // Mono duplicates to both channels.
        assert_eq!(result.samples[48_000 * 2], result.samples[48_000 * 2 + 1]);
        assert!(result.stats.peak <= 1.0);
        assert_eq!(result.stats.limited_samples, 0);
    }

    #[test]
    fn fades_trim_and_loop() {
        // Trim 0.5s of a 1s clip, fade in over 15 frames (0.5s).
        let mut c = clip(tone(48_000, 1, 48_000, 1.0), 0);
        c.trim_start_seconds = 0.5;
        c.fade_in_frames = 15;
        c.gain_db = -20.0; // 0.1 amplitude, below limiter knee
        let result = mix(&[c], 30, 30);
        assert_eq!(result.samples[0], 0.0, "fade starts at zero");
        let mid = result.samples[12_000 * 2];
        assert!((mid - 0.05).abs() < 0.005, "half fade, got {mid}");
        // After trimmed source ends (0.5s), silence.
        assert_eq!(result.samples[30_000 * 2], 0.0);

        // Loop a 0.25s clip across a full second.
        let mut looping = clip(tone(48_000, 1, 12_000, 0.5), 0);
        looping.duration_frames = Some(30);
        looping.loop_clip = true;
        looping.gain_db = -20.0;
        let result = mix(&[looping], 30, 30);
        assert!(result.samples[40_000 * 2] > 0.04, "loop keeps playing");
    }

    #[test]
    fn resample_changes_length_not_pitch_content() {
        // 22050 Hz source, 1 second, mixed into 48 kHz timeline.
        let c = clip(tone(22_050, 1, 22_050, 0.5), 0);
        let mut c = c;
        c.gain_db = -20.0;
        let result = mix(&[c], 30, 60);
        assert_eq!(result.stats.frames, 96_000);
        assert!(result.samples[47_000 * 2] > 0.04, "still sounding at ~1s");
        assert_eq!(result.samples[60_000 * 2], 0.0, "ended after 1s");
    }

    #[test]
    fn soft_limiter_bounds_peak_and_reports() {
        assert_eq!(soft_limit(0.5), 0.5);
        assert!(soft_limit(2.0) <= 1.0 && soft_limit(2.0) > 0.99);
        assert!(soft_limit(-2.0) >= -1.0);
        let loud = clip(tone(48_000, 2, 48_000, 0.9), 0);
        let result = mix(&[loud.clone(), loud], 30, 30);
        assert!(result.stats.peak_before_limiter > 1.7);
        assert!(result.stats.peak <= 1.0);
        assert!(result.stats.limited_samples > 0);
        assert!(result.stats.rms > 0.5);
    }

    #[test]
    fn wav_roundtrip_through_symphonia() {
        let samples: Vec<f32> = (0..4800)
            .map(|i| (i as f32 / 4800.0 * std::f32::consts::TAU * 4.0).sin() * 0.5)
            .collect();
        let stereo: Vec<f32> = samples.iter().flat_map(|s| [*s, *s]).collect();
        let path =
            std::env::temp_dir().join(format!("rustmotion-audio-test-{}.wav", std::process::id()));
        write_wav(&path, &stereo, 48_000, 2).expect("write wav");
        let decoded = decode_file(&path).expect("decode wav");
        let _ = std::fs::remove_file(&path);
        assert_eq!(decoded.sample_rate, 48_000);
        assert_eq!(decoded.channels, 2);
        assert_eq!(decoded.frames(), 4800);
        assert!((decoded.samples[100] - stereo[100]).abs() < 0.001);
    }

    #[test]
    fn decode_missing_and_garbage_files_error() {
        assert!(decode_file(Path::new("/nonexistent/nope.wav")).is_err());
        let path = std::env::temp_dir().join(format!(
            "rustmotion-audio-garbage-{}.wav",
            std::process::id()
        ));
        std::fs::write(&path, b"not audio at all").expect("write garbage");
        let result = decode_file(&path);
        let _ = std::fs::remove_file(&path);
        assert!(result.is_err(), "garbage must be a typed error");
    }
}
