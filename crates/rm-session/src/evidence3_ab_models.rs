//! Phase G writer 1 (A+B remaining): concrete execution models for
//! the dimensions Phase B/F left unclaimed in domains A (agentic
//! studio, RM-2001..3000) and B (RMScript, RM-3001..4000).
//!
//! Each workstream gets a seeded [`Envelope`]: an ordered,
//! capability-checked, audited key/value artifact carrying the
//! workstream id, title and real host command (see
//! `evidence3_ab_catalog`). The dimension models below execute real
//! behaviour on that envelope — export/import round-trips with loss
//! reports, bounded memory with eviction, undo/journal recovery,
//! three-way merge, migration fixtures, golden hashes, malformed
//! input handling, templates, cache/streaming, low-resource
//! fallback, quality tiers, cost/approval gates, backup/restore,
//! CAS concurrency, plugin hooks, asset relink, privacy redaction,
//! API-compatibility and deprecation windows, and a deterministic
//! operation-count performance budget.
//!
//! Honesty bounds (see `docs/mega/g-ab-evidence.md`): these are
//! in-process execution models, not a live editor/GPU host.
//! D12 is an operation-count measurement, not wall-clock/hardware
//! timing. D32 (distributed dispatch), D36 (telemetry transport),
//! D42 (glTF/USD/Blender exchange) and D47 (release-gate proof)
//! are deliberately NOT modelled or claimed here.

use std::collections::{BTreeMap, BTreeSet};

/// Export format header, version 1.
pub const ENVELOPE_FORMAT_V1: &str = "rm-evidence3/1";
/// Export format header, version 2 (`status` renamed to `state`).
pub const ENVELOPE_FORMAT_V2: &str = "rm-evidence3/2";
/// Current public API major version for compatibility checks.
pub const API_MAJOR: u32 = 1;
/// Current public API minor version for compatibility checks.
pub const API_MINOR: u32 = 3;

/// Typed model errors; no model path panics on bad input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModelError {
    /// Caller lacked the required capability.
    CapabilityDenied(String),
    /// Destructive/expensive action needs an approval token.
    ApprovalRequired,
    /// Compare-and-swap version mismatch.
    StaleVersion { expected: u64, actual: u64 },
    /// Single entry larger than the whole memory budget.
    Oversize { bytes: usize, cap: usize },
    /// Malformed import/backup text.
    Parse(String),
    /// Format/API version newer than supported.
    UnsupportedVersion(u32),
    /// Merge conflict on a key.
    Conflict(String),
    /// Backup checksum mismatch.
    Corrupt(String),
    /// Measured cost/operations above the cap.
    BudgetExceeded { measured: u64, cap: u64 },
    /// Feature used after its removal version.
    DeprecatedRemoved(String),
    /// Plugin/API version outside the compatible window.
    Incompatible(String),
}

/// FNV-1a 64-bit hash (deterministic across runs and platforms).
pub fn fnv1a64(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 14695981039346656037;
    for byte in bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(1099511628211);
    }
    hash
}

/// One append-only audit record (D15).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuditEntry {
    pub actor: String,
    pub op: String,
    pub key: String,
    pub input_hash: u64,
}

/// Agent-readable status snapshot (D16).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatusReport {
    pub workstream: String,
    pub entries: usize,
    pub version: u64,
    pub ops: u64,
    pub audit_len: usize,
    pub hash: u64,
}

/// One semantic diff row (D19).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiffEntry {
    pub key: String,
    pub before: Option<String>,
    pub after: Option<String>,
}

/// Quality tiers with explicit settings (D35).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QualityTier {
    Preview,
    Review,
    Final,
    Archival,
}

/// Concrete per-tier settings; losses vs Archival are explicit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TierSettings {
    pub scale_percent: u32,
    pub samples: u32,
    pub lossless: bool,
}

/// Settings for a quality tier (D35).
pub fn tier_settings(tier: QualityTier) -> TierSettings {
    match tier {
        QualityTier::Preview => TierSettings {
            scale_percent: 50,
            samples: 4,
            lossless: false,
        },
        QualityTier::Review => TierSettings {
            scale_percent: 75,
            samples: 16,
            lossless: false,
        },
        QualityTier::Final => TierSettings {
            scale_percent: 100,
            samples: 64,
            lossless: false,
        },
        QualityTier::Archival => TierSettings {
            scale_percent: 100,
            samples: 256,
            lossless: true,
        },
    }
}

/// Low-resource fallback plan with named quality losses (D34).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FallbackPlan {
    pub tier: QualityTier,
    pub cpu_only: bool,
    pub losses: Vec<String>,
}

/// Pick a tier that fits an operation budget, naming every loss
/// relative to the requested tier (D34). Never silently clamps:
/// the returned plan lists each downgrade.
pub fn select_fallback(budget_ops: u64, requested: QualityTier) -> FallbackPlan {
    let tiers = [
        QualityTier::Archival,
        QualityTier::Final,
        QualityTier::Review,
        QualityTier::Preview,
    ];
    let cost = |tier: QualityTier| -> u64 {
        let s = tier_settings(tier);
        u64::from(s.scale_percent) * u64::from(s.samples)
    };
    let start = tiers.iter().position(|t| *t == requested).unwrap_or(0);
    let mut chosen = QualityTier::Preview;
    for tier in &tiers[start..] {
        if cost(*tier) <= budget_ops {
            chosen = *tier;
            break;
        }
    }
    let mut losses = Vec::new();
    if chosen != requested {
        let want = tier_settings(requested);
        let got = tier_settings(chosen);
        losses.push(format!(
            "tier {requested:?} -> {chosen:?}: scale {}% -> {}%, samples {} -> {}",
            want.scale_percent, got.scale_percent, want.samples, got.samples
        ));
        if want.lossless && !got.lossless {
            losses.push("lossless output dropped".to_string());
        }
    }
    FallbackPlan {
        tier: chosen,
        cpu_only: budget_ops < cost(QualityTier::Final),
        losses,
    }
}

