//! Phase A pack: standard library pure functions.
//! Plan 3 domain B: B03 Standard library (RM-3101..3150), plus
//! the deterministic RNG/noise core B11/B05 rely on.
//!
//! Std-only, deterministic, no wall clock, no ambient randomness:
//! every random-looking value is a pure function of an explicit
//! seed. Phase B exposes these as RMScript builtins/modules
//! (`math`, `string`, `collections`, `time`, `color`, `easing`)
//! behind the existing capability table; pure computation needs
//! no grant. Float helpers reject non-finite input where a NaN
//! would silently poison a scene (return `None`/`Err`).

use std::collections::BTreeMap;

// ----------------------------------------------------------------
// math
// ----------------------------------------------------------------

pub fn clamp(x: f64, lo: f64, hi: f64) -> f64 {
    if lo > hi {
        return clamp(x, hi, lo);
    }
    x.clamp(lo, hi)
}

pub fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

/// Inverse lerp; `None` for a degenerate range.
pub fn inverse_lerp(a: f64, b: f64, x: f64) -> Option<f64> {
    if (b - a).abs() < f64::EPSILON {
        return None;
    }
    Some((x - a) / (b - a))
}

pub fn remap(x: f64, in_lo: f64, in_hi: f64, out_lo: f64, out_hi: f64) -> Option<f64> {
    inverse_lerp(in_lo, in_hi, x).map(|t| lerp(out_lo, out_hi, t))
}

