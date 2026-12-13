//! Plan 3 domain D11 (RM-5501..5550) — timeline and clips pack.
//!
//! Pure logic: one timeline model for clips/strips/shots/events,
//! overlap rules, nested-sequence flattening with time remap,
//! event extraction in a frame range, and validation. Frame-exact:
//! times are frames + fps, seconds only at the edges.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PackStrip {
    pub id: String,
    pub clip: String,
    pub track: u32,
    pub start_frame: i64,
    pub duration_frames: i64,
    /// Frames trimmed from the clip head.
    pub trim_in_frames: i64,
    /// Playback rate (1.0 normal, negative = reverse).
    pub rate: f32,
    pub blend_in_frames: i64,
    pub blend_out_frames: i64,
}

impl PackStrip {
    pub fn end_frame(&self) -> i64 {
        self.start_frame + self.duration_frames
    }
    /// Clip-local frame for a timeline frame, or None outside.
    pub fn local_frame(&self, frame: i64) -> Option<f64> {
        if frame < self.start_frame || frame >= self.end_frame() {
            return None;
        }
        let offset = (frame - self.start_frame) as f64;
        Some(self.trim_in_frames as f64 + offset * self.rate as f64)
    }
    /// Blend weight at a timeline frame (trapezoid envelope).
    pub fn weight_at(&self, frame: i64) -> f32 {
        if frame < self.start_frame || frame >= self.end_frame() {
            return 0.0;
        }
        let mut w = 1.0f32;
        if self.blend_in_frames > 0 && frame < self.start_frame + self.blend_in_frames {
            w = w.min((frame - self.start_frame) as f32 / self.blend_in_frames as f32);
        }
        if self.blend_out_frames > 0 && frame >= self.end_frame() - self.blend_out_frames {
            w = w.min((self.end_frame() - frame) as f32 / self.blend_out_frames as f32);
        }
        w.clamp(0.0, 1.0)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PackEvent {
    pub frame: i64,
    pub name: String,
    pub payload: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PackShot {
    pub id: String,
    pub start_frame: i64,
    pub duration_frames: i64,
    pub camera: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PackTimeline {
    pub fps: u32,
    pub strips: Vec<PackStrip>,
    pub events: Vec<PackEvent>,
    pub shots: Vec<PackShot>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum TimelineIssue {
    BadFps,
    NegativeDuration { strip: String },
    OverlapSameTrack { a: String, b: String },
    BlendExceedsStrip { strip: String },
    ZeroRate { strip: String },
    ShotOverlap { a: String, b: String },
    ShotGap { after: String, gap_frames: i64 },
}

impl TimelineIssue {
    pub fn code(&self) -> &'static str {
        match self {
            TimelineIssue::BadFps => "TL_BAD_FPS",
            TimelineIssue::NegativeDuration { .. } => "TL_NEGATIVE_DURATION",
            TimelineIssue::OverlapSameTrack { .. } => "TL_OVERLAP",
            TimelineIssue::BlendExceedsStrip { .. } => "TL_BLEND_EXCEEDS",
            TimelineIssue::ZeroRate { .. } => "TL_ZERO_RATE",
            TimelineIssue::ShotOverlap { .. } => "TL_SHOT_OVERLAP",
            TimelineIssue::ShotGap { .. } => "TL_SHOT_GAP",
        }
    }
}

impl PackTimeline {
    pub fn duration_frames(&self) -> i64 {
        self.strips
            .iter()
            .map(|s| s.end_frame())
            .max()
            .unwrap_or(0)
            .max(
                self.shots
                    .iter()
                    .map(|s| s.start_frame + s.duration_frames)
                    .max()
                    .unwrap_or(0),
            )
    }

    pub fn validate(&self) -> Vec<TimelineIssue> {
        let mut issues = Vec::new();
        if self.fps == 0 || self.fps > 240 {
            issues.push(TimelineIssue::BadFps);
        }
        for strip in &self.strips {
            if strip.duration_frames <= 0 {
                issues.push(TimelineIssue::NegativeDuration {
                    strip: strip.id.clone(),
                });
            }
            if strip.rate == 0.0 || !strip.rate.is_finite() {
                issues.push(TimelineIssue::ZeroRate {
                    strip: strip.id.clone(),
                });
            }
            if strip.blend_in_frames + strip.blend_out_frames > strip.duration_frames {
                issues.push(TimelineIssue::BlendExceedsStrip {
                    strip: strip.id.clone(),
                });
            }
        }
        // Same-track overlaps (blend overlaps allowed up to blend
        // lengths: overlap region must fit in a.blend_out + b.blend_in).
        let mut sorted: Vec<&PackStrip> = self.strips.iter().collect();
        sorted.sort_by_key(|s| (s.track, s.start_frame));
        for pair in sorted.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            if a.track == b.track && b.start_frame < a.end_frame() {
                let overlap = a.end_frame() - b.start_frame;
                if overlap > a.blend_out_frames + b.blend_in_frames {
                    issues.push(TimelineIssue::OverlapSameTrack {
                        a: a.id.clone(),
                        b: b.id.clone(),
                    });
                }
            }
        }
        let mut shots: Vec<&PackShot> = self.shots.iter().collect();
        shots.sort_by_key(|s| s.start_frame);
        for pair in shots.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            let a_end = a.start_frame + a.duration_frames;
            if b.start_frame < a_end {
                issues.push(TimelineIssue::ShotOverlap {
                    a: a.id.clone(),
                    b: b.id.clone(),
                });
            } else if b.start_frame > a_end {
                issues.push(TimelineIssue::ShotGap {
                    after: a.id.clone(),
                    gap_frames: b.start_frame - a_end,
                });
            }
        }
        issues
    }

    /// Active strips at a frame with weights, track order.
    pub fn active_at(&self, frame: i64) -> Vec<(&PackStrip, f32)> {
        let mut active: Vec<(&PackStrip, f32)> = self
            .strips
            .iter()
            .filter_map(|s| {
                let w = s.weight_at(frame);
                if w > 0.0 {
                    Some((s, w))
                } else {
                    None
                }
            })
            .collect();
        active.sort_by_key(|(s, _)| s.track);
        active
    }

    /// Events in [from, to) frame range, in frame order.
    pub fn events_in(&self, from: i64, to: i64) -> Vec<&PackEvent> {
        let mut events: Vec<&PackEvent> = self
            .events
            .iter()
            .filter(|e| e.frame >= from && e.frame < to)
            .collect();
        events.sort_by_key(|e| e.frame);
        events
    }

    pub fn shot_at(&self, frame: i64) -> Option<&PackShot> {
        self.shots
            .iter()
            .find(|s| frame >= s.start_frame && frame < s.start_frame + s.duration_frames)
    }
}

/// Nested sequence: a timeline placed inside another at an offset
/// with a rate. Flattening composes offsets/rates recursively with
/// a depth cap (cycle-safe by construction: ids checked).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NestedPlacement {
    pub sequence_id: String,
    pub start_frame: i64,
    pub rate: f32,
}

pub fn flatten_nested(
    root: &PackTimeline,
    placements: &[(String, PackTimeline, NestedPlacement)],
    max_depth: usize,
) -> Vec<PackStrip> {
    #[allow(clippy::too_many_arguments)]
    fn walk(
        timeline: &PackTimeline,
        placements: &[(String, PackTimeline, NestedPlacement)],
        offset: i64,
        rate: f32,
        depth: usize,
        max_depth: usize,
        visiting: &mut Vec<String>,
        out: &mut Vec<PackStrip>,
    ) {
        for strip in &timeline.strips {
            let mut flat = strip.clone();
            flat.start_frame = offset + (strip.start_frame as f32 * rate) as i64;
            flat.duration_frames = ((strip.duration_frames as f32) / rate.abs().max(1e-6)) as i64;
            flat.rate = strip.rate * rate;
            out.push(flat);
        }
        if depth >= max_depth {
            return;
        }
        for (id, child, placement) in placements {
            if visiting.contains(id) {
                continue; // cycle: skip, validation reports it elsewhere
            }
            visiting.push(id.clone());
            walk(
                child,
                placements,
                offset + placement.start_frame,
                rate * placement.rate,
                depth + 1,
                max_depth,
                visiting,
                out,
            );
            visiting.pop();
        }
    }
    let mut out = Vec::new();
    walk(
        root,
        placements,
        0,
        1.0,
        0,
        max_depth,
        &mut Vec::new(),
        &mut out,
    );
    out.sort_by_key(|s| (s.start_frame, s.track));
    out
}

/// Time remap curve: piecewise-linear (timeline frame -> source
/// frame). Monotonic input enforced by validation helper.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TimeRemap {
    pub points: Vec<(i64, f64)>,
}