/// Cost estimate in milli-units (estimates, not billing) (D37).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CostEstimate {
    pub ops: u64,
    pub milli_units: u64,
}

/// Estimate cost and enforce cap + approval threshold (D37/D38):
/// above `cap` refuses, above `approval_threshold` needs approval.
pub fn check_cost(
    ops: u64,
    milli_per_op: u64,
    cap_milli: u64,
    approval_threshold_milli: u64,
    approved: bool,
) -> Result<CostEstimate, ModelError> {
    let estimate = CostEstimate {
        ops,
        milli_units: ops.saturating_mul(milli_per_op),
    };
    if estimate.milli_units > cap_milli {
        return Err(ModelError::BudgetExceeded {
            measured: estimate.milli_units,
            cap: cap_milli,
        });
    }
    if estimate.milli_units > approval_threshold_milli && !approved {
        return Err(ModelError::ApprovalRequired);
    }
    Ok(estimate)
}

/// Deterministic workload: executes `n` hash steps and returns the
/// measured operation count (D12 operation-count measurement; not
/// wall-clock or hardware timing).
pub fn measure_ops(n: u64) -> u64 {
    let mut acc: u64 = 0;
    let mut done: u64 = 0;
    while done < n {
        acc = acc.wrapping_add(fnv1a64(&done.to_le_bytes()) & 0xff);
        done += 1;
    }
    std::hint::black_box(acc);
    done
}

/// Enforce a performance budget on a measured op count (D12).
pub fn check_perf_budget(measured_ops: u64, budget_ops: u64) -> Result<u64, ModelError> {
    if measured_ops > budget_ops {
        return Err(ModelError::BudgetExceeded {
            measured: measured_ops,
            cap: budget_ops,
        });
    }
    Ok(measured_ops)
}

/// EN/BN status labels (D17). Unknown locales fall back to EN and
/// say so via the returned flag instead of silently pretending.
pub fn status_label(locale: &str, status: &str) -> (String, bool) {
    match (locale, status) {
        ("bn", "ready") => ("প্রস্তুত".to_string(), true),
        ("bn", "instantiated") => ("তৈরি".to_string(), true),
        ("en", _) => (status.to_string(), true),
        _ => (status.to_string(), false),
    }
}

/// Unicode-safe truncation on a char boundary (D17).
pub fn truncate_unicode(text: &str, max_chars: usize) -> String {
    text.chars().take(max_chars).collect()
}

/// WCAG contrast ratio between two sRGB colours (D17).
pub fn contrast_ratio(fg: (u8, u8, u8), bg: (u8, u8, u8)) -> f64 {
    fn luminance(c: (u8, u8, u8)) -> f64 {
        let channel = |v: u8| -> f64 {
            let s = f64::from(v) / 255.0;
            if s <= 0.03928 {
                s / 12.92
            } else {
                ((s + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * channel(c.0) + 0.7152 * channel(c.1) + 0.0722 * channel(c.2)
    }
    let (a, b) = (luminance(fg), luminance(bg));
    let (hi, lo) = if a >= b { (a, b) } else { (b, a) };
    (hi + 0.05) / (lo + 0.05)
}

/// API compatibility window check (D45): same major, client minor
/// not newer than the server minor.
pub fn check_api_compat(client_major: u32, client_minor: u32) -> Result<(), ModelError> {
    if client_major != API_MAJOR || client_minor > API_MINOR {
        return Err(ModelError::Incompatible(format!(
            "client {client_major}.{client_minor} vs api {API_MAJOR}.{API_MINOR}"
        )));
    }
    Ok(())
}

/// Deprecation window (D46): warning from `since`, removal at
/// `remove_in`; use after removal is a typed refusal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Deprecation {
    pub feature: String,
    pub since: u32,
    pub remove_in: u32,
}

/// Lifecycle state of a deprecated feature at a version (D46).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeprecationState {
    Active,
    Warning,
    Removed,
}

impl Deprecation {
    pub fn state_at(&self, version: u32) -> DeprecationState {
        if version >= self.remove_in {
            DeprecationState::Removed
        } else if version >= self.since {
            DeprecationState::Warning
        } else {
            DeprecationState::Active
        }
    }

    pub fn check_use(&self, version: u32) -> Result<DeprecationState, ModelError> {
        match self.state_at(version) {
            DeprecationState::Removed => {
                Err(ModelError::DeprecatedRemoved(self.feature.clone()))
            }
            state => Ok(state),
        }
    }
}

/// Capability-scoped plugin hook with a compatibility window (D41).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PluginHook {
    pub name: String,
    pub capability: String,
    pub min_api: u32,
    pub max_api: u32,
}

/// Registry of plugin hooks (D41).
#[derive(Debug, Default)]
pub struct HookRegistry {
    hooks: Vec<PluginHook>,
}

impl HookRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    /// Register a hook: capability must be granted and the current
    /// API major must lie inside the hook's window.
    pub fn register(
        &mut self,
        hook: PluginHook,
        granted: &BTreeSet<String>,
    ) -> Result<(), ModelError> {
        if !granted.contains(&hook.capability) {
            return Err(ModelError::CapabilityDenied(hook.capability.clone()));
        }
        if API_MAJOR < hook.min_api || API_MAJOR > hook.max_api {
            return Err(ModelError::Incompatible(format!(
                "hook {} wants api {}..={}, current {API_MAJOR}",
                hook.name, hook.min_api, hook.max_api
            )));
        }
        if self.hooks.iter().any(|h| h.name == hook.name) {
            return Err(ModelError::Conflict(hook.name.clone()));
        }
        self.hooks.push(hook);
        Ok(())
    }

    pub fn names(&self) -> Vec<&str> {
        self.hooks.iter().map(|h| h.name.as_str()).collect()
    }
}

