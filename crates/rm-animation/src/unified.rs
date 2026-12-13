//! Wave 12 unified animation model (RM-1301..1350): typed
//! tracks with tangents, layers, clips/strips (NLA), blend
//! trees, state machines, parameters, cue events, constraints,
//! drivers, procedural motion, nested sequences and shots.
//!
//! Everything here is a pure function of an exact frame/time:
//! no wall clock, no unseeded randomness. The same frame
//! evaluates identically in the editor, native render, web
//! runtime, and distributed chunks, in any order.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::{Easing, LoopMode};

fn one_f32() -> f32 {
    1.0
}
fn default_handle_time() -> f64 {
    0.33
}

/// A typed animated value (RM-1302).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum AnimValue {
    Scalar(f32),
    Vec3([f32; 3]),
    Quat([f32; 4]),
    Color([f32; 4]),
    Bool(bool),
    Discrete(String),
}

impl AnimValue {
    pub fn kind_name(&self) -> &'static str {
        match self {
            AnimValue::Scalar(_) => "scalar",
            AnimValue::Vec3(_) => "vec3",
            AnimValue::Quat(_) => "quat",
            AnimValue::Color(_) => "color",
            AnimValue::Bool(_) => "bool",
            AnimValue::Discrete(_) => "discrete",
        }
    }

    pub fn is_finite(&self) -> bool {
        match self {
            AnimValue::Scalar(v) => v.is_finite(),
            AnimValue::Vec3(v) => v.iter().all(|c| c.is_finite()),
            AnimValue::Quat(v) | AnimValue::Color(v) => v.iter().all(|c| c.is_finite()),
            AnimValue::Bool(_) | AnimValue::Discrete(_) => true,
        }
    }

    /// Numeric components padded to 4; bool/discrete report
    /// length 0 (they only step).
    pub fn components(&self) -> ([f32; 4], usize) {
        match self {
            AnimValue::Scalar(v) => ([*v, 0.0, 0.0, 0.0], 1),
            AnimValue::Vec3(v) => ([v[0], v[1], v[2], 0.0], 3),
            AnimValue::Quat(v) | AnimValue::Color(v) => (*v, 4),
            AnimValue::Bool(_) | AnimValue::Discrete(_) => ([0.0; 4], 0),
        }
    }

    pub fn from_components(kind: &str, c: [f32; 4]) -> AnimValue {
        match kind {
            "vec3" => AnimValue::Vec3([c[0], c[1], c[2]]),
            "quat" => AnimValue::Quat(normalize_quat(c)),
            "color" => AnimValue::Color(c),
            _ => AnimValue::Scalar(c[0]),
        }
    }

    pub fn zero_like(&self) -> AnimValue {
        match self {
            AnimValue::Scalar(_) => AnimValue::Scalar(0.0),
            AnimValue::Vec3(_) => AnimValue::Vec3([0.0; 3]),
            AnimValue::Quat(_) => AnimValue::Quat([0.0, 0.0, 0.0, 1.0]),
            AnimValue::Color(_) => AnimValue::Color([0.0; 4]),
            AnimValue::Bool(_) => AnimValue::Bool(false),
            AnimValue::Discrete(_) => AnimValue::Discrete(String::new()),
        }
    }

    /// Interpolate toward `other`; mismatched kinds step.
    pub fn lerp(&self, other: &AnimValue, t: f32) -> AnimValue {
        match (self, other) {
            (AnimValue::Quat(a), AnimValue::Quat(b)) => AnimValue::Quat(slerp_quat(*a, *b, t)),
            _ if self.kind_name() == other.kind_name() => {
                let (a, n) = self.components();
                let (b, _) = other.components();
                if n == 0 {
                    return if t >= 1.0 {
                        other.clone()
                    } else {
                        self.clone()
                    };
                }
                let mut c = [0.0f32; 4];
                for i in 0..n {
                    c[i] = a[i] + (b[i] - a[i]) * t;
                }
                AnimValue::from_components(self.kind_name(), c)
            }
            _ => {
                if t >= 1.0 {
                    other.clone()
                } else {
                    self.clone()
                }
            }
        }
    }

    pub fn add(&self, other: &AnimValue) -> AnimValue {
        let (a, n) = self.components();
        let (b, _) = other.components();
        if n == 0 || self.kind_name() != other.kind_name() {
            return self.clone();
        }
        let mut c = [0.0f32; 4];
        for i in 0..n {
            c[i] = a[i] + b[i];
        }
        AnimValue::from_components(self.kind_name(), c)
    }

    pub fn scale(&self, factor: f32) -> AnimValue {
        let (a, n) = self.components();
        if n == 0 {
            return self.clone();
        }
        let mut c = [0.0f32; 4];
        for i in 0..n {
            c[i] = a[i] * factor;
        }
        // Quat scaling is not meaningful componentwise; callers
        // use lerp for quats. from_components renormalizes.
        AnimValue::from_components(self.kind_name(), c)
    }

    pub fn multiply(&self, other: &AnimValue) -> AnimValue {
        let (a, n) = self.components();
        let (b, _) = other.components();
        if n == 0 || self.kind_name() != other.kind_name() {
            return self.clone();
        }
        let mut c = [0.0f32; 4];
        for i in 0..n {
            c[i] = a[i] * b[i];
        }
        AnimValue::from_components(self.kind_name(), c)
    }

    pub fn as_scalar(&self) -> Option<f32> {
        match self {
            AnimValue::Scalar(v) => Some(*v),
            _ => None,
        }
    }
    pub fn as_vec3(&self) -> Option<[f32; 3]> {
        match self {
            AnimValue::Vec3(v) => Some(*v),
            _ => None,
        }
    }
    pub fn as_color(&self) -> Option<[f32; 4]> {
        match self {
            AnimValue::Color(v) => Some(*v),
            AnimValue::Vec3(v) => Some([v[0], v[1], v[2], 1.0]),
            _ => None,
        }
    }
    pub fn as_bool(&self) -> Option<bool> {
        match self {
            AnimValue::Bool(v) => Some(*v),
            AnimValue::Scalar(v) => Some(*v != 0.0),
            _ => None,
        }
    }
}

pub fn normalize_quat(q: [f32; 4]) -> [f32; 4] {
    let len = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3]).sqrt();
    if len <= f32::EPSILON {
        return [0.0, 0.0, 0.0, 1.0];
    }
    [q[0] / len, q[1] / len, q[2] / len, q[3] / len]
}

/// Shortest-arc spherical interpolation between quaternions
/// stored as [x, y, z, w].
pub fn slerp_quat(a: [f32; 4], b: [f32; 4], t: f32) -> [f32; 4] {
    let a = normalize_quat(a);
    let mut b = normalize_quat(b);
    let mut dot = a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3];
    if dot < 0.0 {
        dot = -dot;
        b = [-b[0], -b[1], -b[2], -b[3]];
    }
    if dot > 0.9995 {
        let mut c = [0.0f32; 4];
        for i in 0..4 {
            c[i] = a[i] + (b[i] - a[i]) * t;
        }
        return normalize_quat(c);
    }
    let theta = dot.clamp(-1.0, 1.0).acos();
    let sin_theta = theta.sin();
    let wa = ((1.0 - t) * theta).sin() / sin_theta;
    let wb = (t * theta).sin() / sin_theta;
    let mut c = [0.0f32; 4];
    for i in 0..4 {
        c[i] = wa * a[i] + wb * b[i];
    }
    normalize_quat(c)
}

/// Euler degrees (X then Y then Z, matching rm-core Transform)
/// to quaternion [x, y, z, w].
pub fn euler_deg_to_quat(euler: [f32; 3]) -> [f32; 4] {
    let (hx, hy, hz) = (
        euler[0].to_radians() / 2.0,
        euler[1].to_radians() / 2.0,
        euler[2].to_radians() / 2.0,
    );
    let qx = [hx.sin(), 0.0, 0.0, hx.cos()];
    let qy = [0.0, hy.sin(), 0.0, hy.cos()];
    let qz = [0.0, 0.0, hz.sin(), hz.cos()];
    quat_mul(quat_mul(qz, qy), qx)
}

pub fn quat_mul(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    normalize_quat([
        a[3] * b[0] + a[0] * b[3] + a[1] * b[2] - a[2] * b[1],
        a[3] * b[1] - a[0] * b[2] + a[1] * b[3] + a[2] * b[0],
        a[3] * b[2] + a[0] * b[1] - a[1] * b[0] + a[2] * b[3],
        a[3] * b[3] - a[0] * b[0] - a[1] * b[1] - a[2] * b[2],
    ])
}

