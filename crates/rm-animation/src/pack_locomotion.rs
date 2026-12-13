//! Plan 3 domain D09 (RM-5401..5450) — locomotion pack.
//!
//! Pure logic: gait phase, speed/stride matching (no foot skate),
//! idle/walk/run blend weights, turn-in-place, root-motion
//! extraction and in-place conversion, footstep events, slope
//! adjustment. Clips are described by metadata; sampling stays in
//! the animation system.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GaitClip {
    pub id: String,
    /// Ground speed the clip was authored at, m/s.
    pub authored_speed: f32,
    /// Stride length (same-foot to same-foot), metres.
    pub stride_length: f32,
    pub duration_s: f32,
    /// Footstep phases in [0,1): (phase, is_left).
    pub footsteps: Vec<(f32, bool)>,
}

impl GaitClip {
    pub fn walk() -> Self {
        Self {
            id: "walk".into(),
            authored_speed: 1.4,
            stride_length: 1.4,
            duration_s: 1.0,
            footsteps: vec![(0.0, true), (0.5, false)],
        }
    }
    pub fn run() -> Self {
        Self {
            id: "run".into(),
            authored_speed: 4.0,
            stride_length: 2.8,
            duration_s: 0.7,
            footsteps: vec![(0.0, true), (0.5, false)],
        }
    }
    pub fn idle() -> Self {
        Self {
            id: "idle".into(),
            authored_speed: 0.0,
            stride_length: 0.0,
            duration_s: 2.0,
            footsteps: Vec::new(),
        }
    }
    /// Playback rate so feet match ground speed exactly.
    pub fn playback_rate(&self, ground_speed: f32) -> f32 {
        if self.authored_speed <= 1e-6 {
            1.0
        } else {
            (ground_speed / self.authored_speed).clamp(0.25, 3.0)
        }
    }
    /// Residual foot skate (m/s) at a ground speed if played at
    /// rate 1 — the metric that tells you rate matching matters.
    pub fn skate_at_rate_one(&self, ground_speed: f32) -> f32 {
        (ground_speed - self.authored_speed).abs()
    }
}

/// Blend weights for idle/walk/run at a speed. Thresholds are the
/// authored speeds; weights always sum to 1.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct LocoBlend {
    pub idle: f32,
    pub walk: f32,
    pub run: f32,
}

pub fn blend_weights(speed: f32, walk_speed: f32, run_speed: f32) -> LocoBlend {
    let speed = speed.max(0.0);
    if speed <= 0.05 {
        return LocoBlend {
            idle: 1.0,
            walk: 0.0,
            run: 0.0,
        };
    }
    if speed < walk_speed {
        let t = (speed - 0.05) / (walk_speed - 0.05).max(1e-6);
        let t = t.clamp(0.0, 1.0);
        return LocoBlend {
            idle: 1.0 - t,
            walk: t,
            run: 0.0,
        };
    }
    if speed < run_speed {
        let t = ((speed - walk_speed) / (run_speed - walk_speed).max(1e-6)).clamp(0.0, 1.0);
        return LocoBlend {
            idle: 0.0,
            walk: 1.0 - t,
            run: t,
        };
    }
    LocoBlend {
        idle: 0.0,
        walk: 0.0,
        run: 1.0,
    }
}

/// Gait phase advance: phase is distance-driven (not time) so
/// speed changes never skate. Returns new phase in [0,1) and the
/// footstep events crossed.
pub fn advance_phase(
    phase: f32,
    distance_moved: f32,
    stride_length: f32,
    footsteps: &[(f32, bool)],
) -> (f32, Vec<bool>) {
    if stride_length <= 1e-6 {
        return (phase.rem_euclid(1.0), Vec::new());
    }
    let delta = distance_moved / stride_length;
    let new_phase = phase + delta;
    let mut events = Vec::new();
    // Whole cycles crossed plus partial.
    let cycles = new_phase.floor() as i64 - phase.floor() as i64;
    for (step_phase, is_left) in footsteps {
        // Count crossings of step_phase + k for integer k.
        let first_k = (phase - step_phase).ceil() as i64;
        let last_k = (new_phase - step_phase).floor() as i64;
        if last_k >= first_k && delta > 0.0 {
            for _ in first_k..=last_k {
                events.push(*is_left);
            }
        }
        let _ = cycles;
    }
    (new_phase.rem_euclid(1.0), events)
}