/// Asset identity record for the asset pipeline model (D43).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssetRecord {
    pub id: String,
    pub content_hash: u64,
    pub path: String,
    pub license: String,
}

/// Validate asset records: stable id, non-empty license metadata,
/// unique ids (D43).
pub fn validate_assets(records: &[AssetRecord]) -> Result<(), ModelError> {
    let mut ids = BTreeSet::new();
    for record in records {
        if record.id.is_empty() || record.license.is_empty() {
            return Err(ModelError::Parse(format!(
                "asset {} missing id or license",
                record.id
            )));
        }
        if !ids.insert(record.id.clone()) {
            return Err(ModelError::Conflict(record.id.clone()));
        }
    }
    Ok(())
}

/// Relink a moved asset by content hash, not by path (D43).
/// Returns the updated record, or `None` when no hash matches.
pub fn relink_asset(
    records: &[AssetRecord],
    content_hash: u64,
    new_path: &str,
) -> Option<AssetRecord> {
    records
        .iter()
        .find(|r| r.content_hash == content_hash)
        .map(|r| AssetRecord {
            path: new_path.to_string(),
            ..r.clone()
        })
}

/// Bounded cache with eviction, invalidation and hit/miss counts
/// (D33).
#[derive(Debug)]
pub struct BoundedCache {
    cap_entries: usize,
    map: BTreeMap<String, String>,
    order: Vec<String>,
    pub hits: u64,
    pub misses: u64,
}

impl BoundedCache {
    pub fn new(cap_entries: usize) -> Self {
        Self {
            cap_entries: cap_entries.max(1),
            map: BTreeMap::new(),
            order: Vec::new(),
            hits: 0,
            misses: 0,
        }
    }

    pub fn get(&mut self, key: &str) -> Option<String> {
        match self.map.get(key) {
            Some(value) => {
                self.hits += 1;
                Some(value.clone())
            }
            None => {
                self.misses += 1;
                None
            }
        }
    }

    /// Insert, evicting oldest entries past the cap (D33).
    /// Returns the evicted keys so eviction is never silent.
    pub fn put(&mut self, key: &str, value: &str) -> Vec<String> {
        if !self.map.contains_key(key) {
            self.order.push(key.to_string());
        }
        self.map.insert(key.to_string(), value.to_string());
        let mut evicted = Vec::new();
        while self.map.len() > self.cap_entries {
            let oldest = self.order.remove(0);
            self.map.remove(&oldest);
            evicted.push(oldest);
        }
        evicted
    }

    /// Invalidate every key with a prefix; returns the count (D33).
    pub fn invalidate_prefix(&mut self, prefix: &str) -> usize {
        let doomed: Vec<String> = self
            .map
            .keys()
            .filter(|k| k.starts_with(prefix))
            .cloned()
            .collect();
        for key in &doomed {
            self.map.remove(key);
        }
        self.order.retain(|k| !doomed.contains(k));
        doomed.len()
    }

    pub fn len(&self) -> usize {
        self.map.len()
    }

    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }
}

/// Deterministic malformed-input generator for property tests
/// (D24): seeded LCG mutations of a valid export. Same seed, same
/// inputs, on every platform.
pub fn malformed_inputs(seed: u64, count: usize, valid: &str) -> Vec<String> {
    let mut state = seed ^ 0x9e3779b97f4a7c15;
    let mut next = move || {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (state >> 33) as u32
    };
    let bytes = valid.as_bytes();
    let mut out = Vec::new();
    for _ in 0..count {
        let mut mutated = bytes.to_vec();
        let edits = 1 + (next() % 4) as usize;
        for _ in 0..edits {
            if mutated.is_empty() {
                break;
            }
            let idx = (next() as usize) % mutated.len();
            match next() % 3 {
                0 => mutated[idx] = b'?',
                1 => {
                    mutated.remove(idx);
                }
                _ => mutated.insert(idx, b'\n'),
            }
        }
        out.push(String::from_utf8_lossy(&mutated).into_owned());
    }
    out
}

/// The per-workstream execution envelope. Seeded from the catalog
/// (workstream, title, real host command); every dimension model
/// below executes against this state.
#[derive(Debug, Clone)]
pub struct Envelope {
    pub workstream: String,
    pub title: String,
    entries: BTreeMap<String, String>,
    order: Vec<String>,
    version: u64,
    ops: u64,
    audit: Vec<AuditEntry>,
    undo_stack: Vec<BTreeMap<String, String>>,
    journal: Vec<String>,
    capabilities: BTreeSet<String>,
}

