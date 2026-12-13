//! Cache policies, resource-pool reuse plans, texture-memory math,
//! shader-variant budgeting, and cache warming
//! (Plan 2 WS17: RM-1805, RM-1818, RM-1819, RM-1820, RM-1830,
//! RM-1838; Plan 3 cells C05/C19/F08 x D13/D33).
//!
//! Policies and accounting only — the actual GPU objects live in
//! rm-render; this module decides what to keep, evict, reuse, warm.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Bounded cache with LRU eviction and byte accounting (D13/D33).
/// Deterministic: ties break by insertion sequence, never hash order.
#[derive(Debug, Clone)]
pub struct LruCache<K, V> {
    capacity_bytes: u64,
    used_bytes: u64,
    seq: u64,
    entries: HashMap<K, Entry<V>>,
    pub hits: u64,
    pub misses: u64,
    pub evictions: u64,
}

#[derive(Debug, Clone)]
struct Entry<V> {
    value: V,
    bytes: u64,
    last_used_seq: u64,
    pinned: bool,
}

impl<K: std::hash::Hash + Eq + Clone, V> LruCache<K, V> {
    pub fn new(capacity_bytes: u64) -> Self {
        LruCache {
            capacity_bytes,
            used_bytes: 0,
            seq: 0,
            entries: HashMap::new(),
            hits: 0,
            misses: 0,
            evictions: 0,
        }
    }
    pub fn used_bytes(&self) -> u64 {
        self.used_bytes
    }
    pub fn len(&self) -> usize {
        self.entries.len()
    }
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
    pub fn hit_rate(&self) -> f64 {
        let total = self.hits + self.misses;
        if total == 0 {
            0.0
        } else {
            self.hits as f64 / total as f64
        }
    }
    pub fn get(&mut self, key: &K) -> Option<&V> {
        self.seq += 1;
        let seq = self.seq;
        match self.entries.get_mut(key) {
            Some(e) => {
                e.last_used_seq = seq;
                self.hits += 1;
                Some(&e.value)
            }
            None => {
                self.misses += 1;
                None
            }
        }
    }
    pub fn contains(&self, key: &K) -> bool {
        self.entries.contains_key(key)
    }
    /// Insert; evicts least-recently-used unpinned entries until the
    /// new entry fits. Returns evicted keys (oldest first). An entry
    /// larger than the whole capacity is refused (returns it back
    /// via `Err` value) rather than flushing the cache.
    pub fn insert(&mut self, key: K, value: V, bytes: u64) -> Result<Vec<K>, V> {
        if bytes > self.capacity_bytes {
            return Err(value);
        }
        if let Some(old) = self.entries.remove(&key) {
            self.used_bytes -= old.bytes;
        }
        let mut evicted = Vec::new();
        while self.used_bytes + bytes > self.capacity_bytes {
            let victim = self
                .entries
                .iter()
                .filter(|(_, e)| !e.pinned)
                .min_by_key(|(_, e)| e.last_used_seq)
                .map(|(k, _)| k.clone());
            match victim {
                Some(k) => {
                    let e = self.entries.remove(&k).expect("victim exists");
                    self.used_bytes -= e.bytes;
                    self.evictions += 1;
                    evicted.push(k);
                }
                None => return Err(value), // everything pinned
            }
        }
        self.seq += 1;
        self.entries.insert(
            key,
            Entry {
                value,
                bytes,
                last_used_seq: self.seq,
                pinned: false,
            },
        );
        self.used_bytes += bytes;
        Ok(evicted)
    }
    pub fn pin(&mut self, key: &K, pinned: bool) -> bool {
        match self.entries.get_mut(key) {
            Some(e) => {
                e.pinned = pinned;
                true
            }
            None => false,
        }
    }
    pub fn remove(&mut self, key: &K) -> Option<V> {
        self.entries.remove(key).map(|e| {
            self.used_bytes -= e.bytes;
            e.value
        })
    }
    /// Drop everything unpinned (scene change / job end, RM-1849).
    pub fn clear_unpinned(&mut self) -> usize {
        let before = self.entries.len();
        let mut freed = 0u64;
        self.entries.retain(|_, e| {
            if e.pinned {
                true
            } else {
                freed += e.bytes;
                false
            }
        });
        self.used_bytes -= freed;
        before - self.entries.len()
    }
}

