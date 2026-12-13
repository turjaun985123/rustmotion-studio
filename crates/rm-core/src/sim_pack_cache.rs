//! Plan 3 domain D18 (RM-5851..5900) — simulation caching pack.
//!
//! Pure logic: baked frame caches with hash chains (tamper/stale
//! detection), invalidation keys from inputs, resume-from-frame,
//! interpolation between cached frames, replay verification, and
//! bounded eviction. Stale caches are rejected, never replayed.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub type Vec3 = [f32; 3];

/// Inputs that determine a simulation result. Any change produces
/// a different key and invalidates the cache.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CacheKey {
    pub scene_hash: u64,
    pub settings_hash: u64,
    pub seed: u64,
    pub fps: u32,
    pub start_frame: i64,
    pub end_frame: i64,
}

impl CacheKey {
    pub fn fingerprint(&self) -> u64 {
        let mut h = Fnv::new();
        h.mix_u64(self.scene_hash);
        h.mix_u64(self.settings_hash);
        h.mix_u64(self.seed);
        h.mix_u64(self.fps as u64);
        h.mix_u64(self.start_frame as u64);
        h.mix_u64(self.end_frame as u64);
        h.finish()
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CachedFrame {
    pub frame: i64,
    /// Body positions, index-aligned with the sim's body list.
    pub positions: Vec<Vec3>,
    /// Hash chain: hash(prev_hash, frame, positions).
    pub hash: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PackSimCache {
    pub key: CacheKey,
    pub frames: Vec<CachedFrame>,
    pub complete: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum CacheError {
    KeyMismatch,
    Empty,
    HashChainBroken { frame: i64 },
    FrameOutOfRange { frame: i64 },
    Incomplete,
}

impl CacheError {
    pub fn code(&self) -> &'static str {
        match self {
            CacheError::KeyMismatch => "CACHE_KEY_MISMATCH",
            CacheError::Empty => "CACHE_EMPTY",
            CacheError::HashChainBroken { .. } => "CACHE_HASH_BROKEN",
            CacheError::FrameOutOfRange { .. } => "CACHE_FRAME_RANGE",
            CacheError::Incomplete => "CACHE_INCOMPLETE",
        }
    }
}

struct Fnv(u64);
impl Fnv {
    fn new() -> Self {
        Self(0xcbf2_9ce4_8422_2325)
    }
    fn mix_bytes(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.0 ^= b as u64;
            self.0 = self.0.wrapping_mul(0x0000_0100_0000_01b3);
        }
    }
    fn mix_u64(&mut self, v: u64) {
        self.mix_bytes(&v.to_le_bytes());
    }
    fn finish(&self) -> u64 {
        self.0
    }
}

fn frame_hash(prev_hash: u64, frame: i64, positions: &[Vec3]) -> u64 {
    let mut h = Fnv::new();
    h.mix_u64(prev_hash);
    h.mix_u64(frame as u64);
    for p in positions {
        for c in p {
            // Quantize to 1e-4 so float noise does not break chains
            // across identical replays on the same platform.
            let q = (*c * 10_000.0).round() as i64;
            h.mix_u64(q as u64);
        }
    }
    h.finish()
}

impl PackSimCache {
    pub fn new(key: CacheKey) -> Self {
        Self {
            key,
            frames: Vec::new(),
            complete: false,
        }
    }

    /// Append a baked frame. Frames must arrive in order.
    pub fn push_frame(&mut self, frame: i64, positions: Vec<Vec3>) -> Result<(), CacheError> {
        if let Some(last) = self.frames.last() {
            if frame != last.frame + 1 {
                return Err(CacheError::FrameOutOfRange { frame });
            }
        } else if frame != self.key.start_frame {
            return Err(CacheError::FrameOutOfRange { frame });
        }
        let prev = self
            .frames
            .last()
            .map(|f| f.hash)
            .unwrap_or_else(|| self.key.fingerprint());
        let hash = frame_hash(prev, frame, &positions);
        self.frames.push(CachedFrame {
            frame,
            positions,
            hash,
        });
        if frame >= self.key.end_frame {
            self.complete = true;
        }
        Ok(())
    }

    /// Verify key + full hash chain before replay.
    pub fn verify(&self, expected_key: &CacheKey) -> Result<(), CacheError> {
        if self.key != *expected_key {
            return Err(CacheError::KeyMismatch);
        }
        if self.frames.is_empty() {
            return Err(CacheError::Empty);
        }
        let mut prev = self.key.fingerprint();
        for frame in &self.frames {
            let expected = frame_hash(prev, frame.frame, &frame.positions);
            if expected != frame.hash {
                return Err(CacheError::HashChainBroken { frame: frame.frame });
            }
            prev = frame.hash;
        }
        Ok(())
    }

    pub fn frame_positions(&self, frame: i64) -> Result<&[Vec3], CacheError> {
        let index = (frame - self.key.start_frame) as usize;
        self.frames
            .get(index)
            .filter(|f| f.frame == frame)
            .map(|f| f.positions.as_slice())
            .ok_or(CacheError::FrameOutOfRange { frame })
    }

    /// Interpolated positions at a fractional frame (playback at a
    /// different rate than the bake).
    pub fn sample(&self, frame: f64) -> Result<Vec<Vec3>, CacheError> {
        if self.frames.is_empty() {
            return Err(CacheError::Empty);
        }
        let clamped = frame.clamp(
            self.key.start_frame as f64,
            self.frames.last().unwrap().frame as f64,
        );
        let lo = clamped.floor() as i64;
        let hi = (lo + 1).min(self.frames.last().unwrap().frame);
        let t = (clamped - lo as f64) as f32;
        let a = self.frame_positions(lo)?;
        let b = self.frame_positions(hi)?;
        Ok(a.iter()
            .zip(b.iter())
            .map(|(pa, pb)| {
                [
                    pa[0] + (pb[0] - pa[0]) * t,
                    pa[1] + (pb[1] - pa[1]) * t,
                    pa[2] + (pb[2] - pa[2]) * t,
                ]
            })
            .collect())
    }

    /// Resume point: last baked frame + its positions, for
    /// continuing a bake after interruption. Requires valid chain.
    pub fn resume_point(&self) -> Result<(i64, Vec<Vec3>), CacheError> {
        self.verify(&self.key.clone())?;
        let last = self.frames.last().ok_or(CacheError::Empty)?;
        Ok((last.frame, last.positions.clone()))
    }

    pub fn estimated_bytes(&self) -> usize {
        self.frames
            .iter()
            .map(|f| 24 + f.positions.len() * 12)
            .sum()
    }
}

/// Bounded cache store: multiple caches by name, LRU eviction by
/// last-access tick (abstract clock), byte budget.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CacheStore {
    pub caches: BTreeMap<String, PackSimCache>,
    pub last_access: BTreeMap<String, u64>,
    pub byte_budget: usize,
}

impl CacheStore {
    pub fn new(byte_budget: usize) -> Self {
        Self {
            caches: BTreeMap::new(),
            last_access: BTreeMap::new(),
            byte_budget,
        }
    }