impl Envelope {
    /// Seed an envelope for one workstream (D28 template source).
    pub fn seed(workstream: &str, title: &str, host_command: &str) -> Self {
        let mut entries = BTreeMap::new();
        entries.insert("host".to_string(), host_command.to_string());
        entries.insert("status".to_string(), "ready".to_string());
        entries.insert("title".to_string(), title.to_string());
        entries.insert("workstream".to_string(), workstream.to_string());
        let order = entries.keys().cloned().collect();
        let mut capabilities = BTreeSet::new();
        capabilities.insert("read".to_string());
        capabilities.insert("write".to_string());
        Self {
            workstream: workstream.to_string(),
            title: title.to_string(),
            entries,
            order,
            version: 1,
            ops: 0,
            audit: Vec::new(),
            undo_stack: Vec::new(),
            journal: Vec::new(),
            capabilities,
        }
    }

    /// Instantiate a named template from the seed (D28): required
    /// keys must survive, status flips to `instantiated`.
    pub fn instantiate_template(
        workstream: &str,
        title: &str,
        host_command: &str,
        template: &str,
    ) -> Result<Self, ModelError> {
        let mut env = Self::seed(workstream, title, host_command);
        env.set("template", template, "template")?;
        env.set("status", "instantiated", "template")?;
        for required in ["host", "status", "title", "workstream", "template"] {
            if !env.entries.contains_key(required) {
                return Err(ModelError::Parse(format!(
                    "template missing {required}"
                )));
            }
        }
        Ok(env)
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        self.entries.get(key).map(String::as_str)
    }

    pub fn version(&self) -> u64 {
        self.version
    }

    pub fn ops(&self) -> u64 {
        self.ops
    }

    fn require(&self, capability: &str) -> Result<(), ModelError> {
        if self.capabilities.contains(capability) {
            Ok(())
        } else {
            Err(ModelError::CapabilityDenied(capability.to_string()))
        }
    }

    /// Grant a capability explicitly (D14); grants are audited.
    pub fn grant(&mut self, capability: &str, actor: &str) {
        self.capabilities.insert(capability.to_string());
        self.audit.push(AuditEntry {
            actor: actor.to_string(),
            op: "grant".to_string(),
            key: capability.to_string(),
            input_hash: fnv1a64(capability.as_bytes()),
        });
    }

    /// Capability-checked, audited, journaled, undoable write
    /// (D14/D15/D18). Keys may not contain `=` or newlines.
    pub fn set(&mut self, key: &str, value: &str, actor: &str) -> Result<(), ModelError> {
        self.set_with_capability("write", key, value, actor)
    }

    /// Write under a named capability (D14).
    pub fn set_with_capability(
        &mut self,
        capability: &str,
        key: &str,
        value: &str,
        actor: &str,
    ) -> Result<(), ModelError> {
        self.require(capability)?;
        if key.is_empty() || key.contains('=') || key.contains('\n') {
            return Err(ModelError::Parse(format!("bad key {key:?}")));
        }
        self.undo_stack.push(self.entries.clone());
        if !self.entries.contains_key(key) {
            self.order.push(key.to_string());
        }
        self.entries.insert(key.to_string(), value.to_string());
        self.version += 1;
        self.ops += 1;
        self.journal.push(format!("set {key}={value}"));
        self.audit.push(AuditEntry {
            actor: actor.to_string(),
            op: "set".to_string(),
            key: key.to_string(),
            input_hash: fnv1a64(format!("{key}={value}").as_bytes()),
        });
        Ok(())
    }

    /// Compare-and-swap write: stale writers are rejected (D40).
    pub fn set_cas(
        &mut self,
        expected_version: u64,
        key: &str,
        value: &str,
        actor: &str,
    ) -> Result<(), ModelError> {
        if expected_version != self.version {
            return Err(ModelError::StaleVersion {
                expected: expected_version,
                actual: self.version,
            });
        }
        self.set(key, value, actor)
    }

    /// Bounded-memory write (D13): evicts oldest non-protected
    /// entries until the byte budget fits; a single entry larger
    /// than the cap is refused, never silently clamped. Returns
    /// the evicted keys.
    pub fn set_bounded(
        &mut self,
        cap_bytes: usize,
        key: &str,
        value: &str,
        actor: &str,
    ) -> Result<Vec<String>, ModelError> {
        let entry_bytes = key.len() + value.len();
        if entry_bytes > cap_bytes {
            return Err(ModelError::Oversize {
                bytes: entry_bytes,
                cap: cap_bytes,
            });
        }
        self.set(key, value, actor)?;
        let protected = ["host", "status", "title", "workstream"];
        let mut evicted = Vec::new();
        while self.total_bytes() > cap_bytes {
            let Some(oldest) = self
                .order
                .iter()
                .find(|k| !protected.contains(&k.as_str()) && k.as_str() != key)
                .cloned()
            else {
                break;
            };
            self.entries.remove(&oldest);
            self.order.retain(|k| k != &oldest);
            evicted.push(oldest);
        }
        Ok(evicted)
    }

    fn total_bytes(&self) -> usize {
        self.entries.iter().map(|(k, v)| k.len() + v.len()).sum()
    }