/// TTL wrapper decision: is an entry still fresh?
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct TtlPolicy {
    pub ttl_ms: u64,
    /// Serve stale while revalidating (preview caches).
    pub stale_while_revalidate: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Freshness {
    Fresh,
    StaleServable,
    Expired,
}

impl TtlPolicy {
    pub fn freshness(&self, age_ms: u64) -> Freshness {
        if age_ms <= self.ttl_ms {
            Freshness::Fresh
        } else if self.stale_while_revalidate {
            Freshness::StaleServable
        } else {
            Freshness::Expired
        }
    }
}

/// RM-1805: GPU resource reuse pool plan. Sizes are bucketed to
/// powers of two so a freed buffer can serve the next request
/// without reallocating; the plan reports reuse vs allocation.
#[derive(Debug, Clone, PartialEq)]
pub struct BufferPoolPlan {
    free: Vec<u64>,
    pub allocations: u64,
    pub reuses: u64,
    pub peak_live_bytes: u64,
    live_bytes: u64,
}

pub fn bucket_size(bytes: u64) -> u64 {
    if bytes <= 256 {
        256
    } else {
        bytes.next_power_of_two()
    }
}

impl BufferPoolPlan {
    pub fn new() -> Self {
        BufferPoolPlan {
            free: Vec::new(),
            allocations: 0,
            reuses: 0,
            peak_live_bytes: 0,
            live_bytes: 0,
        }
    }
    /// Acquire a buffer of at least `bytes`; returns bucket size.
    pub fn acquire(&mut self, bytes: u64) -> u64 {
        let want = bucket_size(bytes);
        if let Some(pos) = self.free.iter().position(|&b| b == want) {
            self.free.remove(pos);
            self.reuses += 1;
        } else {
            self.allocations += 1;
        }
        self.live_bytes += want;
        self.peak_live_bytes = self.peak_live_bytes.max(self.live_bytes);
        want
    }
    pub fn release(&mut self, bucket: u64) {
        self.live_bytes = self.live_bytes.saturating_sub(bucket);
        self.free.push(bucket);
    }
    pub fn reuse_rate(&self) -> f64 {
        let total = self.allocations + self.reuses;
        if total == 0 {
            0.0
        } else {
            self.reuses as f64 / total as f64
        }
    }
    /// Trim idle pooled bytes down to `keep_bytes` (largest first).
    pub fn trim(&mut self, keep_bytes: u64) -> u64 {
        self.free.sort_unstable_by(|a, b| b.cmp(a));
        let mut kept = 0u64;
        let mut freed = 0u64;
        self.free.retain(|&b| {
            if kept + b <= keep_bytes {
                kept += b;
                true
            } else {
                freed += b;
                false
            }
        });
        freed
    }
}

impl Default for BufferPoolPlan {
    fn default() -> Self {
        Self::new()
    }
}

/// RM-1830: staging-buffer pool for async uploads — ring of staging
/// slots with in-flight tracking; upload plans chunk to slot size.
#[derive(Debug, Clone, PartialEq)]
pub struct StagingRing {
    pub slot_bytes: u64,
    pub slots: usize,
    in_flight: Vec<bool>,
    cursor: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UploadChunk {
    pub slot: usize,
    pub offset: u64,
    pub bytes: u64,
}

impl StagingRing {
    pub fn new(slot_bytes: u64, slots: usize) -> Self {
        StagingRing {
            slot_bytes: slot_bytes.max(1),
            slots: slots.max(1),
            in_flight: vec![false; slots.max(1)],
            cursor: 0,
        }
    }
    /// Plan an upload of `total_bytes`; `None` if not enough free
    /// slots right now (caller waits for completions).
    pub fn plan_upload(&mut self, total_bytes: u64) -> Option<Vec<UploadChunk>> {
        let chunks_needed = total_bytes.div_ceil(self.slot_bytes) as usize;
        let free = self.in_flight.iter().filter(|&&f| !f).count();
        if chunks_needed > free {
            return None;
        }
        let mut plan = Vec::with_capacity(chunks_needed);
        let mut remaining = total_bytes;
        let mut offset = 0u64;
        while remaining > 0 {
            while self.in_flight[self.cursor] {
                self.cursor = (self.cursor + 1) % self.slots;
            }
            let slot = self.cursor;
            self.in_flight[slot] = true;
            self.cursor = (self.cursor + 1) % self.slots;
            let bytes = remaining.min(self.slot_bytes);
            plan.push(UploadChunk {
                slot,
                offset,
                bytes,
            });
            offset += bytes;
            remaining -= bytes;
        }
        Some(plan)
    }
    pub fn complete(&mut self, slot: usize) {
        if slot < self.slots {
            self.in_flight[slot] = false;
        }
    }
    pub fn in_flight_count(&self) -> usize {
        self.in_flight.iter().filter(|&&f| f).count()
    }
}

/// RM-1818: texture memory math — mip chains and block compression.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TextureFormatClass {
    Rgba8,
    Rgba16Float,
    Bc1,
    Bc3,
    Bc7,
    Etc2Rgb,
    Astc4x4,
    Astc8x8,
}

impl TextureFormatClass {
    /// Bytes per 4x4 block (block formats) or per pixel (uncompressed,
    /// expressed via `block_texels` = 1).
    fn block_bytes(&self) -> u64 {
        match self {
            TextureFormatClass::Rgba8 => 4,
            TextureFormatClass::Rgba16Float => 8,
            TextureFormatClass::Bc1 => 8,
            TextureFormatClass::Bc3 | TextureFormatClass::Bc7 => 16,
            TextureFormatClass::Etc2Rgb => 8,
            TextureFormatClass::Astc4x4 | TextureFormatClass::Astc8x8 => 16,
        }
    }
    fn block_texels(&self) -> (u32, u32) {
        match self {
            TextureFormatClass::Rgba8 | TextureFormatClass::Rgba16Float => (1, 1),
            TextureFormatClass::Astc8x8 => (8, 8),
            _ => (4, 4),
        }
    }
    pub fn level_bytes(&self, width: u32, height: u32) -> u64 {
        let (bw, bh) = self.block_texels();
        let blocks_x = (width.max(1)).div_ceil(bw) as u64;
        let blocks_y = (height.max(1)).div_ceil(bh) as u64;
        blocks_x * blocks_y * self.block_bytes()
    }
    /// Full mip chain bytes (down to 1x1).
    pub fn mip_chain_bytes(&self, width: u32, height: u32) -> u64 {
        let (mut w, mut h) = (width.max(1), height.max(1));
        let mut total = 0u64;
        loop {
            total += self.level_bytes(w, h);
            if w == 1 && h == 1 {
                break;
            }
            w = (w / 2).max(1);
            h = (h / 2).max(1);
        }
        total
    }
    pub fn mip_levels(width: u32, height: u32) -> u32 {
        let m = width.max(height).max(1);
        32 - m.leading_zeros()
    }
}

/// Choose a downscale so a texture fits a byte budget (streaming /
/// mobile tier). Returns (width, height, mip_skip).
pub fn fit_texture_budget(
    format: TextureFormatClass,
    width: u32,
    height: u32,
    budget_bytes: u64,
) -> (u32, u32, u32) {
    let (mut w, mut h, mut skip) = (width.max(1), height.max(1), 0u32);
    while format.mip_chain_bytes(w, h) > budget_bytes && (w > 1 || h > 1) {
        w = (w / 2).max(1);
        h = (h / 2).max(1);
        skip += 1;
    }
    (w, h, skip)
}

/// RM-1819: shader-variant budget — count permutations, flag the
/// explosion, suggest which feature flags to collapse.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ShaderVariantBudget {
    pub max_variants: usize,
    /// (flag name, number of values) per permutation axis.
    pub axes: Vec<(String, usize)>,
}