/// Quaternion to Euler degrees (X then Y then Z order inverse).
pub fn quat_to_euler_deg(q: [f32; 4]) -> [f32; 3] {
    let [x, y, z, w] = normalize_quat(q);
    let sin_x = 2.0 * (w * x + y * z);
    let cos_x = 1.0 - 2.0 * (x * x + y * y);
    let ex = sin_x.atan2(cos_x);
    let sin_y = (2.0 * (w * y - z * x)).clamp(-1.0, 1.0);
    let ey = sin_y.asin();
    let sin_z = 2.0 * (w * z + x * y);
    let cos_z = 1.0 - 2.0 * (y * y + z * z);
    let ez = sin_z.atan2(cos_z);
    [ex.to_degrees(), ey.to_degrees(), ez.to_degrees()]
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Interpolation {
    Stepped,
    #[default]
    Linear,
    Cubic,
    Bezier,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum TangentMode {
    #[default]
    Auto,
    Aligned,
    Broken,
    Flat,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum InfinityMode {
    #[default]
    Constant,
    Linear,
    Cycle,
    CycleOffset,
    Oscillate,
}

/// One keyframe with stable ID and tangent metadata (RM-1303).
/// Handles are value offsets per component; handle times are
/// seconds from the key. Cubic Hermite slope = offset / time.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AnimKey {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub id: String,
    pub time: f64,
    pub value: AnimValue,
    #[serde(default)]
    pub interpolation: Interpolation,
    #[serde(default)]
    pub tangent_mode: TangentMode,
    #[serde(default, skip_serializing_if = "is_zero4")]
    pub in_handle: [f32; 4],
    #[serde(default, skip_serializing_if = "is_zero4")]
    pub out_handle: [f32; 4],
    #[serde(default = "default_handle_time")]
    pub in_handle_time: f64,
    #[serde(default = "default_handle_time")]
    pub out_handle_time: f64,
}

fn is_zero4(v: &[f32; 4]) -> bool {
    v.iter().all(|c| *c == 0.0)
}

impl AnimKey {
    pub fn new(time: f64, value: AnimValue) -> AnimKey {
        AnimKey {
            id: String::new(),
            time,
            value,
            interpolation: Interpolation::Linear,
            tangent_mode: TangentMode::Auto,
            in_handle: [0.0; 4],
            out_handle: [0.0; 4],
            in_handle_time: default_handle_time(),
            out_handle_time: default_handle_time(),
        }
    }
}

/// A typed track bound to a property path (RM-1301/1302), e.g.
/// `fox.position`, `sun.material.emissive_intensity`,
/// `camera.fov_degrees`, `key.intensity`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AnimTrack {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub id: String,
    #[serde(default)]
    pub name: String,
    pub target: String,
    #[serde(default)]
    pub keys: Vec<AnimKey>,
    #[serde(default)]
    pub pre_infinity: InfinityMode,
    #[serde(default)]
    pub post_infinity: InfinityMode,
    #[serde(default)]
    pub muted: bool,
}

impl AnimTrack {
    pub fn new(target: &str, keys: Vec<AnimKey>) -> AnimTrack {
        AnimTrack {
            id: String::new(),
            name: String::new(),
            target: target.to_string(),
            keys,
            pre_infinity: InfinityMode::Constant,
            post_infinity: InfinityMode::Constant,
            muted: false,
        }
    }

    pub fn value_kind(&self) -> Option<&'static str> {
        self.keys.first().map(|k| k.value.kind_name())
    }

    fn slope(&self, index: usize, outgoing: bool) -> [f32; 4] {
        let key = &self.keys[index];
        match key.tangent_mode {
            TangentMode::Flat => [0.0; 4],
            TangentMode::Broken => {
                let (handle, ht) = if outgoing {
                    (key.out_handle, key.out_handle_time)
                } else {
                    (key.in_handle, key.in_handle_time)
                };
                if ht.abs() <= f64::EPSILON {
                    [0.0; 4]
                } else {
                    let mut s = [0.0f32; 4];
                    for i in 0..4 {
                        s[i] = handle[i] / ht as f32;
                    }
                    s
                }
            }
            TangentMode::Aligned => {
                let in_s = broken_slope(key.in_handle, key.in_handle_time);
                let out_s = broken_slope(key.out_handle, key.out_handle_time);
                if in_s == [0.0; 4] && out_s == [0.0; 4] {
                    self.auto_slope(index)
                } else {
                    let mut s = [0.0f32; 4];
                    for i in 0..4 {
                        s[i] = (in_s[i] + out_s[i]) / 2.0;
                    }
                    s
                }
            }
            TangentMode::Auto => self.auto_slope(index),
        }
    }

    fn auto_slope(&self, index: usize) -> [f32; 4] {
        let n = self.keys.len();
        if n < 2 {
            return [0.0; 4];
        }
        let (a, b) = if index == 0 {
            (&self.keys[0], &self.keys[1])
        } else if index + 1 >= n {
            (&self.keys[n - 2], &self.keys[n - 1])
        } else {
            (&self.keys[index - 1], &self.keys[index + 1])
        };
        let dt = (b.time - a.time) as f32;
        if dt.abs() <= f32::EPSILON {
            return [0.0; 4];
        }
        let (av, _) = a.value.components();
        let (bv, _) = b.value.components();
        let mut s = [0.0f32; 4];
        for i in 0..4 {
            s[i] = (bv[i] - av[i]) / dt;
        }
        s
    }

    fn eval_segment(&self, index: usize, time: f64) -> AnimValue {
        let a = &self.keys[index];
        let b = &self.keys[index + 1];
        let dt = b.time - a.time;
        if dt <= 0.0 {
            return b.value.clone();
        }
        let t = ((time - a.time) / dt).clamp(0.0, 1.0) as f32;
        match a.interpolation {
            Interpolation::Stepped => {
                if t >= 1.0 {
                    b.value.clone()
                } else {
                    a.value.clone()
                }
            }
            Interpolation::Linear => a.value.lerp(&b.value, t),
            Interpolation::Cubic => {
                let (av, n) = a.value.components();
                let (bv, _) = b.value.components();
                if n == 0 {
                    return a.value.lerp(&b.value, t);
                }
                let m0 = self.slope(index, true);
                let m1 = self.slope(index + 1, false);
                let t2 = t * t;
                let t3 = t2 * t;
                let h00 = 2.0 * t3 - 3.0 * t2 + 1.0;
                let h10 = t3 - 2.0 * t2 + t;
                let h01 = -2.0 * t3 + 3.0 * t2;
                let h11 = t3 - t2;
                let mut c = [0.0f32; 4];
                for i in 0..n {
                    c[i] = h00 * av[i]
                        + h10 * dt as f32 * m0[i]
                        + h01 * bv[i]
                        + h11 * dt as f32 * m1[i];
                }
                AnimValue::from_components(a.value.kind_name(), c)
            }
            Interpolation::Bezier => {
                let (av, n) = a.value.components();
                let (bv, _) = b.value.components();
                if n == 0 {
                    return a.value.lerp(&b.value, t);
                }
                // Control points: value + handle offset, at
                // key time +/- handle time (clamped inside the
                // segment so x(u) stays monotonic).
                let cx1 = (a.time + a.out_handle_time.abs()).min(b.time);
                let cx2 = (b.time - b.in_handle_time.abs()).max(a.time);
                let (cx1, cx2) = if cx1 <= cx2 {
                    (cx1, cx2)
                } else {
                    (a.time + dt / 3.0, a.time + 2.0 * dt / 3.0)
                };
                let bez = |u: f64, p0: f64, p1: f64, p2: f64, p3: f64| {
                    let v = 1.0 - u;
                    v * v * v * p0 + 3.0 * v * v * u * p1 + 3.0 * v * u * u * p2 + u * u * u * p3
                };
                let (mut lo, mut hi) = (0.0f64, 1.0f64);
                for _ in 0..40 {
                    let mid = (lo + hi) / 2.0;
                    if bez(mid, a.time, cx1, cx2, b.time) < time {
                        lo = mid;
                    } else {
                        hi = mid;
                    }
                }
                let u = (lo + hi) / 2.0;
                let mut c = [0.0f32; 4];
                for i in 0..n {
                    c[i] = bez(
                        u,
                        av[i] as f64,
                        (av[i] + a.out_handle[i]) as f64,
                        (bv[i] - b.in_handle[i]) as f64,
                        bv[i] as f64,
                    ) as f32;
                }
                AnimValue::from_components(a.value.kind_name(), c)
            }
        }
    }

    fn eval_inside(&self, time: f64) -> AnimValue {
        let first = &self.keys[0];
        let last = &self.keys[self.keys.len() - 1];
        if time <= first.time {
            return first.value.clone();
        }
        if time >= last.time {
            return last.value.clone();
        }
        let idx = self.keys.partition_point(|k| k.time <= time);
        self.eval_segment(idx - 1, time)
    }

    /// Evaluate at an exact time in seconds, applying
    /// pre/post infinity modes. Assumes validated keys;
    /// empty tracks return None.
    pub fn evaluate(&self, time: f64) -> Option<AnimValue> {
        if self.keys.is_empty() || self.muted {
            return None;
        }
        if self.keys.len() == 1 {
            return Some(self.keys[0].value.clone());
        }
        let t0 = self.keys[0].time;
        let t1 = self.keys[self.keys.len() - 1].time;
        let duration = t1 - t0;
        if duration <= 0.0 {
            return Some(self.keys[0].value.clone());
        }
        if time < t0 {
            return Some(self.eval_outside(time, t0, t1, duration, true));
        }
        if time > t1 {
            return Some(self.eval_outside(time, t0, t1, duration, false));
        }
        Some(self.eval_inside(time))
    }

    fn eval_outside(&self, time: f64, t0: f64, t1: f64, duration: f64, pre: bool) -> AnimValue {
        let mode = if pre {
            self.pre_infinity
        } else {
            self.post_infinity
        };
        let first = self.keys[0].value.clone();
        let last = self.keys[self.keys.len() - 1].value.clone();
        match mode {
            InfinityMode::Constant => {
                if pre {
                    first
                } else {
                    last
                }
            }
            InfinityMode::Linear => {
                // Extrapolate the edge segment slope.
                let (edge, slope, edge_time) = if pre {
                    (first, self.slope(0, true), t0)
                } else {
                    (last, self.slope(self.keys.len() - 1, false), t1)
                };
                let (ev, n) = edge.components();
                if n == 0 {
                    return edge;
                }
                let mut c = [0.0f32; 4];
                for i in 0..n {
                    c[i] = ev[i] + slope[i] * (time - edge_time) as f32;
                }
                AnimValue::from_components(edge.kind_name(), c)
            }
            InfinityMode::Cycle => {
                let mapped = t0 + (time - t0).rem_euclid(duration);
                self.eval_inside(mapped)
            }
            InfinityMode::CycleOffset => {
                let cycles = ((time - t0) / duration).floor();
                let mapped = time - cycles * duration;
                let base = self.eval_inside(mapped.clamp(t0, t1));
                let (fv, n) = first.components();
                let (lv, _) = last.components();
                if n == 0 {
                    return base;
                }
                let (bv, _) = base.components();
                let mut c = [0.0f32; 4];
                for i in 0..n {
                    c[i] = bv[i] + (lv[i] - fv[i]) * cycles as f32;
                }
                AnimValue::from_components(base.kind_name(), c)
            }
            InfinityMode::Oscillate => {
                let cycle = (time - t0).rem_euclid(2.0 * duration);
                let mapped = if cycle <= duration {
                    t0 + cycle
                } else {
                    t0 + 2.0 * duration - cycle
                };
                self.eval_inside(mapped)
            }
        }
    }

    pub fn evaluate_frame(&self, frame: u64, fps: u32) -> Option<AnimValue> {
        self.evaluate(frame as f64 / fps.max(1) as f64)
    }

    /// Retime by scaling key times (RM-1325): tangent handle
    /// times scale with the keys so curve shape/intent holds.
    pub fn retimed(&self, factor: f64) -> AnimTrack {
        let mut track = self.clone();
        for key in &mut track.keys {
            key.time *= factor;
            key.in_handle_time *= factor;
            key.out_handle_time *= factor;
        }
        track
    }

    /// Bake to dense keys at an explicit sample rate (RM-1327);
    /// the source track is untouched (reversible).
    pub fn baked(&self, fps: u32, start_frame: u64, end_frame: u64) -> AnimTrack {
        let mut keys = Vec::new();
        for frame in start_frame..=end_frame {
            if let Some(value) = self.evaluate_frame(frame, fps) {
                keys.push(AnimKey {
                    id: format!("bake-{frame}"),
                    ..AnimKey::new(frame as f64 / fps.max(1) as f64, value)
                });
            }
        }
        AnimTrack {
            keys,
            ..self.clone()
        }
    }

    /// Loop continuity report (RM-1330): value, velocity, and
    /// quaternion deltas across the loop seam.
    pub fn loop_report(&self) -> LoopReport {
        if self.keys.len() < 2 {
            return LoopReport {
                value_delta: 0.0,
                velocity_delta: 0.0,
                quat_angle_deg: 0.0,
                seamless: true,
            };
        }
        let first = &self.keys[0].value;
        let last = &self.keys[self.keys.len() - 1].value;
        let (fv, n) = first.components();
        let (lv, _) = last.components();
        let mut value_delta = 0.0f32;
        for i in 0..n {
            value_delta = value_delta.max((lv[i] - fv[i]).abs());
        }
        let s0 = self.slope(0, true);
        let s1 = self.slope(self.keys.len() - 1, false);
        let mut velocity_delta = 0.0f32;
        for i in 0..n {
            velocity_delta = velocity_delta.max((s1[i] - s0[i]).abs());
        }
        let quat_angle_deg = match (first, last) {
            (AnimValue::Quat(a), AnimValue::Quat(b)) => {
                let dot = (a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3])
                    .abs()
                    .clamp(0.0, 1.0);
                2.0 * dot.acos().to_degrees()
            }
            _ => 0.0,
        };
        LoopReport {
            value_delta,
            velocity_delta,
            quat_angle_deg,
            seamless: value_delta < 1e-4 && quat_angle_deg < 0.1,
        }
    }
}