    /// Undo the last write (D18). Returns false when empty.
    pub fn undo(&mut self) -> bool {
        match self.undo_stack.pop() {
            Some(previous) => {
                self.entries = previous;
                self.order = self.entries.keys().cloned().collect();
                self.version += 1;
                self.ops += 1;
                true
            }
            None => false,
        }
    }

    /// The write journal, for crash recovery replay (D18).
    pub fn journal(&self) -> &[String] {
        &self.journal
    }

    /// Recover an envelope by replaying a journal onto a fresh
    /// seed (D18). Malformed journal lines are typed errors.
    pub fn recover(
        workstream: &str,
        title: &str,
        host_command: &str,
        journal: &[String],
    ) -> Result<Self, ModelError> {
        let mut env = Self::seed(workstream, title, host_command);
        for line in journal {
            let Some(rest) = line.strip_prefix("set ") else {
                return Err(ModelError::Parse(format!("bad journal line {line:?}")));
            };
            let Some((key, value)) = rest.split_once('=') else {
                return Err(ModelError::Parse(format!("bad journal line {line:?}")));
            };
            env.set(key, value, "recovery")?;
        }
        Ok(env)
    }

    /// Canonical serialization: sorted `key=value` lines (D11).
    pub fn canonical(&self) -> String {
        let mut out = String::new();
        for (key, value) in &self.entries {
            out.push_str(key);
            out.push('=');
            out.push_str(value);
            out.push('\n');
        }
        out
    }

    /// Golden hash of the canonical form (D11/D23).
    pub fn golden_hash(&self) -> u64 {
        fnv1a64(self.canonical().as_bytes())
    }

    /// Export to the versioned text format (D08). Keys starting
    /// `x-` are not representable and are reported as loss, never
    /// dropped silently.
    pub fn export_text(&self) -> (String, Vec<String>) {
        let mut loss = Vec::new();
        let mut out = String::new();
        out.push_str(ENVELOPE_FORMAT_V1);
        out.push('\n');
        for (key, value) in &self.entries {
            if key.starts_with("x-") {
                loss.push(key.clone());
                continue;
            }
            out.push_str(key);
            out.push('=');
            out.push_str(&value.replace('\\', "\\\\").replace('\n', "\\n"));
            out.push('\n');
        }
        (out, loss)
    }

    /// Import an exported envelope (D08). Accepts format v1 and
    /// v2 (migrating `state` back to `status`, D20); newer
    /// versions and malformed lines are typed errors (D24).
    pub fn import_text(text: &str) -> Result<Self, ModelError> {
        let mut lines = text.lines();
        let header = lines
            .next()
            .ok_or_else(|| ModelError::Parse("empty import".to_string()))?;
        let version = match header {
            ENVELOPE_FORMAT_V1 => 1,
            ENVELOPE_FORMAT_V2 => 2,
            other => {
                if let Some(v) = other.strip_prefix("rm-evidence3/") {
                    let parsed: u32 = v
                        .parse()
                        .map_err(|_| ModelError::Parse(format!("bad header {other:?}")))?;
                    return Err(ModelError::UnsupportedVersion(parsed));
                }
                return Err(ModelError::Parse(format!("bad header {other:?}")));
            }
        };
        let mut entries: BTreeMap<String, String> = BTreeMap::new();
        for line in lines {
            if line.is_empty() {
                continue;
            }
            let Some((key, raw)) = line.split_once('=') else {
                return Err(ModelError::Parse(format!("bad line {line:?}")));
            };
            if key.is_empty() {
                return Err(ModelError::Parse(format!("empty key in {line:?}")));
            }
            let key = if version == 2 && key == "state" {
                "status"
            } else {
                key
            };
            let value = raw.replace("\\n", "\n").replace("\\\\", "\\");
            if entries.insert(key.to_string(), value).is_some() {
                return Err(ModelError::Parse(format!("duplicate key {key}")));
            }
        }
        for required in ["host", "status", "title", "workstream"] {
            if !entries.contains_key(required) {
                return Err(ModelError::Parse(format!("missing {required}")));
            }
        }
        let workstream = entries["workstream"].clone();
        let title = entries["title"].clone();
        let order = entries.keys().cloned().collect();
        let mut capabilities = BTreeSet::new();
        capabilities.insert("read".to_string());
        capabilities.insert("write".to_string());
        Ok(Self {
            workstream,
            title,
            entries,
            order,
            version: 1,
            ops: 0,
            audit: Vec::new(),
            undo_stack: Vec::new(),
            journal: Vec::new(),
            capabilities,
        })
    }

    /// Migrate a v1 export to v2 (`status` -> `state`) (D20).
    /// The fixture path is exercised by tests for every
    /// workstream seed.
    pub fn migrate_v1_to_v2(text: &str) -> Result<String, ModelError> {
        let env = Self::import_text(text)?;
        let mut out = String::new();
        out.push_str(ENVELOPE_FORMAT_V2);
        out.push('\n');
        for (key, value) in &env.entries {
            let key = if key == "status" { "state" } else { key.as_str() };
            out.push_str(key);
            out.push('=');
            out.push_str(&value.replace('\\', "\\\\").replace('\n', "\\n"));
            out.push('\n');
        }
        Ok(out)
    }

    /// Audit log (D15).
    pub fn audit_log(&self) -> &[AuditEntry] {
        &self.audit
    }

    /// Who last wrote a key, from the audit log (D15).
    pub fn provenance(&self, key: &str) -> Option<&AuditEntry> {
        self.audit.iter().rev().find(|e| e.key == key)
    }

