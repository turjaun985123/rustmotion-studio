//! Deterministic keyframe animation.
//!
//! Evaluation is a pure function of an exact timestamp (or an exact
//! frame number plus fps). Nothing here reads a wall clock, so the
//! same project renders the same frame on every machine, in any
//! order — the property distributed/CI rendering depends on.
#![forbid(unsafe_code)]

pub mod unified;

// Phase B wiring: mega write-all modules (docs/mega/*-cells.md).
pub mod evidence2_cd_rig;
pub mod evidence3_cd_rig;
pub mod evidence_cd_rig;
pub mod pack_compression;
pub mod pack_crowd;
pub mod pack_curves;
pub mod pack_ik;
pub mod pack_locomotion;
pub mod pack_procedural;
pub mod pack_state;
pub mod pack_timeline;
pub mod pack_viseme;

// Domain D fix wiring: write-all remaining-cell pack
// (docs/mega/w-d-cells.md, audit docs/mega/fix-d-audit.md).
pub mod write_d_d05_ik;
pub mod write_d_d08_viseme;
pub mod write_d_d09_locomotion;
pub mod write_d_d10_state;
pub mod write_d_d11_timeline;
pub mod write_d_d12_curves;
pub mod write_d_d13_procedural;
pub mod write_d_d14_crowd;
pub mod write_d_d19_compression;

pub use unified::{
    easing_preset, easing_presets, euler_deg_to_quat, noise1, normalize_quat, quat_mul,
    quat_to_euler_deg, sample_track, slerp_quat, AnimClip, AnimConstraint, AnimDiagnostic,
    AnimDriver, AnimEvent, AnimKey, AnimLayer, AnimParameter, AnimState, AnimTrack, AnimValue,
    AnimationSystem, BlendChild, BlendTree, ClipStrip, ConditionOp, ConstraintKind, CurveAsset,
    DriverSourceKind, InfinityMode, Interpolation, LayerMode, LoopReport, NestedSequence,
    ParameterKey, ParameterKind, ProceduralKind, ProceduralMotion, RemapKey, RootMotionSettings,
    Shot, ShotTransition, StateAtFrame, StateMachine, StateSegment, StateTransition, TangentMode,
    TransitionCondition, ANIMATION_INVARIANTS,
};

use serde::{Deserialize, Serialize};

/// Interpolation curve applied to the segment that *starts* at a key.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Default)]
pub enum Easing {
    #[default]
    Linear,
    /// Hold the segment's start value until the next key.
    Step,
    Smoothstep,
    /// Cubic ease-in-out.
    Cubic,
    /// Cubic Bezier easing with control points (x1, y1), (x2, y2).
    /// x components must lie in [0, 1] (validated by `Track::validate`).
    Bezier {
        x1: f32,
        y1: f32,
        x2: f32,
        y2: f32,
    },
}

impl Easing {
    /// Map linear segment progress `t` in [0, 1] through the curve.
    /// Every easing satisfies apply(0) == 0 and apply(1) == 1,
    /// except `Step`, which holds 0 until t reaches 1.
    pub fn apply(self, t: f32) -> f32 {
        let t = t.clamp(0.0, 1.0);
        match self {
            Easing::Linear => t,
            Easing::Step => {
                if t >= 1.0 {
                    1.0
                } else {
                    0.0
                }
            }
            Easing::Smoothstep => t * t * (3.0 - 2.0 * t),
            Easing::Cubic => {
                if t < 0.5 {
                    4.0 * t * t * t
                } else {
                    let u = -2.0 * t + 2.0;
                    1.0 - u * u * u / 2.0
                }
            }
            Easing::Bezier { x1, y1, x2, y2 } => cubic_bezier_ease(x1, y1, x2, y2, t),
        }
    }
}

/// Solve a cubic Bezier easing: find u with x(u) == t by bisection
/// (x is monotonic for x1, x2 in [0, 1]), then return y(u).
fn cubic_bezier_ease(x1: f32, y1: f32, x2: f32, y2: f32, t: f32) -> f32 {
    if t <= 0.0 {
        return 0.0;
    }
    if t >= 1.0 {
        return 1.0;
    }
    let bez = |u: f32, a: f32, b: f32| {
        let v = 1.0 - u;
        3.0 * v * v * u * a + 3.0 * v * u * u * b + u * u * u
    };
    let (mut lo, mut hi) = (0.0f32, 1.0f32);
    for _ in 0..32 {
        let mid = (lo + hi) / 2.0;
        if bez(mid, x1, x2) < t {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    bez((lo + hi) / 2.0, y1, y2)
}

/// What a track does outside its keyed time range.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum LoopMode {
    /// Clamp to the first/last key value.
    #[default]
    Once,
    /// Wrap around the keyed duration.
    Loop,
    /// Play forward, then backward, repeating.
    PingPong,
}

/// Values that can be keyframed.
pub trait Lerp: Copy {
    fn lerp(self, other: Self, t: f32) -> Self;
}

impl Lerp for f32 {
    fn lerp(self, other: Self, t: f32) -> Self {
        self + (other - self) * t
    }
}

impl Lerp for [f32; 3] {
    fn lerp(self, other: Self, t: f32) -> Self {
        [
            self[0].lerp(other[0], t),
            self[1].lerp(other[1], t),
            self[2].lerp(other[2], t),
        ]
    }
}

/// One keyframe. `easing` shapes the segment from this key to the next.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Keyframe<T> {
    /// Time in seconds from the start of the project.
    pub time: f64,
    pub value: T,
    #[serde(default)]
    pub easing: Easing,
}

