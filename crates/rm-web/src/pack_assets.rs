//! Mega pack (Plan 3 domain F): asset delivery, streaming, cache.
//!
//! Pure models for F07 asset delivery and F08 storage/caching:
//! manifests, chunked range streaming plans, retry policy, and
//! a versioned bounded LRU cache index (OPFS/IndexedDB are the
//! caller's storage; this decides what stays). No network, no
//! filesystem, injected time everywhere.

use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssetKind {
    Scene,
    Mesh,
    Texture,
    Audio,
    Font,
    Caption,
    Manifest,
    Other,
}

impl AssetKind {
    /// Streaming priority: scene/manifest first, captions before
    /// decorative textures; lower = earlier.
    pub fn priority(self) -> u8 {
        match self {
            AssetKind::Manifest => 0,
            AssetKind::Scene => 1,
            AssetKind::Caption => 2,
            AssetKind::Mesh => 3,
            AssetKind::Font => 4,
            AssetKind::Audio => 5,
            AssetKind::Texture => 6,
            AssetKind::Other => 7,
        }
    }
    pub fn from_extension(path: &str) -> AssetKind {
        let lower = path.to_ascii_lowercase();
        let ext = lower.rsplit('.').next().unwrap_or("");
        match ext {
            "ron" | "json" if lower.contains("manifest") => AssetKind::Manifest,
            "ron" | "rmscript" => AssetKind::Scene,
            "gltf" | "glb" | "obj" => AssetKind::Mesh,
            "png" | "jpg" | "jpeg" | "webp" | "ktx2" | "basis" => AssetKind::Texture,
            "wav" | "mp3" | "ogg" | "opus" | "m4a" => AssetKind::Audio,
            "ttf" | "otf" | "woff" | "woff2" => AssetKind::Font,
            "vtt" | "srt" | "ass" => AssetKind::Caption,
            _ => AssetKind::Other,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssetEntry {
    pub path: String,
    pub kind: AssetKind,
    pub bytes: u64,
    /// Caller-computed content hash (hex); compared, not computed here.
    pub sha256_hex: Option<String>,
    pub required: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssetManifest {
    pub version: u32,
    pub assets: Vec<AssetEntry>,
}

impl AssetManifest {
    pub fn total_bytes(&self) -> u64 {
        self.assets.iter().map(|a| a.bytes).sum()
    }
    pub fn required_bytes(&self) -> u64 {
        self.assets
            .iter()
            .filter(|a| a.required)
            .map(|a| a.bytes)
            .sum()
    }
    /// Structural validation: duplicate/unsafe paths, bad hashes.
    pub fn validate(&self) -> Vec<String> {
        let mut errors = Vec::new();
        if self.version == 0 {
            errors.push("manifest version must be >= 1".into());
        }
        let mut seen = std::collections::BTreeSet::new();
        for a in &self.assets {
            if a.path.is_empty() || a.path.starts_with('/') || a.path.contains("..") {
                errors.push(format!("unsafe asset path: {}", a.path));
            }
            if !seen.insert(a.path.clone()) {
                errors.push(format!("duplicate asset path: {}", a.path));
            }
            if let Some(h) = &a.sha256_hex {
                if h.len() != 64 || !h.chars().all(|c| c.is_ascii_hexdigit()) {
                    errors.push(format!("bad sha256 for {}", a.path));
                }
            }
        }
        errors
    }
    /// Load order: priority, then required first, then path.
    pub fn load_order(&self) -> Vec<&AssetEntry> {
        let mut v: Vec<&AssetEntry> = self.assets.iter().collect();
        v.sort_by(|a, b| {
            a.kind
                .priority()
                .cmp(&b.kind.priority())
                .then(b.required.cmp(&a.required))
                .then(a.path.cmp(&b.path))
        });
        v
    }
    /// Assets whose hash differs from `have` (path -> hash) or
    /// are absent: the delta a returning visitor must fetch.
    pub fn delta<'a>(&'a self, have: &BTreeMap<String, String>) -> Vec<&'a AssetEntry> {
        self.assets
            .iter()
            .filter(|a| match (&a.sha256_hex, have.get(&a.path)) {
                (Some(want), Some(got)) => want != got,
                _ => true,
            })
            .collect()
    }
}

/// One HTTP range request in a streaming plan.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ByteRange {
    pub start: u64,
    pub end_inclusive: u64,
}

impl ByteRange {
    pub fn len(&self) -> u64 {
        self.end_inclusive.saturating_sub(self.start) + 1
    }
    pub fn is_empty(&self) -> bool {
        self.end_inclusive < self.start
    }
    pub fn header(&self) -> String {
        format!("bytes={}-{}", self.start, self.end_inclusive)
    }
}

/// Split `total` bytes into chunk ranges; resume from
/// `already_have` (contiguous prefix) without re-fetching it.
pub fn stream_plan(total: u64, chunk_bytes: u64, already_have: u64) -> Vec<ByteRange> {
    if total == 0 || already_have >= total {
        return vec![];
    }
    let chunk = chunk_bytes.max(1);
    let mut ranges = Vec::new();
    let mut start = already_have;
    while start < total {
        let end = (start + chunk - 1).min(total - 1);
        ranges.push(ByteRange {
            start,
            end_inclusive: end,
        });
        start = end + 1;
    }
    ranges
}

/// Progress tracker for one asset download (injected bytes).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DownloadProgress {
    pub total: u64,
    pub received: u64,
}

