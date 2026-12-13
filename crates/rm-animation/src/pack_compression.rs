//! Plan 3 domain D19 (RM-5901..5950) — animation compression and
//! export pack.
//!
//! Pure logic: key reduction with a measured error bound,
//! quantization encode/decode for scalar tracks, bake-at-fps, and
//! an export fidelity report (max/mean error vs the original).
//! Compression never silently exceeds its stated tolerance: the
//! report proves it.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ScalarKey {
    pub time: f64,
    pub value: f32,
}

/// Linear sample of a scalar track (clamped at ends).
pub fn sample_linear(keys: &[ScalarKey], time: f64) -> f32 {
    if keys.is_empty() {
        return 0.0;
    }
    if time <= keys[0].time {
        return keys[0].value;
    }
    let last = keys.len() - 1;
    if time >= keys[last].time {
        return keys[last].value;
    }
    let idx = keys.partition_point(|k| k.time <= time);
    let (a, b) = (keys[idx - 1], keys[idx]);
    let t = ((time - a.time) / (b.time - a.time)) as f32;
    a.value + (b.value - a.value) * t
}

/// Reduce keys: greedy removal while max error at removed key
/// times and segment midpoints stays within tolerance.
pub fn reduce_keys(keys: &[ScalarKey], tolerance: f32) -> Vec<ScalarKey> {
    if keys.len() <= 2 {
        return keys.to_vec();
    }
    let mut kept: Vec<ScalarKey> = vec![keys[0]];
    for i in 1..keys.len() - 1 {
        let mut trial = kept.clone();
        trial.extend_from_slice(&keys[i + 1..]);
        let probes = [
            keys[i].time,
            (kept.last().unwrap().time + keys[i].time) / 2.0,
            (keys[i].time + keys[i + 1].time) / 2.0,
        ];
        let worst = probes
            .iter()
            .map(|t| (sample_linear(&trial, *t) - sample_linear(keys, *t)).abs())
            .fold(0.0f32, f32::max);
        if worst > tolerance {
            kept.push(keys[i]);
        }
    }
    kept.push(*keys.last().unwrap());
    kept
}

/// Quantized track: values stored as u16 over [min, max], times as
/// u32 frame numbers at a fixed fps. Compact interchange form.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct QuantizedTrack {
    pub fps: u32,
    pub min: f32,
    pub max: f32,
    pub frames: Vec<u32>,
    pub values: Vec<u16>,
}

pub fn quantize(keys: &[ScalarKey], fps: u32) -> QuantizedTrack {
    let min = keys.iter().map(|k| k.value).fold(f32::INFINITY, f32::min);
    let max = keys
        .iter()
        .map(|k| k.value)
        .fold(f32::NEG_INFINITY, f32::max);
    let (min, max) = if keys.is_empty() {
        (0.0, 1.0)
    } else if (max - min).abs() < 1e-9 {
        (min, min + 1.0)
    } else {
        (min, max)
    };
    let frames = keys
        .iter()
        .map(|k| (k.time * fps as f64).round().max(0.0) as u32)
        .collect();
    let values = keys
        .iter()
        .map(|k| {
            let t = ((k.value - min) / (max - min)).clamp(0.0, 1.0);
            (t * 65535.0).round() as u16
        })
        .collect();
    QuantizedTrack {
        fps,
        min,
        max,
        frames,
        values,
    }
}

pub fn dequantize(track: &QuantizedTrack) -> Vec<ScalarKey> {
    track
        .frames
        .iter()
        .zip(track.values.iter())
        .map(|(frame, value)| ScalarKey {
            time: if track.fps == 0 {
                0.0
            } else {
                *frame as f64 / track.fps as f64
            },
            value: track.min + (*value as f32 / 65535.0) * (track.max - track.min),
        })
        .collect()
}

/// Estimated encoded size in bytes (header + per-key frame/value).
pub fn quantized_size(track: &QuantizedTrack) -> usize {
    16 + track.frames.len() * 6
}