fn broken_slope(handle: [f32; 4], handle_time: f64) -> [f32; 4] {
    if handle_time.abs() <= f64::EPSILON {
        return [0.0; 4];
    }
    let mut s = [0.0f32; 4];
    for i in 0..4 {
        s[i] = handle[i] / handle_time as f32;
    }
    s
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct LoopReport {
    pub value_delta: f32,
    pub velocity_delta: f32,
    pub quat_angle_deg: f32,
    pub seamless: bool,
}

/// Reusable easing presets (RM-1307): name -> bezier
/// (x1, y1, x2, y2).
pub fn easing_presets() -> Vec<(&'static str, [f32; 4])> {
    vec![
        ("linear", [0.0, 0.0, 1.0, 1.0]),
        ("ease", [0.25, 0.1, 0.25, 1.0]),
        ("ease-in", [0.42, 0.0, 1.0, 1.0]),
        ("ease-out", [0.0, 0.0, 0.58, 1.0]),
        ("ease-in-out", [0.42, 0.0, 0.58, 1.0]),
        ("ease-out-back", [0.34, 1.56, 0.64, 1.0]),
        ("ease-in-back", [0.36, 0.0, 0.66, -0.56]),
        ("ease-out-expo", [0.16, 1.0, 0.3, 1.0]),
        ("ease-in-expo", [0.7, 0.0, 0.84, 0.0]),
        ("ease-out-quart", [0.25, 1.0, 0.5, 1.0]),
        ("anticipate", [0.68, -0.55, 0.27, 1.55]),
        ("snap", [0.85, 0.0, 0.15, 1.0]),
    ]
}

pub fn easing_preset(name: &str) -> Option<Easing> {
    easing_presets()
        .into_iter()
        .find(|(n, _)| *n == name)
        .map(|(_, [x1, y1, x2, y2])| Easing::Bezier { x1, y1, x2, y2 })
}

/// Named curve asset (RM-1307).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CurveAsset {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub id: String,
    pub name: String,
    pub easing: [f32; 4],
}

impl CurveAsset {
    pub fn apply(&self, t: f32) -> f32 {
        Easing::Bezier {
            x1: self.easing[0],
            y1: self.easing[1],
            x2: self.easing[2],
            y2: self.easing[3],
        }
        .apply(t)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum LayerMode {
    #[default]
    Replace,
    Add,
    Multiply,
    Mask,
}

/// Animation layer (RM-1308/1309).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AnimLayer {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub mode: LayerMode,
    #[serde(default = "one_f32")]
    pub weight: f32,
    #[serde(default)]
    pub muted: bool,
    #[serde(default)]
    pub solo: bool,
    /// Mask mode: only targets with one of these prefixes are
    /// replaced; empty mask replaces everything.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub mask: Vec<String>,
    #[serde(default)]
    pub tracks: Vec<AnimTrack>,
}

impl Default for AnimLayer {
    fn default() -> Self {
        AnimLayer {
            id: String::new(),
            name: String::new(),
            mode: LayerMode::Replace,
            weight: 1.0,
            muted: false,
            solo: false,
            mask: Vec::new(),
            tracks: Vec::new(),
        }
    }
}

/// Cue event (RM-1314): footfall, dialogue, particle, camera
/// cut, script hook, or custom kind.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AnimEvent {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub id: String,
    pub frame: u64,
    #[serde(default)]
    pub kind: String,
    pub name: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub payload: String,
}

/// Named reusable clip (RM-1310).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AnimClip {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub id: String,
    pub name: String,
    /// Owning character/entity id, empty for generic clips.
    #[serde(default)]
    pub owner: String,
    #[serde(default)]
    pub start_frame: u64,
    #[serde(default)]
    pub end_frame: u64,
    #[serde(default)]
    pub loop_mode: LoopMode,
    #[serde(default)]
    pub tracks: Vec<AnimTrack>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub events: Vec<AnimEvent>,
}

impl AnimClip {
    pub fn duration_frames(&self) -> u64 {
        self.end_frame.saturating_sub(self.start_frame)
    }

    /// Evaluate clip tracks at a local time in seconds.
    pub fn evaluate(&self, local_seconds: f64, fps: u32) -> BTreeMap<String, AnimValue> {
        let duration = self.duration_frames() as f64 / fps.max(1) as f64;
        let t = if duration > 0.0 {
            match self.loop_mode {
                LoopMode::Once => local_seconds.clamp(0.0, duration),
                LoopMode::Loop => local_seconds.rem_euclid(duration),
                LoopMode::PingPong => {
                    let cycle = local_seconds.rem_euclid(2.0 * duration);
                    if cycle <= duration {
                        cycle
                    } else {
                        2.0 * duration - cycle
                    }
                }
            }
        } else {
            local_seconds
        };
        let mut out = BTreeMap::new();
        for track in &self.tracks {
            if let Some(value) = track.evaluate(t) {
                out.insert(track.target.clone(), value);
            }
        }
        out
    }
}

/// Time-remap key for a strip (RM-1324): at timeline `frame`,
/// source time is `source_seconds`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct RemapKey {
    pub frame: u64,
    pub source_seconds: f64,
}

/// NLA strip: a clip instance on the timeline.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ClipStrip {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub id: String,
    pub clip_id: String,
    #[serde(default)]
    pub start_frame: u64,
    pub duration_frames: u64,
    #[serde(default)]
    pub offset_frames: i64,
    #[serde(default = "one_f32")]
    pub speed: f32,
    #[serde(default)]
    pub reverse: bool,
    #[serde(default)]
    pub blend_in_frames: u64,
    #[serde(default)]
    pub blend_out_frames: u64,
    #[serde(default)]
    pub mode: LayerMode,
    #[serde(default = "one_f32")]
    pub weight: f32,
    #[serde(default)]
    pub muted: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub remap: Vec<RemapKey>,
}

impl ClipStrip {
    pub fn end_frame(&self) -> u64 {
        self.start_frame + self.duration_frames
    }