pub fn smoothstep(edge0: f64, edge1: f64, x: f64) -> f64 {
    let t = clamp(inverse_lerp(edge0, edge1, x).unwrap_or(0.0), 0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub fn smootherstep(edge0: f64, edge1: f64, x: f64) -> f64 {
    let t = clamp(inverse_lerp(edge0, edge1, x).unwrap_or(0.0), 0.0, 1.0);
    t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
}

pub fn sign(x: f64) -> f64 {
    if x > 0.0 {
        1.0
    } else if x < 0.0 {
        -1.0
    } else {
        0.0
    }
}

/// Euclidean modulo: result has the divisor's sign, in [0, |b|)
/// for positive b. `None` for zero/non-finite divisor.
pub fn mod_euclid(a: f64, b: f64) -> Option<f64> {
    if b == 0.0 || !a.is_finite() || !b.is_finite() {
        return None;
    }
    Some(a.rem_euclid(b))
}

/// Wrap an angle in degrees to (-180, 180].
pub fn wrap_degrees(deg: f64) -> f64 {
    let w = deg.rem_euclid(360.0);
    if w > 180.0 {
        w - 360.0
    } else {
        w
    }
}

/// Shortest-path angular interpolation in degrees.
pub fn lerp_angle_deg(a: f64, b: f64, t: f64) -> f64 {
    a + wrap_degrees(b - a) * t
}

pub fn deg_to_rad(deg: f64) -> f64 {
    deg * std::f64::consts::PI / 180.0
}

pub fn rad_to_deg(rad: f64) -> f64 {
    rad * 180.0 / std::f64::consts::PI
}

/// Round to `places` decimal places (half away from zero, like
/// f64::round). Places clamped to a sane range.
pub fn round_to(x: f64, places: i32) -> f64 {
    let p = places.clamp(-9, 12);
    let scale = 10f64.powi(p);
    (x * scale).round() / scale
}

pub fn approx_eq(a: f64, b: f64, eps: f64) -> bool {
    (a - b).abs() <= eps.abs()
}

/// Vec3 helpers on plain arrays (mirrors Value::Vec3 shape).
pub type Vec3 = [f64; 3];

pub fn vec3_add(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
pub fn vec3_sub(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
pub fn vec3_scale(a: Vec3, s: f64) -> Vec3 {
    [a[0] * s, a[1] * s, a[2] * s]
}
pub fn vec3_dot(a: Vec3, b: Vec3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub fn vec3_cross(a: Vec3, b: Vec3) -> Vec3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
pub fn vec3_length(a: Vec3) -> f64 {
    vec3_dot(a, a).sqrt()
}
pub fn vec3_normalize(a: Vec3) -> Option<Vec3> {
    let len = vec3_length(a);
    if len < f64::EPSILON || !len.is_finite() {
        return None;
    }
    Some(vec3_scale(a, 1.0 / len))
}
pub fn vec3_lerp(a: Vec3, b: Vec3, t: f64) -> Vec3 {
    [
        lerp(a[0], b[0], t),
        lerp(a[1], b[1], t),
        lerp(a[2], b[2], t),
    ]
}
pub fn vec3_distance(a: Vec3, b: Vec3) -> f64 {
    vec3_length(vec3_sub(a, b))
}

// ----------------------------------------------------------------
// easing (B05 animation API surface, pure curves on t in [0,1])
// ----------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Easing {
    Linear,
    EaseInQuad,
    EaseOutQuad,
    EaseInOutQuad,
    EaseInCubic,
    EaseOutCubic,
    EaseInOutCubic,
    EaseOutBack,
    EaseOutBounce,
    EaseOutElastic,
    Smooth,
    Smoother,
}

impl Easing {
    pub fn from_name(name: &str) -> Option<Easing> {
        Some(match name {
            "linear" => Easing::Linear,
            "ease_in_quad" => Easing::EaseInQuad,
            "ease_out_quad" => Easing::EaseOutQuad,
            "ease_in_out_quad" => Easing::EaseInOutQuad,
            "ease_in_cubic" => Easing::EaseInCubic,
            "ease_out_cubic" => Easing::EaseOutCubic,
            "ease_in_out_cubic" => Easing::EaseInOutCubic,
            "ease_out_back" => Easing::EaseOutBack,
            "ease_out_bounce" => Easing::EaseOutBounce,
            "ease_out_elastic" => Easing::EaseOutElastic,
            "smooth" => Easing::Smooth,
            "smoother" => Easing::Smoother,
            _ => return None,
        })
    }
    pub fn name(self) -> &'static str {
        match self {
            Easing::Linear => "linear",
            Easing::EaseInQuad => "ease_in_quad",
            Easing::EaseOutQuad => "ease_out_quad",
            Easing::EaseInOutQuad => "ease_in_out_quad",
            Easing::EaseInCubic => "ease_in_cubic",
            Easing::EaseOutCubic => "ease_out_cubic",
            Easing::EaseInOutCubic => "ease_in_out_cubic",
            Easing::EaseOutBack => "ease_out_back",
            Easing::EaseOutBounce => "ease_out_bounce",
            Easing::EaseOutElastic => "ease_out_elastic",
            Easing::Smooth => "smooth",
            Easing::Smoother => "smoother",
        }
    }
    pub fn all() -> Vec<Easing> {
        vec![
            Easing::Linear,
            Easing::EaseInQuad,
            Easing::EaseOutQuad,
            Easing::EaseInOutQuad,
            Easing::EaseInCubic,
            Easing::EaseOutCubic,
            Easing::EaseInOutCubic,
            Easing::EaseOutBack,
            Easing::EaseOutBounce,
            Easing::EaseOutElastic,
            Easing::Smooth,
            Easing::Smoother,
        ]
    }
    /// Evaluate at t clamped to [0,1]. Endpoints exact: f(0)=0,
    /// f(1)=1 for every curve (back/elastic overshoot between).
    pub fn eval(self, t: f64) -> f64 {
        let t = clamp(t, 0.0, 1.0);
        if t == 0.0 || t == 1.0 {
            return t;
        }
        match self {
            Easing::Linear => t,
            Easing::EaseInQuad => t * t,
            Easing::EaseOutQuad => 1.0 - (1.0 - t) * (1.0 - t),
            Easing::EaseInOutQuad => {
                if t < 0.5 {
                    2.0 * t * t
                } else {
                    1.0 - (-2.0 * t + 2.0).powi(2) / 2.0
                }
            }
            Easing::EaseInCubic => t * t * t,
            Easing::EaseOutCubic => 1.0 - (1.0 - t).powi(3),
            Easing::EaseInOutCubic => {
                if t < 0.5 {
                    4.0 * t * t * t
                } else {
                    1.0 - (-2.0 * t + 2.0).powi(3) / 2.0
                }
            }
            Easing::EaseOutBack => {
                let c1 = 1.70158;
                let c3 = c1 + 1.0;
                1.0 + c3 * (t - 1.0).powi(3) + c1 * (t - 1.0).powi(2)
            }
            Easing::EaseOutBounce => {
                let n1 = 7.5625;
                let d1 = 2.75;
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
            Easing::EaseOutElastic => {
                let c4 = 2.0 * std::f64::consts::PI / 3.0;
                (2f64).powf(-10.0 * t) * ((t * 10.0 - 0.75) * c4).sin() + 1.0
            }
            Easing::Smooth => smoothstep(0.0, 1.0, t),
            Easing::Smoother => smootherstep(0.0, 1.0, t),
        }
    }
}

/// Cubic bezier easing (CSS-style control points), solved by
/// bisection on x(u)=t — deterministic fixed iteration count.
pub fn cubic_bezier_ease(x1: f64, y1: f64, x2: f64, y2: f64, t: f64) -> f64 {
    let t = clamp(t, 0.0, 1.0);
    if t == 0.0 || t == 1.0 || (x1 == y1 && x2 == y2) {
        return t;
    }
    let bez = |u: f64, p1: f64, p2: f64| {
        let v = 1.0 - u;
        3.0 * v * v * u * p1 + 3.0 * v * u * u * p2 + u * u * u
    };
    let (mut lo, mut hi) = (0.0f64, 1.0f64);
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

// ----------------------------------------------------------------
// deterministic RNG + noise (seeded, index-addressable)
// ----------------------------------------------------------------

/// SplitMix64 finalizer: pure hash of a 64-bit state.
pub fn splitmix64(mut z: u64) -> u64 {
    z = z.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// Stateful seeded RNG for script-side streams. Same seed, same
/// stream, on every platform (integer math only).
#[derive(Debug, Clone)]
pub struct Rng {
    state: u64,
}

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng { state: seed }
    }
    pub fn next_u64(&mut self) -> u64 {
        let out = splitmix64(self.state);
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        out
    }
    /// Uniform in [0, 1) with 53-bit precision.
    pub fn next_f64(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }
    pub fn range_f64(&mut self, lo: f64, hi: f64) -> f64 {
        lerp(lo, hi, self.next_f64())
    }
    /// Uniform integer in [lo, hi] inclusive; `None` if empty.
    pub fn range_i64(&mut self, lo: i64, hi: i64) -> Option<i64> {
        if lo > hi {
            return None;
        }
        let span = (hi as i128 - lo as i128 + 1) as u64;
        Some(lo + (self.next_u64() % span) as i64)
    }
    pub fn chance(&mut self, p: f64) -> bool {
        self.next_f64() < clamp(p, 0.0, 1.0)
    }
    pub fn pick<'a, T>(&mut self, items: &'a [T]) -> Option<&'a T> {
        if items.is_empty() {
            return None;
        }
        let idx = (self.next_u64() % items.len() as u64) as usize;
        Some(&items[idx])
    }
    /// Fisher-Yates shuffle, deterministic for the seed.
    pub fn shuffle<T>(&mut self, items: &mut [T]) {
        let n = items.len();
        for i in (1..n).rev() {
            let j = (self.next_u64() % (i as u64 + 1)) as usize;
            items.swap(i, j);
        }
    }
    /// Fork an independent child stream (per-scene/per-node).
    pub fn fork(&mut self, label: u64) -> Rng {
        Rng::new(splitmix64(self.next_u64() ^ label))
    }
}

/// Index-addressable random in [0,1): `random(seed, index)` as
/// the existing builtin promises — order-independent.
pub fn random_at(seed: u64, index: u64) -> f64 {
    let h = splitmix64(seed ^ index.wrapping_mul(0xD1B5_4A32_D192_ED03));
    (h >> 11) as f64 / (1u64 << 53) as f64
}

fn hash2(seed: u64, x: i64, y: i64) -> f64 {
    let h = splitmix64(
        seed ^ (x as u64).wrapping_mul(0xA24B_AED4_963E_E407)
            ^ (y as u64).wrapping_mul(0x9FB2_1C65_1E98_DF25),
    );
    (h >> 11) as f64 / (1u64 << 53) as f64
}

/// 2D value noise in [0,1), smoothstep-interpolated lattice.
pub fn value_noise_2d(seed: u64, x: f64, y: f64) -> f64 {
    let xi = x.floor() as i64;
    let yi = y.floor() as i64;
    let xf = x - xi as f64;
    let yf = y - yi as f64;
    let u = xf * xf * (3.0 - 2.0 * xf);
    let v = yf * yf * (3.0 - 2.0 * yf);
    let a = hash2(seed, xi, yi);
    let b = hash2(seed, xi + 1, yi);
    let c = hash2(seed, xi, yi + 1);
    let d = hash2(seed, xi + 1, yi + 1);
    lerp(lerp(a, b, u), lerp(c, d, u), v)
}

/// Fractal Brownian motion over value noise, normalized [0,1).
pub fn fbm_2d(seed: u64, x: f64, y: f64, octaves: u32) -> f64 {
    let octaves = octaves.clamp(1, 8);
    let (mut amp, mut freq, mut sum, mut norm) = (1.0, 1.0, 0.0, 0.0);
    for o in 0..octaves {
        sum += amp * value_noise_2d(seed.wrapping_add(o as u64), x * freq, y * freq);
        norm += amp;
        amp *= 0.5;
        freq *= 2.0;
    }
    sum / norm
}

// ----------------------------------------------------------------
// string (Unicode-scalar aware; Bangla text must not split)
// ----------------------------------------------------------------

pub fn char_count(s: &str) -> usize {
    s.chars().count()
}

pub fn substring_chars(s: &str, start: usize, len: usize) -> String {
    s.chars().skip(start).take(len).collect()
}

pub fn repeat_str(s: &str, n: usize, max_len: usize) -> Result<String, String> {
    if s.len().saturating_mul(n) > max_len {
        return Err(format!("repeat would exceed {max_len} bytes"));
    }
    Ok(s.repeat(n))
}

/// Pad to a char width (not bytes) on the left/right.
pub fn pad_start(s: &str, width: usize, pad: char) -> String {
    let n = char_count(s);
    if n >= width {
        return s.to_string();
    }
    let mut out: String = std::iter::repeat_n(pad, width - n).collect();
    out.push_str(s);
    out
}

pub fn pad_end(s: &str, width: usize, pad: char) -> String {
    let n = char_count(s);
    if n >= width {
        return s.to_string();
    }
    let mut out = s.to_string();
    out.extend(std::iter::repeat_n(pad, width - n));
    out
}

/// Split on a literal separator; empty separator splits chars.
pub fn split_str(s: &str, sep: &str) -> Vec<String> {
    if sep.is_empty() {
        return s.chars().map(|c| c.to_string()).collect();
    }
    s.split(sep).map(|p| p.to_string()).collect()
}

pub fn join_str(parts: &[String], sep: &str) -> String {
    parts.join(sep)
}

/// Template interpolation `{name}` from a record of strings;
/// unknown names are an error, `{{`/`}}` escape braces.
pub fn format_template(template: &str, vars: &BTreeMap<String, String>) -> Result<String, String> {
    let mut out = String::new();
    let mut chars = template.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '{' if chars.peek() == Some(&'{') => {
                chars.next();
                out.push('{');
            }
            '}' if chars.peek() == Some(&'}') => {
                chars.next();
                out.push('}');
            }
            '{' => {
                let mut name = String::new();
                let mut closed = false;
                for c in chars.by_ref() {
                    if c == '}' {
                        closed = true;
                        break;
                    }
                    name.push(c);
                }
                if !closed {
                    return Err("unterminated { in template".into());
                }
                match vars.get(name.trim()) {
                    Some(v) => out.push_str(v),
                    None => return Err(format!("unknown template var '{name}'")),
                }
            }
            _ => out.push(c),
        }
    }
    Ok(out)
}

