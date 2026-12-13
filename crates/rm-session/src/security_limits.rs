//! Resource limits, rate limits and DoS budgets (Phase A
//! write-all; enforcement wiring is the fix phase).
//!
//! Roadmap: RM-1866 (script memory/CPU/allocation/time limits),
//! RM-1875 (decompression/media/node-count/script-size limits),
//! RM-1876 (DoS: huge scenes, loops, shaders, render graphs),
//! RM-1877 (rate + request-size limits for local/remote
//! services). Plan 3: H01 x D12/D13, H10 x D37.
//!
//! Pure accounting: callers pass timestamps and sizes; nothing
//! here sleeps, spawns or reads a clock.

use serde::{Deserialize, Serialize};

/// Token bucket rate limiter (RM-1877). Deterministic given the
/// caller's timestamps, so tests need no sleeping.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TokenBucket {
    pub capacity: f64,
    pub refill_per_sec: f64,
    tokens: f64,
    last_refill: i64,
}

impl TokenBucket {
    pub fn new(capacity: f64, refill_per_sec: f64, now: i64) -> TokenBucket {
        TokenBucket {
            capacity,
            refill_per_sec,
            tokens: capacity,
            last_refill: now,
        }
    }

    fn refill(&mut self, now: i64) {
        if now > self.last_refill {
            let gained = (now - self.last_refill) as f64 * self.refill_per_sec;
            self.tokens = (self.tokens + gained).min(self.capacity);
            self.last_refill = now;
        }
    }

    /// Try to spend `cost` tokens. On denial returns the whole
    /// seconds until enough tokens accumulate (retry-after).
    pub fn try_acquire(&mut self, cost: f64, now: i64) -> Result<(), u64> {
        self.refill(now);
        if cost <= self.tokens {
            self.tokens -= cost;
            Ok(())
        } else if self.refill_per_sec <= 0.0 {
            Err(u64::MAX)
        } else {
            let missing = cost - self.tokens;
            Err((missing / self.refill_per_sec).ceil() as u64)
        }
    }

    pub fn available(&mut self, now: i64) -> f64 {
        self.refill(now);
        self.tokens
    }
}

/// Per-actor buckets with a hard cap on tracked actors, so the
/// limiter itself cannot be memory-DoSed by rotating identities
/// (RM-1876). When full, new actors share one overflow bucket.
#[derive(Debug, Clone)]
pub struct RateLimiter {
    pub capacity: f64,
    pub refill_per_sec: f64,
    pub max_actors: usize,
    buckets: Vec<(String, TokenBucket)>,
    overflow: TokenBucket,
}

impl RateLimiter {
    pub fn new(capacity: f64, refill_per_sec: f64, max_actors: usize, now: i64) -> RateLimiter {
        RateLimiter {
            capacity,
            refill_per_sec,
            max_actors,
            buckets: Vec::new(),
            overflow: TokenBucket::new(capacity, refill_per_sec, now),
        }
    }

    pub fn try_acquire(&mut self, actor: &str, cost: f64, now: i64) -> Result<(), u64> {
        if let Some((_, bucket)) = self.buckets.iter_mut().find(|(name, _)| name == actor) {
            return bucket.try_acquire(cost, now);
        }
        if self.buckets.len() < self.max_actors {
            let mut bucket = TokenBucket::new(self.capacity, self.refill_per_sec, now);
            let result = bucket.try_acquire(cost, now);
            self.buckets.push((actor.to_string(), bucket));
            result
        } else {
            self.overflow.try_acquire(cost, now)
        }
    }
}

/// Request-size gate (RM-1877): checked before parsing, so a
/// giant body is rejected without allocating for it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SizeLimits {
    pub max_request_bytes: u64,
    pub max_script_bytes: u64,
    pub max_scene_nodes: u64,
    pub max_decompressed_bytes: u64,
    pub max_media_pixels: u64,
    pub max_shader_bytes: u64,
    pub max_render_graph_passes: u64,
}

