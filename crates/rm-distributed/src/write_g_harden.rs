//! Domain G hardening/governance dimensions for remaining
//! cells: D03 identity, D08 import/export, D09 preflight,
//! D10 errors, D11 determinism, D13 memory, D14 security,
//! D15 provenance, D16 observability, D17 accessibility,
//! D18 undo/recovery, D19 collaboration, D20 migration,
//! D33 cache/streaming, D34 low-resource, D35 quality
//! tiers, D36 telemetry, D37 cost, D38 approval, D39
//! backup, D40 concurrency, D41 plugin, D42 interop, D43
//! asset pipeline, D44 privacy, D45 API compat, D46
//! deprecation, D47 release gate, D50 ownership.
//!
//! Pure logic over caller-supplied facts: no I/O, clocks or
//! randomness. Enforcement in hosts, external DCC/telemetry
//! execution and named human owners stay named gaps in the
//! catalog; nothing here claims them.

use std::collections::BTreeMap;

use sha2::{Digest, Sha256};

use crate::write_g_catalog::WorkstreamProfile;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HardenError {
    Invalid(String),
    Blocked(Vec<String>),
    Stale { expected: u64, got: u64 },
}

impl HardenError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::Invalid(_) => "harden.invalid",
            Self::Blocked(_) => "harden.blocked",
            Self::Stale { .. } => "harden.stale",
        }
    }
}

pub type HardenResult<T> = Result<T, HardenError>;

fn invalid(message: impl Into<String>) -> HardenError {
    HardenError::Invalid(message.into())
}

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

// ------------------------------------------------------- D03 identity

fn checksum(seq: u64) -> u64 {
    let mut sum = 0u64;
    let mut rest = seq;
    loop {
        sum += rest % 10;
        rest /= 10;
        if rest == 0 {
            break;
        }
    }
    sum % 10
}

/// Stable id: `<prefix><seq>-<checksum digit>`.
pub fn make_id(p: &WorkstreamProfile, seq: u64) -> String {
    format!("{}{seq}-{}", p.id_prefix, checksum(seq))
}

pub fn validate_id(p: &WorkstreamProfile, id: &str) -> Result<u64, String> {
    let rest = id
        .strip_prefix(p.id_prefix)
        .ok_or_else(|| format!("id {id:?} lacks prefix {}", p.id_prefix))?;
    let (seq_text, check_text) = rest
        .rsplit_once('-')
        .ok_or_else(|| format!("id {id:?} lacks checksum"))?;
    if seq_text.is_empty()
        || !seq_text.bytes().all(|b| b.is_ascii_digit())
        || check_text.len() != 1
        || !check_text.bytes().all(|b| b.is_ascii_digit())
    {
        return Err(format!("id {id:?} malformed"));
    }
    let seq: u64 = seq_text
        .parse()
        .map_err(|_| format!("id {id:?} seq overflow"))?;
    let check: u64 = check_text
        .parse()
        .map_err(|_| format!("id {id:?} bad checksum"))?;
    if check != checksum(seq) {
        return Err(format!("id {id:?} checksum mismatch"));
    }
    Ok(seq)
}

// ------------------------------------------------- D08 import / export

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportExportSpec {
    pub format_in: &'static str,
    pub format_out: &'static str,
    pub loss_fields: Vec<&'static str>,
}

pub fn import_export(p: &WorkstreamProfile) -> ImportExportSpec {
    ImportExportSpec {
        format_in: p.format_in,
        format_out: p.format_out,
        loss_fields: vec!["unsupported_nodes", "dropped_metadata", "resampled_media"],
    }
}

/// Round-trip judge: changed fields beyond the allowed
/// loss list block; allowed losses are reported, not hidden.
pub fn roundtrip_judge(
    before: &BTreeMap<String, String>,
    after: &BTreeMap<String, String>,
    allowed_loss: &[&str],
) -> HardenResult<Vec<String>> {
    let mut losses = Vec::new();
    let mut blockers = Vec::new();
    for (key, value) in before {
        match after.get(key) {
            Some(other) if other == value => {}
            _ if allowed_loss.contains(&key.as_str()) => losses.push(key.clone()),
            _ => blockers.push(format!("field {key} changed or dropped")),
        }
    }
    for key in after.keys() {
        if !before.contains_key(key) {
            blockers.push(format!("field {key} appeared"));
        }
    }
    if blockers.is_empty() {
        Ok(losses)
    } else {
        Err(HardenError::Blocked(blockers))
    }
}

// ------------------------------------------------------ D09 preflight

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreflightFacts {
    pub entity_count: u64,
    pub estimated_ms: u64,
    pub format: String,
    pub approved: bool,
}

