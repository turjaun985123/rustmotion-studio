//! Write-only domain C runtime: D12 performance budgets (the 18
//! workstreams Phase G did not count), D13 memory budgets (15),
//! D23 table-only goldens (8), D32 distributed workers, D33
//! cache/streaming, D34 low-resource fallback (17) and D35
//! quality tiers (18) for C01..C20.
//!
//! Honesty gates in code: software samples can never satisfy
//! C19/C20 hardware D12, and a table golden stays `Pending`
//! until a named reviewer approves an image hash from a
//! `hardware:` environment. No perf number is claimed here;
//! samples are supplied by the integrator's measured runs.

use std::collections::BTreeMap;

/// (code, budget_ms, budget_mib, hardware_perf, table_golden).
/// Mirrors `rm_core::write_c_catalog`; duplicated so this module
/// compiles even if wired before the core catalog.
pub const WRITE_C_RUNTIME_WS: [(&str, f64, u64, bool, bool); 20] = [
    ("C01", 1.0, 64, false, false),
    ("C02", 0.5, 32, false, false),
    ("C03", 4.0, 512, false, false),
    ("C04", 2.0, 128, false, false),
    ("C05", 3.0, 1024, false, false),
    ("C06", 2.0, 256, false, false),
    ("C07", 3.0, 256, false, true),
    ("C08", 0.5, 16, false, false),
    ("C09", 1.5, 128, false, false),
    ("C10", 1.5, 256, false, false),
    ("C11", 1.0, 512, false, false),
    ("C12", 8.0, 1024, false, true),
    ("C13", 12.0, 512, false, true),
    ("C14", 4.0, 512, false, true),
    ("C15", 1.0, 64, false, false),
    ("C16", 3.0, 256, false, false),
    ("C17", 4.0, 512, false, true),
    ("C18", 1.0, 64, false, true),
    ("C19", 16.7, 2048, true, true),
    ("C20", 16.7, 1024, true, true),
];

pub fn write_c_runtime_ws(code: &str) -> Option<(&'static str, f64, u64, bool, bool)> {
    WRITE_C_RUNTIME_WS.iter().copied().find(|w| w.0 == code)
}

// ---- D12 performance budget -----------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WriteCSampleKind {
    /// CI software rendering (llvmpipe class). Never GPU proof.
    Software,
    /// Real GPU / real browser on named hardware.
    Hardware,
}

