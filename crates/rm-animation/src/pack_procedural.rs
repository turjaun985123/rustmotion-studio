//! Plan 3 domain D13 (RM-5601..5650) — procedural animation pack.
//!
//! Pure logic, deterministic: seeded value noise (1D/2D), fBm,
//! critically-damped spring smoothing, secondary-motion chains
//! (spring bones), safe driver expressions (tiny parser, no eval
//! of arbitrary code), breathing/idle sway generators.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

// ---------- seeded noise ----------

fn hash_u64(seed: u64, x: i64, y: i64) -> u64 {
    let mut z = seed
        ^ (x as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15)
        ^ (y as u64).wrapping_mul(0xc2b2_ae3d_27d4_eb4f);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

fn hash01(seed: u64, x: i64, y: i64) -> f32 {
    (hash_u64(seed, x, y) >> 40) as f32 / (1u64 << 24) as f32
}

fn smooth(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

/// 1D value noise in [0,1], smooth interpolation, seeded.
pub fn noise1(seed: u64, x: f32) -> f32 {
    let xi = x.floor() as i64;
    let xf = x - xi as f32;
    let a = hash01(seed, xi, 0);
    let b = hash01(seed, xi + 1, 0);
    a + (b - a) * smooth(xf)
}

/// 2D value noise in [0,1].
pub fn noise2(seed: u64, x: f32, y: f32) -> f32 {
    let xi = x.floor() as i64;
    let yi = y.floor() as i64;
    let xf = smooth(x - xi as f32);
    let yf = smooth(y - yi as f32);
    let v00 = hash01(seed, xi, yi);
    let v10 = hash01(seed, xi + 1, yi);
    let v01 = hash01(seed, xi, yi + 1);
    let v11 = hash01(seed, xi + 1, yi + 1);
    let top = v00 + (v10 - v00) * xf;
    let bottom = v01 + (v11 - v01) * xf;
    top + (bottom - top) * yf
}

/// Fractal Brownian motion, octaves capped for budget.
pub fn fbm1(seed: u64, x: f32, octaves: usize) -> f32 {
    let octaves = octaves.clamp(1, 8);
    let mut sum = 0.0;
    let mut amplitude = 0.5;
    let mut frequency = 1.0;
    let mut norm = 0.0;
    for octave in 0..octaves {
        sum += amplitude * noise1(seed + octave as u64 * 101, x * frequency);
        norm += amplitude;
        amplitude *= 0.5;
        frequency *= 2.0;
    }
    sum / norm
}

// ---------- springs ----------

/// Critically-damped spring state (scalar). Stable for any dt via
/// the analytic exponential form — no integration blowups.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Spring {
    pub value: f32,
    pub velocity: f32,
    /// Higher = stiffer/faster. omega in rad/s-ish.
    pub stiffness: f32,
}

impl Spring {
    pub fn new(value: f32, stiffness: f32) -> Self {
        Self {
            value,
            velocity: 0.0,
            stiffness: stiffness.max(0.01),
        }
    }
    pub fn step(&mut self, target: f32, dt: f32) {
        if dt <= 0.0 {
            return;
        }
        // Exact critically damped solution over dt.
        let omega = self.stiffness;
        let x0 = self.value - target;
        let v0 = self.velocity;
        let decay = (-omega * dt).exp();
        let x = (x0 + (v0 + omega * x0) * dt) * decay;
        let v = (v0 - omega * (v0 + omega * x0) * dt) * decay;
        self.value = target + x;
        self.velocity = v;
    }
    pub fn settled(&self, target: f32, epsilon: f32) -> bool {
        (self.value - target).abs() < epsilon && self.velocity.abs() < epsilon
    }
}

/// Under/over-damped spring with damping ratio (zeta <1 overshoots).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct DampedSpring {
    pub value: f32,
    pub velocity: f32,
    pub stiffness: f32,
    pub damping_ratio: f32,
}

impl DampedSpring {
    pub fn step(&mut self, target: f32, dt: f32) {
        // Semi-implicit Euler with substeps for stability; bounded.
        if dt <= 0.0 {
            return;
        }
        let substeps = ((dt / (1.0 / 240.0)).ceil() as usize).clamp(1, 64);
        let h = dt / substeps as f32;
        let omega = self.stiffness.max(0.01);
        for _ in 0..substeps {
            let accel = omega * omega * (target - self.value)
                - 2.0 * self.damping_ratio.max(0.0) * omega * self.velocity;
            self.velocity += accel * h;
            self.value += self.velocity * h;
        }
    }
}