/// Structural + production preflight over caller facts.
pub fn preflight(p: &WorkstreamProfile, facts: &PreflightFacts) -> Vec<String> {
    let mut blockers = Vec::new();
    if facts.entity_count == 0 {
        blockers.push(format!("{}: no {} to process", p.code, p.entity));
    }
    if facts.estimated_ms > p.budget_ms.saturating_mul(10) {
        blockers.push(format!(
            "{}: estimate {}ms exceeds 10x budget {}ms",
            p.code, facts.estimated_ms, p.budget_ms
        ));
    }
    if facts.format != p.format_in && facts.format != p.format_out {
        blockers.push(format!(
            "{}: format {} is neither {} nor {}",
            p.code, facts.format, p.format_in, p.format_out
        ));
    }
    if !facts.approved {
        blockers.push(format!("{}: {} not approved", p.code, p.approval));
    }
    blockers
}

// ------------------------------------------------- D10 error taxonomy

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErrorInfo {
    pub code: String,
    pub retryable: bool,
    pub owner: &'static str,
    pub hint: String,
}

pub fn error_taxonomy(p: &WorkstreamProfile) -> Vec<ErrorInfo> {
    let prefix = p.code.to_lowercase();
    vec![
        ErrorInfo {
            code: format!("{prefix}.invalid_input"),
            retryable: false,
            owner: p.owner_role,
            hint: format!("fix the {} and retry", p.entity),
        },
        ErrorInfo {
            code: format!("{prefix}.stale_state"),
            retryable: true,
            owner: p.owner_role,
            hint: "refresh revision and retry".to_string(),
        },
        ErrorInfo {
            code: format!("{prefix}.budget_exceeded"),
            retryable: false,
            owner: p.owner_role,
            hint: format!("raise the {} budget with approval", p.cost_unit),
        },
        ErrorInfo {
            code: format!("{prefix}.approval_required"),
            retryable: false,
            owner: p.owner_role,
            hint: format!("obtain {} first", p.approval),
        },
        ErrorInfo {
            code: format!("{prefix}.external_unavailable"),
            retryable: true,
            owner: p.owner_role,
            hint: "external service unavailable; retry later".to_string(),
        },
    ]
}

pub fn lookup_error(p: &WorkstreamProfile, code: &str) -> Option<ErrorInfo> {
    error_taxonomy(p).into_iter().find(|e| e.code == code)
}

// ---------------------------------------------------- D11 determinism

/// Canonical order: sorted, deduplicated. Same input set
/// in any order yields the same output and hash.
pub fn canonical_order(items: &[String]) -> Vec<String> {
    let mut ordered = items.to_vec();
    ordered.sort();
    ordered.dedup();
    ordered
}

pub fn determinism_hash(p: &WorkstreamProfile, items: &[String]) -> String {
    let joined = canonical_order(items).join("\n");
    sha256_hex(format!("{}|{joined}", p.code).as_bytes())
}

// ------------------------------------------- D13/D33 bounded cache

/// Bounded LRU cache with namespace invalidation and
/// bounded streaming chunk sizes (D13 memory, D33 cache).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BoundedCache {
    pub namespace: String,
    pub capacity_entries: usize,
    pub max_entry_bytes: u64,
    entries: Vec<(String, u64)>, // oldest first
}

impl BoundedCache {
    pub fn new(p: &WorkstreamProfile, capacity_entries: usize, max_entry_bytes: u64) -> Self {
        Self {
            namespace: p.cache_ns.to_string(),
            capacity_entries: capacity_entries.max(1),
            max_entry_bytes,
            entries: Vec::new(),
        }
    }

    /// Insert; returns evicted keys (LRU first). Oversize
    /// entries are refused, never silently truncated.
    pub fn put(&mut self, key: &str, bytes: u64) -> HardenResult<Vec<String>> {
        if bytes > self.max_entry_bytes {
            return Err(invalid(format!(
                "entry {key} {bytes}B exceeds bound {}B",
                self.max_entry_bytes
            )));
        }
        self.entries.retain(|(k, _)| k != key);
        self.entries.push((key.to_string(), bytes));
        let mut evicted = Vec::new();
        while self.entries.len() > self.capacity_entries {
            evicted.push(self.entries.remove(0).0);
        }
        Ok(evicted)
    }

    /// Lookup touches the entry (most-recently-used).
    pub fn get(&mut self, key: &str) -> Option<u64> {
        let pos = self.entries.iter().position(|(k, _)| k == key)?;
        let entry = self.entries.remove(pos);
        let bytes = entry.1;
        self.entries.push(entry);
        Some(bytes)
    }

    pub fn invalidate_namespace(&mut self) -> usize {
        let count = self.entries.len();
        self.entries.clear();
        count
    }