impl Default for SizeLimits {
    fn default() -> Self {
        SizeLimits {
            max_request_bytes: 8 * 1024 * 1024,
            max_script_bytes: 1024 * 1024,
            max_scene_nodes: 100_000,
            max_decompressed_bytes: 512 * 1024 * 1024,
            // 16k x 16k; beyond this is a decompression bomb in
            // image clothing.
            max_media_pixels: 16_384 * 16_384,
            max_shader_bytes: 256 * 1024,
            max_render_graph_passes: 512,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LimitBreach {
    pub limit: &'static str,
    pub actual: u64,
    pub max: u64,
}

impl SizeLimits {
    fn check(&self, limit: &'static str, actual: u64, max: u64) -> Result<(), LimitBreach> {
        if actual <= max {
            Ok(())
        } else {
            Err(LimitBreach { limit, actual, max })
        }
    }

    pub fn check_request(&self, bytes: u64) -> Result<(), LimitBreach> {
        self.check("request_bytes", bytes, self.max_request_bytes)
    }

    pub fn check_script(&self, bytes: u64) -> Result<(), LimitBreach> {
        self.check("script_bytes", bytes, self.max_script_bytes)
    }

    pub fn check_scene(&self, nodes: u64) -> Result<(), LimitBreach> {
        self.check("scene_nodes", nodes, self.max_scene_nodes)
    }

    pub fn check_decompressed(&self, bytes: u64) -> Result<(), LimitBreach> {
        self.check("decompressed_bytes", bytes, self.max_decompressed_bytes)
    }

    pub fn check_media(&self, width: u64, height: u64) -> Result<(), LimitBreach> {
        let pixels = width.saturating_mul(height);
        self.check("media_pixels", pixels, self.max_media_pixels)
    }

    pub fn check_shader(&self, bytes: u64) -> Result<(), LimitBreach> {
        self.check("shader_bytes", bytes, self.max_shader_bytes)
    }

    pub fn check_render_graph(&self, passes: u64) -> Result<(), LimitBreach> {
        self.check(
            "render_graph_passes",
            passes,
            self.max_render_graph_passes,
        )
    }
}

/// Script execution budget (RM-1866): fuel for instructions,
/// allocation bytes, wall-clock deadline. The VM/interpreter
/// charges as it runs; exhausting any axis stops execution
/// with a typed reason instead of hanging the host.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScriptBudget {
    pub max_instructions: u64,
    pub max_alloc_bytes: u64,
    pub max_wall_ms: u64,
    pub max_call_depth: u32,
}

impl Default for ScriptBudget {
    fn default() -> Self {
        ScriptBudget {
            max_instructions: 10_000_000,
            max_alloc_bytes: 64 * 1024 * 1024,
            max_wall_ms: 5_000,
            max_call_depth: 256,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BudgetExhausted {
    Instructions,
    Allocation,
    WallClock,
    CallDepth,
}

#[derive(Debug, Clone)]
pub struct BudgetMeter {
    budget: ScriptBudget,
    instructions: u64,
    alloc_bytes: u64,
    started_ms: u64,
}

impl BudgetMeter {
    pub fn new(budget: ScriptBudget, started_ms: u64) -> BudgetMeter {
        BudgetMeter {
            budget,
            instructions: 0,
            alloc_bytes: 0,
            started_ms,
        }
    }

    pub fn charge_instructions(&mut self, count: u64) -> Result<(), BudgetExhausted> {
        self.instructions = self.instructions.saturating_add(count);
        if self.instructions > self.budget.max_instructions {
            Err(BudgetExhausted::Instructions)
        } else {
            Ok(())
        }
    }

    pub fn charge_alloc(&mut self, bytes: u64) -> Result<(), BudgetExhausted> {
        self.alloc_bytes = self.alloc_bytes.saturating_add(bytes);
        if self.alloc_bytes > self.budget.max_alloc_bytes {
            Err(BudgetExhausted::Allocation)
        } else {
            Ok(())
        }
    }

    pub fn check_wall_clock(&self, now_ms: u64) -> Result<(), BudgetExhausted> {
        if now_ms.saturating_sub(self.started_ms) > self.budget.max_wall_ms {
            Err(BudgetExhausted::WallClock)
        } else {
            Ok(())
        }
    }

    pub fn check_call_depth(&self, depth: u32) -> Result<(), BudgetExhausted> {
        if depth > self.budget.max_call_depth {
            Err(BudgetExhausted::CallDepth)
        } else {
            Ok(())
        }
    }

    /// Fraction of the tightest budget consumed, 0.0..=1.0+, for
    /// progress reporting before the hard stop.
    pub fn pressure(&self) -> f64 {
        let by_instructions =
            self.instructions as f64 / self.budget.max_instructions.max(1) as f64;
        let by_alloc = self.alloc_bytes as f64 / self.budget.max_alloc_bytes.max(1) as f64;
        by_instructions.max(by_alloc)
    }
}

/// Loop guard for scene/render-graph traversal (RM-1876): a
/// visited-set-free depth+count budget that turns cyclic or
/// explosive graphs into a typed error.
#[derive(Debug, Clone, Copy)]
pub struct TraversalBudget {
    pub max_depth: usize,
    pub max_visits: usize,
    visits: usize,
}

impl TraversalBudget {
    pub fn new(max_depth: usize, max_visits: usize) -> TraversalBudget {
        TraversalBudget {
            max_depth,
            max_visits,
            visits: 0,
        }
    }

    pub fn visit(&mut self, depth: usize) -> Result<(), LimitBreach> {
        self.visits += 1;
        if depth > self.max_depth {
            return Err(LimitBreach {
                limit: "traversal_depth",
                actual: depth as u64,
                max: self.max_depth as u64,
            });
        }
        if self.visits > self.max_visits {
            return Err(LimitBreach {
                limit: "traversal_visits",
                actual: self.visits as u64,
                max: self.max_visits as u64,
            });
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn token_bucket_refills_and_reports_retry_after() {
        let mut bucket = TokenBucket::new(10.0, 2.0, 0);
        assert!(bucket.try_acquire(10.0, 0).is_ok());
        assert_eq!(bucket.try_acquire(4.0, 0), Err(2));
        assert!(bucket.try_acquire(4.0, 2).is_ok());
        // Capacity caps refill: idle time cannot bank a burst
        // larger than capacity.
        assert_eq!(bucket.available(1000), 10.0);
    }

    #[test]
    fn rate_limiter_bounds_tracked_actors() {
        let mut limiter = RateLimiter::new(1.0, 0.0, 2, 0);
        assert!(limiter.try_acquire("a", 1.0, 0).is_ok());
        assert!(limiter.try_acquire("b", 1.0, 0).is_ok());
        // Third actor shares the overflow bucket.
        assert!(limiter.try_acquire("c", 1.0, 0).is_ok());
        assert!(limiter.try_acquire("d", 1.0, 0).is_err());
        assert!(limiter.try_acquire("a", 1.0, 0).is_err());
    }

    #[test]
    fn size_limits_name_the_breach() {
        let limits = SizeLimits::default();
        assert!(limits.check_request(1024).is_ok());
        let breach = limits.check_script(u64::MAX).unwrap_err();
        assert_eq!(breach.limit, "script_bytes");
        assert!(limits.check_media(100_000, 100_000).is_err());
        assert!(limits.check_media(1920, 1080).is_ok());
        assert!(limits.check_scene(100_001).is_err());
    }

    #[test]
    fn script_budget_stops_each_axis() {
        let budget = ScriptBudget {
            max_instructions: 100,
            max_alloc_bytes: 1000,
            max_wall_ms: 50,
            max_call_depth: 4,
        };
        let mut meter = BudgetMeter::new(budget, 1000);
        assert!(meter.charge_instructions(100).is_ok());
        assert_eq!(
            meter.charge_instructions(1),
            Err(BudgetExhausted::Instructions)
        );
        assert_eq!(meter.charge_alloc(1001), Err(BudgetExhausted::Allocation));
        assert_eq!(meter.check_wall_clock(1051), Err(BudgetExhausted::WallClock));
        assert_eq!(meter.check_call_depth(5), Err(BudgetExhausted::CallDepth));
        assert!(meter.pressure() > 1.0);
    }

    #[test]
    fn traversal_budget_catches_cycles() {
        let mut budget = TraversalBudget::new(8, 3);
        assert!(budget.visit(1).is_ok());
        assert!(budget.visit(9).is_err());
        let mut budget = TraversalBudget::new(8, 2);
        assert!(budget.visit(1).is_ok());
        assert!(budget.visit(1).is_ok());
        assert!(budget.visit(1).is_err());
    }
}