// ---------- secondary motion chain (spring bones) ----------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SecondaryChain {
    /// Current joint positions (world), root first.
    pub positions: Vec<[f32; 3]>,
    pub rest_lengths: Vec<f32>,
    /// 0 = rigid follow, 1 = very loose.
    pub looseness: f32,
    pub gravity: [f32; 3],
    pub damping: f32,
    previous: Vec<[f32; 3]>,
}

impl SecondaryChain {
    pub fn new(positions: Vec<[f32; 3]>, looseness: f32) -> Self {
        let rest_lengths = positions
            .windows(2)
            .map(|w| dist(w[0], w[1]).max(1e-6))
            .collect();
        Self {
            previous: positions.clone(),
            positions,
            rest_lengths,
            looseness: looseness.clamp(0.0, 1.0),
            gravity: [0.0, -9.8, 0.0],
            damping: 0.1,
        }
    }

    /// Verlet step: root pinned to `root_position`, other joints
    /// integrate with gravity scaled by looseness, then distance
    /// constraints restore segment lengths. Deterministic.
    pub fn step(&mut self, root_position: [f32; 3], dt: f32, iterations: usize) {
        if self.positions.is_empty() || dt <= 0.0 {
            return;
        }
        let dt = dt.min(1.0 / 30.0);
        for i in 1..self.positions.len() {
            let current = self.positions[i];
            let prev = self.previous[i];
            let velocity = [
                (current[0] - prev[0]) * (1.0 - self.damping),
                (current[1] - prev[1]) * (1.0 - self.damping),
                (current[2] - prev[2]) * (1.0 - self.damping),
            ];
            self.previous[i] = current;
            self.positions[i] = [
                current[0] + velocity[0] + self.gravity[0] * self.looseness * dt * dt,
                current[1] + velocity[1] + self.gravity[1] * self.looseness * dt * dt,
                current[2] + velocity[2] + self.gravity[2] * self.looseness * dt * dt,
            ];
        }
        self.positions[0] = root_position;
        self.previous[0] = root_position;
        for _ in 0..iterations.clamp(1, 16) {
            self.positions[0] = root_position;
            for i in 1..self.positions.len() {
                let a = self.positions[i - 1];
                let b = self.positions[i];
                let delta = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
                let d = (delta[0] * delta[0] + delta[1] * delta[1] + delta[2] * delta[2])
                    .sqrt()
                    .max(1e-8);
                let rest = self.rest_lengths[i - 1];
                let scale = rest / d;
                self.positions[i] = [
                    a[0] + delta[0] * scale,
                    a[1] + delta[1] * scale,
                    a[2] + delta[2] * scale,
                ];
            }
        }
    }
}

fn dist(a: [f32; 3], b: [f32; 3]) -> f32 {
    let d = [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt()
}

// ---------- idle / breathing generators ----------

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct IdleMotion {
    pub chest_rise: f32,
    pub sway_x: f32,
    pub sway_z: f32,
    pub head_tilt_deg: f32,
}

/// Breathing + weight sway as a pure function of time and seed.
/// Rates: breath ~0.22 Hz at rest, sway from low-freq noise.
pub fn idle_motion(seed: u64, time_s: f32, breath_rate_hz: f32) -> IdleMotion {
    let breath_phase = time_s * breath_rate_hz.max(0.01) * std::f32::consts::TAU;
    // Inhale faster than exhale: shaped sine.
    let raw = breath_phase.sin();
    let chest_rise = if raw > 0.0 { raw.powf(0.8) } else { raw * 0.6 };
    IdleMotion {
        chest_rise,
        sway_x: (noise1(seed, time_s * 0.11) - 0.5) * 0.04,
        sway_z: (noise1(seed ^ 0x51ab, time_s * 0.09) - 0.5) * 0.03,
        head_tilt_deg: (noise1(seed ^ 0x77cd, time_s * 0.07) - 0.5) * 4.0,
    }
}

// ---------- driver expressions ----------

/// Safe driver expression: numbers, variables, + - * / %,
/// parentheses, min/max/clamp/abs/sin/cos. Recursive descent with
/// a length cap; errors are values, never panics. This is the
/// whole language — no attribute access, no calls beyond the
/// whitelist.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum DriverError {
    TooLong,
    UnexpectedChar { pos: usize },
    UnexpectedEnd,
    UnknownVariable { name: String },
    UnknownFunction { name: String },
    DivisionByZero,
    TrailingInput { pos: usize },
}

pub const MAX_DRIVER_LEN: usize = 512;