/// Slug for stable ids: lowercase ASCII, `-` separators,
/// non-ASCII letters kept (Bangla ids stay readable).
pub fn slugify(s: &str) -> String {
    let mut out = String::new();
    let mut last_dash = true;
    for c in s.chars() {
        if c.is_alphanumeric() {
            out.extend(c.to_lowercase());
            last_dash = false;
        } else if !last_dash {
            out.push('-');
            last_dash = true;
        }
    }
    out.trim_end_matches('-').to_string()
}

/// Word wrap by char count; long words are hard-split.
pub fn wrap_text(s: &str, width: usize) -> Vec<String> {
    let width = width.max(1);
    let mut lines = Vec::new();
    let mut line = String::new();
    for word in s.split_whitespace() {
        let mut word = word.to_string();
        while char_count(&word) > width {
            if !line.is_empty() {
                lines.push(std::mem::take(&mut line));
            }
            lines.push(substring_chars(&word, 0, width));
            word = substring_chars(&word, width, char_count(&word));
        }
        if line.is_empty() {
            line = word;
        } else if char_count(&line) + 1 + char_count(&word) <= width {
            line.push(' ');
            line.push_str(&word);
        } else {
            lines.push(std::mem::replace(&mut line, word));
        }
    }
    if !line.is_empty() {
        lines.push(line);
    }
    lines
}

