//! Phase D deepening — Harden-phase engines: D31 native runtime,
//! D32 distributed workers, D33 cache/streaming, D34 low-resource
//! fallback, D35 quality tiers, D36 opt-in telemetry, D37 cost
//! controls, D38 approval gates, D39 backup/recovery,
//! D40 concurrency. Decision models over injected values:
//! no socket, thread, filesystem, GPU or device is touched,
//! and no measured number is claimed.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::deep_catalog::{fnv1a, profile_for, verdict, DeepVerdict, Workstream};
use crate::deep_runtime::ByteLru;

// ---- D31: native runtime surface ----

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum NativeTier {
    /// Full desktop/headless with GPU assumed present.
    Gpu,
    /// CPU/software path, explicit quality loss.
    Software,
    /// Headless batch, no display assumed.
    Headless,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NativeSpec {
    pub tier: NativeTier,
    pub os: String,
    pub arch: String,
    pub gpu_assumed: bool,
    pub fallback: Option<NativeTier>,
    pub quality_loss: String,
}

pub fn check_native(ws: &Workstream, spec: &NativeSpec) -> DeepVerdict {
    let mut issues = Vec::new();
    if !matches!(spec.os.as_str(), "linux" | "macos" | "windows") {
        issues.push(format!("unsupported_os:{}", spec.os));
    }
    if !matches!(spec.arch.as_str(), "x86_64" | "aarch64") {
        issues.push(format!("unsupported_arch:{}", spec.arch));
    }
    if spec.tier == NativeTier::Gpu && !spec.gpu_assumed {
        issues.push("gpu_tier_without_gpu_assumption".to_string());
    }
    if spec.tier == NativeTier::Gpu && spec.fallback.is_none() {
        issues.push("gpu_tier_without_fallback".to_string());
    }
    if spec.tier == NativeTier::Software && spec.quality_loss.trim().is_empty() {
        issues.push("software_tier_without_stated_loss".to_string());
    }
    if spec.tier == NativeTier::Headless && spec.gpu_assumed {
        issues.push("headless_assumes_gpu".to_string());
    }
    verdict(ws, 31, issues)
}

pub fn canonical_native(ws: &Workstream) -> NativeSpec {
    let _ = ws;
    NativeSpec {
        tier: NativeTier::Gpu,
        os: "linux".to_string(),
        arch: "x86_64".to_string(),
        gpu_assumed: true,
        fallback: Some(NativeTier::Software),
        quality_loss: "software path drops post effects".to_string(),
    }
}

// ---- D32: distributed worker surface ----

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChunkLease {
    pub chunk_id: String,
    pub worker: String,
    pub lease_expires_tick: u64,
    pub attempt: u32,
    pub artifact_hash: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DistributedPlan {
    pub chunks: Vec<ChunkLease>,
    pub now_tick: u64,
    pub max_attempts: u32,
}

pub fn check_distributed(ws: &Workstream, plan: &DistributedPlan) -> DeepVerdict {
    let p = profile_for(ws);
    let mut issues = Vec::new();
    if plan.chunks.is_empty() {
        issues.push("no_chunks".to_string());
    }
    if plan.max_attempts == 0 || plan.max_attempts > 10 {
        issues.push("bad_max_attempts".to_string());
    }
    let workers: BTreeSet<&str> = plan.chunks.iter().map(|c| c.worker.as_str()).collect();
    if workers.len() > p.max_concurrency as usize {
        issues.push("over_worker_concurrency".to_string());
    }
    let mut seen = BTreeSet::new();
    for c in &plan.chunks {
        if !seen.insert(c.chunk_id.clone()) {
            issues.push(format!("duplicate_chunk:{}", c.chunk_id));
        }
        if c.attempt > plan.max_attempts {
            issues.push(format!("attempts_exhausted:{}", c.chunk_id));
        }
        // A completed chunk must carry a verifiable artifact hash;
        // an expired lease without one must be reclaimed, not lost.
        if c.artifact_hash == Some(0) {
            issues.push(format!("zero_artifact_hash:{}", c.chunk_id));
        }
        if c.lease_expires_tick <= plan.now_tick && c.artifact_hash.is_none() && c.attempt == 0 {
            issues.push(format!("expired_unattempted_lease:{}", c.chunk_id));
        }
    }
    verdict(ws, 32, issues)
}

pub fn canonical_distributed(ws: &Workstream) -> DistributedPlan {
    DistributedPlan {
        chunks: vec![
            ChunkLease {
                chunk_id: format!("{}-chunk-0", ws.code().to_lowercase()),
                worker: "worker-1".into(),
                lease_expires_tick: 100,
                attempt: 1,
                artifact_hash: Some(fnv1a(b"chunk-0")),
            },
            ChunkLease {
                chunk_id: format!("{}-chunk-1", ws.code().to_lowercase()),
                worker: "worker-1".into(),
                lease_expires_tick: 100,
                attempt: 1,
                artifact_hash: None,
            },
        ],
        now_tick: 10,
        max_attempts: 3,
    }
}

/// Deterministic chunk partition of `total` units into at most
/// `workers` contiguous ranges (remainder to earliest chunks).
pub fn partition(total: u64, workers: u32) -> Vec<(u64, u64)> {
    if total == 0 || workers == 0 {
        return Vec::new();
    }
    let n = u64::from(workers).min(total);
    let base = total / n;
    let rem = total % n;
    let mut out = Vec::new();
    let mut start = 0u64;
    for i in 0..n {
        let len = base + u64::from(i < rem);
        out.push((start, start + len));
        start += len;
    }
    out
}

// ---- D33: cache and streaming ----

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CacheSpec {
    pub capacity_bytes: u64,
    pub ttl_ticks: u64,
    pub invalidation_key: String,
    pub stream_chunk_bytes: u64,
    pub max_in_flight: u32,
}

pub fn check_cache(ws: &Workstream, spec: &CacheSpec, cache: &ByteLru) -> DeepVerdict {
    let p = profile_for(ws);
    let mut issues = Vec::new();
    if spec.capacity_bytes == 0 || spec.capacity_bytes > p.cache_budget_bytes {
        issues.push("cache_capacity_out_of_budget".to_string());
    }
    if cache.capacity_bytes != spec.capacity_bytes {
        issues.push("cache_capacity_mismatch".to_string());
    }
    if cache.used() > spec.capacity_bytes {
        issues.push("cache_over_capacity".to_string());
    }
    if spec.ttl_ticks == 0 {
        issues.push("zero_ttl".to_string());
    }
    if spec.invalidation_key.trim().is_empty() {
        issues.push("no_invalidation_key".to_string());
    }
    if spec.stream_chunk_bytes == 0 || spec.stream_chunk_bytes > spec.capacity_bytes {
        issues.push("bad_stream_chunk".to_string());
    }
    if spec.max_in_flight == 0 || spec.max_in_flight > p.max_concurrency {
        issues.push("bad_max_in_flight".to_string());
    }
    verdict(ws, 33, issues)
}

pub fn canonical_cache(ws: &Workstream) -> (CacheSpec, ByteLru) {
    let cap = profile_for(ws).cache_budget_bytes / 2;
    let spec = CacheSpec {
        capacity_bytes: cap,
        ttl_ticks: 3600,
        invalidation_key: format!("{}-v1", ws.code().to_lowercase()),
        stream_chunk_bytes: 64 << 10,
        max_in_flight: 2,
    };
    let mut cache = ByteLru::new(cap);
    cache.insert("entry", 1024);
    (spec, cache)
}

// ---- D34: low-resource fallback ----

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FallbackSpec {
    pub trigger_memory_bytes: u64,
    pub trigger_perf_us: u64,
    pub losses: Vec<String>,
    pub preserves_correctness: bool,
}

pub fn check_fallback(ws: &Workstream, spec: &FallbackSpec) -> DeepVerdict {
    let p = profile_for(ws);
    let mut issues = Vec::new();
    if spec.trigger_memory_bytes == 0 || spec.trigger_memory_bytes > p.memory_budget_bytes {
        issues.push("bad_memory_trigger".to_string());
    }
    if spec.trigger_perf_us == 0 {
        issues.push("bad_perf_trigger".to_string());
    }
    if spec.losses.is_empty() || spec.losses.iter().any(|l| l.trim().is_empty()) {
        issues.push("unstated_quality_loss".to_string());
    }
    if !spec.preserves_correctness {
        issues.push("fallback_breaks_correctness".to_string());
    }
    verdict(ws, 34, issues)
}

pub fn canonical_fallback(ws: &Workstream) -> FallbackSpec {
    let p = profile_for(ws);
    FallbackSpec {
        trigger_memory_bytes: p.memory_budget_bytes / 2,
        trigger_perf_us: p.perf_budget_us,
        losses: vec!["half resolution preview".into(), "no post effects".into()],
        preserves_correctness: true,
    }
}

// ---- D35: quality tiers ----

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum QualityTier {
    Preview = 0,
    Review = 1,
    Final = 2,
    Archival = 3,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TierSpec {
    pub tier: QualityTier,
    pub scale_percent: u32,
    pub samples: u32,
    pub cost_cents: u64,
}

pub fn check_quality_tiers(ws: &Workstream, tiers: &[TierSpec]) -> DeepVerdict {
    let mut issues = Vec::new();
    let mut sorted = tiers.to_vec();
    sorted.sort_by_key(|t| t.tier);
    for want in [
        QualityTier::Preview,
        QualityTier::Review,
        QualityTier::Final,
        QualityTier::Archival,
    ] {
        if !sorted.iter().any(|t| t.tier == want) {
            issues.push(format!("missing_tier:{want:?}"));
        }
    }
    for pair in sorted.windows(2) {
        // Higher tier must not be cheaper or lower-fidelity.
        if pair[1].scale_percent < pair[0].scale_percent
            || pair[1].samples < pair[0].samples
            || pair[1].cost_cents < pair[0].cost_cents
        {
            issues.push(format!("tier_not_monotonic:{:?}", pair[1].tier));
        }
    }
    if let Some(preview) = sorted.iter().find(|t| t.tier == QualityTier::Preview) {
        if preview.scale_percent > 50 {
            issues.push("preview_too_expensive".to_string());
        }
    }
    verdict(ws, 35, issues)
}

pub fn canonical_tiers(ws: &Workstream) -> Vec<TierSpec> {
    let _ = ws;
    vec![
        TierSpec {
            tier: QualityTier::Preview,
            scale_percent: 25,
            samples: 1,
            cost_cents: 1,
        },
        TierSpec {
            tier: QualityTier::Review,
            scale_percent: 50,
            samples: 4,
            cost_cents: 10,
        },
        TierSpec {
            tier: QualityTier::Final,
            scale_percent: 100,
            samples: 16,
            cost_cents: 100,
        },
        TierSpec {
            tier: QualityTier::Archival,
            scale_percent: 100,
            samples: 64,
            cost_cents: 400,
        },
    ]
}

// ---- D36: opt-in telemetry ----

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TelemetrySpec {
    pub opt_in: bool,
    pub fields: BTreeSet<String>,
    pub retention_days: u32,
}

/// Field allowlist: feature/health counters only, never content.
pub const TELEMETRY_ALLOWLIST: [&str; 6] = [
    "feature_used",
    "error_code",
    "duration_bucket",
    "tier",
    "version",
    "platform",
];

pub fn check_telemetry(ws: &Workstream, spec: &TelemetrySpec) -> DeepVerdict {
    let p = profile_for(ws);
    let mut issues = Vec::new();
    if !spec.fields.is_empty() && !spec.opt_in {
        issues.push("telemetry_without_opt_in".to_string());
    }
    for f in &spec.fields {
        if !TELEMETRY_ALLOWLIST.contains(&f.as_str()) {
            issues.push(format!("field_not_allowlisted:{f}"));
        }
    }
    if spec.retention_days > p.retention_days {
        issues.push("retention_over_policy".to_string());
    }
    verdict(ws, 36, issues)
}

pub fn canonical_telemetry(ws: &Workstream) -> TelemetrySpec {
    let _ = ws;
    TelemetrySpec {
        opt_in: true,
        fields: ["feature_used".to_string(), "error_code".to_string()]
            .into_iter()
            .collect(),
        retention_days: 90,
    }
}

// ---- D37: cost controls ----

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CostSpec {
    pub estimate_cents: u64,
    pub cap_cents: u64,
    pub approved_over_cap: bool,
    pub line_items: Vec<(String, u64)>,
}

pub fn check_cost(ws: &Workstream, spec: &CostSpec) -> DeepVerdict {
    let p = profile_for(ws);
    let mut issues = Vec::new();
    let sum: u64 = spec
        .line_items
        .iter()
        .fold(0u64, |a, (_, c)| a.saturating_add(*c));
    if sum != spec.estimate_cents {
        issues.push("estimate_not_sum_of_items".to_string());
    }
    if spec.cap_cents > p.cost_cap_cents && !spec.approved_over_cap {
        issues.push("cap_over_domain_policy".to_string());
    }
    if spec.estimate_cents > spec.cap_cents && !spec.approved_over_cap {
        issues.push("estimate_over_cap".to_string());
    }
    if spec.line_items.iter().any(|(n, _)| n.trim().is_empty()) {
        issues.push("unlabeled_line_item".to_string());
    }
    verdict(ws, 37, issues)
}

pub fn canonical_cost(ws: &Workstream) -> CostSpec {
    let cap = profile_for(ws).cost_cap_cents;
    CostSpec {
        estimate_cents: cap / 4,
        cap_cents: cap,
        approved_over_cap: false,
        line_items: vec![("compute".into(), cap / 4)],
    }
}

// ---- D38: approval gates ----

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum ActionRisk {
    ReadOnly = 0,
    Mutating = 1,
    Expensive = 2,
    Destructive = 3,
    Publish = 4,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApprovalSpec {
    pub risk: ActionRisk,
    pub approver: Option<String>,
    pub requester: String,
    pub confirm_token: Option<String>,
    pub expires_tick: u64,
    pub now_tick: u64,
}

pub fn approval_required(risk: ActionRisk) -> bool {
    risk >= ActionRisk::Expensive
}

pub fn check_approval(ws: &Workstream, spec: &ApprovalSpec) -> DeepVerdict {
    let mut issues = Vec::new();
    if approval_required(spec.risk) {
        match &spec.approver {
            None => issues.push("missing_approver".to_string()),
            Some(a) if a == &spec.requester => {
                issues.push("self_approval".to_string());
            }
            Some(a) if a.trim().is_empty() => issues.push("missing_approver".to_string()),
            Some(_) => {}
        }
        if spec.confirm_token.as_deref().unwrap_or("").is_empty() {
            issues.push("missing_confirm_token".to_string());
        }
        if spec.expires_tick <= spec.now_tick {
            issues.push("approval_expired".to_string());
        }
    }
    verdict(ws, 38, issues)
}

pub fn canonical_approval(ws: &Workstream) -> ApprovalSpec {
    let _ = ws;
    ApprovalSpec {
        risk: ActionRisk::Destructive,
        approver: Some("human".into()),
        requester: "agent".into(),
        confirm_token: Some("confirm-123".into()),
        expires_tick: 100,
        now_tick: 10,
    }
}

// ---- D39: backup and recovery ----

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BackupSpec {
    pub snapshot_hash: u64,
    pub entries: BTreeMap<String, u64>,
    pub created_tick: u64,
    pub verified_restore: bool,
    pub retention_copies: u32,
}

pub fn snapshot_hash(entries: &BTreeMap<String, u64>) -> u64 {
    let mut buf = String::new();
    for (k, v) in entries {
        buf.push_str(&format!("{k}={v}\n"));
    }
    fnv1a(buf.as_bytes())
}

pub fn check_backup(ws: &Workstream, spec: &BackupSpec) -> DeepVerdict {
    let mut issues = Vec::new();
    if spec.entries.is_empty() {
        issues.push("empty_backup".to_string());
    }
    if spec.snapshot_hash != snapshot_hash(&spec.entries) {
        issues.push("snapshot_hash_mismatch".to_string());
    }
    if spec.entries.values().any(|h| *h == 0) {
        issues.push("zero_entry_hash".to_string());
    }
    if !spec.verified_restore {
        issues.push("restore_never_verified".to_string());
    }
    if spec.retention_copies == 0 {
        issues.push("no_retention_copies".to_string());
    }
    verdict(ws, 39, issues)
}

pub fn canonical_backup(ws: &Workstream) -> BackupSpec {
    let entries: BTreeMap<String, u64> = [
        ("project".to_string(), fnv1a(ws.code().as_bytes())),
        ("assets".to_string(), fnv1a(b"assets")),
    ]
    .into_iter()
    .collect();
    BackupSpec {
        snapshot_hash: snapshot_hash(&entries),
        entries,
        created_tick: 10,
        verified_restore: true,
        retention_copies: 2,
    }
}

// ---- D40: concurrency ----

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConcurrencySpec {
    /// Optimistic-concurrency token the writer based its edit on.
    pub base_version: u64,
    pub current_version: u64,
    pub lock_holder: Option<String>,
    pub writer: String,
    pub lock_expires_tick: u64,
    pub now_tick: u64,
}

pub fn check_concurrency(ws: &Workstream, spec: &ConcurrencySpec) -> DeepVerdict {
    let mut issues = Vec::new();
    if spec.base_version != spec.current_version {
        issues.push("stale_base_version".to_string());
    }
    if let Some(holder) = &spec.lock_holder {
        if holder != &spec.writer && spec.lock_expires_tick > spec.now_tick {
            issues.push(format!("locked_by:{holder}"));
        }
    }
    if spec.writer.trim().is_empty() {
        issues.push("anonymous_writer".to_string());
    }
    verdict(ws, 40, issues)
}

pub fn canonical_concurrency(ws: &Workstream) -> ConcurrencySpec {
    let _ = ws;
    ConcurrencySpec {
        base_version: 7,
        current_version: 7,
        lock_holder: Some("writer-1".into()),
        writer: "writer-1".into(),
        lock_expires_tick: 100,
        now_tick: 10,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::deep_catalog::WORKSTREAMS;

    #[test]
    fn canonical_inputs_pass_for_all_workstreams() {
        for ws in WORKSTREAMS.iter() {
            assert!(check_native(ws, &canonical_native(ws)).ok, "{}", ws.code());
            assert!(
                check_distributed(ws, &canonical_distributed(ws)).ok,
                "{}",
                ws.code()
            );
            let (spec, cache) = canonical_cache(ws);
            assert!(check_cache(ws, &spec, &cache).ok, "{}", ws.code());
            assert!(
                check_fallback(ws, &canonical_fallback(ws)).ok,
                "{}",
                ws.code()
            );
            assert!(
                check_quality_tiers(ws, &canonical_tiers(ws)).ok,
                "{}",
                ws.code()
            );
            assert!(
                check_telemetry(ws, &canonical_telemetry(ws)).ok,
                "{}",
                ws.code()
            );
            assert!(check_cost(ws, &canonical_cost(ws)).ok, "{}", ws.code());
            assert!(
                check_approval(ws, &canonical_approval(ws)).ok,
                "{}",
                ws.code()
            );
            assert!(check_backup(ws, &canonical_backup(ws)).ok, "{}", ws.code());
            assert!(
                check_concurrency(ws, &canonical_concurrency(ws)).ok,
                "{}",
                ws.code()
            );
        }
    }

    #[test]
    fn negative_cases_are_rejected() {
        let ws = &WORKSTREAMS[0];
        let mut native = canonical_native(ws);
        native.fallback = None;
        assert!(!check_native(ws, &native).ok);
        let mut plan = canonical_distributed(ws);
        plan.chunks.push(plan.chunks[0].clone());
        assert!(!check_distributed(ws, &plan).ok);
        assert_eq!(partition(10, 3), vec![(0, 4), (4, 7), (7, 10)]);
        assert!(partition(0, 3).is_empty());
        let (mut spec, cache) = canonical_cache(ws);
        spec.invalidation_key.clear();
        assert!(!check_cache(ws, &spec, &cache).ok);
        let mut fb = canonical_fallback(ws);
        fb.losses.clear();
        assert!(!check_fallback(ws, &fb).ok);
        let mut tiers = canonical_tiers(ws);
        tiers[3].cost_cents = 0;
        assert!(!check_quality_tiers(ws, &tiers).ok);
        let mut tel = canonical_telemetry(ws);
        tel.fields.insert("scene_name".into());
        assert!(!check_telemetry(ws, &tel).ok);
        tel = canonical_telemetry(ws);
        tel.opt_in = false;
        assert!(!check_telemetry(ws, &tel).ok);
        let mut cost = canonical_cost(ws);
        cost.estimate_cents = u64::MAX;
        assert!(!check_cost(ws, &cost).ok);
        let mut appr = canonical_approval(ws);
        appr.approver = Some("agent".into());
        assert!(!check_approval(ws, &appr).ok);
        let mut backup = canonical_backup(ws);
        backup.entries.insert("tampered".into(), 9);
        assert!(!check_backup(ws, &backup).ok);
        let mut conc = canonical_concurrency(ws);
        conc.base_version = 6;
        assert!(!check_concurrency(ws, &conc).ok);
    }
}