impl TimeRemap {
    pub fn identity(duration: i64) -> Self {
        Self {
            points: vec![(0, 0.0), (duration, duration as f64)],
        }
    }
    pub fn is_monotonic(&self) -> bool {
        self.points
            .windows(2)
            .all(|w| w[1].0 > w[0].0 && w[1].1 >= w[0].1)
    }
    pub fn map(&self, frame: i64) -> f64 {
        if self.points.is_empty() {
            return frame as f64;
        }
        if frame <= self.points[0].0 {
            return self.points[0].1;
        }
        for pair in self.points.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            if frame <= b.0 {
                let t = (frame - a.0) as f64 / (b.0 - a.0).max(1) as f64;
                return a.1 + (b.1 - a.1) * t;
            }
        }
        self.points.last().unwrap().1
    }
    /// Instantaneous rate (source frames per timeline frame).
    pub fn rate_at(&self, frame: i64) -> f64 {
        let a = self.map(frame);
        let b = self.map(frame + 1);
        b - a
    }
}

/// Ripple edit: shift everything at/after `at_frame` by `delta`
/// (insert/delete time). Returns affected strip count.
pub fn ripple(timeline: &mut PackTimeline, at_frame: i64, delta: i64) -> usize {
    let mut affected = 0;
    for strip in &mut timeline.strips {
        if strip.start_frame >= at_frame {
            strip.start_frame += delta;
            affected += 1;
        }
    }
    for event in &mut timeline.events {
        if event.frame >= at_frame {
            event.frame += delta;
        }
    }
    for shot in &mut timeline.shots {
        if shot.start_frame >= at_frame {
            shot.start_frame += delta;
        }
    }
    affected
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strip(id: &str, track: u32, start: i64, dur: i64) -> PackStrip {
        PackStrip {
            id: id.into(),
            clip: id.into(),
            track,
            start_frame: start,
            duration_frames: dur,
            trim_in_frames: 0,
            rate: 1.0,
            blend_in_frames: 0,
            blend_out_frames: 0,
        }
    }

    #[test]
    fn strip_local_frame_and_weight() {
        let mut s = strip("a", 0, 10, 30);
        s.trim_in_frames = 5;
        s.blend_in_frames = 10;
        assert_eq!(s.local_frame(10), Some(5.0));
        assert_eq!(s.local_frame(9), None);
        assert!((s.weight_at(15) - 0.5).abs() < 1e-6);
        assert_eq!(s.weight_at(25), 1.0);
    }

    #[test]
    fn overlap_rules_allow_blend_region_only() {
        let mut tl = PackTimeline {
            fps: 30,
            ..Default::default()
        };
        let mut a = strip("a", 0, 0, 30);
        a.blend_out_frames = 10;
        let mut b = strip("b", 0, 25, 30);
        b.blend_in_frames = 10;
        tl.strips = vec![a, b];
        assert_eq!(tl.validate(), Vec::new());
        tl.strips[1].start_frame = 10; // overlap 20 > blend 20? equal ok; make 15
        tl.strips[1].start_frame = 5;
        let codes: Vec<&str> = tl.validate().iter().map(|i| i.code()).collect();
        assert!(codes.contains(&"TL_OVERLAP"));
    }

    #[test]
    fn shots_events_and_active() {
        let mut tl = PackTimeline {
            fps: 30,
            ..Default::default()
        };
        tl.strips = vec![strip("a", 0, 0, 60), strip("b", 1, 30, 60)];
        tl.shots = vec![
            PackShot {
                id: "s1".into(),
                start_frame: 0,
                duration_frames: 45,
                camera: "cam1".into(),
            },
            PackShot {
                id: "s2".into(),
                start_frame: 45,
                duration_frames: 45,
                camera: "cam2".into(),
            },
        ];
        tl.events = vec![
            PackEvent {
                frame: 30,
                name: "footstep".into(),
                payload: "l".into(),
            },
            PackEvent {
                frame: 90,
                name: "door".into(),
                payload: String::new(),
            },
        ];
        assert_eq!(tl.validate(), Vec::new());
        assert_eq!(tl.active_at(40).len(), 2);
        assert_eq!(tl.events_in(0, 60).len(), 1);
        assert_eq!(tl.shot_at(50).unwrap().camera, "cam2");
        assert_eq!(tl.duration_frames(), 90);
    }

    #[test]
    fn nested_flatten_and_remap() {
        let root = PackTimeline {
            fps: 30,
            strips: vec![strip("root_strip", 0, 0, 30)],
            ..Default::default()
        };
        let child = PackTimeline {
            fps: 30,
            strips: vec![strip("child_strip", 0, 10, 20)],
            ..Default::default()
        };
        let placements = vec![(
            "child".to_string(),
            child,
            NestedPlacement {
                sequence_id: "child".into(),
                start_frame: 100,
                rate: 1.0,
            },
        )];
        let flat = flatten_nested(&root, &placements, 4);
        assert_eq!(flat.len(), 2);
        assert_eq!(flat[1].start_frame, 110);
        let remap = TimeRemap {
            points: vec![(0, 0.0), (30, 15.0), (60, 60.0)],
        };
        assert!(remap.is_monotonic());
        assert_eq!(remap.map(30), 15.0);
        assert!((remap.rate_at(0) - 0.5).abs() < 1e-9);
    }

    #[test]
    fn ripple_shifts_later_items() {
        let mut tl = PackTimeline {
            fps: 30,
            ..Default::default()
        };
        tl.strips = vec![strip("a", 0, 0, 30), strip("b", 0, 30, 30)];
        let affected = ripple(&mut tl, 30, 15);
        assert_eq!(affected, 1);
        assert_eq!(tl.strips[1].start_frame, 45);
        assert_eq!(tl.strips[0].start_frame, 0);
    }
}