// ----------------------------------------------------------------
// collections (generic helpers over slices)
// ----------------------------------------------------------------

pub fn sum_f64(xs: &[f64]) -> f64 {
    xs.iter().sum()
}

pub fn mean_f64(xs: &[f64]) -> Option<f64> {
    if xs.is_empty() {
        None
    } else {
        Some(sum_f64(xs) / xs.len() as f64)
    }
}

pub fn min_max_f64(xs: &[f64]) -> Option<(f64, f64)> {
    let mut iter = xs.iter().copied().filter(|x| x.is_finite());
    let first = iter.next()?;
    Some(iter.fold((first, first), |(lo, hi), x| (lo.min(x), hi.max(x))))
}

/// Deterministic sort of floats (total order; NaN last).
pub fn sort_f64(xs: &mut [f64]) {
    xs.sort_by(|a, b| a.total_cmp(b));
}

pub fn median_f64(xs: &[f64]) -> Option<f64> {
    if xs.is_empty() {
        return None;
    }
    let mut sorted = xs.to_vec();
    sort_f64(&mut sorted);
    let mid = sorted.len() / 2;
    if sorted.len() % 2 == 1 {
        Some(sorted[mid])
    } else {
        Some((sorted[mid - 1] + sorted[mid]) / 2.0)
    }
}

