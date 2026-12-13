//! Plan 3 domain D12 (RM-5551..5600) — curve editor pack.
//!
//! Pure logic: keyframed scalar curves with tangent modes
//! (auto/clamped/stepped/linear/bezier handles), curve operations
//! (offset, scale, reverse, bake, simplify with error bound),
//! animation layers (override/additive), and an easing library.
//! Everything scriptable: operations are plain functions on data.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TangentMode {
    Auto,
    Clamped,
    Linear,
    Stepped,
    /// Explicit in/out slopes (value per second).
    Manual,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct CurveKey {
    pub time: f64,
    pub value: f32,
    pub mode: TangentMode,
    pub in_slope: f32,
    pub out_slope: f32,
}

impl CurveKey {
    pub fn new(time: f64, value: f32) -> Self {
        Self {
            time,
            value,
            mode: TangentMode::Auto,
            in_slope: 0.0,
            out_slope: 0.0,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PackCurve {
    pub keys: Vec<CurveKey>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum CurveIssue {
    Empty,
    NotIncreasing { index: usize },
    NonFinite { index: usize },
}

impl CurveIssue {
    pub fn code(&self) -> &'static str {
        match self {
            CurveIssue::Empty => "CURVE_EMPTY",
            CurveIssue::NotIncreasing { .. } => "CURVE_NOT_INCREASING",
            CurveIssue::NonFinite { .. } => "CURVE_NON_FINITE",
        }
    }
}

impl PackCurve {
    pub fn validate(&self) -> Vec<CurveIssue> {
        let mut issues = Vec::new();
        if self.keys.is_empty() {
            issues.push(CurveIssue::Empty);
            return issues;
        }
        for (i, key) in self.keys.iter().enumerate() {
            if !key.time.is_finite() || !key.value.is_finite() {
                issues.push(CurveIssue::NonFinite { index: i });
            }
            if i > 0 && key.time <= self.keys[i - 1].time {
                issues.push(CurveIssue::NotIncreasing { index: i });
            }
        }
        issues
    }

    fn slope_at(&self, index: usize, outgoing: bool) -> f32 {
        let key = &self.keys[index];
        match key.mode {
            TangentMode::Stepped => 0.0,
            TangentMode::Manual => {
                if outgoing {
                    key.out_slope
                } else {
                    key.in_slope
                }
            }
            TangentMode::Linear => {
                let other = if outgoing {
                    self.keys.get(index + 1)
                } else if index > 0 {
                    self.keys.get(index - 1)
                } else {
                    None
                };
                match other {
                    Some(o) => {
                        let dt = (o.time - key.time) as f32;
                        if dt.abs() < 1e-9 {
                            0.0
                        } else {
                            (o.value - key.value) / dt
                        }
                    }
                    None => 0.0,
                }
            }
            TangentMode::Auto | TangentMode::Clamped => {
                // Catmull-Rom style finite difference; Clamped also
                // zeroes slope at local extrema (no overshoot).
                let prev = if index > 0 {
                    Some(&self.keys[index - 1])
                } else {
                    None
                };
                let next = self.keys.get(index + 1);
                let slope = match (prev, next) {
                    (Some(p), Some(n)) => {
                        let dt = (n.time - p.time) as f32;
                        if dt.abs() < 1e-9 {
                            0.0
                        } else {
                            (n.value - p.value) / dt
                        }
                    }
                    (None, Some(n)) => {
                        let dt = (n.time - key.time) as f32;
                        if dt.abs() < 1e-9 {
                            0.0
                        } else {
                            (n.value - key.value) / dt
                        }
                    }
                    (Some(p), None) => {
                        let dt = (key.time - p.time) as f32;
                        if dt.abs() < 1e-9 {
                            0.0
                        } else {
                            (key.value - p.value) / dt
                        }
                    }
                    (None, None) => 0.0,
                };
                if key.mode == TangentMode::Clamped {
                    if let (Some(p), Some(n)) = (prev, next) {
                        let d1 = key.value - p.value;
                        let d2 = n.value - key.value;
                        if d1 * d2 <= 0.0 {
                            return 0.0;
                        }
                    }
                }
                slope
            }
        }
    }

    /// Hermite evaluation. Outside the keyed range: clamp.
    pub fn sample(&self, time: f64) -> f32 {
        if self.keys.is_empty() {
            return 0.0;
        }
        if time <= self.keys[0].time {
            return self.keys[0].value;
        }
        let last = self.keys.len() - 1;
        if time >= self.keys[last].time {
            return self.keys[last].value;
        }
        let idx = self.keys.partition_point(|k| k.time <= time);
        let (a, b) = (&self.keys[idx - 1], &self.keys[idx]);
        if a.mode == TangentMode::Stepped {
            return a.value;
        }
        let dt = (b.time - a.time) as f32;
        let t = ((time - a.time) as f32) / dt;
        let m0 = self.slope_at(idx - 1, true) * dt;
        let m1 = self.slope_at(idx, false) * dt;
        let t2 = t * t;
        let t3 = t2 * t;
        let h00 = 2.0 * t3 - 3.0 * t2 + 1.0;
        let h10 = t3 - 2.0 * t2 + t;
        let h01 = -2.0 * t3 + 3.0 * t2;
        let h11 = t3 - t2;
        h00 * a.value + h10 * m0 + h01 * b.value + h11 * m1
    }

    pub fn offset_time(&mut self, delta: f64) {
        for key in &mut self.keys {
            key.time += delta;
        }
    }
    pub fn offset_value(&mut self, delta: f32) {
        for key in &mut self.keys {
            key.value += delta;
        }
    }
    pub fn scale_value(&mut self, factor: f32, pivot: f32) {
        for key in &mut self.keys {
            key.value = pivot + (key.value - pivot) * factor;
            key.in_slope *= factor;
            key.out_slope *= factor;
        }
    }
    pub fn scale_time(&mut self, factor: f64, pivot: f64) {
        for key in &mut self.keys {
            key.time = pivot + (key.time - pivot) * factor;
            if factor.abs() > 1e-9 {
                key.in_slope /= factor as f32;
                key.out_slope /= factor as f32;
            }
        }
        if factor < 0.0 {
            self.keys.reverse();
        }
    }
    pub fn reverse(&mut self) {
        if let (Some(first), Some(last)) = (self.keys.first(), self.keys.last()) {
            let (t0, t1) = (first.time, last.time);
            for key in &mut self.keys {
                key.time = t0 + t1 - key.time;
                std::mem::swap(&mut key.in_slope, &mut key.out_slope);
                key.in_slope = -key.in_slope;
                key.out_slope = -key.out_slope;
            }
            self.keys.reverse();
        }
    }

    /// Bake to dense keys at fps over [start, end].
    pub fn bake(&self, start: f64, end: f64, fps: u32) -> PackCurve {
        if fps == 0 || end < start {
            return PackCurve::default();
        }
        let steps = ((end - start) * fps as f64).round() as i64;
        let mut keys = Vec::new();
        for i in 0..=steps {
            let t = start + i as f64 / fps as f64;
            keys.push(CurveKey::new(t, self.sample(t)));
        }
        PackCurve { keys }
    }

    /// Simplify: drop keys whose removal changes the curve by at
    /// most `tolerance` (checked at the dropped key's time and
    /// segment midpoints). Greedy, deterministic.
    pub fn simplify(&self, tolerance: f32) -> PackCurve {
        if self.keys.len() <= 2 {
            return self.clone();
        }
        let mut kept: Vec<CurveKey> = vec![self.keys[0]];
        for i in 1..self.keys.len() - 1 {
            let candidate = self.keys[i];
            // Trial curve: kept + remaining keys without candidate.
            let mut trial_keys = kept.clone();
            trial_keys.extend_from_slice(&self.keys[i + 1..]);
            let trial = PackCurve { keys: trial_keys };
            let probes = [
                candidate.time,
                (kept.last().unwrap().time + candidate.time) / 2.0,
                (candidate.time + self.keys[i + 1].time) / 2.0,
            ];
            let worst = probes
                .iter()
                .map(|t| (trial.sample(*t) - self.sample(*t)).abs())
                .fold(0.0f32, f32::max);
            if worst > tolerance {
                kept.push(candidate);
            }
        }
        kept.push(*self.keys.last().unwrap());
        PackCurve { keys: kept }
    }

    /// Insert a key, replacing any key at (nearly) the same time.
    pub fn set_key(&mut self, key: CurveKey) {
        if let Some(existing) = self
            .keys
            .iter_mut()
            .find(|k| (k.time - key.time).abs() < 1e-9)
        {
            *existing = key;
            return;
        }
        let pos = self.keys.partition_point(|k| k.time < key.time);
        self.keys.insert(pos, key);
    }
}

// ---------- layers ----------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LayerMode {
    Override,
    Additive,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CurveLayer {
    pub name: String,
    pub mode: LayerMode,
    pub weight: f32,
    pub curve: PackCurve,
}

/// Evaluate a layer stack over a base value.
pub fn evaluate_layers(base: f32, layers: &[CurveLayer], time: f64) -> f32 {
    let mut value = base;
    for layer in layers {
        let w = layer.weight.clamp(0.0, 1.0);
        let sampled = layer.curve.sample(time);
        value = match layer.mode {
            LayerMode::Override => value + (sampled - value) * w,
            LayerMode::Additive => value + sampled * w,
        };
    }
    value
}

// ---------- easing library ----------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EasingKind {
    Linear,
    EaseInQuad,
    EaseOutQuad,
    EaseInOutQuad,
    EaseInCubic,
    EaseOutCubic,
    EaseInOutCubic,
    EaseOutBack,
    EaseOutBounce,
    EaseInOutSine,
}

pub fn ease(kind: EasingKind, t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    match kind {
        EasingKind::Linear => t,
        EasingKind::EaseInQuad => t * t,
        EasingKind::EaseOutQuad => 1.0 - (1.0 - t) * (1.0 - t),
        EasingKind::EaseInOutQuad => {
            if t < 0.5 {
                2.0 * t * t
            } else {
                1.0 - (-2.0 * t + 2.0).powi(2) / 2.0
            }
        }
        EasingKind::EaseInCubic => t * t * t,
        EasingKind::EaseOutCubic => 1.0 - (1.0 - t).powi(3),
        EasingKind::EaseInOutCubic => {
            if t < 0.5 {
                4.0 * t * t * t
            } else {
                1.0 - (-2.0 * t + 2.0).powi(3) / 2.0
            }
        }
        EasingKind::EaseOutBack => {
            let c1 = 1.70158f32;
            let c3 = c1 + 1.0;
            1.0 + c3 * (t - 1.0).powi(3) + c1 * (t - 1.0).powi(2)
        }
        EasingKind::EaseOutBounce => {
            let n1 = 7.5625f32;
            let d1 = 2.75f32;
            if t < 1.0 / d1 {
                n1 * t * t
            } else if t < 2.0 / d1 {
                let u = t - 1.5 / d1;
                n1 * u * u + 0.75
            } else if t < 2.5 / d1 {
                let u = t - 2.25 / d1;
                n1 * u * u + 0.9375
            } else {
                let u = t - 2.625 / d1;
                n1 * u * u + 0.984375
            }
        }
        EasingKind::EaseInOutSine => -(std::f32::consts::PI * t).cos() / 2.0 + 0.5,
    }
}

pub fn easing_names() -> Vec<&'static str> {
    vec![
        "linear",
        "ease_in_quad",
        "ease_out_quad",
        "ease_in_out_quad",
        "ease_in_cubic",
        "ease_out_cubic",
        "ease_in_out_cubic",
        "ease_out_back",
        "ease_out_bounce",
        "ease_in_out_sine",
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn curve() -> PackCurve {
        PackCurve {
            keys: vec![
                CurveKey::new(0.0, 0.0),
                CurveKey::new(1.0, 10.0),
                CurveKey::new(2.0, 0.0),
            ],
        }
    }

    #[test]
    fn sample_endpoints_and_peak() {
        let c = curve();
        assert_eq!(c.sample(0.0), 0.0);
        assert_eq!(c.sample(1.0), 10.0);
        assert_eq!(c.sample(-5.0), 0.0);
        assert_eq!(c.sample(99.0), 0.0);
        let mid = c.sample(0.5);
        assert!(mid > 3.0 && mid < 8.0, "{mid}");
    }

    #[test]
    fn stepped_holds() {
        let mut c = curve();
        c.keys[0].mode = TangentMode::Stepped;
        assert_eq!(c.sample(0.9), 0.0);
        assert_eq!(c.sample(1.0), 10.0);
    }

    #[test]
    fn ops_offset_scale_reverse() {
        let mut c = curve();
        c.offset_value(5.0);
        assert_eq!(c.sample(1.0), 15.0);
        c.scale_value(2.0, 5.0);
        assert_eq!(c.sample(1.0), 25.0);
        let mut r = PackCurve {
            keys: vec![CurveKey::new(0.0, 0.0), CurveKey::new(2.0, 10.0)],
        };
        r.reverse();
        assert_eq!(r.sample(0.0), 10.0);
        assert_eq!(r.sample(2.0), 0.0);
    }

    #[test]
    fn bake_and_simplify() {
        let c = curve();
        let baked = c.bake(0.0, 2.0, 30);
        assert_eq!(baked.keys.len(), 61);
        // Dense bake of a smooth curve simplifies back down.
        let simplified = baked.simplify(0.05);
        assert!(simplified.keys.len() < 20, "{}", simplified.keys.len());
        for i in 0..=20 {
            let t = i as f64 * 0.1;
            assert!((simplified.sample(t) - c.sample(t)).abs() < 0.2);
        }
    }

    #[test]
    fn layers_override_and_additive() {
        let layers = vec![
            CurveLayer {
                name: "base".into(),
                mode: LayerMode::Override,
                weight: 1.0,
                curve: PackCurve {
                    keys: vec![CurveKey::new(0.0, 10.0)],
                },
            },
            CurveLayer {
                name: "add".into(),
                mode: LayerMode::Additive,
                weight: 0.5,
                curve: PackCurve {
                    keys: vec![CurveKey::new(0.0, 4.0)],
                },
            },
        ];
        assert_eq!(evaluate_layers(0.0, &layers, 0.0), 12.0);
    }

    #[test]
    fn easing_endpoints() {
        for kind in [
            EasingKind::Linear,
            EasingKind::EaseInQuad,
            EasingKind::EaseOutCubic,
            EasingKind::EaseInOutSine,
            EasingKind::EaseOutBounce,
            EasingKind::EaseOutBack,
        ] {
            assert!(ease(kind, 0.0).abs() < 1e-6, "{kind:?} at 0");
            assert!((ease(kind, 1.0) - 1.0).abs() < 1e-5, "{kind:?} at 1");
        }
        assert_eq!(easing_names().len(), 10);
    }
}