#[derive(Debug, Clone, PartialEq)]
pub struct WriteCPerfReport {
    pub ws: &'static str,
    pub budget_ms: f64,
    pub p95_ms: f64,
    pub samples: usize,
    pub verdict: WriteCPerfVerdict,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WriteCPerfVerdict {
    Pass,
    Fail,
    /// Not countable: wrong sample kind or too few samples.
    NotCountable(&'static str),
}

pub fn write_c_p95(samples: &[f64]) -> Option<f64> {
    let mut sorted: Vec<f64> = samples
        .iter()
        .copied()
        .filter(|s| s.is_finite() && *s >= 0.0)
        .collect();
    if sorted.is_empty() {
        return None;
    }
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let idx = ((sorted.len() as f64) * 0.95).ceil() as usize;
    sorted
        .get(idx.saturating_sub(1).min(sorted.len() - 1))
        .copied()
}

/// Judge measured samples against the workstream budget.
/// Requires >= 30 measured samples (warmup excluded by caller)
/// and, for C19/C20, hardware provenance.
pub fn write_c_judge_perf(
    code: &str,
    samples_ms: &[f64],
    kind: WriteCSampleKind,
    provenance: &str,
) -> Option<WriteCPerfReport> {
    let (ws, budget_ms, _, hardware, _) = write_c_runtime_ws(code)?;
    let p95 = write_c_p95(samples_ms).unwrap_or(f64::INFINITY);
    let verdict = if samples_ms.len() < 30 {
        WriteCPerfVerdict::NotCountable("fewer than 30 measured samples")
    } else if provenance.trim().is_empty() {
        WriteCPerfVerdict::NotCountable("missing provenance (machine/commit)")
    } else if hardware && kind != WriteCSampleKind::Hardware {
        WriteCPerfVerdict::NotCountable("hardware workstream: software sample rejected")
    } else if p95 <= budget_ms {
        WriteCPerfVerdict::Pass
    } else {
        WriteCPerfVerdict::Fail
    };
    Some(WriteCPerfReport {
        ws,
        budget_ms,
        p95_ms: p95,
        samples: samples_ms.len(),
        verdict,
    })
}

// ---- D13 memory budget ----------------------------------------

/// Bounded allocation tracker with LRU eviction. Allocation
/// beyond budget evicts least-recently-used entries; a single
/// allocation larger than the whole budget is rejected.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WriteCMemory {
    pub budget_bytes: u64,
    pub used_bytes: u64,
    pub evictions: u64,
    entries: BTreeMap<String, (u64, u64)>, // key -> (bytes, last_use tick)
    tick: u64,
}

impl WriteCMemory {
    pub fn for_ws(code: &str) -> Option<Self> {
        let (_, _, mib, _, _) = write_c_runtime_ws(code)?;
        Some(Self {
            budget_bytes: mib * 1024 * 1024,
            used_bytes: 0,
            evictions: 0,
            entries: BTreeMap::new(),
            tick: 0,
        })
    }
    pub fn allocate(&mut self, key: &str, bytes: u64) -> Result<Vec<String>, String> {
        if bytes > self.budget_bytes {
            return Err(format!(
                "allocation {bytes} exceeds budget {}",
                self.budget_bytes
            ));
        }
        if let Some((old, _)) = self.entries.remove(key) {
            self.used_bytes -= old;
        }
        let mut evicted = Vec::new();
        while self.used_bytes + bytes > self.budget_bytes {
            let lru = self
                .entries
                .iter()
                .min_by_key(|(_, (_, tick))| *tick)
                .map(|(k, (b, _))| (k.clone(), *b));
            match lru {
                Some((k, b)) => {
                    self.entries.remove(&k);
                    self.used_bytes -= b;
                    self.evictions += 1;
                    evicted.push(k);
                }
                None => break,
            }
        }
        self.tick += 1;
        self.entries.insert(key.to_string(), (bytes, self.tick));
        self.used_bytes += bytes;
        Ok(evicted)
    }
    pub fn touch(&mut self, key: &str) -> bool {
        self.tick += 1;
        match self.entries.get_mut(key) {
            Some((_, tick)) => {
                *tick = self.tick;
                true
            }
            None => false,
        }
    }
    pub fn free(&mut self, key: &str) -> bool {
        match self.entries.remove(key) {
            Some((bytes, _)) => {
                self.used_bytes -= bytes;
                true
            }
            None => false,
        }
    }
}

// ---- D23 table-only golden judge ------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WriteCTableGolden {
    pub ws: &'static str,
    pub table_hash: u64,
    pub image_hash: Option<u64>,
    pub reviewer: Option<String>,
    pub environment: String,
    /// Hash the approval was bound to; must equal `table_hash`.
    pub approved_table_hash: Option<u64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WriteCGoldenVerdict {
    /// Countable: image judged by a named reviewer on hardware.
    Approved,
    /// Table recorded; human/hardware verdict still owed.
    Pending(&'static str),
}

pub fn write_c_judge_table_golden(g: &WriteCTableGolden) -> WriteCGoldenVerdict {
    if g.table_hash == 0 {
        return WriteCGoldenVerdict::Pending("no table hash recorded");
    }
    match g.image_hash {
        None => return WriteCGoldenVerdict::Pending("no image golden captured"),
        Some(h) if h == g.table_hash => {
            return WriteCGoldenVerdict::Pending("image hash must differ from table hash")
        }
        _ => {}
    }
    if g.reviewer.as_deref().is_none_or(|r| r.trim().is_empty()) {
        return WriteCGoldenVerdict::Pending("no named reviewer");
    }
    if !g.environment.starts_with("hardware:") {
        return WriteCGoldenVerdict::Pending("environment is not hardware:");
    }
    if g.approved_table_hash != Some(g.table_hash) {
        return WriteCGoldenVerdict::Pending("approval not bound to this table hash");
    }
    WriteCGoldenVerdict::Approved
}

// ---- D32 distributed worker surface ---------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WriteCChunk {
    pub ws: &'static str,
    pub index: usize,
    pub start: u64,
    pub count: u64,
    pub attempt: u32,
}

/// Split `total` units (frames/items) into bounded chunks.
pub fn write_c_chunk_plan(code: &str, total: u64, max_per_chunk: u64) -> Vec<WriteCChunk> {
    let ws = match write_c_runtime_ws(code) {
        Some(w) => w.0,
        None => return Vec::new(),
    };
    if total == 0 || max_per_chunk == 0 {
        return Vec::new();
    }
    let mut chunks = Vec::new();
    let mut start = 0u64;
    while start < total {
        let count = max_per_chunk.min(total - start);
        chunks.push(WriteCChunk {
            ws,
            index: chunks.len(),
            start,
            count,
            attempt: 0,
        });
        start += count;
    }
    chunks
}

/// Retry policy: exponential backoff, hard attempt cap, and a
/// chunk is only done when its artifact hash verifies.
pub fn write_c_retry_delay_ms(attempt: u32) -> Option<u64> {
    if attempt >= 5 {
        None
    } else {
        Some(250u64 << attempt)
    }
}

pub fn write_c_verify_artifact(expected_hash: u64, bytes: &[u8]) -> bool {
    if expected_hash == 0 || bytes.is_empty() {
        return false;
    }
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in bytes {
        h ^= u64::from(*b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h == expected_hash
}

// ---- D33 cache and streaming ----------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WriteCCache {
    pub capacity: usize,
    pub version: u64,
    entries: BTreeMap<String, (u64, u64)>, // key -> (value_hash, version)
    pub hits: u64,
    pub misses: u64,
}

impl WriteCCache {
    pub fn new(capacity: usize) -> Self {
        Self {
            capacity,
            version: 1,
            entries: BTreeMap::new(),
            hits: 0,
            misses: 0,
        }
    }
    pub fn get(&mut self, key: &str) -> Option<u64> {
        match self.entries.get(key) {
            Some((hash, version)) if *version == self.version => {
                self.hits += 1;
                Some(*hash)
            }
            _ => {
                self.misses += 1;
                None
            }
        }
    }
    pub fn put(&mut self, key: &str, hash: u64) {
        if self.entries.len() >= self.capacity && !self.entries.contains_key(key) {
            if let Some(first) = self.entries.keys().next().cloned() {
                self.entries.remove(&first);
            }
        }
        self.entries.insert(key.to_string(), (hash, self.version));
    }
    /// Version bump invalidates everything lazily (stale entries
    /// miss on read) without an O(n) clear.
    pub fn invalidate(&mut self) {
        self.version += 1;
    }
}

/// Bounded streaming window over `total` items: at most `window`
/// in flight, in order, no unbounded buffering.
pub fn write_c_stream_window(total: u64, window: u64, delivered: u64) -> (u64, u64) {
    let start = delivered.min(total);
    let end = (start + window).min(total);
    (start, end)
}

// ---- D34 low-resource fallback --------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WriteCFallback {
    pub ws: &'static str,
    pub tier: &'static str,
    pub losses: Vec<&'static str>,
    pub scale: &'static str,
}

/// Named-loss fallback for every workstream (Phase F counted
/// only C12/C13/C19; this writes the other 17 the same way).
pub fn write_c_fallback(code: &str) -> Option<WriteCFallback> {
    let (ws, _, _, _, _) = write_c_runtime_ws(code)?;
    let (tier, losses, scale): (&str, Vec<&str>, &str) = match ws {
        "C01" => ("cpu", vec!["prefab variants flattened"], "n/a"),
        "C02" => ("cpu", vec!["world matrices baked per frame"], "n/a"),
        "C03" => (
            "webgl2",
            vec!["tangents recomputed, morph targets capped at 4"],
            "lod+1",
        ),
        "C04" => (
            "webgl2",
            vec!["clearcoat lobe off, variant count capped"],
            "n/a",
        ),
        "C05" => (
            "webgl2",
            vec!["anisotropy 4x, BC7->ETC2/ASTC by device"],
            "mip+1",
        ),
        "C06" => (
            "webgl2",
            vec!["area lights approximated as spots, probe count halved"],
            "n/a",
        ),
        "C07" => (
            "webgl2",
            vec!["PCSS off, cascades 4->2, shadow map half-res"],
            "0.5x",
        ),
        "C08" => ("cpu", vec!["DOF preview off"], "n/a"),
        "C09" => (
            "cpu",
            vec!["occlusion queries off, frustum+distance only"],
            "n/a",
        ),
        "C10" => (
            "webgl2",
            vec!["indirect draw off, per-batch draws"],
            "instance cap halved",
        ),
        "C11" => (
            "webgl2",
            vec!["transient aliasing off, passes fused"],
            "n/a",
        ),
        "C12" => (
            "webgl2",
            vec!["compute passes to fragment, storage buffers capped"],
            "0.75x",
        ),
        "C13" => ("cpu", vec!["software rasterizer, flat materials"], "0.5x"),
        "C14" => (
            "webgl2",
            vec!["SSR/SSAO off, bloom half-res, DOF taps halved"],
            "0.75x",
        ),
        "C15" => (
            "cpu",
            vec!["LUT 32^3, gamut clamp instead of soft-clamp"],
            "n/a",
        ),
        "C16" => ("cpu", vec!["particle cap 10k, trails shortened"], "n/a"),
        "C17" => ("webgl2", vec!["splat layers 8->4, terrain lod+1"], "lod+1"),
        "C18" => (
            "cpu",
            vec!["glyph atlas 1024, no subpixel positioning"],
            "n/a",
        ),
        "C19" => (
            "cpu",
            vec!["timestamp queries off, budget from CPU timers"],
            "n/a",
        ),
        _ => (
            "cpu",
            vec!["backend matrix reduced to native+webgl2"],
            "n/a",
        ),
    };
    Some(WriteCFallback {
        ws,
        tier,
        losses,
        scale,
    })
}

// ---- D35 quality tiers ----------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum WriteCQuality {
    Preview,
    Review,
    Final,
    Archival,
}