    pub fn total_bytes(&self) -> u64 {
        self.entries.iter().map(|(_, b)| *b).sum()
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

/// Bounded streaming: chunk sizes covering `total` bytes,
/// each at most `max_chunk`, count bounded by construction.
pub fn streaming_chunks(total: u64, max_chunk: u64) -> HardenResult<Vec<u64>> {
    if max_chunk == 0 {
        return Err(invalid("max_chunk must be positive"));
    }
    let mut chunks = Vec::new();
    let mut rest = total;
    while rest > 0 {
        let chunk = rest.min(max_chunk);
        chunks.push(chunk);
        rest -= chunk;
    }
    Ok(chunks)
}

// ------------------------------------------------------- D14 security

pub fn capability_gate(p: &WorkstreamProfile, granted: &[&str]) -> HardenResult<()> {
    if granted.contains(&p.capability) {
        Ok(())
    } else {
        Err(HardenError::Blocked(vec![format!(
            "{}: capability {} not granted",
            p.code, p.capability
        )]))
    }
}

/// Path allowlist judge: traversal, absolute paths outside
/// the allowlist and empty paths are refused.
pub fn sandbox_path_check(allowlist: &[&str], path: &str) -> HardenResult<()> {
    if path.is_empty() || path.split('/').any(|part| part == "..") {
        return Err(invalid(format!("path {path:?} refused")));
    }
    if allowlist
        .iter()
        .any(|root| path == *root || path.starts_with(&format!("{root}/")))
    {
        Ok(())
    } else {
        Err(HardenError::Blocked(vec![format!(
            "path {path:?} outside allowlist"
        )]))
    }
}

// ----------------------------------------------------- D15 provenance

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProvenanceEvent {
    pub actor: String,
    pub action: String,
    pub hash: String,
}

/// Hash-chained provenance: tampering with any earlier
/// event breaks verification of the whole chain.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ProvenanceChain {
    pub events: Vec<ProvenanceEvent>,
}

impl ProvenanceChain {
    pub fn append(&mut self, actor: &str, action: &str) -> String {
        let prev = self
            .events
            .last()
            .map(|e| e.hash.as_str())
            .unwrap_or("genesis");
        let hash = sha256_hex(format!("{prev}|{actor}|{action}").as_bytes());
        self.events.push(ProvenanceEvent {
            actor: actor.to_string(),
            action: action.to_string(),
            hash: hash.clone(),
        });
        hash
    }