impl DownloadProgress {
    pub fn new(total: u64) -> DownloadProgress {
        DownloadProgress { total, received: 0 }
    }
    pub fn add(&mut self, n: u64) {
        self.received = (self.received + n).min(self.total.max(self.received));
        if self.total > 0 {
            self.received = self.received.min(self.total);
        }
    }
    pub fn fraction(&self) -> f32 {
        if self.total == 0 {
            1.0
        } else {
            self.received as f32 / self.total as f32
        }
    }
    pub fn complete(&self) -> bool {
        self.received >= self.total
    }
}

/// Retry classification + bounded exponential backoff (D10).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FetchFailure {
    Network,
    Timeout,
    Http5xx,
    Http429,
    Http4xx,
    HashMismatch,
    QuotaExceeded,
}

impl FetchFailure {
    pub fn retryable(self) -> bool {
        matches!(
            self,
            FetchFailure::Network
                | FetchFailure::Timeout
                | FetchFailure::Http5xx
                | FetchFailure::Http429
        )
    }
    pub fn code(self) -> &'static str {
        match self {
            FetchFailure::Network => "ASSET_NETWORK",
            FetchFailure::Timeout => "ASSET_TIMEOUT",
            FetchFailure::Http5xx => "ASSET_HTTP_5XX",
            FetchFailure::Http429 => "ASSET_RATE_LIMITED",
            FetchFailure::Http4xx => "ASSET_HTTP_4XX",
            FetchFailure::HashMismatch => "ASSET_HASH_MISMATCH",
            FetchFailure::QuotaExceeded => "ASSET_QUOTA",
        }
    }
}

/// Delay before retry `attempt` (0-based), capped; deterministic
/// jitter from `seed` so tests/replays are reproducible (D11).
pub fn retry_delay_ms(attempt: u32, base_ms: u64, cap_ms: u64, seed: u64) -> u64 {
    let exp = base_ms.saturating_mul(1u64 << attempt.min(20));
    let capped = exp.min(cap_ms.max(base_ms));
    let jitter = if capped > 0 {
        (seed.wrapping_mul(2_654_435_761) >> 16) % (capped / 4 + 1)
    } else {
        0
    };
    capped + jitter
}

pub fn should_retry(failure: FetchFailure, attempt: u32, max_attempts: u32) -> bool {
    failure.retryable() && attempt + 1 < max_attempts.max(1)
}