impl<T> Keyframe<T> {
    pub fn new(time: f64, value: T) -> Self {
        Self {
            time,
            value,
            easing: Easing::Linear,
        }
    }

    pub fn with_easing(time: f64, value: T, easing: Easing) -> Self {
        Self {
            time,
            value,
            easing,
        }
    }
}

#[derive(Debug, thiserror::Error, PartialEq)]
pub enum TrackError {
    #[error("track has no keyframes")]
    Empty,
    #[error("keyframe times must be strictly increasing (key {index} at {time}s)")]
    NotIncreasing { index: usize, time: f64 },
    #[error("keyframe time must be finite and >= 0 (key {index} at {time}s)")]
    BadTime { index: usize, time: f64 },
    #[error("bezier easing x components must be in [0, 1] (key {index})")]
    BadBezier { index: usize },
}

/// A single animated property: sorted keys plus a loop mode.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Track<T> {
    pub keys: Vec<Keyframe<T>>,
    #[serde(default)]
    pub loop_mode: LoopMode,
}

impl<T: Lerp> Track<T> {
    pub fn new(keys: Vec<Keyframe<T>>, loop_mode: LoopMode) -> Self {
        Self { keys, loop_mode }
    }

    pub fn validate(&self) -> Result<(), TrackError> {
        if self.keys.is_empty() {
            return Err(TrackError::Empty);
        }
        for (index, key) in self.keys.iter().enumerate() {
            if !key.time.is_finite() || key.time < 0.0 {
                return Err(TrackError::BadTime {
                    index,
                    time: key.time,
                });
            }
            if index > 0 && key.time <= self.keys[index - 1].time {
                return Err(TrackError::NotIncreasing {
                    index,
                    time: key.time,
                });
            }
            if let Easing::Bezier { x1, x2, .. } = key.easing {
                if !(0.0..=1.0).contains(&x1) || !(0.0..=1.0).contains(&x2) {
                    return Err(TrackError::BadBezier { index });
                }
            }
        }
        Ok(())
    }

    /// Keyed duration in seconds (last key time minus first key time).
    pub fn duration(&self) -> f64 {
        match (self.keys.first(), self.keys.last()) {
            (Some(first), Some(last)) => last.time - first.time,
            _ => 0.0,
        }
    }

    /// Map an absolute time into the keyed range per the loop mode.
    fn map_time(&self, time: f64) -> f64 {
        let first = self.keys[0].time;
        let last = self.keys[self.keys.len() - 1].time;
        let duration = last - first;
        if duration <= 0.0 {
            return first;
        }
        match self.loop_mode {
            LoopMode::Once => time.clamp(first, last),
            LoopMode::Loop => first + (time - first).rem_euclid(duration),
            LoopMode::PingPong => {
                let cycle = (time - first).rem_euclid(2.0 * duration);
                if cycle <= duration {
                    first + cycle
                } else {
                    first + 2.0 * duration - cycle
                }
            }
        }
    }

    /// Sample at an exact time in seconds. Assumes a validated track
    /// (non-empty, strictly increasing key times).
    pub fn sample(&self, time: f64) -> T {
        debug_assert!(!self.keys.is_empty(), "sample called on empty track");
        if self.keys.len() == 1 {
            return self.keys[0].value;
        }
        let t = self.map_time(time);
        if t <= self.keys[0].time {
            return self.keys[0].value;
        }
        let last = &self.keys[self.keys.len() - 1];
        if t >= last.time {
            return last.value;
        }
        // First key strictly after t; the segment is [idx-1, idx].
        let idx = self.keys.partition_point(|k| k.time <= t);
        let a = &self.keys[idx - 1];
        let b = &self.keys[idx];
        let progress = ((t - a.time) / (b.time - a.time)) as f32;
        a.value.lerp(b.value, a.easing.apply(progress))
    }