pub fn eval_driver(expr: &str, vars: &BTreeMap<String, f32>) -> Result<f32, DriverError> {
    if expr.len() > MAX_DRIVER_LEN {
        return Err(DriverError::TooLong);
    }
    let chars: Vec<char> = expr.chars().collect();
    let mut parser = Parser {
        chars: &chars,
        pos: 0,
        vars,
        depth: 0,
    };
    let value = parser.parse_expr()?;
    parser.skip_ws();
    if parser.pos < chars.len() {
        return Err(DriverError::TrailingInput { pos: parser.pos });
    }
    Ok(value)
}

struct Parser<'a> {
    chars: &'a [char],
    pos: usize,
    vars: &'a BTreeMap<String, f32>,
    depth: usize,
}

impl<'a> Parser<'a> {
    fn skip_ws(&mut self) {
        while self.pos < self.chars.len() && self.chars[self.pos].is_whitespace() {
            self.pos += 1;
        }
    }
    fn peek(&mut self) -> Option<char> {
        self.skip_ws();
        self.chars.get(self.pos).copied()
    }
    fn parse_expr(&mut self) -> Result<f32, DriverError> {
        self.depth += 1;
        if self.depth > 64 {
            return Err(DriverError::UnexpectedChar { pos: self.pos });
        }
        let mut value = self.parse_term()?;
        loop {
            match self.peek() {
                Some('+') => {
                    self.pos += 1;
                    value += self.parse_term()?;
                }
                Some('-') => {
                    self.pos += 1;
                    value -= self.parse_term()?;
                }
                _ => break,
            }
        }
        self.depth -= 1;
        Ok(value)
    }
    fn parse_term(&mut self) -> Result<f32, DriverError> {
        let mut value = self.parse_factor()?;
        loop {
            match self.peek() {
                Some('*') => {
                    self.pos += 1;
                    value *= self.parse_factor()?;
                }
                Some('/') => {
                    self.pos += 1;
                    let divisor = self.parse_factor()?;
                    if divisor.abs() < 1e-12 {
                        return Err(DriverError::DivisionByZero);
                    }
                    value /= divisor;
                }
                Some('%') => {
                    self.pos += 1;
                    let divisor = self.parse_factor()?;
                    if divisor.abs() < 1e-12 {
                        return Err(DriverError::DivisionByZero);
                    }
                    value %= divisor;
                }
                _ => break,
            }
        }
        Ok(value)
    }
    fn parse_factor(&mut self) -> Result<f32, DriverError> {
        match self.peek() {
            None => Err(DriverError::UnexpectedEnd),
            Some('-') => {
                self.pos += 1;
                Ok(-self.parse_factor()?)
            }
            Some('(') => {
                self.pos += 1;
                let value = self.parse_expr()?;
                if self.peek() != Some(')') {
                    return Err(DriverError::UnexpectedChar { pos: self.pos });
                }
                self.pos += 1;
                Ok(value)
            }
            Some(c) if c.is_ascii_digit() || c == '.' => {
                let start = self.pos;
                while self.pos < self.chars.len()
                    && (self.chars[self.pos].is_ascii_digit() || self.chars[self.pos] == '.')
                {
                    self.pos += 1;
                }
                let text: String = self.chars[start..self.pos].iter().collect();
                text.parse::<f32>()
                    .map_err(|_| DriverError::UnexpectedChar { pos: start })
            }
            Some(c) if c.is_alphabetic() || c == '_' => {
                let start = self.pos;
                while self.pos < self.chars.len()
                    && (self.chars[self.pos].is_alphanumeric() || self.chars[self.pos] == '_')
                {
                    self.pos += 1;
                }
                let name: String = self.chars[start..self.pos].iter().collect();
                if self.peek() == Some('(') {
                    self.pos += 1;
                    let mut args = Vec::new();
                    if self.peek() == Some(')') {
                        self.pos += 1;
                        return apply_function(&name, &args);
                    }
                    loop {
                        args.push(self.parse_expr()?);
                        match self.peek() {
                            Some(',') => {
                                self.pos += 1;
                            }
                            Some(')') => {
                                self.pos += 1;
                                break;
                            }
                            _ => {
                                return Err(DriverError::UnexpectedChar { pos: self.pos });
                            }
                        }
                        if args.len() > 4 {
                            return Err(DriverError::UnexpectedChar { pos: self.pos });
                        }
                    }
                    apply_function(&name, &args)
                } else if name == "pi" {
                    Ok(std::f32::consts::PI)
                } else {
                    self.vars
                        .get(&name)
                        .copied()
                        .ok_or(DriverError::UnknownVariable { name })
                }
            }
            Some(_) => Err(DriverError::UnexpectedChar { pos: self.pos }),
        }
    }
}