/// Chunk into groups of `n` (last may be short); n=0 errors.
pub fn chunk<T: Clone>(xs: &[T], n: usize) -> Result<Vec<Vec<T>>, String> {
    if n == 0 {
        return Err("chunk size must be >= 1".into());
    }
    Ok(xs.chunks(n).map(|c| c.to_vec()).collect())
}

/// Zip two lists, truncating to the shorter (documented).
pub fn zip_pairs<A: Clone, B: Clone>(a: &[A], b: &[B]) -> Vec<(A, B)> {
    a.iter().cloned().zip(b.iter().cloned()).collect()
}

/// Group consecutive equal keys; input order preserved.
pub fn group_by_key<T: Clone, K: PartialEq>(xs: &[T], key: impl Fn(&T) -> K) -> Vec<(K, Vec<T>)> {
    let mut out: Vec<(K, Vec<T>)> = Vec::new();
    for x in xs {
        let k = key(x);
        match out.last_mut() {
            Some((last_k, group)) if *last_k == k => group.push(x.clone()),
            _ => out.push((k, vec![x.clone()])),
        }
    }
    out
}

/// Frequency table, sorted by key (deterministic iteration).
pub fn frequencies(xs: &[String]) -> BTreeMap<String, usize> {
    let mut out = BTreeMap::new();
    for x in xs {
        *out.entry(x.clone()).or_insert(0) += 1;
    }
    out
}

/// Range with step; empty when step sign cannot reach end.
pub fn range_step(start: f64, end: f64, step: f64, max_len: usize) -> Result<Vec<f64>, String> {
    if step == 0.0 || !step.is_finite() {
        return Err("range step must be non-zero".into());
    }
    let mut out = Vec::new();
    let mut x = start;
    while (step > 0.0 && x < end) || (step < 0.0 && x > end) {
        out.push(x);
        if out.len() > max_len {
            return Err(format!("range exceeds {max_len} items"));
        }
        x += step;
    }
    Ok(out)
}

// ----------------------------------------------------------------
// time (frames/seconds/timecode; no wall clock anywhere)
// ----------------------------------------------------------------

pub fn frames_to_seconds(frames: f64, fps: f64) -> Option<f64> {
    if fps <= 0.0 || !fps.is_finite() {
        return None;
    }
    Some(frames / fps)
}

pub fn seconds_to_frames(seconds: f64, fps: f64) -> Option<f64> {
    if fps <= 0.0 || !fps.is_finite() {
        return None;
    }
    Some((seconds * fps).round())
}

/// `HH:MM:SS:FF` timecode at an integer fps (non-drop).
pub fn format_timecode(frame: u64, fps: u32) -> String {
    let fps = fps.max(1) as u64;
    let ff = frame % fps;
    let total_s = frame / fps;
    format!(
        "{:02}:{:02}:{:02}:{:02}",
        total_s / 3600,
        (total_s / 60) % 60,
        total_s % 60,
        ff
    )
}

pub fn parse_timecode(text: &str, fps: u32) -> Option<u64> {
    let parts: Vec<&str> = text.split(':').collect();
    if parts.len() != 4 {
        return None;
    }
    let mut nums = [0u64; 4];
    for (i, p) in parts.iter().enumerate() {
        nums[i] = p.parse().ok()?;
    }
    if nums[1] >= 60 || nums[2] >= 60 || nums[3] >= fps.max(1) as u64 {
        return None;
    }
    Some(((nums[0] * 60 + nums[1]) * 60 + nums[2]) * fps.max(1) as u64 + nums[3])
}

/// `M:SS.mmm` duration label for dialogue/subtitle tooling.
pub fn format_duration_ms(ms: u64) -> String {
    format!("{}:{:02}.{:03}", ms / 60_000, (ms / 1000) % 60, ms % 1000)
}