    /// Agent-readable status (D16).
    pub fn status_report(&self) -> StatusReport {
        StatusReport {
            workstream: self.workstream.clone(),
            entries: self.entries.len(),
            version: self.version,
            ops: self.ops,
            audit_len: self.audit.len(),
            hash: self.golden_hash(),
        }
    }

    /// Semantic diff against another envelope (D19).
    pub fn diff(&self, other: &Envelope) -> Vec<DiffEntry> {
        let keys: BTreeSet<&String> = self.entries.keys().chain(other.entries.keys()).collect();
        let mut out = Vec::new();
        for key in keys {
            let before = self.entries.get(key);
            let after = other.entries.get(key);
            if before != after {
                out.push(DiffEntry {
                    key: key.clone(),
                    before: before.cloned(),
                    after: after.cloned(),
                });
            }
        }
        out
    }

    /// Three-way merge (D19): disjoint edits merge, divergent
    /// edits to the same key are a typed conflict.
    pub fn merge(base: &Envelope, left: &Envelope, right: &Envelope) -> Result<Envelope, ModelError> {
        let mut merged = base.clone();
        let keys: BTreeSet<&String> = base
            .entries
            .keys()
            .chain(left.entries.keys())
            .chain(right.entries.keys())
            .collect();
        for key in keys {
            let b = base.entries.get(key);
            let l = left.entries.get(key);
            let r = right.entries.get(key);
            let chosen = if l == r {
                l
            } else if l == b {
                r
            } else if r == b {
                l
            } else {
                return Err(ModelError::Conflict(key.clone()));
            };
            match chosen {
                Some(value) => {
                    merged.entries.insert(key.clone(), value.clone());
                }
                None => {
                    merged.entries.remove(key);
                }
            }
        }
        merged.order = merged.entries.keys().cloned().collect();
        merged.version += 1;
        Ok(merged)
    }

    /// Bounded streaming of entries in sorted chunks (D33):
    /// chunk size is capped, order is deterministic.
    pub fn stream_chunks(&self, chunk_size: usize) -> Vec<Vec<(String, String)>> {
        let size = chunk_size.clamp(1, 64);
        let pairs: Vec<(String, String)> = self
            .entries
            .iter()
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();
        pairs.chunks(size).map(|c| c.to_vec()).collect()
    }

    /// Destructive clear behind an approval token (D38).
    pub fn clear_with_approval(&mut self, token: Option<&str>) -> Result<(), ModelError> {
        self.require("write")?;
        if token != Some("confirm-clear") {
            return Err(ModelError::ApprovalRequired);
        }
        self.undo_stack.push(self.entries.clone());
        let protected: Vec<(String, String)> = ["host", "status", "title", "workstream"]
            .iter()
            .filter_map(|k| self.entries.get(*k).map(|v| (k.to_string(), v.clone())))
            .collect();
        self.entries = protected.into_iter().collect();
        self.order = self.entries.keys().cloned().collect();
        self.version += 1;
        self.ops += 1;
        Ok(())
    }

    /// Checksummed backup snapshot (D39).
    pub fn backup(&self) -> String {
        let (text, _loss) = self.export_text();
        format!("{text}checksum={:016x}\n", fnv1a64(text.as_bytes()))
    }

    /// Restore a backup; corruption is refused, never repaired
    /// silently (D39).
    pub fn restore(text: &str) -> Result<Self, ModelError> {
        let Some(idx) = text.rfind("checksum=") else {
            return Err(ModelError::Corrupt("missing checksum".to_string()));
        };
        let (body, tail) = text.split_at(idx);
        let expected = tail
            .trim()
            .strip_prefix("checksum=")
            .ok_or_else(|| ModelError::Corrupt("bad checksum line".to_string()))?;
        let actual = format!("{:016x}", fnv1a64(body.as_bytes()));
        if expected != actual {
            return Err(ModelError::Corrupt(format!(
                "checksum {expected} != {actual}"
            )));
        }
        Self::import_text(body)
    }

    /// Privacy-minimized export (D44): sensitive keys are masked,
    /// `x-private` keys are deleted from the export entirely.
    pub fn redacted_export(&self, sensitive: &[&str]) -> String {
        let mut out = String::new();
        out.push_str(ENVELOPE_FORMAT_V1);
        out.push('\n');
        for (key, value) in &self.entries {
            if key.starts_with("x-private") {
                continue;
            }
            out.push_str(key);
            out.push('=');
            if sensitive.contains(&key.as_str()) {
                out.push_str("[redacted]");
            } else {
                out.push_str(value);
            }
            out.push('\n');
        }
        out
    }

    /// Retention deletion (D44): purge keys with a prefix,
    /// returning how many were deleted.
    pub fn purge_prefix(&mut self, prefix: &str) -> usize {
        let doomed: Vec<String> = self
            .entries
            .keys()
            .filter(|k| k.starts_with(prefix))
            .cloned()
            .collect();
        for key in &doomed {
            self.entries.remove(key);
        }
        self.order.retain(|k| !doomed.contains(k));
        if !doomed.is_empty() {
            self.version += 1;
            self.ops += 1;
        }
        doomed.len()
    }
}