    pub fn verify(&self) -> bool {
        let mut prev = "genesis".to_string();
        for event in &self.events {
            let expected =
                sha256_hex(format!("{prev}|{}|{}", event.actor, event.action).as_bytes());
            if expected != event.hash {
                return false;
            }
            prev = event.hash.clone();
        }
        true
    }
}

// -------------------------------------------------- D16 observability

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObservabilitySnapshot {
    pub metric: &'static str,
    pub entity: &'static str,
    pub counters: BTreeMap<String, u64>,
}

pub fn observability_snapshot(
    p: &WorkstreamProfile,
    counters: BTreeMap<String, u64>,
) -> HardenResult<ObservabilitySnapshot> {
    if counters.keys().any(|k| k.trim().is_empty()) {
        return Err(invalid("counter names must be non-empty"));
    }
    Ok(ObservabilitySnapshot {
        metric: p.metric,
        entity: p.entity,
        counters,
    })
}

/// Log attribution: every line names workstream + entity id.
pub fn validate_log_line(p: &WorkstreamProfile, line: &str) -> HardenResult<()> {
    if line.contains(p.code) && line.contains(p.id_prefix) {
        Ok(())
    } else {
        Err(invalid(format!(
            "log line lacks {} / {} attribution",
            p.code, p.id_prefix
        )))
    }
}

// -------------------------------------------------- D17 accessibility

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct A11ySpec {
    pub label_en: &'static str,
    pub label_bn: &'static str,
    pub dir: &'static str,
    pub focus_order: Vec<&'static str>,
}

pub fn a11y_spec(p: &WorkstreamProfile) -> A11ySpec {
    A11ySpec {
        label_en: p.panel,
        label_bn: p.label_bn,
        dir: "ltr", // Bangla is LTR; RTL locales flip in host.
        focus_order: vec!["panel", "primary-action", "approval", "close"],
    }
}

fn luminance_milli(rgb: (u8, u8, u8)) -> u64 {
    (299 * u64::from(rgb.0) + 587 * u64::from(rgb.1) + 114 * u64::from(rgb.2)) / 1000
}

/// Approximate contrast ratio x1000; WCAG AA text needs
/// >= 4500. Approximation is labelled, host verdict owed.
pub fn contrast_ratio_milli(fg: (u8, u8, u8), bg: (u8, u8, u8)) -> u64 {
    let a = luminance_milli(fg);
    let b = luminance_milli(bg);
    let (hi, lo) = if a >= b { (a, b) } else { (b, a) };
    (hi + 13) * 1000 / (lo + 13)
}

pub fn contrast_passes_aa(fg: (u8, u8, u8), bg: (u8, u8, u8)) -> bool {
    contrast_ratio_milli(fg, bg) >= 4500
}

// ---------------------------------------------- D18 undo / recovery

pub fn undo_inverse(p: &WorkstreamProfile, action: &str) -> HardenResult<&'static str> {
    if action == p.command {
        Ok(p.undo)
    } else {
        Err(invalid(format!("no inverse for {action:?} in {}", p.code)))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecoveryPlan {
    pub snapshot_revision: u64,
    pub journal_replay: u64,
    pub backup: &'static str,
}

/// Crash recovery: restore snapshot, replay journal entries
/// after it; a journal shorter than the snapshot is corrupt.
pub fn recovery_plan(
    p: &WorkstreamProfile,
    snapshot_revision: u64,
    journal_len: u64,
) -> HardenResult<RecoveryPlan> {
    if journal_len < snapshot_revision {
        return Err(invalid(format!(
            "{}: journal {journal_len} shorter than snapshot {snapshot_revision}",
            p.code
        )));
    }
    Ok(RecoveryPlan {
        snapshot_revision,
        journal_replay: journal_len - snapshot_revision,
        backup: p.backup,
    })
}

// -------------------------------------------------- D19 collaboration

/// Semantic diff: keys added/removed/changed, sorted.
pub fn collab_diff(
    before: &BTreeMap<String, String>,
    after: &BTreeMap<String, String>,
) -> Vec<String> {
    let mut changed = Vec::new();
    for (key, value) in before {
        if after.get(key) != Some(value) {
            changed.push(key.clone());
        }
    }
    for key in after.keys() {
        if !before.contains_key(key) {
            changed.push(key.clone());
        }
    }
    changed.sort();
    changed.dedup();
    changed
}

/// Three-way merge over entity fields: disjoint changes
/// merge, same-field divergent changes are explicit
/// conflicts (never silently resolved).
pub fn merge3(
    base: &BTreeMap<String, String>,
    ours: &BTreeMap<String, String>,
    theirs: &BTreeMap<String, String>,
) -> (BTreeMap<String, String>, Vec<String>) {
    let mut merged = BTreeMap::new();
    let mut conflicts = Vec::new();
    let mut keys: Vec<&String> = base
        .keys()
        .chain(ours.keys())
        .chain(theirs.keys())
        .collect();
    keys.sort();
    keys.dedup();
    for key in keys {
        let (b, o, t) = (base.get(key), ours.get(key), theirs.get(key));
        let chosen = if o == t {
            o
        } else if o == b {
            t
        } else if t == b {
            o
        } else {
            conflicts.push(key.clone());
            o // keep ours visible; conflict must be resolved
        };
        if let Some(value) = chosen {
            merged.insert(key.clone(), value.clone());
        }
    }
    (merged, conflicts)
}

// ------------------------------------------------------ D20 migration

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MigrationPlan {
    pub name: &'static str,
    pub from: u32,
    pub to: u32,
    pub steps: Vec<String>,
}

/// Forward migration steps; downgrade is refused unless it
/// is the single-step lossless case the profile names.
pub fn migration_plan(p: &WorkstreamProfile, from: u32, to: u32) -> HardenResult<MigrationPlan> {
    if from == to {
        return Err(invalid(format!("{}: already at v{to}", p.code)));
    }
    if to < from {
        return Err(HardenError::Blocked(vec![format!(
            "{}: downgrade v{from} -> v{to} refused ({})",
            p.code, p.loss
        )]));
    }
    let steps = (from..to)
        .map(|v| format!("migrate {} v{v} -> v{}", p.entity, v + 1))
        .collect();
    Ok(MigrationPlan {
        name: p.migration,
        from,
        to,
        steps,
    })
}

// ------------------------------------------------- D34 low-resource

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LowResourcePlan {
    pub loss: &'static str,
    pub budget_ms: u64,
    pub memory_mb: u64,
    pub scale_percent: u32,
}

/// Low-resource fallback with the quality loss named
/// up front, never silent.
pub fn low_resource_plan(p: &WorkstreamProfile) -> LowResourcePlan {
    LowResourcePlan {
        loss: p.loss,
        budget_ms: p.budget_ms.saturating_mul(2),
        memory_mb: (p.memory_mb / 2).max(64),
        scale_percent: 50,
    }
}

// --------------------------------------------------- D35 quality tiers

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QualityTier {
    pub name: &'static str,
    pub scale_percent: u32,
    pub budget_ms: u64,
}

pub fn quality_tiers(p: &WorkstreamProfile) -> Vec<QualityTier> {
    vec![
        QualityTier {
            name: "preview",
            scale_percent: 25,
            budget_ms: p.budget_ms / 4,
        },
        QualityTier {
            name: "review",
            scale_percent: 50,
            budget_ms: p.budget_ms / 2,
        },
        QualityTier {
            name: "final",
            scale_percent: 100,
            budget_ms: p.budget_ms,
        },
        QualityTier {
            name: "archival",
            scale_percent: 100,
            budget_ms: p.budget_ms.saturating_mul(2),
        },
    ]
}

// ------------------------------------------------------- D36 telemetry

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TelemetryEvent {
    pub name: &'static str,
    pub fields: Vec<String>,
    /// Transport is external; this cell stays Blocked.
    pub transport_blocked: bool,
}

/// Opt-in telemetry: consent required, and scene/user
/// content fields are refused by name.
pub fn telemetry_event(
    p: &WorkstreamProfile,
    consented: bool,
    fields: &[&str],
) -> HardenResult<TelemetryEvent> {
    if !consented {
        return Err(HardenError::Blocked(vec![
            "telemetry requires opt-in consent".to_string(),
        ]));
    }
    const CONTENT_FIELDS: [&str; 5] = ["scene", "script", "prompt", "path", "user_name"];
    if fields.iter().any(|f| CONTENT_FIELDS.contains(f)) {
        return Err(invalid("telemetry must not carry scene/user content"));
    }
    Ok(TelemetryEvent {
        name: p.telemetry,
        fields: fields.iter().map(|f| f.to_string()).collect(),
        transport_blocked: true,
    })
}

// ------------------------------------------------------------ D37 cost

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CostEstimate {
    pub unit: &'static str,
    pub units: u64,
    pub total_milli: u64,
    pub within_cap: bool,
}

/// Cost estimate from a caller-supplied rate; rates are
/// never invented here.
pub fn cost_estimate(
    p: &WorkstreamProfile,
    units: u64,
    rate_milli_per_unit: u64,
    cap_milli: u64,
) -> CostEstimate {
    let total = units.saturating_mul(rate_milli_per_unit);
    CostEstimate {
        unit: p.cost_unit,
        units,
        total_milli: total,
        within_cap: total <= cap_milli,
    }
}

// -------------------------------------------------------- D38 approval

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApprovalState {
    Pending,
    Approved,
    Rejected,
    Expired,
}

/// Approval gate with quorum, distinct approvers and expiry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApprovalGate {
    pub action: String,
    pub required: u32,
    pub expires_day: u64,
    pub state: ApprovalState,
    approvals: Vec<String>,
}

impl ApprovalGate {
    pub fn new(p: &WorkstreamProfile, required: u32, expires_day: u64) -> Self {
        Self {
            action: p.approval.to_string(),
            required: required.max(1),
            expires_day,
            state: ApprovalState::Pending,
            approvals: Vec::new(),
        }
    }