// ----------------------------------------------------------------
// color (sRGB floats in [0,1], HSL/HSV, hex, mixing)
// ----------------------------------------------------------------

pub type Color = [f64; 4]; // r, g, b, a

pub fn parse_hex_color(text: &str) -> Option<Color> {
    let hex = text.strip_prefix('#')?;
    let byte = |s: &str| u8::from_str_radix(s, 16).ok().map(|v| v as f64 / 255.0);
    match hex.len() {
        3 => {
            let c: Vec<char> = hex.chars().collect();
            Some([
                byte(&format!("{}{}", c[0], c[0]))?,
                byte(&format!("{}{}", c[1], c[1]))?,
                byte(&format!("{}{}", c[2], c[2]))?,
                1.0,
            ])
        }
        6 => Some([byte(&hex[0..2])?, byte(&hex[2..4])?, byte(&hex[4..6])?, 1.0]),
        8 => Some([
            byte(&hex[0..2])?,
            byte(&hex[2..4])?,
            byte(&hex[4..6])?,
            byte(&hex[6..8])?,
        ]),
        _ => None,
    }
}

pub fn to_hex_color(c: Color) -> String {
    let b = |v: f64| (clamp(v, 0.0, 1.0) * 255.0).round() as u8;
    if c[3] >= 1.0 {
        format!("#{:02x}{:02x}{:02x}", b(c[0]), b(c[1]), b(c[2]))
    } else {
        format!(
            "#{:02x}{:02x}{:02x}{:02x}",
            b(c[0]),
            b(c[1]),
            b(c[2]),
            b(c[3])
        )
    }
}

pub fn color_lerp(a: Color, b: Color, t: f64) -> Color {
    [
        lerp(a[0], b[0], t),
        lerp(a[1], b[1], t),
        lerp(a[2], b[2], t),
        lerp(a[3], b[3], t),
    ]
}

/// RGB -> HSL (h in degrees [0,360), s/l in [0,1]).
pub fn rgb_to_hsl(c: Color) -> (f64, f64, f64) {
    let (r, g, b) = (c[0], c[1], c[2]);
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let l = (max + min) / 2.0;
    if (max - min).abs() < f64::EPSILON {
        return (0.0, 0.0, l);
    }
    let d = max - min;
    let s = if l > 0.5 {
        d / (2.0 - max - min)
    } else {
        d / (max + min)
    };
    let h = if max == r {
        60.0 * (((g - b) / d) % 6.0)
    } else if max == g {
        60.0 * ((b - r) / d + 2.0)
    } else {
        60.0 * ((r - g) / d + 4.0)
    };
    (h.rem_euclid(360.0), s, l)
}

pub fn hsl_to_rgb(h: f64, s: f64, l: f64, a: f64) -> Color {
    let h = h.rem_euclid(360.0);
    let s = clamp(s, 0.0, 1.0);
    let l = clamp(l, 0.0, 1.0);
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let m = l - c / 2.0;
    let (r, g, b) = if h < 60.0 {
        (c, x, 0.0)
    } else if h < 120.0 {
        (x, c, 0.0)
    } else if h < 180.0 {
        (0.0, c, x)
    } else if h < 240.0 {
        (0.0, x, c)
    } else if h < 300.0 {
        (x, 0.0, c)
    } else {
        (c, 0.0, x)
    };
    [r + m, g + m, b + m, a]
}