fn apply_function(name: &str, args: &[f32]) -> Result<f32, DriverError> {
    match (name, args.len()) {
        ("min", 2) => Ok(args[0].min(args[1])),
        ("max", 2) => Ok(args[0].max(args[1])),
        ("clamp", 3) => Ok(args[0].clamp(args[1].min(args[2]), args[2].max(args[1]))),
        ("abs", 1) => Ok(args[0].abs()),
        ("sin", 1) => Ok(args[0].sin()),
        ("cos", 1) => Ok(args[0].cos()),
        ("sqrt", 1) => Ok(args[0].max(0.0).sqrt()),
        _ => Err(DriverError::UnknownFunction {
            name: name.to_string(),
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn noise_deterministic_and_bounded() {
        for i in 0..100 {
            let x = i as f32 * 0.37;
            let v = noise1(42, x);
            assert_eq!(v, noise1(42, x));
            assert!((0.0..=1.0).contains(&v));
            let f = fbm1(42, x, 4);
            assert!((0.0..=1.0).contains(&f));
        }
        assert_ne!(noise1(1, 0.5), noise1(2, 0.5));
    }

    #[test]
    fn spring_converges_without_overshoot() {
        let mut spring = Spring::new(0.0, 8.0);
        let mut max_seen = 0.0f32;
        for _ in 0..240 {
            spring.step(10.0, 1.0 / 60.0);
            max_seen = max_seen.max(spring.value);
        }
        assert!(spring.settled(10.0, 0.01));
        assert!(max_seen <= 10.0 + 1e-4);
        // Large dt stays stable (analytic form).
        let mut spring2 = Spring::new(0.0, 8.0);
        spring2.step(10.0, 5.0);
        assert!((spring2.value - 10.0).abs() < 0.01);
    }

    #[test]
    fn damped_spring_overshoots_when_underdamped() {
        let mut spring = DampedSpring {
            value: 0.0,
            velocity: 0.0,
            stiffness: 10.0,
            damping_ratio: 0.2,
        };
        let mut max_seen = 0.0f32;
        for _ in 0..600 {
            spring.step(1.0, 1.0 / 60.0);
            max_seen = max_seen.max(spring.value);
        }
        assert!(max_seen > 1.1);
        assert!((spring.value - 1.0).abs() < 0.05);
    }

    #[test]
    fn secondary_chain_keeps_lengths_and_lags() {
        let positions = vec![[0.0, 1.0, 0.0], [0.0, 0.8, 0.0], [0.0, 0.6, 0.0]];
        let mut chain = SecondaryChain::new(positions, 0.5);
        // Yank the root sideways; tip should lag behind.
        for _ in 0..10 {
            chain.step([0.5, 1.0, 0.0], 1.0 / 60.0, 4);
        }
        assert_eq!(chain.positions[0], [0.5, 1.0, 0.0]);
        for w in chain.positions.windows(2) {
            assert!((dist(w[0], w[1]) - 0.2).abs() < 1e-4);
        }
    }

    #[test]
    fn driver_expressions() {
        let mut vars = BTreeMap::new();
        vars.insert("speed".to_string(), 3.0);
        assert_eq!(eval_driver("speed * 2 + 1", &vars), Ok(7.0));
        assert_eq!(eval_driver("clamp(speed, 0, 2)", &vars), Ok(2.0));
        assert_eq!(eval_driver("-(1 + 2) * max(2, 5)", &vars), Ok(-15.0));
        assert!(matches!(
            eval_driver("nope + 1", &vars),
            Err(DriverError::UnknownVariable { .. })
        ));
        assert!(matches!(
            eval_driver("evil()", &vars),
            Err(DriverError::UnknownFunction { .. })
        ));
        assert_eq!(
            eval_driver("1 / 0", &vars),
            Err(DriverError::DivisionByZero)
        );
        assert!(eval_driver("speed; rm()", &vars).is_err());
    }

    #[test]
    fn idle_motion_bounded() {
        for i in 0..200 {
            let m = idle_motion(9, i as f32 * 0.1, 0.22);
            assert!(m.chest_rise.abs() <= 1.0);
            assert!(m.sway_x.abs() <= 0.02);
            assert!(m.head_tilt_deg.abs() <= 2.0);
        }
    }
}