    pub fn total_bytes(&self) -> usize {
        self.caches.values().map(|c| c.estimated_bytes()).sum()
    }

    /// Insert and evict least-recently-used until within budget.
    /// Returns evicted names. The just-inserted cache is never
    /// evicted by its own insert (even if alone over budget —
    /// caller sees that via total_bytes).
    pub fn insert(&mut self, name: &str, cache: PackSimCache, tick: u64) -> Vec<String> {
        self.caches.insert(name.to_string(), cache);
        self.last_access.insert(name.to_string(), tick);
        let mut evicted = Vec::new();
        while self.total_bytes() > self.byte_budget && self.caches.len() > 1 {
            let lru = self
                .last_access
                .iter()
                .filter(|(n, _)| n.as_str() != name)
                .min_by_key(|(_, tick)| **tick)
                .map(|(n, _)| n.clone());
            match lru {
                Some(victim) => {
                    self.caches.remove(&victim);
                    self.last_access.remove(&victim);
                    evicted.push(victim);
                }
                None => break,
            }
        }
        evicted
    }

    pub fn get(&mut self, name: &str, tick: u64) -> Option<&PackSimCache> {
        if self.caches.contains_key(name) {
            self.last_access.insert(name.to_string(), tick);
        }
        self.caches.get(name)
    }

    /// Invalidate everything whose key fingerprint changed.
    pub fn invalidate_stale(&mut self, current: &BTreeMap<String, CacheKey>) -> Vec<String> {
        let stale: Vec<String> = self
            .caches
            .iter()
            .filter(|(name, cache)| {
                current
                    .get(*name)
                    .map(|k| k.fingerprint() != cache.key.fingerprint())
                    .unwrap_or(true)
            })
            .map(|(name, _)| name.clone())
            .collect();
        for name in &stale {
            self.caches.remove(name);
            self.last_access.remove(name);
        }
        stale
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key() -> CacheKey {
        CacheKey {
            scene_hash: 111,
            settings_hash: 222,
            seed: 42,
            fps: 30,
            start_frame: 0,
            end_frame: 10,
        }
    }

    fn baked() -> PackSimCache {
        let mut cache = PackSimCache::new(key());
        for frame in 0..=10 {
            cache
                .push_frame(frame, vec![[frame as f32 * 0.1, 1.0, 0.0]])
                .unwrap();
        }
        cache
    }

    #[test]
    fn bake_verify_and_sample() {
        let cache = baked();
        assert!(cache.complete);
        assert_eq!(cache.verify(&key()), Ok(()));
        let mid = cache.sample(5.5).unwrap();
        assert!((mid[0][0] - 0.55).abs() < 1e-6);
        let (frame, _) = cache.resume_point().unwrap();
        assert_eq!(frame, 10);
    }

    #[test]
    fn stale_key_and_tamper_rejected() {
        let cache = baked();
        let mut other = key();
        other.scene_hash = 999;
        assert_eq!(cache.verify(&other), Err(CacheError::KeyMismatch));
        let mut tampered = baked();
        tampered.frames[5].positions[0][0] = 99.0;
        assert!(matches!(
            tampered.verify(&key()),
            Err(CacheError::HashChainBroken { frame: 5 })
        ));
    }

    #[test]
    fn out_of_order_frames_rejected() {
        let mut cache = PackSimCache::new(key());
        assert!(cache.push_frame(3, vec![]).is_err());
        cache.push_frame(0, vec![[0.0; 3]]).unwrap();
        assert!(cache.push_frame(2, vec![[0.0; 3]]).is_err());
        assert!(cache.frame_positions(7).is_err());
    }

    #[test]
    fn store_evicts_lru_and_invalidates() {
        let mut store = CacheStore::new(200);
        store.insert("a", baked(), 1);
        let evicted = store.insert("b", baked(), 2);
        // Each cache ~11 frames * 36B = 396B > budget: a evicted.
        assert_eq!(evicted, vec!["a".to_string()]);
        assert!(store.get("b", 3).is_some());
        let mut current = BTreeMap::new();
        let mut changed = key();
        changed.seed = 43;
        current.insert("b".to_string(), changed);
        assert_eq!(store.invalidate_stale(&current), vec!["b".to_string()]);
        assert_eq!(store.total_bytes(), 0);
    }
}