#[derive(Debug, Clone, PartialEq)]
pub struct WriteCQualitySettings {
    pub tier: WriteCQuality,
    pub resolution_scale: f64,
    pub samples: u32,
    pub shadow_map: u32,
    pub budget_multiplier: f64,
}

pub fn write_c_quality(tier: WriteCQuality) -> WriteCQualitySettings {
    match tier {
        WriteCQuality::Preview => WriteCQualitySettings {
            tier,
            resolution_scale: 0.5,
            samples: 1,
            shadow_map: 512,
            budget_multiplier: 0.25,
        },
        WriteCQuality::Review => WriteCQualitySettings {
            tier,
            resolution_scale: 0.75,
            samples: 2,
            shadow_map: 1024,
            budget_multiplier: 0.6,
        },
        WriteCQuality::Final => WriteCQualitySettings {
            tier,
            resolution_scale: 1.0,
            samples: 4,
            shadow_map: 2048,
            budget_multiplier: 1.0,
        },
        WriteCQuality::Archival => WriteCQualitySettings {
            tier,
            resolution_scale: 2.0,
            samples: 16,
            shadow_map: 4096,
            budget_multiplier: 4.0,
        },
    }
}

/// Tiers must be monotonic: a higher tier never renders cheaper
/// than a lower one, and Final is the budget reference (1.0x).
pub fn write_c_quality_monotonic() -> bool {
    let tiers = [
        WriteCQuality::Preview,
        WriteCQuality::Review,
        WriteCQuality::Final,
        WriteCQuality::Archival,
    ];
    tiers.windows(2).all(|w| {
        let (a, b) = (write_c_quality(w[0]), write_c_quality(w[1]));
        b.resolution_scale >= a.resolution_scale
            && b.samples >= a.samples
            && b.shadow_map >= a.shadow_map
            && b.budget_multiplier > a.budget_multiplier
    }) && (write_c_quality(WriteCQuality::Final).budget_multiplier - 1.0).abs() < f64::EPSILON
}