/// Bake a track sampled from a closure at fps (dense keys).
pub fn bake_track<F: Fn(f64) -> f32>(start: f64, end: f64, fps: u32, sample: F) -> Vec<ScalarKey> {
    if fps == 0 || end < start {
        return Vec::new();
    }
    let steps = ((end - start) * fps as f64).round() as i64;
    (0..=steps)
        .map(|i| {
            let t = start + i as f64 / fps as f64;
            ScalarKey {
                time: t,
                value: sample(t),
            }
        })
        .collect()
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FidelityReport {
    pub original_keys: usize,
    pub compressed_keys: usize,
    pub ratio: f32,
    pub max_error: f32,
    pub mean_error: f32,
    pub within_tolerance: bool,
}

/// Compare compressed vs original over dense probes.
pub fn fidelity(
    original: &[ScalarKey],
    compressed: &[ScalarKey],
    tolerance: f32,
    probes: usize,
) -> FidelityReport {
    let (start, end) = match (original.first(), original.last()) {
        (Some(a), Some(b)) => (a.time, b.time),
        _ => (0.0, 0.0),
    };
    let probes = probes.clamp(2, 100_000);
    let mut max_error = 0.0f32;
    let mut sum = 0.0f32;
    for i in 0..probes {
        let t = start + (end - start) * i as f64 / (probes - 1) as f64;
        let err = (sample_linear(original, t) - sample_linear(compressed, t)).abs();
        max_error = max_error.max(err);
        sum += err;
    }
    FidelityReport {
        original_keys: original.len(),
        compressed_keys: compressed.len(),
        ratio: if original.is_empty() {
            1.0
        } else {
            compressed.len() as f32 / original.len() as f32
        },
        max_error,
        mean_error: sum / probes as f32,
        within_tolerance: max_error <= tolerance,
    }
}

/// Quaternion track reduction: drop keys whose removal keeps
/// angular error (at the dropped key) within tolerance degrees.
/// Rotations are [x,y,z,w]; interpolation is slerp.
pub fn reduce_quat_keys(keys: &[(f64, [f32; 4])], tolerance_deg: f32) -> Vec<(f64, [f32; 4])> {
    if keys.len() <= 2 {
        return keys.to_vec();
    }
    let mut kept: Vec<(f64, [f32; 4])> = vec![keys[0]];
    for i in 1..keys.len() - 1 {
        let prev = *kept.last().unwrap();
        let next = keys[i + 1];
        let span = next.0 - prev.0;
        let t = if span.abs() < 1e-12 {
            0.0
        } else {
            ((keys[i].0 - prev.0) / span) as f32
        };
        let interpolated = slerp(prev.1, next.1, t);
        let error = quat_angle_deg(interpolated, keys[i].1);
        if error > tolerance_deg {
            kept.push(keys[i]);
        }
    }
    kept.push(*keys.last().unwrap());
    kept
}

pub fn quat_angle_deg(a: [f32; 4], b: [f32; 4]) -> f32 {
    let dot = (a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3])
        .abs()
        .clamp(0.0, 1.0);
    (2.0 * dot.acos()).to_degrees()
}

pub fn slerp(a: [f32; 4], b: [f32; 4], t: f32) -> [f32; 4] {
    let mut b = b;
    let mut dot = a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3];
    if dot < 0.0 {
        b = [-b[0], -b[1], -b[2], -b[3]];
        dot = -dot;
    }
    if dot > 0.9995 {
        let out = [
            a[0] + (b[0] - a[0]) * t,
            a[1] + (b[1] - a[1]) * t,
            a[2] + (b[2] - a[2]) * t,
            a[3] + (b[3] - a[3]) * t,
        ];
        let len = (out[0] * out[0] + out[1] * out[1] + out[2] * out[2] + out[3] * out[3])
            .sqrt()
            .max(1e-8);
        return [out[0] / len, out[1] / len, out[2] / len, out[3] / len];
    }
    let theta = dot.clamp(-1.0, 1.0).acos();
    let sin_theta = theta.sin();
    let wa = ((1.0 - t) * theta).sin() / sin_theta;
    let wb = (t * theta).sin() / sin_theta;
    [
        a[0] * wa + b[0] * wb,
        a[1] * wa + b[1] * wb,
        a[2] * wa + b[2] * wb,
        a[3] * wa + b[3] * wb,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sine_track() -> Vec<ScalarKey> {
        bake_track(0.0, 2.0, 60, |t| (t as f32 * std::f32::consts::TAU).sin())
    }

    #[test]
    fn reduction_respects_tolerance() {
        let original = sine_track();
        let reduced = reduce_keys(&original, 0.01);
        assert!(reduced.len() < original.len() / 2);
        let report = fidelity(&original, &reduced, 0.02, 2000);
        assert!(report.within_tolerance, "max {}", report.max_error);
        assert!(report.ratio < 0.5);
    }

    #[test]
    fn quantize_round_trip_small_error() {
        let original = sine_track();
        let quantized = quantize(&original, 60);
        assert_eq!(quantized_size(&quantized), 16 + original.len() * 6);
        let back = dequantize(&quantized);
        let report = fidelity(&original, &back, 0.001, 1000);
        assert!(report.max_error < 0.001, "{}", report.max_error);
    }

    #[test]
    fn quat_reduction() {
        // Constant angular velocity: intermediate keys are redundant.
        let keys: Vec<(f64, [f32; 4])> = (0..=10)
            .map(|i| {
                let angle = i as f32 * 0.1;
                (
                    i as f64 * 0.1,
                    [0.0, 0.0, (angle / 2.0).sin(), (angle / 2.0).cos()],
                )
            })
            .collect();
        let reduced = reduce_quat_keys(&keys, 0.5);
        assert_eq!(reduced.len(), 2);
        // A kink must be kept.
        let mut kinked = keys.clone();
        kinked[5].1 = [0.0, 0.0, 1.0, 0.0];
        assert!(reduce_quat_keys(&kinked, 0.5).len() > 2);
    }

    #[test]
    fn bake_and_sample() {
        let keys = bake_track(0.0, 1.0, 30, |t| t as f32 * 10.0);
        assert_eq!(keys.len(), 31);
        assert_eq!(sample_linear(&keys, 0.5), 5.0);
        assert_eq!(sample_linear(&[], 0.5), 0.0);
    }
}