    pub fn approve(&mut self, approver: &str, today_day: u64) -> HardenResult<ApprovalState> {
        if today_day > self.expires_day {
            self.state = ApprovalState::Expired;
            return Err(invalid("approval gate expired"));
        }
        if self.state != ApprovalState::Pending {
            return Err(invalid("approval gate already decided"));
        }
        if !self.approvals.iter().any(|a| a == approver) {
            self.approvals.push(approver.to_string());
        }
        if self.approvals.len() as u32 >= self.required {
            self.state = ApprovalState::Approved;
        }
        Ok(self.state)
    }

    pub fn reject(&mut self) -> ApprovalState {
        if self.state == ApprovalState::Pending {
            self.state = ApprovalState::Rejected;
        }
        self.state
    }
}

// ---------------------------------------------------------- D39 backup

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackupPlan {
    pub object: &'static str,
    pub retention_days: u64,
    pub verify_hash: bool,
}

pub fn backup_plan(p: &WorkstreamProfile) -> BackupPlan {
    BackupPlan {
        object: p.backup,
        retention_days: 90,
        verify_hash: true,
    }
}

/// Restore judge: hash mismatch or corruption refuses.
pub fn restore_judge(
    p: &WorkstreamProfile,
    manifest_sha256: &str,
    actual_sha256: &str,
    corrupt: bool,
) -> HardenResult<()> {
    if corrupt {
        return Err(HardenError::Blocked(vec![format!(
            "{}: {} is corrupt; restore refused",
            p.code, p.backup
        )]));
    }
    if manifest_sha256 != actual_sha256 {
        return Err(HardenError::Blocked(vec![format!(
            "{}: backup hash mismatch; restore refused",
            p.code
        )]));
    }
    Ok(())
}

// ----------------------------------------------------- D40 concurrency

/// Versioned value with compare-and-swap stale rejection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VersionedValue<T> {
    pub version: u64,
    pub value: T,
}

impl<T> VersionedValue<T> {
    pub fn new(value: T) -> Self {
        Self { version: 0, value }
    }

    pub fn compare_and_swap(&mut self, expected_version: u64, value: T) -> HardenResult<u64> {
        if expected_version != self.version {
            return Err(HardenError::Stale {
                expected: self.version,
                got: expected_version,
            });
        }
        self.value = value;
        self.version += 1;
        Ok(self.version)
    }
}

/// Lock acquisition must follow the profile lock key order
/// to avoid deadlock; out-of-order acquisition is refused.
pub fn lock_order_ok(p: &WorkstreamProfile, held: &[&str], next: &str) -> bool {
    next == p.lock_key || held.iter().all(|h| *h < next)
}

// ---------------------------------------------------------- D41 plugin

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PluginHook {
    pub hook: &'static str,
    pub capability: &'static str,
    pub min_api: u32,
    pub max_api: u32,
}

pub fn plugin_hook(p: &WorkstreamProfile) -> PluginHook {
    PluginHook {
        hook: p.hook,
        capability: p.capability,
        min_api: 1,
        max_api: 2,
    }
}