impl ShaderVariantBudget {
    pub fn variant_count(&self) -> usize {
        self.axes.iter().map(|(_, n)| (*n).max(1)).product()
    }
    pub fn over_budget(&self) -> bool {
        self.variant_count() > self.max_variants
    }
    /// Axes ranked by multiplier — collapse the biggest first.
    pub fn collapse_candidates(&self) -> Vec<(String, usize)> {
        let mut axes = self.axes.clone();
        axes.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        axes
    }
}

/// RM-1820: pipeline-cache persistence plan. Where the platform
/// supports a serialized cache, key it by everything that can
/// invalidate it; where it does not, say so honestly.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PipelineCacheKey {
    pub adapter_name: String,
    pub driver_version: String,
    pub shader_hash: String,
    pub app_version: String,
}

impl PipelineCacheKey {
    /// Stable file name for the persisted cache blob.
    pub fn file_name(&self) -> String {
        let clean = |s: &str| {
            s.chars()
                .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
                .collect::<String>()
        };
        format!(
            "pipeline-{}-{}-{}-{}.bin",
            clean(&self.adapter_name),
            clean(&self.driver_version),
            clean(&self.shader_hash),
            clean(&self.app_version)
        )
    }
    pub fn matches(&self, other: &PipelineCacheKey) -> bool {
        self == other
    }
}