/// Turn-in-place: when heading error exceeds threshold and speed
/// is low, play a turn clip; returns (should_turn, direction,
/// suggested turn angle bucket in degrees: 45/90/180).
pub fn turn_in_place(heading_error_deg: f32, speed: f32) -> (bool, i32, f32) {
    let err = wrap_degrees(heading_error_deg);
    if speed > 0.3 || err.abs() < 35.0 {
        return (false, 0, 0.0);
    }
    let direction = if err > 0.0 { 1 } else { -1 };
    let bucket = if err.abs() < 67.5 {
        45.0
    } else if err.abs() < 135.0 {
        90.0
    } else {
        180.0
    };
    (true, direction, bucket)
}

pub fn wrap_degrees(deg: f32) -> f32 {
    let mut d = deg % 360.0;
    if d > 180.0 {
        d -= 360.0;
    }
    if d < -180.0 {
        d += 360.0;
    }
    d
}

/// Shortest-arc heading interpolation with a max turn rate.
pub fn turn_toward(current_deg: f32, target_deg: f32, max_rate_deg_s: f32, dt: f32) -> f32 {
    let err = wrap_degrees(target_deg - current_deg);
    let step = (max_rate_deg_s.max(0.0) * dt.max(0.0)).min(err.abs());
    wrap_degrees(current_deg + step * err.signum())
}

/// Root motion: extract per-frame deltas from a root track, and
/// convert an in-place clip + velocity into a moving root track.
pub fn root_deltas(track: &[[f32; 3]]) -> Vec<[f32; 3]> {
    track
        .windows(2)
        .map(|w| [w[1][0] - w[0][0], w[1][1] - w[0][1], w[1][2] - w[0][2]])
        .collect()
}

pub fn apply_velocity(
    start: [f32; 3],
    velocity: [f32; 3],
    frames: usize,
    fps: f32,
) -> Vec<[f32; 3]> {
    let dt = if fps > 0.0 { 1.0 / fps } else { 0.0 };
    (0..frames)
        .map(|i| {
            let t = i as f32 * dt;
            [
                start[0] + velocity[0] * t,
                start[1] + velocity[1] * t,
                start[2] + velocity[2] * t,
            ]
        })
        .collect()
}

/// Strip horizontal root motion (make in-place), keeping Y bob.
pub fn make_in_place(track: &[[f32; 3]]) -> Vec<[f32; 3]> {
    let origin = track.first().copied().unwrap_or([0.0; 3]);
    track.iter().map(|p| [origin[0], p[1], origin[2]]).collect()
}

/// Slope adjustment: pitch the character into the slope by a
/// fraction of the slope angle, and scale stride uphill/downhill.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SlopeAdjust {
    pub pitch_deg: f32,
    pub stride_scale: f32,
    pub speed_scale: f32,
}

pub fn slope_adjust(slope_deg: f32, facing_uphill: bool) -> SlopeAdjust {
    let signed = if facing_uphill { slope_deg } else { -slope_deg };
    SlopeAdjust {
        pitch_deg: signed * 0.6,
        stride_scale: (1.0 - signed.abs() / 180.0).clamp(0.6, 1.0),
        speed_scale: if signed > 0.0 {
            (1.0 - signed / 90.0).clamp(0.5, 1.0)
        } else {
            (1.0 + (-signed) / 180.0).clamp(1.0, 1.25)
        },
    }
}

/// Acceleration-limited speed smoothing (no instant starts/stops).
pub fn smooth_speed(current: f32, target: f32, accel: f32, decel: f32, dt: f32) -> f32 {
    let rate = if target > current { accel } else { decel };
    let max_delta = rate.max(0.0) * dt.max(0.0);
    if (target - current).abs() <= max_delta {
        target
    } else {
        current + max_delta * (target - current).signum()
    }
}