// ---- Versioned bounded cache index (F08) ----

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CacheEntry {
    pub key: String,
    pub bytes: u64,
    pub version: u32,
    pub stored_at_ms: u64,
    pub last_used_ms: u64,
    pub pinned: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EvictionPlan {
    pub evict_keys: Vec<String>,
    pub fits: bool,
    pub bytes_after: u64,
}

/// In-memory index model of an OPFS/IndexedDB cache: bounded,
/// LRU eviction, version invalidation, pinning for the active
/// scene. The caller performs the actual storage operations.
#[derive(Debug, Clone)]
pub struct CacheIndex {
    pub cap_bytes: u64,
    pub current_version: u32,
    entries: BTreeMap<String, CacheEntry>,
}

impl CacheIndex {
    pub fn new(cap_bytes: u64, current_version: u32) -> CacheIndex {
        CacheIndex {
            cap_bytes,
            current_version,
            entries: BTreeMap::new(),
        }
    }
    pub fn used_bytes(&self) -> u64 {
        self.entries.values().map(|e| e.bytes).sum()
    }
    pub fn len(&self) -> usize {
        self.entries.len()
    }
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
    /// Hit only when present AND stored under the current
    /// version; stale-version entries are misses (D20/D33).
    pub fn get(&mut self, key: &str, now_ms: u64) -> Option<&CacheEntry> {
        let entry = self.entries.get_mut(key)?;
        if entry.version != self.current_version {
            return None;
        }
        entry.last_used_ms = now_ms;
        Some(entry)
    }
    pub fn contains_fresh(&self, key: &str) -> bool {
        self.entries
            .get(key)
            .map(|e| e.version == self.current_version)
            .unwrap_or(false)
    }
    /// Plan eviction so `incoming` bytes fit. Evicts LRU
    /// unpinned entries first; pinned entries are never evicted,
    /// so `fits` can be false (caller must degrade, not crash).
    pub fn plan_insert(&self, key: &str, incoming: u64) -> EvictionPlan {
        let replaced = self.entries.get(key).map(|e| e.bytes).unwrap_or(0);
        let mut projected = self.used_bytes() - replaced + incoming;
        let mut evict = Vec::new();
        if projected > self.cap_bytes {
            let mut candidates: Vec<&CacheEntry> = self
                .entries
                .values()
                .filter(|e| !e.pinned && e.key != key)
                .collect();
            candidates.sort_by_key(|e| (e.last_used_ms, e.key.clone()));
            for c in candidates {
                if projected <= self.cap_bytes {
                    break;
                }
                projected -= c.bytes;
                evict.push(c.key.clone());
            }
        }
        EvictionPlan {
            fits: projected <= self.cap_bytes,
            evict_keys: evict,
            bytes_after: projected,
        }
    }
    /// Insert applying the eviction plan; returns evicted keys.
    /// Refuses (returns None) when it cannot fit even after
    /// evicting everything unpinned.
    pub fn insert(
        &mut self,
        key: &str,
        bytes: u64,
        now_ms: u64,
        pinned: bool,
    ) -> Option<Vec<String>> {
        let plan = self.plan_insert(key, bytes);
        if !plan.fits {
            return None;
        }
        for k in &plan.evict_keys {
            self.entries.remove(k);
        }
        self.entries.insert(
            key.to_string(),
            CacheEntry {
                key: key.to_string(),
                bytes,
                version: self.current_version,
                stored_at_ms: now_ms,
                last_used_ms: now_ms,
                pinned,
            },
        );
        Some(plan.evict_keys)
    }
    /// Drop every entry not at `new_version`; returns count.
    pub fn invalidate_to_version(&mut self, new_version: u32) -> usize {
        self.current_version = new_version;
        let before = self.entries.len();
        self.entries.retain(|_, e| e.version == new_version);
        before - self.entries.len()
    }
    /// Entries older than `max_age_ms` (retention, D44).
    pub fn expired_keys(&self, now_ms: u64, max_age_ms: u64) -> Vec<String> {
        self.entries
            .values()
            .filter(|e| !e.pinned && now_ms.saturating_sub(e.stored_at_ms) > max_age_ms)
            .map(|e| e.key.clone())
            .collect()
    }
    pub fn remove(&mut self, key: &str) -> bool {
        self.entries.remove(key).is_some()
    }
    pub fn clear_unpinned(&mut self) -> usize {
        let before = self.entries.len();
        self.entries.retain(|_, e| e.pinned);
        before - self.entries.len()
    }
}

/// Storage backend choice model (F08): OPFS for large blobs,
/// IndexedDB for structured/small, memory-only fallback.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StorageBackend {
    Opfs,
    IndexedDb,
    MemoryOnly,
}

pub fn choose_storage(opfs: bool, indexed_db: bool, largest_asset_bytes: u64) -> StorageBackend {
    if opfs && largest_asset_bytes >= 1_048_576 {
        StorageBackend::Opfs
    } else if indexed_db {
        StorageBackend::IndexedDb
    } else if opfs {
        StorageBackend::Opfs
    } else {
        StorageBackend::MemoryOnly
    }
}

/// Quota headroom: keep at least `reserve_fraction` free.
pub fn quota_admits(used: u64, quota: u64, incoming: u64, reserve_fraction: f32) -> bool {
    if quota == 0 {
        return false;
    }
    let reserve = (quota as f64 * reserve_fraction.clamp(0.0, 0.9) as f64) as u64;
    used + incoming + reserve <= quota
}

#[cfg(test)]
mod tests {
    use super::*;

    fn manifest() -> AssetManifest {
        AssetManifest {
            version: 1,
            assets: vec![
                AssetEntry {
                    path: "tex/hero.png".into(),
                    kind: AssetKind::Texture,
                    bytes: 500,
                    sha256_hex: Some("a".repeat(64)),
                    required: false,
                },
                AssetEntry {
                    path: "scene.ron".into(),
                    kind: AssetKind::Scene,
                    bytes: 100,
                    sha256_hex: Some("b".repeat(64)),
                    required: true,
                },
                AssetEntry {
                    path: "cap/en.vtt".into(),
                    kind: AssetKind::Caption,
                    bytes: 10,
                    sha256_hex: None,
                    required: true,
                },
            ],
        }
    }