/// Relative luminance (WCAG) + contrast ratio, for subtitle /
/// caption legibility checks in script tooling (D17).
pub fn relative_luminance(c: Color) -> f64 {
    let lin = |v: f64| {
        if v <= 0.03928 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * lin(c[0]) + 0.7152 * lin(c[1]) + 0.0722 * lin(c[2])
}

pub fn contrast_ratio(a: Color, b: Color) -> f64 {
    let (la, lb) = (relative_luminance(a), relative_luminance(b));
    let (hi, lo) = if la >= lb { (la, lb) } else { (lb, la) };
    (hi + 0.05) / (lo + 0.05)
}

/// Stdlib module inventory: module -> function names, the data
/// LSP completion and the reference doc render from (D05/D26).
pub fn stdlib_modules() -> Vec<(&'static str, Vec<&'static str>)> {
    vec![
        (
            "math",
            vec![
                "clamp",
                "lerp",
                "remap",
                "smoothstep",
                "wrap_degrees",
                "lerp_angle",
                "round_to",
                "approx_eq",
            ],
        ),
        (
            "vec3",
            vec![
                "add",
                "sub",
                "scale",
                "dot",
                "cross",
                "length",
                "normalize",
                "lerp",
                "distance",
            ],
        ),
        ("easing", vec!["eval", "cubic_bezier", "names"]),
        (
            "random",
            vec!["at", "stream", "noise2d", "fbm2d", "shuffle", "pick"],
        ),
        (
            "string",
            vec![
                "len",
                "substring",
                "repeat",
                "pad_start",
                "pad_end",
                "split",
                "join",
                "format",
                "slugify",
                "wrap",
            ],
        ),
        (
            "collections",
            vec![
                "sum",
                "mean",
                "median",
                "min_max",
                "sort",
                "chunk",
                "zip",
                "group_by",
                "frequencies",
                "range_step",
            ],
        ),
        (
            "time",
            vec![
                "frames_to_seconds",
                "seconds_to_frames",
                "timecode",
                "parse_timecode",
                "duration_label",
            ],
        ),
        (
            "color",
            vec![
                "parse_hex",
                "to_hex",
                "lerp",
                "rgb_to_hsl",
                "hsl_to_rgb",
                "contrast_ratio",
            ],
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn math_helpers() {
        assert_eq!(clamp(5.0, 0.0, 1.0), 1.0);
        assert_eq!(clamp(5.0, 1.0, 0.0), 1.0);
        assert_eq!(lerp(0.0, 10.0, 0.25), 2.5);
        assert_eq!(remap(5.0, 0.0, 10.0, 0.0, 100.0), Some(50.0));
        assert_eq!(inverse_lerp(1.0, 1.0, 1.0), None);
        assert_eq!(smoothstep(0.0, 1.0, 0.5), 0.5);
        assert_eq!(mod_euclid(-1.0, 3.0), Some(2.0));
        assert_eq!(mod_euclid(1.0, 0.0), None);
        assert_eq!(wrap_degrees(270.0), -90.0);
        assert_eq!(wrap_degrees(180.0), 180.0);
        assert!((lerp_angle_deg(350.0, 10.0, 0.5) - 360.0).abs() < 1e-9);
        assert_eq!(round_to(1.2345, 2), 1.23);
    }

    #[test]
    fn vec3_math() {
        assert_eq!(
            vec3_cross([1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
            [0.0, 0.0, 1.0]
        );
        assert_eq!(vec3_length([3.0, 4.0, 0.0]), 5.0);
        assert_eq!(vec3_normalize([0.0, 0.0, 0.0]), None);
        assert_eq!(vec3_distance([0.0, 0.0, 0.0], [3.0, 4.0, 0.0]), 5.0);
    }

    #[test]
    fn easing_endpoints_and_monotonic_core() {
        for e in Easing::all() {
            assert_eq!(e.eval(0.0), 0.0, "{}", e.name());
            assert_eq!(e.eval(1.0), 1.0, "{}", e.name());
            assert_eq!(Easing::from_name(e.name()), Some(e));
        }
        assert!(Easing::from_name("wobble").is_none());
        // quad/cubic/smooth family is monotonic
        for e in [Easing::EaseInQuad, Easing::EaseOutCubic, Easing::Smooth] {
            let mut prev = 0.0;
            for i in 1..=20 {
                let v = e.eval(i as f64 / 20.0);
                assert!(v >= prev, "{} at {i}", e.name());
                prev = v;
            }
        }
        assert!((cubic_bezier_ease(0.25, 0.1, 0.25, 1.0, 0.5) - 0.8024).abs() < 0.01);
        assert_eq!(cubic_bezier_ease(0.0, 0.0, 1.0, 1.0, 0.5), 0.5);
    }

    #[test]
    fn rng_is_deterministic_and_bounded() {
        let mut a = Rng::new(42);
        let mut b = Rng::new(42);
        for _ in 0..100 {
            let (x, y) = (a.next_f64(), b.next_f64());
            assert_eq!(x, y);
            assert!((0.0..1.0).contains(&x));
        }
        let mut c = Rng::new(7);
        for _ in 0..100 {
            let v = c.range_i64(1, 6).unwrap();
            assert!((1..=6).contains(&v));
        }
        assert_eq!(c.range_i64(6, 1), None);
        assert_eq!(random_at(42, 0), random_at(42, 0));
        assert_ne!(random_at(42, 0), random_at(42, 1));
        let mut xs: Vec<i32> = (0..20).collect();
        Rng::new(1).shuffle(&mut xs);
        let mut sorted = xs.clone();
        sorted.sort_unstable();
        assert_eq!(sorted, (0..20).collect::<Vec<_>>());
        let mut xs2: Vec<i32> = (0..20).collect();
        Rng::new(1).shuffle(&mut xs2);
        assert_eq!(xs, xs2);
    }

    #[test]
    fn noise_is_deterministic_and_smooth() {
        assert_eq!(value_noise_2d(3, 1.5, 2.5), value_noise_2d(3, 1.5, 2.5));
        let a = value_noise_2d(3, 1.0, 1.0);
        let b = value_noise_2d(3, 1.01, 1.0);
        assert!((a - b).abs() < 0.05);
        for i in 0..50 {
            let v = fbm_2d(9, i as f64 * 0.37, i as f64 * 0.11, 4);
            assert!((0.0..1.0).contains(&v), "{v}");
        }
    }

    #[test]
    fn string_helpers_unicode_safe() {
        assert_eq!(char_count("শিয়াল"), 6);
        assert_eq!(substring_chars("শিয়াল", 0, 2), "শি");
        assert_eq!(pad_start("7", 3, '0'), "007");
        assert_eq!(pad_end("ab", 4, '.'), "ab..");
        assert_eq!(split_str("a,b,,c", ","), vec!["a", "b", "", "c"]);
        assert!(repeat_str("ab", 100, 10).is_err());
        let mut vars = BTreeMap::new();
        vars.insert("name".to_string(), "fox".to_string());
        assert_eq!(
            format_template("hi {name} {{ok}}", &vars).unwrap(),
            "hi fox {ok}"
        );
        assert!(format_template("hi {nope}", &vars).is_err());
        assert_eq!(slugify("Hello, Fox World!"), "hello-fox-world");
        assert_eq!(wrap_text("one two three", 7), vec!["one two", "three"]);
    }

    #[test]
    fn collections_helpers() {
        assert_eq!(mean_f64(&[1.0, 2.0, 3.0]), Some(2.0));
        assert_eq!(mean_f64(&[]), None);
        assert_eq!(median_f64(&[3.0, 1.0, 2.0]), Some(2.0));
        assert_eq!(median_f64(&[1.0, 2.0, 3.0, 4.0]), Some(2.5));
        assert_eq!(min_max_f64(&[2.0, f64::NAN, -1.0]), Some((-1.0, 2.0)));
        assert_eq!(chunk(&[1, 2, 3, 4, 5], 2).unwrap().len(), 3);
        assert!(chunk(&[1], 0).is_err());
        let groups = group_by_key(&[1, 1, 2, 1], |x| *x);
        assert_eq!(groups.len(), 3);
        assert_eq!(range_step(0.0, 1.0, 0.25, 100).unwrap().len(), 4);
        assert!(range_step(0.0, 1.0, 0.0, 100).is_err());
        assert!(range_step(0.0, 1e9, 1.0, 10).is_err());
    }

    #[test]
    fn time_helpers() {
        assert_eq!(frames_to_seconds(90.0, 30.0), Some(3.0));
        assert_eq!(seconds_to_frames(2.5, 30.0), Some(75.0));
        assert_eq!(frames_to_seconds(90.0, 0.0), None);
        assert_eq!(format_timecode(30 * 3661 + 15, 30), "01:01:01:15");
        assert_eq!(parse_timecode("01:01:01:15", 30), Some(30 * 3661 + 15));
        assert_eq!(parse_timecode("01:01:01:30", 30), None);
        assert_eq!(format_duration_ms(65_250), "1:05.250");
    }

    #[test]
    fn color_helpers() {
        let orange = parse_hex_color("#ff8000").unwrap();
        assert_eq!(orange, [1.0, 128.0 / 255.0, 0.0, 1.0]);
        assert_eq!(to_hex_color(orange), "#ff8000");
        assert_eq!(parse_hex_color("#f80"), parse_hex_color("#ff8800"));
        assert!(parse_hex_color("#xyz").is_none());
        assert!(parse_hex_color("ff8000").is_none());
        let (h, s, l) = rgb_to_hsl([1.0, 0.0, 0.0, 1.0]);
        assert_eq!((h, s, l), (0.0, 1.0, 0.5));
        let back = hsl_to_rgb(h, s, l, 1.0);
        assert!(approx_eq(back[0], 1.0, 1e-9) && approx_eq(back[1], 0.0, 1e-9));
        let bw = contrast_ratio([0.0, 0.0, 0.0, 1.0], [1.0, 1.0, 1.0, 1.0]);
        assert!((bw - 21.0).abs() < 0.1);
        assert_eq!(stdlib_modules().len(), 8);
    }
}