/// RM-1838: cache-warming plan — order warm-up loads by expected
/// hit probability per byte, stop at the byte/time budget.
#[derive(Debug, Clone, PartialEq)]
pub struct WarmCandidate {
    pub id: String,
    pub bytes: u64,
    pub hit_probability: f64,
    pub load_ms: f64,
}

pub fn warming_plan(
    mut candidates: Vec<WarmCandidate>,
    byte_budget: u64,
    time_budget_ms: f64,
) -> Vec<String> {
    candidates.sort_by(|a, b| {
        let score = |c: &WarmCandidate| {
            if c.bytes == 0 {
                f64::INFINITY
            } else {
                c.hit_probability / c.bytes as f64
            }
        };
        score(b).total_cmp(&score(a)).then(a.id.cmp(&b.id))
    });
    let mut plan = Vec::new();
    let (mut bytes, mut ms) = (0u64, 0.0f64);
    for c in candidates {
        if bytes + c.bytes <= byte_budget && ms + c.load_ms <= time_budget_ms {
            bytes += c.bytes;
            ms += c.load_ms;
            plan.push(c.id);
        }
    }
    plan
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lru_evicts_oldest_and_accounts_bytes() {
        let mut c: LruCache<String, u32> = LruCache::new(100);
        assert!(c.insert("a".into(), 1, 40).unwrap().is_empty());
        assert!(c.insert("b".into(), 2, 40).unwrap().is_empty());
        assert_eq!(c.get(&"a".to_string()), Some(&1)); // a now newest
        let evicted = c.insert("c".into(), 3, 40).unwrap();
        assert_eq!(evicted, vec!["b".to_string()]);
        assert_eq!(c.used_bytes(), 80);
        assert_eq!(c.evictions, 1);
        assert!(c.hit_rate() > 0.0);
    }

    #[test]
    fn lru_refuses_oversize_and_respects_pins() {
        let mut c: LruCache<String, u32> = LruCache::new(50);
        assert!(c.insert("big".into(), 9, 51).is_err());
        c.insert("a".into(), 1, 50).unwrap();
        assert!(c.pin(&"a".to_string(), true));
        assert!(c.insert("b".into(), 2, 10).is_err());
        assert_eq!(c.clear_unpinned(), 0);
        c.pin(&"a".to_string(), false);
        assert_eq!(c.clear_unpinned(), 1);
        assert_eq!(c.used_bytes(), 0);
    }

    #[test]
    fn ttl_freshness() {
        let p = TtlPolicy {
            ttl_ms: 1000,
            stale_while_revalidate: true,
        };
        assert_eq!(p.freshness(500), Freshness::Fresh);
        assert_eq!(p.freshness(2000), Freshness::StaleServable);
        let strict = TtlPolicy {
            stale_while_revalidate: false,
            ..p
        };
        assert_eq!(strict.freshness(2000), Freshness::Expired);
    }

    #[test]
    fn buffer_pool_reuses_buckets() {
        let mut pool = BufferPoolPlan::new();
        let b = pool.acquire(1000);
        assert_eq!(b, 1024);
        pool.release(b);
        assert_eq!(pool.acquire(900), 1024);
        assert_eq!(pool.reuses, 1);
        assert_eq!(pool.allocations, 1);
        pool.release(1024);
        assert_eq!(pool.trim(0), 1024);
        assert_eq!(bucket_size(1), 256);
    }

    #[test]
    fn staging_ring_plans_and_blocks() {
        let mut ring = StagingRing::new(1024, 2);
        let plan = ring.plan_upload(1500).unwrap();
        assert_eq!(plan.len(), 2);
        assert_eq!(plan[1].bytes, 476);
        assert!(ring.plan_upload(10).is_none());
        ring.complete(plan[0].slot);
        assert!(ring.plan_upload(10).is_some());
    }

    #[test]
    fn texture_memory_math() {
        // 1024x1024 RGBA8 = 4 MiB base, mip chain ~5.33 MiB.
        let base = TextureFormatClass::Rgba8.level_bytes(1024, 1024);
        assert_eq!(base, 4 * 1024 * 1024);
        let chain = TextureFormatClass::Rgba8.mip_chain_bytes(1024, 1024);
        assert!(chain > base && chain < base * 4 / 3 + 1024);
        // BC7 is 1 byte/texel: quarter of RGBA8.
        assert_eq!(
            TextureFormatClass::Bc7.level_bytes(1024, 1024),
            1024 * 1024
        );
        assert_eq!(TextureFormatClass::mip_levels(1024, 512), 11);
        let (w, h, skip) = fit_texture_budget(
            TextureFormatClass::Rgba8,
            4096,
            4096,
            4 * 1024 * 1024,
        );
        assert!(skip >= 1 && w <= 2048 && h <= 2048);
    }

    #[test]
    fn shader_variant_budget_flags_explosion() {
        let b = ShaderVariantBudget {
            max_variants: 64,
            axes: vec![
                ("lighting".into(), 4),
                ("shadows".into(), 3),
                ("fog".into(), 2),
                ("skinning".into(), 2),
            ],
        };
        assert_eq!(b.variant_count(), 48);
        assert!(!b.over_budget());
        assert_eq!(b.collapse_candidates()[0].0, "lighting");
    }

    #[test]
    fn pipeline_cache_key_and_warming() {
        let k = PipelineCacheKey {
            adapter_name: "AMD Vega 7".into(),
            driver_version: "24.1".into(),
            shader_hash: "deadbeef".into(),
            app_version: "0.2.0".into(),
        };
        assert!(k.file_name().starts_with("pipeline-AMD-Vega-7-"));
        assert!(k.matches(&k.clone()));
        let plan = warming_plan(
            vec![
                WarmCandidate {
                    id: "big-rare".into(),
                    bytes: 900,
                    hit_probability: 0.1,
                    load_ms: 5.0,
                },
                WarmCandidate {
                    id: "small-hot".into(),
                    bytes: 100,
                    hit_probability: 0.9,
                    load_ms: 1.0,
                },
            ],
            1000,
            10.0,
        );
        assert_eq!(plan[0], "small-hot");
    }
}