    #[test]
    fn manifest_validate_and_order() {
        let m = manifest();
        assert!(m.validate().is_empty());
        assert_eq!(m.total_bytes(), 610);
        assert_eq!(m.required_bytes(), 110);
        let order: Vec<&str> = m.load_order().iter().map(|a| a.path.as_str()).collect();
        assert_eq!(order, vec!["scene.ron", "cap/en.vtt", "tex/hero.png"]);
        let mut bad = manifest();
        bad.assets.push(bad.assets[0].clone());
        bad.assets[0].path = "../evil.png".into();
        assert_eq!(bad.validate().len(), 2);
    }

    #[test]
    fn manifest_delta_by_hash() {
        let m = manifest();
        let mut have = BTreeMap::new();
        have.insert("scene.ron".to_string(), "b".repeat(64));
        have.insert("tex/hero.png".to_string(), "c".repeat(64));
        let delta: Vec<&str> = m.delta(&have).iter().map(|a| a.path.as_str()).collect();
        assert_eq!(delta, vec!["tex/hero.png", "cap/en.vtt"]);
    }

    #[test]
    fn kind_from_extension() {
        assert_eq!(AssetKind::from_extension("a/b.GLb"), AssetKind::Mesh);
        assert_eq!(
            AssetKind::from_extension("manifest.json"),
            AssetKind::Manifest
        );
        assert_eq!(AssetKind::from_extension("x.woff2"), AssetKind::Font);
        assert_eq!(AssetKind::from_extension("x.bin"), AssetKind::Other);
    }

    #[test]
    fn stream_plan_chunks_and_resume() {
        let plan = stream_plan(1000, 256, 0);
        assert_eq!(plan.len(), 4);
        assert_eq!(
            plan[3],
            ByteRange {
                start: 768,
                end_inclusive: 999
            }
        );
        assert_eq!(plan[0].header(), "bytes=0-255");
        assert_eq!(stream_plan(1000, 256, 1000).len(), 0);
        assert_eq!(stream_plan(1000, 256, 900)[0].start, 900);
        assert_eq!(stream_plan(0, 256, 0).len(), 0);
    }

    #[test]
    fn progress_clamps_and_completes() {
        let mut p = DownloadProgress::new(100);
        p.add(40);
        assert_eq!(p.fraction(), 0.4);
        p.add(1000);
        assert!(p.complete());
        assert_eq!(p.received, 100);
    }

    #[test]
    fn retry_policy_bounded_deterministic() {
        assert!(should_retry(FetchFailure::Network, 0, 3));
        assert!(!should_retry(FetchFailure::Http4xx, 0, 3));
        assert!(!should_retry(FetchFailure::Network, 2, 3));
        assert_eq!(
            retry_delay_ms(1, 100, 1000, 42),
            retry_delay_ms(1, 100, 1000, 42)
        );
        assert!(retry_delay_ms(30, 100, 1000, 1) <= 1250);
        assert_eq!(FetchFailure::HashMismatch.code(), "ASSET_HASH_MISMATCH");
    }

    #[test]
    fn cache_lru_eviction_and_pinning() {
        let mut c = CacheIndex::new(1000, 1);
        assert!(c.insert("a", 400, 1, false).is_some());
        assert!(c.insert("b", 400, 2, false).is_some());
        assert!(c.get("a", 10).is_some()); // a now most-recent
        let evicted = c.insert("c", 400, 11, false).unwrap();
        assert_eq!(evicted, vec!["b".to_string()]);
        assert!(c.contains_fresh("a") && c.contains_fresh("c"));
        // Pinned entries block insertion rather than being evicted.
        let mut p = CacheIndex::new(500, 1);
        p.insert("scene", 500, 1, true);
        assert!(p.insert("tex", 100, 2, false).is_none());
        assert!(p.contains_fresh("scene"));
    }

    #[test]
    fn cache_version_invalidation_and_expiry() {
        let mut c = CacheIndex::new(10_000, 1);
        c.insert("a", 10, 0, false);
        c.insert("b", 10, 0, true);
        assert_eq!(c.invalidate_to_version(2), 2);
        assert!(!c.contains_fresh("a"));
        c.insert("d", 10, 0, false);
        assert_eq!(c.expired_keys(10_000, 5_000), vec!["d".to_string()]);
        assert_eq!(c.clear_unpinned(), 1);
        assert!(c.is_empty());
    }

    #[test]
    fn storage_and_quota_choice() {
        assert_eq!(choose_storage(true, true, 5_000_000), StorageBackend::Opfs);
        assert_eq!(choose_storage(true, true, 100), StorageBackend::IndexedDb);
        assert_eq!(
            choose_storage(false, false, 100),
            StorageBackend::MemoryOnly
        );
        assert!(quota_admits(100, 1000, 100, 0.1));
        assert!(!quota_admits(900, 1000, 100, 0.1));
        assert!(!quota_admits(0, 0, 1, 0.0));
    }
}