/// Effective D12 budget for a workstream at a quality tier.
pub fn write_c_tier_budget_ms(code: &str, tier: WriteCQuality) -> Option<f64> {
    let (_, budget, _, _, _) = write_c_runtime_ws(code)?;
    Some(budget * write_c_quality(tier).budget_multiplier)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn perf_judge_pass_fail_and_hardware_gate() {
        let fast = vec![0.5f64; 60];
        let r =
            write_c_judge_perf("C07", &fast, WriteCSampleKind::Software, "ci commit abc").unwrap();
        assert_eq!(r.verdict, WriteCPerfVerdict::Pass);
        let slow = vec![9.0f64; 60];
        assert_eq!(
            write_c_judge_perf("C07", &slow, WriteCSampleKind::Software, "ci")
                .unwrap()
                .verdict,
            WriteCPerfVerdict::Fail
        );
        // C19 software sample can never count, however fast.
        assert!(matches!(
            write_c_judge_perf("C19", &fast, WriteCSampleKind::Software, "ci")
                .unwrap()
                .verdict,
            WriteCPerfVerdict::NotCountable(_)
        ));
        assert_eq!(
            write_c_judge_perf("C19", &fast, WriteCSampleKind::Hardware, "hardware: vega7")
                .unwrap()
                .verdict,
            WriteCPerfVerdict::Pass
        );
        assert!(matches!(
            write_c_judge_perf("C07", &[0.1; 5], WriteCSampleKind::Software, "ci")
                .unwrap()
                .verdict,
            WriteCPerfVerdict::NotCountable(_)
        ));
        assert!(write_c_judge_perf("C99", &fast, WriteCSampleKind::Software, "ci").is_none());
    }

    #[test]
    fn p95_is_order_statistic_not_mean() {
        let mut samples = vec![1.0f64; 95];
        samples.extend([100.0; 5]);
        assert_eq!(write_c_p95(&samples), Some(1.0));
        assert_eq!(write_c_p95(&[]), None);
    }

    #[test]
    fn memory_budget_evicts_lru_and_rejects_oversize() {
        let mut mem = WriteCMemory::for_ws("C08").unwrap(); // 16 MiB
        let mib = 1024 * 1024;
        mem.allocate("a", 8 * mib).unwrap();
        mem.allocate("b", 8 * mib).unwrap();
        assert!(mem.touch("a"));
        let evicted = mem.allocate("c", 8 * mib).unwrap();
        assert_eq!(evicted, vec!["b".to_string()]);
        assert!(mem.used_bytes <= mem.budget_bytes);
        assert!(mem.allocate("huge", 17 * mib).is_err());
        assert!(mem.free("a"));
        assert!(!mem.free("a"));
    }

    #[test]
    fn table_golden_pending_until_human_hardware_verdict() {
        let mut g = WriteCTableGolden {
            ws: "C07",
            table_hash: 111,
            image_hash: None,
            reviewer: None,
            environment: "ci-software".into(),
            approved_table_hash: None,
        };
        assert!(matches!(
            write_c_judge_table_golden(&g),
            WriteCGoldenVerdict::Pending(_)
        ));
        g.image_hash = Some(222);
        g.reviewer = Some("named-reviewer".into());
        assert!(matches!(
            write_c_judge_table_golden(&g),
            WriteCGoldenVerdict::Pending(_)
        ));
        g.environment = "hardware: vega7".into();
        g.approved_table_hash = Some(999);
        assert!(matches!(
            write_c_judge_table_golden(&g),
            WriteCGoldenVerdict::Pending(_)
        ));
        g.approved_table_hash = Some(111);
        assert_eq!(
            write_c_judge_table_golden(&g),
            WriteCGoldenVerdict::Approved
        );
    }

    #[test]
    fn chunks_retries_and_artifact_verification() {
        let chunks = write_c_chunk_plan("C03", 250, 100);
        assert_eq!(chunks.len(), 3);
        assert_eq!(chunks[2].count, 50);
        assert!(write_c_chunk_plan("C99", 10, 5).is_empty());
        assert_eq!(write_c_retry_delay_ms(0), Some(250));
        assert_eq!(write_c_retry_delay_ms(4), Some(4000));
        assert_eq!(write_c_retry_delay_ms(5), None);
        assert!(!write_c_verify_artifact(0, b"x"));
        assert!(!write_c_verify_artifact(123, b""));
    }

    #[test]
    fn cache_invalidation_and_stream_window_bounded() {
        let mut cache = WriteCCache::new(2);
        cache.put("a", 1);
        assert_eq!(cache.get("a"), Some(1));
        cache.invalidate();
        assert_eq!(cache.get("a"), None);
        assert_eq!((cache.hits, cache.misses), (1, 1));
        assert_eq!(write_c_stream_window(100, 10, 95), (95, 100));
        assert_eq!(write_c_stream_window(100, 10, 200), (100, 100));
    }

    #[test]
    fn fallback_and_quality_for_all_workstreams() {
        for (code, _, _, _, _) in WRITE_C_RUNTIME_WS {
            let fb = write_c_fallback(code).unwrap();
            assert!(!fb.losses.is_empty(), "{code} fallback must name losses");
            assert!(write_c_tier_budget_ms(code, WriteCQuality::Final).is_some());
        }
        assert!(write_c_quality_monotonic());
        let preview = write_c_tier_budget_ms("C14", WriteCQuality::Preview).unwrap();
        let archival = write_c_tier_budget_ms("C14", WriteCQuality::Archival).unwrap();
        assert!(preview < archival);
    }
}