/// Start/stop phase matching: pick the gait phase whose foot is
/// planted for a stop, so the character does not freeze mid-air.
pub fn stop_phase(current_phase: f32, footsteps: &[(f32, bool)]) -> f32 {
    if footsteps.is_empty() {
        return 0.0;
    }
    // Nearest footstep phase at or ahead of current (wrap-aware).
    let mut best = footsteps[0].0;
    let mut best_delta = f32::INFINITY;
    for (step_phase, _) in footsteps {
        let delta = (step_phase - current_phase).rem_euclid(1.0);
        if delta < best_delta {
            best_delta = delta;
            best = *step_phase;
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blend_weights_sum_to_one() {
        for speed in [0.0, 0.5, 1.4, 2.5, 4.0, 9.0] {
            let b = blend_weights(speed, 1.4, 4.0);
            assert!((b.idle + b.walk + b.run - 1.0).abs() < 1e-6, "{speed}");
        }
        assert_eq!(blend_weights(0.0, 1.4, 4.0).idle, 1.0);
        assert_eq!(blend_weights(1.4, 1.4, 4.0).walk, 1.0);
        assert_eq!(blend_weights(9.0, 1.4, 4.0).run, 1.0);
    }

    #[test]
    fn playback_rate_matches_ground() {
        let walk = GaitClip::walk();
        assert!((walk.playback_rate(1.4) - 1.0).abs() < 1e-6);
        assert!((walk.playback_rate(2.8) - 2.0).abs() < 1e-6);
        assert!(walk.skate_at_rate_one(2.8) > 1.0);
    }

    #[test]
    fn phase_advance_emits_footsteps() {
        let steps = vec![(0.0, true), (0.5, false)];
        // Move one full stride from phase 0.1: crosses 0.5 and 1.0(=0).
        let (phase, events) = advance_phase(0.1, 1.4, 1.4, &steps);
        assert!((phase - 0.1).abs() < 1e-6);
        assert_eq!(events.len(), 2);
        // Quarter stride from 0: crosses nothing new (0 already passed
        // at exactly phase 0 counts as crossing when moving).
        let (_, events2) = advance_phase(0.1, 0.35, 1.4, &steps);
        assert!(events2.is_empty());
    }

    #[test]
    fn turn_logic() {
        assert_eq!(turn_in_place(90.0, 0.0), (true, 1, 90.0));
        assert_eq!(turn_in_place(-170.0, 0.0), (true, -1, 180.0));
        assert!(!turn_in_place(20.0, 0.0).0);
        assert!(!turn_in_place(90.0, 2.0).0);
        assert_eq!(wrap_degrees(270.0), -90.0);
        let turned = turn_toward(170.0, -170.0, 90.0, 0.1);
        assert!(turned > 170.0); // shortest arc goes through 180
    }

    #[test]
    fn root_motion_round_trip() {
        let track = apply_velocity([0.0, 0.95, 0.0], [1.4, 0.0, 0.0], 31, 30.0);
        assert!((track[30][0] - 1.4).abs() < 1e-5);
        let deltas = root_deltas(&track);
        assert_eq!(deltas.len(), 30);
        let in_place = make_in_place(&track);
        assert!(in_place.iter().all(|p| p[0] == 0.0 && p[1] == 0.95));
    }

    #[test]
    fn slope_and_speed_smoothing() {
        let up = slope_adjust(20.0, true);
        assert!(up.pitch_deg > 0.0 && up.speed_scale < 1.0);
        let down = slope_adjust(20.0, false);
        assert!(down.speed_scale > 1.0);
        assert_eq!(smooth_speed(0.0, 4.0, 2.0, 3.0, 0.5), 1.0);
        assert_eq!(smooth_speed(3.9, 4.0, 2.0, 3.0, 0.5), 4.0);
        assert_eq!(stop_phase(0.6, &[(0.0, true), (0.5, false)]), 0.0);
    }
}