    /// Envelope weight at a frame (0 outside the strip).
    pub fn envelope(&self, frame: u64) -> f32 {
        if self.muted || frame < self.start_frame || frame >= self.end_frame() {
            return 0.0;
        }
        let mut w = self.weight.clamp(0.0, 1.0);
        if self.blend_in_frames > 0 && frame < self.start_frame + self.blend_in_frames {
            let t = (frame - self.start_frame) as f32 / self.blend_in_frames as f32;
            w *= t * t * (3.0 - 2.0 * t);
        }
        if self.blend_out_frames > 0 && frame + self.blend_out_frames >= self.end_frame() {
            let t = (self.end_frame() - frame) as f32 / self.blend_out_frames as f32;
            w *= (t * t * (3.0 - 2.0 * t)).clamp(0.0, 1.0);
        }
        w
    }

    /// Clip-local seconds at a timeline frame, honoring
    /// offset/speed/reverse/remap.
    pub fn local_seconds(&self, frame: u64, fps: u32) -> f64 {
        let fps = fps.max(1) as f64;
        if !self.remap.is_empty() {
            let mut sorted: Vec<&RemapKey> = self.remap.iter().collect();
            sorted.sort_by_key(|k| k.frame);
            if frame <= sorted[0].frame {
                return sorted[0].source_seconds;
            }
            if frame >= sorted[sorted.len() - 1].frame {
                return sorted[sorted.len() - 1].source_seconds;
            }
            let idx = sorted.partition_point(|k| k.frame <= frame);
            let a = sorted[idx - 1];
            let b = sorted[idx];
            let t = (frame - a.frame) as f64 / (b.frame - a.frame).max(1) as f64;
            return a.source_seconds + (b.source_seconds - a.source_seconds) * t;
        }
        let elapsed = frame.saturating_sub(self.start_frame) as f64;
        let mut local = (elapsed * self.speed as f64 + self.offset_frames as f64) / fps;
        if self.reverse {
            local = self.duration_frames as f64 / fps - local;
        }
        local
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ParameterKind {
    Float,
    Bool,
    Trigger,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ParameterKey {
    pub frame: u64,
    pub value: f32,
}

/// State-machine parameter with an authored timeline
/// (RM-1312/1318): float keys interpolate linearly, bool keys
/// step, triggers fire on listed frames.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AnimParameter {
    pub name: String,
    pub kind: ParameterKind,
    #[serde(default)]
    pub default_value: f32,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub keys: Vec<ParameterKey>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub trigger_frames: Vec<u64>,
}

impl AnimParameter {
    pub fn value_at(&self, frame: u64) -> f32 {
        match self.kind {
            ParameterKind::Trigger => {
                if self.trigger_frames.contains(&frame) {
                    1.0
                } else {
                    0.0
                }
            }
            ParameterKind::Bool => {
                let mut value = self.default_value;
                for key in &self.keys {
                    if key.frame <= frame {
                        value = key.value;
                    }
                }
                if value != 0.0 {
                    1.0
                } else {
                    0.0
                }
            }
            ParameterKind::Float => {
                if self.keys.is_empty() {
                    return self.default_value;
                }
                let mut sorted: Vec<&ParameterKey> = self.keys.iter().collect();
                sorted.sort_by_key(|k| k.frame);
                if frame <= sorted[0].frame {
                    return sorted[0].value;
                }
                if frame >= sorted[sorted.len() - 1].frame {
                    return sorted[sorted.len() - 1].value;
                }
                let idx = sorted.partition_point(|k| k.frame <= frame);
                let a = sorted[idx - 1];
                let b = sorted[idx];
                let t = (frame - a.frame) as f32 / (b.frame - a.frame).max(1) as f32;
                a.value + (b.value - a.value) * t
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BlendChild {
    pub clip: String,
    #[serde(default)]
    pub threshold: f32,
}

/// 1D blend tree (RM-1311): clips weighted by a parameter
/// against thresholds; weights always sum to 1.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BlendTree {
    pub parameter: String,
    #[serde(default)]
    pub children: Vec<BlendChild>,
}

impl BlendTree {
    pub fn weights(&self, value: f32) -> Vec<(String, f32)> {
        if self.children.is_empty() {
            return Vec::new();
        }
        let mut sorted: Vec<&BlendChild> = self.children.iter().collect();
        sorted.sort_by(|a, b| {
            a.threshold
                .partial_cmp(&b.threshold)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        if sorted.len() == 1 || value <= sorted[0].threshold {
            return vec![(sorted[0].clip.clone(), 1.0)];
        }
        if value >= sorted[sorted.len() - 1].threshold {
            return vec![(sorted[sorted.len() - 1].clip.clone(), 1.0)];
        }
        let idx = sorted.partition_point(|c| c.threshold <= value);
        let a = sorted[idx - 1];
        let b = sorted[idx];
        let span = (b.threshold - a.threshold).max(f32::EPSILON);
        let t = ((value - a.threshold) / span).clamp(0.0, 1.0);
        vec![(a.clip.clone(), 1.0 - t), (b.clip.clone(), t)]
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AnimState {
    pub id: String,
    #[serde(default)]
    pub name: String,
    /// Character clip name (GLB clip or AnimClip id).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clip: Option<String>,
    #[serde(default = "one_f32")]
    pub speed: f32,
    #[serde(default)]
    pub loop_mode: LoopMode,
    /// Nominal state length for exit-time conditions.
    #[serde(default)]
    pub duration_frames: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub blend_tree: Option<BlendTree>,
    /// Editor graph layout.
    #[serde(default)]
    pub x: f32,
    #[serde(default)]
    pub y: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ConditionOp {
    Greater,
    Less,
    Equal,
    NotEqual,
    True,
    False,
    Triggered,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TransitionCondition {
    pub parameter: String,
    pub op: ConditionOp,
    #[serde(default)]
    pub value: f32,
}

impl TransitionCondition {
    pub fn holds(&self, parameters: &[AnimParameter], frame: u64) -> bool {
        let Some(param) = parameters.iter().find(|p| p.name == self.parameter) else {
            return false;
        };
        let v = param.value_at(frame);
        match self.op {
            ConditionOp::Greater => v > self.value,
            ConditionOp::Less => v < self.value,
            ConditionOp::Equal => (v - self.value).abs() < 1e-6,
            ConditionOp::NotEqual => (v - self.value).abs() >= 1e-6,
            ConditionOp::True | ConditionOp::Triggered => v != 0.0,
            ConditionOp::False => v == 0.0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StateTransition {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub id: String,
    /// None = any-state transition.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    pub to: String,
    #[serde(default)]
    pub conditions: Vec<TransitionCondition>,
    #[serde(default)]
    pub duration_frames: u64,
    /// Normalized exit time 0..=1 of the source state.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exit_time: Option<f32>,
    #[serde(default = "default_true")]
    pub interruptible: bool,
}

fn default_true() -> bool {
    true
}

/// Animation state machine (RM-1312/1313). Evaluation
/// simulates frame-by-frame from frame 0 — deterministic and
/// order-independent, like camera follow smoothing.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StateMachine {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub id: String,
    #[serde(default)]
    pub name: String,
    /// Character this machine drives, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub character: Option<String>,
    pub entry: String,
    #[serde(default)]
    pub states: Vec<AnimState>,
    #[serde(default)]
    pub transitions: Vec<StateTransition>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StateSegment {
    pub state: String,
    pub start_frame: u64,
    pub end_frame: u64,
    pub blend_in_frames: u64,
    pub from_state: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StateAtFrame {
    pub state: String,
    pub entered_frame: u64,
    pub from_state: Option<String>,
    /// Crossfade weight toward `state` in [0, 1].
    pub blend_weight: f32,
    pub segments: Vec<StateSegment>,
    pub events: Vec<AnimEvent>,
}

impl StateMachine {
    pub fn state(&self, id: &str) -> Option<&AnimState> {
        self.states.iter().find(|s| s.id == id)
    }

    /// Simulate from frame 0 to `duration_frames`, returning
    /// state segments and state-change events.
    pub fn simulate(
        &self,
        parameters: &[AnimParameter],
        duration_frames: u64,
    ) -> (Vec<StateSegment>, Vec<AnimEvent>) {
        let mut segments = Vec::new();
        let mut events = Vec::new();
        if self.state(&self.entry).is_none() || duration_frames == 0 {
            return (segments, events);
        }
        let mut current = self.entry.clone();
        let mut entered = 0u64;
        let mut blend_in = 0u64;
        let mut from_state: Option<String> = None;
        for frame in 1..duration_frames {
            let blending = frame < entered + blend_in;
            let mut fired: Option<&StateTransition> = None;
            // Authored transitions from current first, then
            // any-state, each in authored order.
            for pass in 0..2 {
                for transition in &self.transitions {
                    let from_matches = match (&transition.from, pass) {
                        (Some(from), 0) => from == &current,
                        (None, 1) => transition.to != current,
                        _ => false,
                    };
                    if !from_matches || self.state(&transition.to).is_none() {
                        continue;
                    }
                    if blending && !transition.interruptible {
                        continue;
                    }
                    if let Some(exit) = transition.exit_time {
                        let state = self.state(&current);
                        let nominal = state.map(|s| s.duration_frames).unwrap_or(0);
                        if nominal == 0
                            || ((frame - entered) as f32 / nominal as f32) < exit.clamp(0.0, 1.0)
                        {
                            continue;
                        }
                    }
                    if transition
                        .conditions
                        .iter()
                        .all(|c| c.holds(parameters, frame))
                    {
                        fired = Some(transition);
                        break;
                    }
                }
                if fired.is_some() {
                    break;
                }
            }
            if let Some(transition) = fired {
                segments.push(StateSegment {
                    state: current.clone(),
                    start_frame: entered,
                    end_frame: frame,
                    blend_in_frames: blend_in,
                    from_state: from_state.clone(),
                });
                events.push(AnimEvent {
                    id: String::new(),
                    frame,
                    kind: "state_change".to_string(),
                    name: format!("{current}->{}", transition.to),
                    payload: self.id.clone(),
                });
                from_state = Some(current.clone());
                current = transition.to.clone();
                entered = frame;
                blend_in = transition.duration_frames;
            }
        }
        segments.push(StateSegment {
            state: current,
            start_frame: entered,
            end_frame: duration_frames,
            blend_in_frames: blend_in,
            from_state,
        });
        (segments, events)
    }

    pub fn at_frame(
        &self,
        parameters: &[AnimParameter],
        frame: u64,
        duration_frames: u64,
    ) -> Option<StateAtFrame> {
        let (segments, events) = self.simulate(parameters, duration_frames.max(frame + 1));
        let segment = segments
            .iter()
            .find(|s| frame >= s.start_frame && frame < s.end_frame)
            .or_else(|| segments.last())?;
        let blend_weight = if segment.blend_in_frames == 0 {
            1.0
        } else {
            let t =
                (frame.saturating_sub(segment.start_frame)) as f32 / segment.blend_in_frames as f32;
            let t = t.clamp(0.0, 1.0);
            t * t * (3.0 - 2.0 * t)
        };
        Some(StateAtFrame {
            state: segment.state.clone(),
            entered_frame: segment.start_frame,
            from_state: segment.from_state.clone(),
            blend_weight,
            segments,
            events,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ConstraintKind {
    Parent,
    Position,
    Rotation,
    Scale,
    Aim,
    LookAt,
}

/// Transform constraint (RM-1317), applied after tracks.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AnimConstraint {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub id: String,
    pub kind: ConstraintKind,
    pub source: String,
    pub target: String,
    #[serde(default = "one_f32")]
    pub weight: f32,
    #[serde(default)]
    pub offset: [f32; 3],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DriverSourceKind {
    Speed,
    Distance,
    AudioLevel,
    Parameter,
    ScriptValue,
}

/// Parameter driver (RM-1318): maps a measured/authored
/// source onto a target property path as scale/offset/clamp.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AnimDriver {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub id: String,
    pub source_kind: DriverSourceKind,
    /// Entity id / parameter name / audio clip id.
    pub source: String,
    /// Second entity for Distance.
    #[serde(default)]
    pub source_b: String,
    pub target: String,
    #[serde(default = "one_f32")]
    pub scale: f32,
    #[serde(default)]
    pub offset: f32,
    #[serde(default = "default_driver_min")]
    pub min: f32,
    #[serde(default = "default_driver_max")]
    pub max: f32,
}

fn default_driver_min() -> f32 {
    f32::MIN
}
fn default_driver_max() -> f32 {
    f32::MAX
}

impl AnimDriver {
    pub fn map(&self, source_value: f32) -> f32 {
        (source_value * self.scale + self.offset).clamp(self.min, self.max)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProceduralKind {
    Noise,
    Wiggle,
    Spring,
    Damped,
}

/// Procedural secondary motion (RM-1319), deterministic and
/// seeded; applied as an additive offset on the target path.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProceduralMotion {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub id: String,
    pub kind: ProceduralKind,
    pub target: String,
    #[serde(default)]
    pub amplitude: f32,
    #[serde(default = "one_f32")]
    pub frequency_hz: f32,
    #[serde(default)]
    pub seed: u64,
    #[serde(default)]
    pub damping: f32,
    #[serde(default = "default_stiffness")]
    pub stiffness: f32,
}

fn default_stiffness() -> f32 {
    40.0
}

/// Deterministic 1D value noise in [-1, 1].
pub fn noise1(seed: u64, x: f64) -> f32 {
    fn hash(seed: u64, cell: i64) -> f32 {
        let mut h = seed ^ (cell as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        h ^= h >> 33;
        h = h.wrapping_mul(0xFF51_AFD7_ED55_8CCD);
        h ^= h >> 33;
        ((h >> 40) as f32 / (1u64 << 24) as f32) * 2.0 - 1.0
    }
    let cell = x.floor() as i64;
    let frac = (x - cell as f64) as f32;
    let smooth = frac * frac * (3.0 - 2.0 * frac);
    let a = hash(seed, cell);
    let b = hash(seed, cell + 1);
    a + (b - a) * smooth
}

impl ProceduralMotion {
    /// Offset at an exact frame. Spring/Damped simulate from
    /// frame 0 driven by a noise impulse train, so any frame
    /// is order-independent.
    pub fn offset_at(&self, frame: u64, fps: u32) -> f32 {
        let fps = fps.max(1) as f64;
        let t = frame as f64 / fps;
        match self.kind {
            ProceduralKind::Noise => {
                self.amplitude * noise1(self.seed, t * self.frequency_hz as f64)
            }
            ProceduralKind::Wiggle => {
                let phase = (self.seed % 628) as f64 / 100.0;
                self.amplitude
                    * ((t * self.frequency_hz as f64 * std::f64::consts::TAU + phase).sin() as f32)
                    * (0.6 + 0.4 * noise1(self.seed ^ 0xA5A5, t * self.frequency_hz as f64))
            }
            ProceduralKind::Spring | ProceduralKind::Damped => {
                let dt = 1.0 / fps;
                let damping = if self.kind == ProceduralKind::Damped {
                    self.damping.max(0.5)
                } else {
                    self.damping
                };
                let mut pos = 0.0f64;
                let mut vel = 0.0f64;
                for f in 0..=frame {
                    let drive = noise1(self.seed, f as f64 / fps * self.frequency_hz as f64) as f64
                        * self.amplitude as f64;
                    let accel = self.stiffness as f64 * (drive - pos) - 2.0 * damping as f64 * vel;
                    vel += accel * dt;
                    pos += vel * dt;
                }
                pos as f32
            }
        }
    }
}

/// Nested sequence block (RM-1321): a reusable timeline
/// region referencing a scene, with offset/speed/reverse.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NestedSequence {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub start_frame: u64,
    pub duration_frames: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scene: Option<String>,
    #[serde(default)]
    pub offset_frames: i64,
    #[serde(default = "one_f32")]
    pub speed: f32,
    #[serde(default)]
    pub reverse: bool,
}

impl NestedSequence {
    pub fn local_frame(&self, frame: u64) -> Option<u64> {
        if frame < self.start_frame || frame >= self.start_frame + self.duration_frames {
            return None;
        }
        let elapsed =
            (frame - self.start_frame) as f64 * self.speed as f64 + self.offset_frames as f64;
        let local = if self.reverse {
            self.duration_frames as f64 - elapsed
        } else {
            elapsed
        };
        Some(local.max(0.0) as u64)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ShotTransition {
    #[default]
    Cut,
    Dissolve,
    Fade,
    Wipe,
    MatchCut,
}

/// Shot range with camera assignment (RM-1322/1323).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Shot {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub id: String,
    #[serde(default)]
    pub name: String,
    pub start_frame: u64,
    pub end_frame: u64,
    /// Camera node/entity id assigned to this shot.
    #[serde(default)]
    pub camera: String,
    #[serde(default)]
    pub transition: ShotTransition,
    #[serde(default)]
    pub transition_frames: u64,
}

/// Root-motion controls (RM-1316).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct RootMotionSettings {
    #[serde(default)]
    pub extract: bool,
    #[serde(default = "default_true")]
    pub apply_xz: bool,
    #[serde(default = "default_true")]
    pub apply_y: bool,
    #[serde(default)]
    pub apply_rotation: bool,
}

impl Default for RootMotionSettings {
    fn default() -> Self {
        RootMotionSettings {
            extract: false,
            apply_xz: true,
            apply_y: true,
            apply_rotation: false,
        }
    }
}

/// The unified animation system stored on a project/scene.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct AnimationSystem {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub layers: Vec<AnimLayer>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub clips: Vec<AnimClip>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub strips: Vec<ClipStrip>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub state_machines: Vec<StateMachine>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub parameters: Vec<AnimParameter>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub events: Vec<AnimEvent>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub constraints: Vec<AnimConstraint>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub drivers: Vec<AnimDriver>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub procedural: Vec<ProceduralMotion>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sequences: Vec<NestedSequence>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub shots: Vec<Shot>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub curve_assets: Vec<CurveAsset>,
    #[serde(default)]
    pub root_motion: RootMotionSettings,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AnimDiagnostic {
    pub code: String,
    pub message: String,
    pub path: String,
}

/// Invariants every timeline mutation must preserve (RM-1350).
pub const ANIMATION_INVARIANTS: &[&str] = &[
    "keyframe times strictly increase within a track",
    "all key values, tangents, weights, and speeds are finite",
    "track key value kinds are uniform within a track",
    "ids are unique across layers, clips, strips, state machines, and shots",
    "state machine entry and transition targets exist",
    "strip clip references resolve",
    "evaluation is a pure function of frame (no wall clock, seeded randomness only)",
    "blend weights are clamped to [0, 1] and blend-tree weights sum to 1",
    "shot and sequence ranges are non-empty and inside the timeline when bounded",
    "constraint graph is acyclic",
];

impl AnimationSystem {
    pub fn is_empty(&self) -> bool {
        self.layers.is_empty()
            && self.clips.is_empty()
            && self.strips.is_empty()
            && self.state_machines.is_empty()
            && self.parameters.is_empty()
            && self.events.is_empty()
            && self.constraints.is_empty()
            && self.drivers.is_empty()
            && self.procedural.is_empty()
            && self.sequences.is_empty()
            && self.shots.is_empty()
            && self.curve_assets.is_empty()
    }

    pub fn clip(&self, id: &str) -> Option<&AnimClip> {
        self.clips.iter().find(|c| c.id == id || c.name == id)
    }

    pub fn parameter(&self, name: &str) -> Option<&AnimParameter> {
        self.parameters.iter().find(|p| p.name == name)
    }

    fn apply_value(
        out: &mut BTreeMap<String, AnimValue>,
        target: &str,
        value: AnimValue,
        mode: LayerMode,
        weight: f32,
        mask: &[String],
    ) {
        let weight = weight.clamp(0.0, 1.0);
        if weight <= 0.0 {
            return;
        }
        match mode {
            LayerMode::Replace => {
                let blended = match out.get(target) {
                    Some(current) => current.lerp(&value, weight),
                    None => value,
                };
                out.insert(target.to_string(), blended);
            }
            LayerMode::Mask => {
                if !mask.is_empty() && !mask.iter().any(|m| target.starts_with(m.as_str())) {
                    return;
                }
                let blended = match out.get(target) {
                    Some(current) => current.lerp(&value, weight),
                    None => value,
                };
                out.insert(target.to_string(), blended);
            }
            LayerMode::Add => {
                let base = out
                    .get(target)
                    .cloned()
                    .unwrap_or_else(|| value.zero_like());
                out.insert(target.to_string(), base.add(&value.scale(weight)));
            }
            LayerMode::Multiply => {
                if let Some(current) = out.get(target).cloned() {
                    let factor = value.zero_like().add(&value.scale(weight)).add(
                        &AnimValue::from_components(
                            value.kind_name(),
                            [1.0 - weight, 1.0 - weight, 1.0 - weight, 1.0 - weight],
                        ),
                    );
                    out.insert(target.to_string(), current.multiply(&factor));
                } else {
                    out.insert(target.to_string(), value);
                }
            }
        }
    }

    /// Evaluate all layers + strips at an exact frame into a
    /// property-path -> value map. Deterministic; solo layers
    /// suppress non-solo layers.
    pub fn evaluate(&self, frame: u64, fps: u32) -> BTreeMap<String, AnimValue> {
        let mut out = BTreeMap::new();
        let any_solo = self.layers.iter().any(|l| l.solo && !l.muted);
        for layer in &self.layers {
            if layer.muted || (any_solo && !layer.solo) {
                continue;
            }
            for track in &layer.tracks {
                if let Some(value) = track.evaluate_frame(frame, fps) {
                    Self::apply_value(
                        &mut out,
                        &track.target,
                        value,
                        layer.mode,
                        layer.weight,
                        &layer.mask,
                    );
                }
            }
        }
        for strip in &self.strips {
            let envelope = strip.envelope(frame);
            if envelope <= 0.0 {
                continue;
            }
            let Some(clip) = self.clip(&strip.clip_id) else {
                continue;
            };
            let values = clip.evaluate(strip.local_seconds(frame, fps), fps);
            for (target, value) in values {
                Self::apply_value(&mut out, &target, value, strip.mode, envelope, &[]);
            }
        }
        out
    }

    /// Events in [from, to), including clip events placed by
    /// strips and state-change events (RM-1314/1347).
    pub fn events_in_range(&self, from: u64, to: u64, duration_frames: u64) -> Vec<AnimEvent> {
        let mut out: Vec<AnimEvent> = self
            .events
            .iter()
            .filter(|e| e.frame >= from && e.frame < to)
            .cloned()
            .collect();
        for strip in &self.strips {
            if strip.muted {
                continue;
            }
            if let Some(clip) = self.clip(&strip.clip_id) {
                for event in &clip.events {
                    let frame = strip.start_frame + event.frame;
                    if frame >= from && frame < to && frame < strip.end_frame() {
                        out.push(AnimEvent {
                            frame,
                            ..event.clone()
                        });
                    }
                }
            }
        }
        for machine in &self.state_machines {
            let (_, events) = machine.simulate(&self.parameters, duration_frames);
            out.extend(
                events
                    .into_iter()
                    .filter(|e| e.frame >= from && e.frame < to),
            );
        }
        out.sort_by_key(|e| e.frame);
        out
    }

    pub fn shot_at(&self, frame: u64) -> Option<&Shot> {
        self.shots
            .iter()
            .find(|s| frame >= s.start_frame && frame < s.end_frame)
    }

    /// Structural validation with stable diagnostic codes.
    pub fn validate(&self) -> Vec<AnimDiagnostic> {
        let mut out = Vec::new();
        fn diag(out: &mut Vec<AnimDiagnostic>, code: &str, message: String, path: String) {
            out.push(AnimDiagnostic {
                code: code.to_string(),
                message,
                path,
            });
        }
        let mut ids: Vec<String> = Vec::new();
        let mut check_id = |id: &str, path: &str, out: &mut Vec<AnimDiagnostic>| {
            if !id.is_empty() {
                if ids.iter().any(|existing| existing == id) {
                    out.push(AnimDiagnostic {
                        code: "animation_duplicate_id".to_string(),
                        message: format!("duplicate animation id '{id}'"),
                        path: path.to_string(),
                    });
                } else {
                    ids.push(id.to_string());
                }
            }
        };
        let validate_track = |track: &AnimTrack, path: &str, out: &mut Vec<AnimDiagnostic>| {
            if track.target.trim().is_empty() {
                out.push(AnimDiagnostic {
                    code: "animation_track_target_empty".to_string(),
                    message: "animation track target must not be empty".to_string(),
                    path: path.to_string(),
                });
            }
            let kind = track.value_kind();
            for (i, key) in track.keys.iter().enumerate() {
                if !key.time.is_finite() || key.time < 0.0 {
                    out.push(AnimDiagnostic {
                        code: "animation_key_time_invalid".to_string(),
                        message: format!("key {i} time must be finite and >= 0"),
                        path: path.to_string(),
                    });
                }
                if i > 0 && key.time <= track.keys[i - 1].time {
                    out.push(AnimDiagnostic {
                        code: "animation_keys_not_increasing".to_string(),
                        message: format!("key {i} time must exceed the previous key"),
                        path: path.to_string(),
                    });
                }
                if !key.value.is_finite() {
                    out.push(AnimDiagnostic {
                        code: "animation_key_value_non_finite".to_string(),
                        message: format!("key {i} value must be finite"),
                        path: path.to_string(),
                    });
                }
                if Some(key.value.kind_name()) != kind {
                    out.push(AnimDiagnostic {
                        code: "animation_key_kind_mismatch".to_string(),
                        message: format!("key {i} kind differs from the track kind"),
                        path: path.to_string(),
                    });
                }
            }
        };
        for layer in &self.layers {
            check_id(&layer.id, "layers", &mut out);
            if !layer.weight.is_finite() {
                diag(
                    &mut out,
                    "animation_weight_non_finite",
                    format!("layer '{}' weight must be finite", layer.id),
                    "layers".to_string(),
                );
            }
            for track in &layer.tracks {
                validate_track(track, &format!("layer:{}", layer.id), &mut out);
            }
        }
        for clip in &self.clips {
            check_id(&clip.id, "clips", &mut out);
            if clip.end_frame < clip.start_frame {
                diag(
                    &mut out,
                    "animation_clip_range_invalid",
                    format!("clip '{}' end precedes start", clip.id),
                    "clips".to_string(),
                );
            }
            for track in &clip.tracks {
                validate_track(track, &format!("clip:{}", clip.id), &mut out);
            }
        }
        for strip in &self.strips {
            check_id(&strip.id, "strips", &mut out);
            if self.clip(&strip.clip_id).is_none() {
                diag(
                    &mut out,
                    "animation_strip_clip_unknown",
                    format!(
                        "strip '{}' references unknown clip '{}'",
                        strip.id, strip.clip_id
                    ),
                    "strips".to_string(),
                );
            }
            if !strip.speed.is_finite() || strip.speed == 0.0 {
                diag(
                    &mut out,
                    "animation_strip_speed_invalid",
                    format!("strip '{}' speed must be finite and non-zero", strip.id),
                    "strips".to_string(),
                );
            }
        }
        for machine in &self.state_machines {
            check_id(&machine.id, "state_machines", &mut out);
            if machine.state(&machine.entry).is_none() {
                diag(
                    &mut out,
                    "animation_state_entry_unknown",
                    format!(
                        "state machine '{}' entry '{}' is not a state",
                        machine.id, machine.entry
                    ),
                    "state_machines".to_string(),
                );
            }
            for transition in &machine.transitions {
                if machine.state(&transition.to).is_none() {
                    diag(
                        &mut out,
                        "animation_transition_target_unknown",
                        format!("transition targets unknown state '{}'", transition.to),
                        "state_machines".to_string(),
                    );
                }
                if let Some(from) = &transition.from {
                    if machine.state(from).is_none() {
                        diag(
                            &mut out,
                            "animation_transition_source_unknown",
                            format!("transition source '{from}' is not a state"),
                            "state_machines".to_string(),
                        );
                    }
                }
                for condition in &transition.conditions {
                    if self.parameter(&condition.parameter).is_none() {
                        diag(
                            &mut out,
                            "animation_condition_parameter_unknown",
                            format!(
                                "condition references unknown parameter '{}'",
                                condition.parameter
                            ),
                            "state_machines".to_string(),
                        );
                    }
                }
            }
            for state in &machine.states {
                if let Some(tree) = &state.blend_tree {
                    if self.parameter(&tree.parameter).is_none() {
                        diag(
                            &mut out,
                            "animation_blend_parameter_unknown",
                            format!(
                                "blend tree references unknown parameter '{}'",
                                tree.parameter
                            ),
                            "state_machines".to_string(),
                        );
                    }
                }
            }
        }
        for shot in &self.shots {
            check_id(&shot.id, "shots", &mut out);
            if shot.start_frame >= shot.end_frame {
                diag(
                    &mut out,
                    "animation_shot_range_invalid",
                    format!("shot '{}' range is empty", shot.id),
                    "shots".to_string(),
                );
            }
        }
        for sequence in &self.sequences {
            if sequence.duration_frames == 0 {
                diag(
                    &mut out,
                    "animation_sequence_empty",
                    format!("sequence '{}' has zero duration", sequence.id),
                    "sequences".to_string(),
                );
            }
        }
        // Constraint cycle detection (target -> source edges).
        for constraint in &self.constraints {
            let mut seen = vec![constraint.target.clone()];
            let mut cursor = constraint.source.clone();
            loop {
                if seen.contains(&cursor) {
                    diag(
                        &mut out,
                        "animation_constraint_cycle",
                        format!("constraint cycle through '{cursor}'"),
                        "constraints".to_string(),
                    );
                    break;
                }
                seen.push(cursor.clone());
                match self.constraints.iter().find(|c| c.target == cursor) {
                    Some(next) => cursor = next.source.clone(),
                    None => break,
                }
            }
        }
        out
    }

    /// Deterministic hash of evaluated values at a frame
    /// (RM-1345 pose/value hash): FNV-1a over path + f32 bits.
    pub fn value_hash(&self, frame: u64, fps: u32) -> u64 {
        let values = self.evaluate(frame, fps);
        let mut hash = 0xcbf2_9ce4_8422_2325u64;
        let mut mix = |bytes: &[u8]| {
            for byte in bytes {
                hash ^= *byte as u64;
                hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
            }
        };
        for (path, value) in &values {
            mix(path.as_bytes());
            let (components, n) = value.components();
            for component in &components[..n] {
                mix(&component.to_bits().to_le_bytes());
            }
            if let AnimValue::Discrete(text) = value {
                mix(text.as_bytes());
            }
            if let AnimValue::Bool(flag) = value {
                mix(&[*flag as u8]);
            }
        }
        hash
    }
}

/// Sample a track at an explicit rate with tolerance-based
/// key reduction (RM-1326): keys whose value is within
/// `tolerance` of linear interpolation between neighbours
/// are dropped.
pub fn sample_track(track: &AnimTrack, fps: u32, tolerance: f32) -> AnimTrack {
    if track.keys.len() < 2 {
        return track.clone();
    }
    let start = (track.keys[0].time * fps as f64).ceil() as u64;
    let end = (track.keys[track.keys.len() - 1].time * fps as f64).floor() as u64;
    let baked = track.baked(fps, start, end);
    if tolerance <= 0.0 || baked.keys.len() < 3 {
        return baked;
    }
    let mut kept: Vec<AnimKey> = vec![baked.keys[0].clone()];
    for i in 1..baked.keys.len() - 1 {
        let prev = kept.last().expect("kept non-empty");
        let next = &baked.keys[i + 1];
        let span = next.time - prev.time;
        let t = if span > 0.0 {
            ((baked.keys[i].time - prev.time) / span) as f32
        } else {
            0.0
        };
        let predicted = prev.value.lerp(&next.value, t);
        let (actual, n) = baked.keys[i].value.components();
        let (pred, _) = predicted.components();
        let error = (0..n).fold(0.0f32, |acc, c| acc.max((actual[c] - pred[c]).abs()));
        if error > tolerance {
            kept.push(baked.keys[i].clone());
        }
    }
    kept.push(baked.keys[baked.keys.len() - 1].clone());
    AnimTrack {
        keys: kept,
        ..baked
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scalar_track() -> AnimTrack {
        let mut track = AnimTrack::new(
            "sun.material.emissive_intensity",
            vec![
                AnimKey::new(0.0, AnimValue::Scalar(0.0)),
                AnimKey::new(1.0, AnimValue::Scalar(10.0)),
                AnimKey::new(2.0, AnimValue::Scalar(0.0)),
            ],
        );
        track.id = "t1".to_string();
        track
    }

    #[test]
    fn typed_values_interpolate() {
        let vec_track = AnimTrack::new(
            "fox.position",
            vec![
                AnimKey::new(0.0, AnimValue::Vec3([0.0, 0.0, 0.0])),
                AnimKey::new(1.0, AnimValue::Vec3([2.0, 4.0, -2.0])),
            ],
        );
        assert_eq!(
            vec_track.evaluate(0.5),
            Some(AnimValue::Vec3([1.0, 2.0, -1.0]))
        );
        let color = AnimValue::Color([1.0, 0.0, 0.0, 1.0])
            .lerp(&AnimValue::Color([0.0, 0.0, 1.0, 1.0]), 0.5);
        assert_eq!(color, AnimValue::Color([0.5, 0.0, 0.5, 1.0]));
        let bool_track = AnimTrack::new(
            "lamp.visible",
            vec![
                AnimKey::new(0.0, AnimValue::Bool(true)),
                AnimKey::new(1.0, AnimValue::Bool(false)),
            ],
        );
        assert_eq!(bool_track.evaluate(0.5), Some(AnimValue::Bool(true)));
        assert_eq!(bool_track.evaluate(1.0), Some(AnimValue::Bool(false)));
        let discrete = AnimTrack::new(
            "fox.emotion",
            vec![
                AnimKey::new(0.0, AnimValue::Discrete("calm".into())),
                AnimKey::new(1.0, AnimValue::Discrete("happy".into())),
            ],
        );
        assert_eq!(
            discrete.evaluate(0.9),
            Some(AnimValue::Discrete("calm".into()))
        );
    }

    #[test]
    fn quat_slerp_and_euler_roundtrip() {
        let a = euler_deg_to_quat([0.0, 0.0, 0.0]);
        let b = euler_deg_to_quat([0.0, 90.0, 0.0]);
        let mid = slerp_quat(a, b, 0.5);
        let euler = quat_to_euler_deg(mid);
        assert!((euler[1] - 45.0).abs() < 0.01, "{euler:?}");
        let roundtrip = quat_to_euler_deg(euler_deg_to_quat([10.0, 20.0, 30.0]));
        assert!((roundtrip[0] - 10.0).abs() < 0.01);
        assert!((roundtrip[1] - 20.0).abs() < 0.01);
        assert!((roundtrip[2] - 30.0).abs() < 0.01);
    }

    #[test]
    fn cubic_tangents_and_bezier_handles() {
        let mut track = scalar_track();
        for key in &mut track.keys {
            key.interpolation = Interpolation::Cubic;
            key.tangent_mode = TangentMode::Flat;
        }
        // Flat tangents: smooth ease, midpoint of rise is 5.
        let mid = track.evaluate(0.5).unwrap().as_scalar().unwrap();
        assert!((mid - 5.0).abs() < 1e-4, "{mid}");
        // Broken tangent with steep out handle overshoots early.
        track.keys[0].tangent_mode = TangentMode::Broken;
        track.keys[0].out_handle = [20.0, 0.0, 0.0, 0.0];
        track.keys[0].out_handle_time = 0.5;
        let early = track.evaluate(0.25).unwrap().as_scalar().unwrap();
        assert!(early > 5.0, "{early}");
        // Bezier segment passes through endpoints.
        let mut bez = scalar_track();
        bez.keys[0].interpolation = Interpolation::Bezier;
        bez.keys[0].out_handle = [0.0; 4];
        bez.keys[1].in_handle = [0.0; 4];
        assert_eq!(bez.evaluate(0.0).unwrap().as_scalar(), Some(0.0));
        assert_eq!(bez.evaluate(1.0).unwrap().as_scalar(), Some(10.0));
        let mid = bez.evaluate(0.5).unwrap().as_scalar().unwrap();
        assert!((mid - 5.0).abs() < 0.6, "{mid}");
        // Stepped holds.
        let mut stepped = scalar_track();
        stepped.keys[0].interpolation = Interpolation::Stepped;
        assert_eq!(stepped.evaluate(0.99).unwrap().as_scalar(), Some(0.0));
    }

    #[test]
    fn infinity_modes() {
        let mut track = AnimTrack::new(
            "x.position",
            vec![
                AnimKey::new(0.0, AnimValue::Scalar(0.0)),
                AnimKey::new(1.0, AnimValue::Scalar(10.0)),
            ],
        );
        track.post_infinity = InfinityMode::Cycle;
        assert_eq!(track.evaluate(1.5).unwrap().as_scalar(), Some(5.0));
        track.post_infinity = InfinityMode::CycleOffset;
        assert_eq!(track.evaluate(2.5).unwrap().as_scalar(), Some(25.0));
        track.post_infinity = InfinityMode::Oscillate;
        assert_eq!(track.evaluate(1.5).unwrap().as_scalar(), Some(5.0));
        assert_eq!(track.evaluate(2.0).unwrap().as_scalar(), Some(0.0));
        track.post_infinity = InfinityMode::Linear;
        assert_eq!(track.evaluate(2.0).unwrap().as_scalar(), Some(20.0));
        track.pre_infinity = InfinityMode::Cycle;
        assert_eq!(track.evaluate(-0.5).unwrap().as_scalar(), Some(5.0));
    }

    #[test]
    fn layers_clips_strips_evaluate() {
        let mut system = AnimationSystem::default();
        system.layers.push(AnimLayer {
            id: "base".into(),
            tracks: vec![AnimTrack::new(
                "fox.position",
                vec![
                    AnimKey::new(0.0, AnimValue::Vec3([0.0, 0.0, 0.0])),
                    AnimKey::new(2.0, AnimValue::Vec3([2.0, 0.0, 0.0])),
                ],
            )],
            ..Default::default()
        });
        system.layers.push(AnimLayer {
            id: "breathing".into(),
            mode: LayerMode::Add,
            weight: 0.5,
            tracks: vec![AnimTrack::new(
                "fox.position",
                vec![
                    AnimKey::new(0.0, AnimValue::Vec3([0.0, 0.2, 0.0])),
                    AnimKey::new(2.0, AnimValue::Vec3([0.0, 0.2, 0.0])),
                ],
            )],
            ..Default::default()
        });
        let values = system.evaluate(30, 30);
        assert_eq!(values["fox.position"], AnimValue::Vec3([1.0, 0.1, 0.0]));
        // Clip + strip with blend envelope and reverse.
        system.clips.push(AnimClip {
            id: "glow".into(),
            name: "glow".into(),
            owner: String::new(),
            start_frame: 0,
            end_frame: 60,
            loop_mode: LoopMode::Once,
            tracks: vec![AnimTrack::new(
                "sun.material.emissive_intensity",
                vec![
                    AnimKey::new(0.0, AnimValue::Scalar(0.0)),
                    AnimKey::new(2.0, AnimValue::Scalar(4.0)),
                ],
            )],
            events: vec![AnimEvent {
                id: String::new(),
                frame: 15,
                kind: "cue".into(),
                name: "peak".into(),
                payload: String::new(),
            }],
        });
        system.strips.push(ClipStrip {
            id: "s1".into(),
            clip_id: "glow".into(),
            start_frame: 0,
            duration_frames: 60,
            offset_frames: 0,
            speed: 1.0,
            reverse: false,
            blend_in_frames: 30,
            blend_out_frames: 0,
            mode: LayerMode::Replace,
            weight: 1.0,
            muted: false,
            remap: Vec::new(),
        });
        let values = system.evaluate(30, 30);
        // Envelope at frame 30 is 1, clip value at 1s is 2.
        assert_eq!(
            values["sun.material.emissive_intensity"].as_scalar(),
            Some(2.0)
        );
        let events = system.events_in_range(0, 60, 60);
        assert!(events.iter().any(|e| e.name == "peak" && e.frame == 15));
        assert!(system.validate().is_empty(), "{:?}", system.validate());
    }

    #[test]
    fn state_machine_simulation_is_deterministic() {
        let parameters = vec![AnimParameter {
            name: "speed".into(),
            kind: ParameterKind::Float,
            default_value: 0.0,
            keys: vec![
                ParameterKey {
                    frame: 0,
                    value: 0.0,
                },
                ParameterKey {
                    frame: 30,
                    value: 0.0,
                },
                ParameterKey {
                    frame: 31,
                    value: 1.0,
                },
                ParameterKey {
                    frame: 90,
                    value: 1.0,
                },
                ParameterKey {
                    frame: 91,
                    value: 3.0,
                },
                ParameterKey {
                    frame: 150,
                    value: 3.0,
                },
                ParameterKey {
                    frame: 151,
                    value: 0.0,
                },
            ],
            trigger_frames: Vec::new(),
        }];
        let machine = StateMachine {
            id: "fox-sm".into(),
            name: "fox".into(),
            character: Some("fox".into()),
            entry: "survey".into(),
            states: vec![
                AnimState {
                    id: "survey".into(),
                    name: "Survey".into(),
                    clip: Some("Survey".into()),
                    speed: 1.0,
                    loop_mode: LoopMode::Once,
                    duration_frames: 45,
                    blend_tree: None,
                    x: 0.0,
                    y: 0.0,
                },
                AnimState {
                    id: "walk".into(),
                    name: "Walk".into(),
                    clip: Some("Walk".into()),
                    speed: 1.0,
                    loop_mode: LoopMode::Loop,
                    duration_frames: 21,
                    blend_tree: None,
                    x: 1.0,
                    y: 0.0,
                },
                AnimState {
                    id: "run".into(),
                    name: "Run".into(),
                    clip: Some("Run".into()),
                    speed: 1.0,
                    loop_mode: LoopMode::Loop,
                    duration_frames: 35,
                    blend_tree: None,
                    x: 2.0,
                    y: 0.0,
                },
            ],
            transitions: vec![
                StateTransition {
                    id: String::new(),
                    from: Some("survey".into()),
                    to: "walk".into(),
                    conditions: vec![TransitionCondition {
                        parameter: "speed".into(),
                        op: ConditionOp::Greater,
                        value: 0.5,
                    }],
                    duration_frames: 10,
                    exit_time: None,
                    interruptible: true,
                },
                StateTransition {
                    id: String::new(),
                    from: Some("walk".into()),
                    to: "run".into(),
                    conditions: vec![TransitionCondition {
                        parameter: "speed".into(),
                        op: ConditionOp::Greater,
                        value: 2.0,
                    }],
                    duration_frames: 10,
                    exit_time: None,
                    interruptible: true,
                },
                StateTransition {
                    id: String::new(),
                    from: None,
                    to: "survey".into(),
                    conditions: vec![TransitionCondition {
                        parameter: "speed".into(),
                        op: ConditionOp::Less,
                        value: 0.1,
                    }],
                    duration_frames: 10,
                    exit_time: None,
                    interruptible: true,
                },
            ],
        };
        let (segments, events) = machine.simulate(&parameters, 180);
        let states: Vec<&str> = segments.iter().map(|s| s.state.as_str()).collect();
        assert_eq!(states, vec!["survey", "walk", "run", "survey"]);
        assert_eq!(events.len(), 3);
        let at = machine.at_frame(&parameters, 35, 180).unwrap();
        assert_eq!(at.state, "walk");
        assert!(at.blend_weight > 0.0 && at.blend_weight < 1.0);
        // Same result every run.
        let (again, _) = machine.simulate(&parameters, 180);
        assert_eq!(segments, again);
    }

    #[test]
    fn blend_tree_weights_sum_to_one() {
        let tree = BlendTree {
            parameter: "speed".into(),
            children: vec![
                BlendChild {
                    clip: "Survey".into(),
                    threshold: 0.0,
                },
                BlendChild {
                    clip: "Walk".into(),
                    threshold: 1.0,
                },
                BlendChild {
                    clip: "Run".into(),
                    threshold: 3.0,
                },
            ],
        };
        for value in [0.0, 0.5, 1.0, 2.0, 3.0, 9.0] {
            let weights = tree.weights(value);
            let sum: f32 = weights.iter().map(|(_, w)| w).sum();
            assert!((sum - 1.0).abs() < 1e-6, "{value}: {weights:?}");
        }
        assert_eq!(tree.weights(2.0).len(), 2);
    }

    #[test]
    fn procedural_and_drivers_are_deterministic() {
        let motion = ProceduralMotion {
            id: String::new(),
            kind: ProceduralKind::Spring,
            target: "fox.position".into(),
            amplitude: 0.1,
            frequency_hz: 2.0,
            seed: 42,
            damping: 0.4,
            stiffness: 40.0,
        };
        let a = motion.offset_at(90, 30);
        let b = motion.offset_at(90, 30);
        assert_eq!(a, b);
        assert!(a.is_finite() && a.abs() < 1.0);
        let noise = ProceduralMotion {
            kind: ProceduralKind::Noise,
            ..motion.clone()
        };
        assert_eq!(noise.offset_at(10, 30), noise.offset_at(10, 30));
        let driver = AnimDriver {
            id: String::new(),
            source_kind: DriverSourceKind::Speed,
            source: "fox".into(),
            source_b: String::new(),
            target: "sun.material.emissive_intensity".into(),
            scale: 2.0,
            offset: 0.5,
            min: 0.0,
            max: 3.0,
        };
        assert_eq!(driver.map(1.0), 2.5);
        assert_eq!(driver.map(10.0), 3.0);
    }

    #[test]
    fn bake_sample_retime_and_loop_report() {
        let track = scalar_track();
        let baked = track.baked(30, 0, 60);
        assert_eq!(baked.keys.len(), 61);
        assert_eq!(baked.evaluate(1.0).unwrap().as_scalar(), Some(10.0));
        let sampled = sample_track(&track, 30, 0.01);
        assert!(sampled.keys.len() < baked.keys.len());
        let retimed = track.retimed(2.0);
        assert_eq!(retimed.keys[1].time, 2.0);
        let report = track.loop_report();
        assert!(report.seamless);
        assert_eq!(report.value_delta, 0.0);
    }

    #[test]
    fn validation_catches_invariant_violations() {
        let mut system = AnimationSystem::default();
        system.layers.push(AnimLayer {
            id: "dup".into(),
            tracks: vec![AnimTrack::new(
                "x.position",
                vec![
                    AnimKey::new(1.0, AnimValue::Scalar(0.0)),
                    AnimKey::new(0.5, AnimValue::Vec3([0.0; 3])),
                ],
            )],
            ..Default::default()
        });
        system.clips.push(AnimClip {
            id: "dup".into(),
            name: "c".into(),
            owner: String::new(),
            start_frame: 10,
            end_frame: 5,
            loop_mode: LoopMode::Once,
            tracks: Vec::new(),
            events: Vec::new(),
        });
        let codes: Vec<String> = system.validate().into_iter().map(|d| d.code).collect();
        assert!(codes.contains(&"animation_duplicate_id".to_string()));
        assert!(codes.contains(&"animation_keys_not_increasing".to_string()));
        assert!(codes.contains(&"animation_key_kind_mismatch".to_string()));
        assert!(codes.contains(&"animation_clip_range_invalid".to_string()));
    }

    #[test]
    fn dense_timeline_performance_smoke() {
        // 10k keys, evaluate 3600 frames: binary search keeps
        // this trivially fast; assert completion + correctness.
        let keys: Vec<AnimKey> = (0..10_000)
            .map(|i| AnimKey::new(i as f64 / 30.0, AnimValue::Scalar((i as f32 * 0.01).sin())))
            .collect();
        let track = AnimTrack::new("x.position", keys);
        let mut sum = 0.0f32;
        for frame in 0..3600u64 {
            sum += track
                .evaluate_frame(frame, 30)
                .unwrap()
                .as_scalar()
                .unwrap();
        }
        assert!(sum.is_finite());
    }
}