pub fn plugin_compat(p: &WorkstreamProfile, api_version: u32, granted: &[&str]) -> bool {
    let hook = plugin_hook(p);
    (hook.min_api..=hook.max_api).contains(&api_version) && granted.contains(&hook.capability)
}

// --------------------------------------------------------- D42 interop

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InteropSpec {
    pub format: &'static str,
    pub loss: &'static str,
    /// External DCC execution is owed (Blocked).
    pub external_blocked: bool,
}

pub fn interop_spec(p: &WorkstreamProfile) -> InteropSpec {
    InteropSpec {
        format: p.interop,
        loss: p.loss,
        external_blocked: true,
    }
}

// --------------------------------------------------- D43 asset pipeline

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssetPipelineSpec {
    pub asset_kind: &'static str,
    pub identity: &'static str,
    pub license_required: bool,
}

pub fn asset_pipeline_spec(p: &WorkstreamProfile) -> AssetPipelineSpec {
    AssetPipelineSpec {
        asset_kind: p.asset_kind,
        identity: "sha256 content hash",
        license_required: true,
    }
}

/// Relink score 0..=100 from name/hash/size agreement;
/// only a hash match may auto-relink.
pub fn relink_score(name_match: bool, hash_match: bool, size_match: bool) -> u32 {
    (if name_match { 30 } else { 0 })
        + (if hash_match { 60 } else { 0 })
        + (if size_match { 10 } else { 0 })
}

pub fn may_auto_relink(score: u32, hash_match: bool) -> bool {
    hash_match && score >= 90
}

// --------------------------------------------------------- D44 privacy

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrivacyPlan {
    pub data_class: &'static str,
    pub retention_days: u64,
    pub deletion: &'static str,
}

pub fn privacy_plan(p: &WorkstreamProfile) -> PrivacyPlan {
    PrivacyPlan {
        data_class: p.privacy,
        retention_days: 90,
        deletion: "delete on request, tombstone in audit log",
    }
}

/// Redact named secret values from text before logging.
pub fn redact(text: &str, secrets: &[&str]) -> String {
    let mut out = text.to_string();
    for secret in secrets {
        if !secret.is_empty() {
            out = out.replace(secret, "[redacted]");
        }
    }
    out
}

// ------------------------------------------------------ D45 API compat

/// Public API compatibility: same major, minor not newer
/// than the host, is compatible.
pub fn api_compat(host: (u32, u32), client: (u32, u32)) -> bool {
    host.0 == client.0 && client.1 <= host.1
}

pub fn api_version(p: &WorkstreamProfile) -> (u32, u32) {
    // Derived from the migration name's target version when
    // present (e.g. "asset-v1-to-v2" -> (2, 0)); else (1, 0).
    let major = p
        .migration
        .rsplit("-v")
        .next()
        .and_then(|tail| tail.parse::<u32>().ok())
        .unwrap_or(1);
    (major, 0)
}

// ----------------------------------------------------- D46 deprecation

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeprecationVerdict {
    pub deprecated: &'static str,
    pub successor: &'static str,
    pub removal_allowed: bool,
}

/// Removal allowed only after the announced window.
pub fn deprecation_judge(
    p: &WorkstreamProfile,
    announced_day: u64,
    window_days: u64,
    today_day: u64,
) -> DeprecationVerdict {
    DeprecationVerdict {
        deprecated: p.deprecated,
        successor: p.command,
        removal_allowed: today_day >= announced_day.saturating_add(window_days),
    }
}

// ----------------------------------------------------- D47 release gate

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ReleaseEvidence {
    pub tests_pass: bool,
    pub security_review: bool,
    pub docs_updated: bool,
    pub migration_tested: bool,
    pub rollback_plan: bool,
}

pub fn release_gate(p: &WorkstreamProfile, evidence: &ReleaseEvidence) -> Vec<String> {
    let mut blockers = Vec::new();
    for (ok, name) in [
        (evidence.tests_pass, "tests"),
        (evidence.security_review, "security review"),
        (evidence.docs_updated, "docs"),
        (evidence.migration_tested, "migration"),
        (evidence.rollback_plan, "rollback plan"),
    ] {
        if !ok {
            blockers.push(format!("{}: {name} evidence missing", p.gate));
        }
    }
    blockers
}

// ------------------------------------------------------- D50 ownership

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ownership {
    pub owner_role: &'static str,
    pub runbook: &'static str,
    /// Named human owner is owed (Blocked); a role is not
    /// a person and is never counted as one.
    pub named_owner: Option<&'static str>,
}