    /// Sample at an exact frame number. Frame N at `fps` is time N/fps;
    /// this is the only time source the renderer uses.
    pub fn sample_frame(&self, frame: u64, fps: u32) -> T {
        debug_assert!(fps > 0, "fps must be positive");
        self.sample(frame as f64 / fps as f64)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scalar_track() -> Track<f32> {
        Track::new(
            vec![Keyframe::new(0.0, 0.0), Keyframe::new(2.0, 10.0)],
            LoopMode::Once,
        )
    }

    #[test]
    fn linear_midpoint_and_clamping() {
        let track = scalar_track();
        assert_eq!(track.sample(0.0), 0.0);
        assert_eq!(track.sample(1.0), 5.0);
        assert_eq!(track.sample(2.0), 10.0);
        assert_eq!(track.sample(-5.0), 0.0);
        assert_eq!(track.sample(99.0), 10.0);
    }

    #[test]
    fn sample_frame_is_exact_and_deterministic() {
        let track = scalar_track();
        // Frame 30 at 30fps == 1.0s == midpoint, every time.
        for _ in 0..100 {
            assert_eq!(track.sample_frame(30, 30), 5.0);
        }
        assert_eq!(track.sample_frame(60, 30), 10.0);
    }

    #[test]
    fn easing_endpoints() {
        for easing in [
            Easing::Linear,
            Easing::Smoothstep,
            Easing::Cubic,
            Easing::Bezier {
                x1: 0.25,
                y1: 0.1,
                x2: 0.25,
                y2: 1.0,
            },
        ] {
            assert_eq!(easing.apply(0.0), 0.0, "{easing:?} at 0");
            assert_eq!(easing.apply(1.0), 1.0, "{easing:?} at 1");
        }
        assert_eq!(Easing::Step.apply(0.999), 0.0);
        assert_eq!(Easing::Step.apply(1.0), 1.0);
        assert_eq!(Easing::Smoothstep.apply(0.5), 0.5);
        assert_eq!(Easing::Cubic.apply(0.5), 0.5);
    }

    #[test]
    fn bezier_ease_is_monotonic() {
        let easing = Easing::Bezier {
            x1: 0.42,
            y1: 0.0,
            x2: 0.58,
            y2: 1.0,
        };
        let mut prev = 0.0;
        for i in 1..=20 {
            let v = easing.apply(i as f32 / 20.0);
            assert!(v >= prev, "not monotonic at {i}: {v} < {prev}");
            prev = v;
        }
        // Symmetric control points pass through the midpoint.
        assert!((easing.apply(0.5) - 0.5).abs() < 1e-4);
    }

    #[test]
    fn loop_and_ping_pong() {
        let keys = vec![Keyframe::new(0.0, 0.0), Keyframe::new(2.0, 10.0)];
        let looping = Track::new(keys.clone(), LoopMode::Loop);
        assert_eq!(looping.sample(2.0), 0.0);
        assert_eq!(looping.sample(3.0), 5.0);
        assert_eq!(looping.sample(-1.0), 5.0);

        let ping = Track::new(keys, LoopMode::PingPong);
        assert_eq!(ping.sample(2.0), 10.0);
        assert_eq!(ping.sample(3.0), 5.0);
        assert_eq!(ping.sample(4.0), 0.0);
        assert_eq!(ping.sample(5.0), 5.0);
    }

    #[test]
    fn vec3_track_interpolates_per_component() {
        let track = Track::new(
            vec![
                Keyframe::new(0.0, [0.0, 10.0, -4.0]),
                Keyframe::new(1.0, [2.0, 20.0, 4.0]),
            ],
            LoopMode::Once,
        );
        assert_eq!(track.sample(0.5), [1.0, 15.0, 0.0]);
    }

    #[test]
    fn validation_rejects_bad_tracks() {
        let empty: Track<f32> = Track::new(vec![], LoopMode::Once);
        assert_eq!(empty.validate(), Err(TrackError::Empty));

        let unordered = Track::new(
            vec![Keyframe::new(1.0, 0.0), Keyframe::new(1.0, 1.0)],
            LoopMode::Once,
        );
        assert!(matches!(
            unordered.validate(),
            Err(TrackError::NotIncreasing { .. })
        ));

        let bad_bezier = Track::new(
            vec![
                Keyframe::with_easing(
                    0.0,
                    0.0,
                    Easing::Bezier {
                        x1: 1.5,
                        y1: 0.0,
                        x2: 0.5,
                        y2: 1.0,
                    },
                ),
                Keyframe::new(1.0, 1.0),
            ],
            LoopMode::Once,
        );
        assert!(matches!(
            bad_bezier.validate(),
            Err(TrackError::BadBezier { .. })
        ));
    }
}