/// Model symbol backing a claimed dimension, used by the
/// validator to tie every claimed cell to a concrete function in
/// this file or `evidence3_ab_hosts`. `None` for dimensions this
/// phase deliberately does not claim (D32/D36/D42/D47) and for
/// dimensions claimed in earlier phases.
pub fn dim_model_symbol(dim: u8) -> Option<&'static str> {
    Some(match dim {
        8 => "export_text",
        11 => "golden_hash",
        12 => "measure_ops",
        13 => "set_bounded",
        14 => "set_with_capability",
        15 => "provenance",
        16 => "status_report",
        17 => "contrast_ratio",
        18 => "recover",
        19 => "merge",
        20 => "migrate_v1_to_v2",
        22 => "run_tutorial",
        23 => "golden_hash",
        24 => "malformed_inputs",
        28 => "instantiate_template",
        31 => "bind_host",
        33 => "BoundedCache",
        34 => "select_fallback",
        35 => "tier_settings",
        37 => "check_cost",
        38 => "clear_with_approval",
        39 => "restore",
        40 => "set_cas",
        41 => "HookRegistry",
        43 => "relink_asset",
        44 => "redacted_export",
        45 => "check_api_compat",
        46 => "Deprecation",
        48 => "acceptance_demo",
        49 => "proof_manifest",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Envelope {
        Envelope::seed("A01", "Agent skill routing and discovery", "command_registry")
    }

    #[test]
    fn export_import_round_trip_with_loss_report() {
        let mut env = sample();
        env.set("note", "hello\nworld", "test").expect("set");
        env.set("x-local", "scratch", "test").expect("set");
        let (text, loss) = env.export_text();
        assert_eq!(loss, vec!["x-local".to_string()]);
        let back = Envelope::import_text(&text).expect("import");
        assert_eq!(back.get("note"), Some("hello\nworld"));
        assert_eq!(back.get("workstream"), Some("A01"));
        assert_eq!(back.get("x-local"), None);
    }

    #[test]
    fn determinism_and_golden_hash_are_order_independent() {
        let mut a = sample();
        a.set("k1", "v1", "t").expect("set");
        a.set("k2", "v2", "t").expect("set");
        let mut b = sample();
        b.set("k2", "v2", "t").expect("set");
        b.set("k1", "v1", "t").expect("set");
        assert_eq!(a.canonical(), b.canonical());
        assert_eq!(a.golden_hash(), b.golden_hash());
        assert_ne!(a.golden_hash(), sample().golden_hash());
    }

    #[test]
    fn memory_budget_evicts_oldest_and_refuses_oversize() {
        let mut env = sample();
        let base = env.total_bytes();
        env.set_bounded(base + 40, "a", "1234567890", "t")
            .expect("bounded");
        let evicted = env
            .set_bounded(base + 40, "b", "1234567890", "t")
            .expect("bounded");
        assert!(!evicted.is_empty() || env.total_bytes() <= base + 40);
        let err = env.set_bounded(8, "big", "123456789", "t");
        assert!(matches!(err, Err(ModelError::Oversize { .. })));
    }

    #[test]
    fn capability_audit_and_provenance() {
        let mut env = sample();
        let denied = env.set_with_capability("export", "k", "v", "mallory");
        assert!(matches!(denied, Err(ModelError::CapabilityDenied(_))));
        env.grant("export", "admin");
        env.set_with_capability("export", "k", "v", "alice")
            .expect("granted");
        assert_eq!(
            env.provenance("k").map(|e| e.actor.as_str()),
            Some("alice")
        );
        assert!(!env.audit_log().is_empty());
        assert_eq!(env.status_report().workstream, "A01");
    }

    #[test]
    fn undo_and_journal_recovery() {
        let mut env = sample();
        env.set("step", "one", "t").expect("set");
        env.set("step", "two", "t").expect("set");
        assert!(env.undo());
        assert_eq!(env.get("step"), Some("one"));
        let journal = env.journal().to_vec();
        let recovered = Envelope::recover(
            "A01",
            "Agent skill routing and discovery",
            "command_registry",
            &journal,
        )
        .expect("recover");
        assert_eq!(recovered.get("step"), Some("two"));
        assert!(Envelope::recover("A01", "t", "h", &["bogus".to_string()]).is_err());
    }

    #[test]
    fn diff_and_three_way_merge() {
        let base = sample();
        let mut left = base.clone();
        left.set("a", "1", "t").expect("set");
        let mut right = base.clone();
        right.set("b", "2", "t").expect("set");
        let merged = Envelope::merge(&base, &left, &right).expect("merge");
        assert_eq!(merged.get("a"), Some("1"));
        assert_eq!(merged.get("b"), Some("2"));
        assert_eq!(base.diff(&merged).len(), 2);
        let mut clash = base.clone();
        clash.set("a", "9", "t").expect("set");
        assert!(matches!(
            Envelope::merge(&base, &left, &clash),
            Err(ModelError::Conflict(_))
        ));
    }

    #[test]
    fn migration_fixture_and_future_version_refusal() {
        let env = sample();
        let (v1, _) = env.export_text();
        let v2 = Envelope::migrate_v1_to_v2(&v1).expect("migrate");
        assert!(v2.starts_with(ENVELOPE_FORMAT_V2));
        assert!(v2.contains("state=ready"));
        let back = Envelope::import_text(&v2).expect("import v2");
        assert_eq!(back.get("status"), Some("ready"));
        let future = v1.replacen(ENVELOPE_FORMAT_V1, "rm-evidence3/99", 1);
        assert!(matches!(
            Envelope::import_text(&future),
            Err(ModelError::UnsupportedVersion(99))
        ));
    }

    #[test]
    fn malformed_inputs_never_panic() {
        let (valid, _) = sample().export_text();
        for mutated in malformed_inputs(42, 256, &valid) {
            // Ok or typed Err are both acceptable; panic is not.
            let _ = Envelope::import_text(&mutated);
            let _ = Envelope::restore(&mutated);
        }
        assert_eq!(
            malformed_inputs(42, 8, &valid),
            malformed_inputs(42, 8, &valid)
        );
    }

    #[test]
    fn template_cache_streaming_and_fallback() {
        let env = Envelope::instantiate_template(
            "B04",
            "Scene API",
            "script_run",
            "scene-starter",
        )
        .expect("template");
        assert_eq!(env.get("status"), Some("instantiated"));
        assert_eq!(env.get("template"), Some("scene-starter"));
        let chunks = env.stream_chunks(2);
        assert!(chunks.iter().all(|c| c.len() <= 2));
        let mut cache = BoundedCache::new(2);
        cache.put("a", "1");
        cache.put("b", "2");
        let evicted = cache.put("c", "3");
        assert_eq!(evicted, vec!["a".to_string()]);
        assert_eq!(cache.get("c"), Some("3".to_string()));
        assert_eq!(cache.get("a"), None);
        assert_eq!(cache.invalidate_prefix("b"), 1);
        let plan = select_fallback(100, QualityTier::Archival);
        assert_eq!(plan.tier, QualityTier::Preview);
        assert!(plan.cpu_only);
        assert!(!plan.losses.is_empty());
        assert_eq!(tier_settings(QualityTier::Archival).samples, 256);
    }

    #[test]
    fn cost_approval_backup_and_cas() {
        assert!(matches!(
            check_cost(1000, 10, 100, 50, true),
            Err(ModelError::BudgetExceeded { .. })
        ));
        assert!(matches!(
            check_cost(10, 10, 1000, 50, false),
            Err(ModelError::ApprovalRequired)
        ));
        assert!(check_cost(10, 10, 1000, 50, true).is_ok());
        let mut env = sample();
        assert!(matches!(
            env.clear_with_approval(None),
            Err(ModelError::ApprovalRequired)
        ));
        let backup = env.backup();
        let restored = Envelope::restore(&backup).expect("restore");
        assert_eq!(restored.golden_hash(), env.golden_hash());
        let corrupt = backup.replacen("ready", "tampered", 1);
        assert!(matches!(
            Envelope::restore(&corrupt),
            Err(ModelError::Corrupt(_))
        ));
        let version = env.version();
        env.set_cas(version, "k", "v", "t").expect("cas");
        assert!(matches!(
            env.set_cas(version, "k", "v2", "t"),
            Err(ModelError::StaleVersion { .. })
        ));
    }

    #[test]
    fn plugin_asset_privacy_compat_deprecation() {
        let mut granted = BTreeSet::new();
        granted.insert("read".to_string());
        let mut hooks = HookRegistry::new();
        hooks
            .register(
                PluginHook {
                    name: "lint".to_string(),
                    capability: "read".to_string(),
                    min_api: 1,
                    max_api: 1,
                },
                &granted,
            )
            .expect("hook");
        assert_eq!(hooks.names(), vec!["lint"]);
        assert!(hooks
            .register(
                PluginHook {
                    name: "future".to_string(),
                    capability: "read".to_string(),
                    min_api: 99,
                    max_api: 99,
                },
                &granted,
            )
            .is_err());
        let records = vec![AssetRecord {
            id: "hero".to_string(),
            content_hash: 7,
            path: "old/hero.glb".to_string(),
            license: "CC0".to_string(),
        }];
        validate_assets(&records).expect("assets");
        let moved = relink_asset(&records, 7, "new/hero.glb").expect("relink");
        assert_eq!(moved.path, "new/hero.glb");
        assert!(relink_asset(&records, 8, "x").is_none());
        let mut env = sample();
        env.set("x-private-note", "secret", "t").expect("set");
        env.set("owner", "someone", "t").expect("set");
        let redacted = env.redacted_export(&["owner"]);
        assert!(!redacted.contains("secret"));
        assert!(redacted.contains("[redacted]"));
        assert_eq!(env.purge_prefix("x-private"), 1);
        assert!(check_api_compat(1, 3).is_ok());
        assert!(check_api_compat(2, 0).is_err());
        let dep = Deprecation {
            feature: "old_flag".to_string(),
            since: 2,
            remove_in: 4,
        };
        assert_eq!(dep.check_use(1).expect("active"), DeprecationState::Active);
        assert_eq!(
            dep.check_use(3).expect("warning"),
            DeprecationState::Warning
        );
        assert!(dep.check_use(4).is_err());
    }

    #[test]
    fn perf_budget_and_accessibility() {
        assert_eq!(measure_ops(100), 100);
        assert!(check_perf_budget(100, 100).is_ok());
        assert!(check_perf_budget(101, 100).is_err());
        assert_eq!(status_label("bn", "ready").0, "প্রস্তুত");
        assert!(!status_label("xx", "ready").1);
        assert_eq!(truncate_unicode("প্রস্তুতabc", 3).chars().count(), 3);
        assert!(contrast_ratio((0, 0, 0), (255, 255, 255)) > 20.0);
        assert!(contrast_ratio((10, 10, 10), (250, 250, 250)) >= 4.5);
    }
}