pub fn ownership(p: &WorkstreamProfile) -> Ownership {
    Ownership {
        owner_role: p.owner_role,
        runbook: p.runbook,
        named_owner: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::write_g_catalog::{remaining_dims, PROFILES};

    fn has(p: &WorkstreamProfile, dim: u8) -> bool {
        remaining_dims(p).contains(&dim)
    }

    fn map(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
        pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    }

    #[test]
    fn identity_roundtrip_and_rejection() {
        for p in PROFILES {
            if has(p, 3) {
                for seq in [0u64, 1, 42, 999_999] {
                    assert_eq!(validate_id(p, &make_id(p, seq)).unwrap(), seq);
                }
                assert!(validate_id(p, "other-1-1").is_err());
                assert!(validate_id(p, "").is_err());
            }
        }
    }

    #[test]
    fn import_export_preflight_errors_determinism() {
        let before = map(&[("a", "1"), ("b", "2")]);
        assert_eq!(
            roundtrip_judge(&before, &map(&[("a", "1")]), &["b"]).unwrap(),
            vec!["b".to_string()]
        );
        assert!(roundtrip_judge(&before, &map(&[("a", "9"), ("b", "2")]), &[]).is_err());
        for p in PROFILES {
            if has(p, 8) {
                assert_eq!(import_export(p).format_in, p.format_in);
            }
            if has(p, 9) {
                let good = PreflightFacts {
                    entity_count: 1,
                    estimated_ms: p.budget_ms,
                    format: p.format_in.to_string(),
                    approved: true,
                };
                assert!(preflight(p, &good).is_empty(), "{}", p.code);
                let bad = PreflightFacts {
                    entity_count: 0,
                    estimated_ms: p.budget_ms.saturating_mul(11),
                    format: "nope".to_string(),
                    approved: false,
                };
                assert_eq!(preflight(p, &bad).len(), 4);
            }
            if has(p, 10) {
                let taxonomy = error_taxonomy(p);
                assert_eq!(taxonomy.len(), 5);
                assert!(taxonomy.iter().all(|e| e.owner == p.owner_role));
                assert!(lookup_error(p, &taxonomy[0].code).is_some());
                assert!(lookup_error(p, "nope").is_none());
            }
            if has(p, 11) {
                let a = vec!["b".to_string(), "a".to_string(), "a".to_string()];
                let b = vec!["a".to_string(), "b".to_string()];
                assert_eq!(determinism_hash(p, &a), determinism_hash(p, &b));
                assert_eq!(canonical_order(&a), b);
            }
        }
    }

    #[test]
    fn cache_security_provenance_observability_a11y() {
        for p in PROFILES {
            if has(p, 13) || has(p, 33) {
                let mut cache = BoundedCache::new(p, 2, 100);
                assert!(cache.is_empty());
                cache.put("a", 10).unwrap();
                cache.put("b", 10).unwrap();
                assert_eq!(cache.get("a"), Some(10));
                // "b" is now LRU and evicts first.
                assert_eq!(cache.put("c", 10).unwrap(), vec!["b".to_string()]);
                assert!(cache.put("huge", 101).is_err());
                assert_eq!(cache.total_bytes(), 20);
                assert_eq!(cache.invalidate_namespace(), 2);
                assert_eq!(streaming_chunks(250, 100).unwrap(), vec![100, 100, 50]);
                assert!(streaming_chunks(10, 0).is_err());
            }
            if has(p, 14) {
                assert!(capability_gate(p, &[p.capability]).is_ok());
                assert!(capability_gate(p, &[]).is_err());
                assert!(sandbox_path_check(&["/work"], "/work/a.png").is_ok());
                assert!(sandbox_path_check(&["/work"], "/work/../etc").is_err());
                assert!(sandbox_path_check(&["/work"], "/etc/passwd").is_err());
            }
            if has(p, 15) {
                let mut chain = ProvenanceChain::default();
                chain.append("agent", p.command);
                chain.append("human", p.approval);
                assert!(chain.verify());
                chain.events[0].action = "tampered".to_string();
                assert!(!chain.verify());
            }
            if has(p, 16) {
                let mut counters = BTreeMap::new();
                counters.insert("done".to_string(), 3u64);
                assert_eq!(
                    observability_snapshot(p, counters).unwrap().metric,
                    p.metric
                );
                let line = format!("{} {}42 done", p.code, p.id_prefix);
                assert!(validate_log_line(p, &line).is_ok());
                assert!(validate_log_line(p, "done").is_err());
            }
            if has(p, 17) {
                assert_eq!(a11y_spec(p).label_bn, p.label_bn);
                assert!(contrast_passes_aa((0, 0, 0), (255, 255, 255)));
                assert!(!contrast_passes_aa((128, 128, 128), (130, 130, 130)));
            }
        }
    }

    #[test]
    fn undo_collab_migration_tiers_telemetry_cost() {
        let base = map(&[("a", "1"), ("b", "2")]);
        let ours = map(&[("a", "9"), ("b", "2")]);
        let theirs = map(&[("a", "1"), ("b", "8")]);
        let (merged, conflicts) = merge3(&base, &ours, &theirs);
        assert!(conflicts.is_empty());
        assert_eq!(merged.get("a").map(|s| s.as_str()), Some("9"));
        assert_eq!(merged.get("b").map(|s| s.as_str()), Some("8"));
        let (_, conflicts) = merge3(&base, &ours, &map(&[("a", "7"), ("b", "2")]));
        assert_eq!(conflicts, vec!["a".to_string()]);
        assert_eq!(collab_diff(&base, &ours), vec!["a".to_string()]);
        for p in PROFILES {
            if has(p, 18) {
                assert_eq!(undo_inverse(p, p.command).unwrap(), p.undo);
                assert_eq!(recovery_plan(p, 10, 25).unwrap().journal_replay, 15);
                assert!(recovery_plan(p, 25, 10).is_err());
            }
            if has(p, 20) {
                assert_eq!(migration_plan(p, 1, 3).unwrap().steps.len(), 2);
                assert!(migration_plan(p, 3, 1).is_err());
                assert!(migration_plan(p, 2, 2).is_err());
            }
            if has(p, 34) {
                let plan = low_resource_plan(p);
                assert_eq!(plan.loss, p.loss);
                assert_eq!(plan.scale_percent, 50);
            }
            if has(p, 35) {
                let tiers = quality_tiers(p);
                assert_eq!(tiers.len(), 4);
                assert!(tiers.windows(2).all(|w| w[0].budget_ms <= w[1].budget_ms));
            }
            if has(p, 36) {
                assert!(telemetry_event(p, false, &["count"]).is_err());
                assert!(telemetry_event(p, true, &["scene"]).is_err());
                let event = telemetry_event(p, true, &["count"]).unwrap();
                assert!(event.transport_blocked);
            }
            if has(p, 37) {
                assert!(cost_estimate(p, 10, 100, 1000).within_cap);
                assert!(!cost_estimate(p, 10, 100, 999).within_cap);
            }
        }
    }

    #[test]
    fn approval_backup_concurrency_plugin_interop_asset() {
        for p in PROFILES {
            if has(p, 38) {
                let mut gate = ApprovalGate::new(p, 2, 100);
                assert_eq!(gate.approve("a", 10).unwrap(), ApprovalState::Pending);
                // Same approver twice does not reach quorum.
                assert_eq!(gate.approve("a", 10).unwrap(), ApprovalState::Pending);
                assert_eq!(gate.approve("b", 10).unwrap(), ApprovalState::Approved);
                let mut expired = ApprovalGate::new(p, 1, 5);
                assert!(expired.approve("a", 6).is_err());
                assert_eq!(expired.state, ApprovalState::Expired);
            }
            if has(p, 39) {
                assert_eq!(backup_plan(p).object, p.backup);
                assert!(restore_judge(p, "abc", "abc", false).is_ok());
                assert!(restore_judge(p, "abc", "def", false).is_err());
                assert!(restore_judge(p, "abc", "abc", true).is_err());
            }
            if has(p, 40) {
                let mut value = VersionedValue::new(1u32);
                assert_eq!(value.compare_and_swap(0, 2).unwrap(), 1);
                assert_eq!(
                    value.compare_and_swap(0, 3).unwrap_err().code(),
                    "harden.stale"
                );
                assert!(lock_order_ok(p, &[], p.lock_key));
            }
            if has(p, 41) {
                assert!(plugin_compat(p, 2, &[p.capability]));
                assert!(!plugin_compat(p, 3, &[p.capability]));
                assert!(!plugin_compat(p, 2, &[]));
            }
            if has(p, 42) {
                assert!(interop_spec(p).external_blocked);
            }
            if has(p, 43) {
                assert!(asset_pipeline_spec(p).license_required);
                assert_eq!(relink_score(true, true, true), 100);
                assert!(may_auto_relink(100, true));
                assert!(!may_auto_relink(100, false));
            }
        }
    }

    #[test]
    fn privacy_api_deprecation_release_ownership() {
        assert_eq!(
            redact("token=abc123 ok", &["abc123"]),
            "token=[redacted] ok"
        );
        assert!(api_compat((2, 1), (2, 0)));
        assert!(!api_compat((2, 1), (3, 0)));
        assert!(!api_compat((2, 1), (2, 2)));
        for p in PROFILES {
            if has(p, 44) {
                assert_eq!(privacy_plan(p).data_class, p.privacy);
            }
            if has(p, 45) {
                let (major, _) = api_version(p);
                assert!(major >= 1);
                assert!(api_compat(api_version(p), (major, 0)));
            }
            if has(p, 46) {
                assert!(!deprecation_judge(p, 0, 90, 89).removal_allowed);
                assert!(deprecation_judge(p, 0, 90, 90).removal_allowed);
                assert_eq!(deprecation_judge(p, 0, 90, 90).successor, p.command);
            }
            if has(p, 47) {
                assert_eq!(release_gate(p, &ReleaseEvidence::default()).len(), 5);
                let full = ReleaseEvidence {
                    tests_pass: true,
                    security_review: true,
                    docs_updated: true,
                    migration_tested: true,
                    rollback_plan: true,
                };
                assert!(release_gate(p, &full).is_empty());
            }
            if has(p, 50) {
                let owner = ownership(p);
                assert_eq!(owner.owner_role, p.owner_role);
                assert!(owner.named_owner.is_none());
            }
        }
    }
}
