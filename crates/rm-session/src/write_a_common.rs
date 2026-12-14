//! WRITE-ONLY phase, domain A (Agentic Studio, RM-2001..3000):
//! shared dimension engines for the cells Phase H left unwritten
//! (the 328 missing cells in `docs/mega/h-a-cells.md` on branch
//! `mega/h-a`, plus D50 for all 20 workstreams = 348 cells).
//!
//! Honesty rule, learned from the Phase G audit that zeroed the
//! generic seeded envelope: this file contains NO cell evidence
//! by itself. It provides real, bounded, deterministic engines
//! for the cross-cutting dimensions (memory, web, distributed,
//! cache, telemetry, DCC exchange, release gate, runbook, ...).
//! Each workstream file (`write_a_01_05` .. `write_a_16_20`)
//! feeds these engines a `Subject` built from that workstream's
//! actual `agent_*` types/validators and a workstream-specific
//! `Profile` (its own CLI verb, web degradation, DCC target and
//! losses, telemetry allowlist, runbook, ...), and pins the
//! outcome in a per-cell test. Nothing here is verified: the
//! modules are unwired (new files only), no CI has run, and the
//! ledger must not count any of these cells until an integrator
//! wires `write_a_*` into `lib.rs` and CI judges them.
//!
//! Local-first rule for external surfaces: web, distributed,
//! telemetry, DCC and release are modelled as local hosts /
//! spools / envelopes with explicit degradation and loss
//! reporting. No network, no wall clock (abstract ticks), no
//! randomness, no filesystem. A future host adapter may carry
//! these envelopes over a real transport; it may not widen the
//! allowlists, caps or gates defined here.

#![allow(dead_code)]

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::agent_safety::fnv1a64;

/// One unit of real workstream work, derived by the caller from
/// a real `agent_*` value (a skill id and its keyword count, a
/// plan task and its estimate, a bone and its length, a tool
/// span and its duration, ...). `digest` is over the id plus
/// the caller's content string, so tampering is detectable.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkItem {
    pub id: String,
    pub weight: u64,
    pub cost_units: u64,
    pub bytes: u64,
    pub pinned: bool,
    pub digest: u64,
}

pub fn work_item(id: &str, weight: u64, cost_units: u64, bytes: u64, pinned: bool) -> WorkItem {
    WorkItem {
        id: id.to_string(),
        weight: weight.max(1),
        cost_units,
        bytes,
        pinned,
        digest: fnv1a64(format!("{id}:{weight}:{cost_units}:{bytes}").as_bytes(), 0),
    }
}

/// The workstream subject under test: its real items plus the
/// verdict string its own validator produced for the fixture.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Subject {
    pub workstream: String,
    pub artifact: String,
    pub verdict: String,
    pub items: Vec<WorkItem>,
}

impl Subject {
    pub fn total_bytes(&self) -> u64 {
        self.items.iter().map(|i| i.bytes).sum()
    }
    pub fn total_cost(&self) -> u64 {
        self.items.iter().map(|i| i.cost_units).sum()
    }
    pub fn total_weight(&self) -> u64 {
        self.items.iter().map(|i| i.weight).sum()
    }
    pub fn subject_digest(&self) -> u64 {
        let mut acc = fnv1a64(self.verdict.as_bytes(), 0);
        for item in &self.items {
            acc = fnv1a64(item.id.as_bytes(), acc ^ item.digest);
        }
        acc
    }
}

/// Workstream-specific parameters for every cross-cutting
/// dimension. Every field is filled per workstream in the
/// `write_a_*` files; there are no shared defaults, so a test
/// that pins a profile value pins that workstream's behaviour.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Profile {
    pub workstream: &'static str,
    pub title: &'static str,
    pub artifact: &'static str,
    pub unit: &'static str,
    pub cli_verb: &'static str,
    pub web_fallback: &'static str,
    pub web_degraded: &'static [&'static str],
    pub dcc_target: &'static str,
    pub dcc_losses: &'static [&'static str],
    pub telemetry_events: &'static [&'static str],
    pub cache_namespace: &'static str,
    pub cache_cap_bytes: u64,
    pub memory_cap_bytes: u64,
    pub low_resource_loss: &'static str,
    pub quality_metric: &'static str,
    pub quality_final_threshold_milli: u32,
    pub cost_unit: &'static str,
    pub approval_action: &'static str,
    pub plugin_hooks: &'static [&'static str],
    pub asset_derivatives: &'static [&'static str],
    pub privacy_fields: &'static [&'static str],
    pub deprecated_subject: &'static str,
    pub deprecation_hint: &'static str,
    pub template_name: &'static str,
    pub template_params: &'static [&'static str],
    pub owner: &'static str,
    pub escalation: &'static str,
    pub runbook_steps: &'static [&'static str],
    pub release_evidence: &'static [&'static str],
    pub api_surface: &'static [&'static str],
    pub label_en: &'static str,
    pub label_bn: &'static str,
}

// ----------------------------------------------------------------
// D13 memory budget: bounded resident set, pinned items are
// never evicted silently; overflow is reported, not hidden.
// ----------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MemoryPlan {
    pub kept_ids: Vec<String>,
    pub evicted_ids: Vec<String>,
    pub used_bytes: u64,
    pub cap_bytes: u64,
    pub pinned_overflow: bool,
}

pub fn memory_plan(subject: &Subject, cap_bytes: u64) -> MemoryPlan {
    let mut kept: Vec<&WorkItem> = Vec::new();
    let mut evicted: Vec<String> = Vec::new();
    let mut used: u64 = 0;
    // Pinned first (in subject order), then lightest unpinned,
    // so eviction is deterministic and reproducible.
    let mut order: Vec<&WorkItem> = subject.items.iter().collect();
    order.sort_by(|a, b| {
        b.pinned
            .cmp(&a.pinned)
            .then_with(|| a.bytes.cmp(&b.bytes))
            .then_with(|| a.id.cmp(&b.id))
    });
    for item in order {
        if item.pinned || used.saturating_add(item.bytes) <= cap_bytes {
            used = used.saturating_add(item.bytes);
            kept.push(item);
        } else {
            evicted.push(item.id.clone());
        }
    }
    let pinned_bytes: u64 = subject
        .items
        .iter()
        .filter(|i| i.pinned)
        .map(|i| i.bytes)
        .sum();
    kept.sort_by(|a, b| a.id.cmp(&b.id));
    evicted.sort();
    MemoryPlan {
        kept_ids: kept.iter().map(|i| i.id.clone()).collect(),
        evicted_ids: evicted,
        used_bytes: used,
        cap_bytes,
        pinned_overflow: pinned_bytes > cap_bytes,
    }
}

// ----------------------------------------------------------------
// D14 security/capability: ranked grants, fail closed.
// ----------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Capability {
    None,
    Read,
    Write,
    Export,
    Publish,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CapabilityVerdict {
    pub allowed: bool,
    pub reason: String,
}

pub fn capability_check(
    required: Capability,
    granted: Capability,
    from_untrusted_content: bool,
) -> CapabilityVerdict {
    if from_untrusted_content && required > Capability::Read {
        return CapabilityVerdict {
            allowed: false,
            reason: "untrusted content may not drive write/export/publish".to_string(),
        };
    }
    if granted >= required {
        CapabilityVerdict {
            allowed: true,
            reason: "grant covers requirement".to_string(),
        }
    } else {
        CapabilityVerdict {
            allowed: false,
            reason: format!("requires {required:?}, granted {granted:?}"),
        }
    }
}

// ----------------------------------------------------------------
// D15 audit/provenance: hash chain over subject items.
// ----------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuditChain {
    pub entries: Vec<(String, u64)>,
    pub head: u64,
}

pub fn audit_chain(subject: &Subject, actor: &str) -> AuditChain {
    let mut prev = fnv1a64(actor.as_bytes(), 0);
    let mut entries = Vec::new();
    for item in &subject.items {
        let hash = fnv1a64(item.id.as_bytes(), prev ^ item.digest);
        entries.push((item.id.clone(), hash));
        prev = hash;
    }
    AuditChain {
        entries,
        head: prev,
    }
}

pub fn audit_verify(subject: &Subject, actor: &str, chain: &AuditChain) -> bool {
    audit_chain(subject, actor) == *chain
}

// ----------------------------------------------------------------
// D17 accessibility/localization: bilingual label pack, WCAG
// contrast ratio, script direction. Bangla is LTR; Urdu/Arabic
// labels must flip layout, never silently render LTR.
// ----------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextDirection {
    Ltr,
    Rtl,
}

pub fn text_direction(language_tag: &str) -> TextDirection {
    match language_tag.split('-').next().unwrap_or("") {
        "ar" | "ur" | "fa" | "he" => TextDirection::Rtl,
        _ => TextDirection::Ltr,
    }
}

fn relative_luminance(rgb: (u8, u8, u8)) -> f64 {
    let channel = |c: u8| {
        let s = c as f64 / 255.0;
        if s <= 0.03928 {
            s / 12.92
        } else {
            ((s + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * channel(rgb.0) + 0.7152 * channel(rgb.1) + 0.0722 * channel(rgb.2)
}

pub fn contrast_ratio(fg: (u8, u8, u8), bg: (u8, u8, u8)) -> f64 {
    let (a, b) = (relative_luminance(fg), relative_luminance(bg));
    let (hi, lo) = if a >= b { (a, b) } else { (b, a) };
    (hi + 0.05) / (lo + 0.05)
}

#[derive(Debug, Clone, PartialEq)]
pub struct LabelPackVerdict {
    pub complete: bool,
    pub missing: Vec<String>,
    pub contrast: f64,
    pub contrast_passes_aa: bool,
}

pub fn label_pack_verdict(
    profile: &Profile,
    fg: (u8, u8, u8),
    bg: (u8, u8, u8),
) -> LabelPackVerdict {
    let mut missing = Vec::new();
    if profile.label_en.trim().is_empty() {
        missing.push("en".to_string());
    }
    if profile.label_bn.trim().is_empty() {
        missing.push("bn".to_string());
    }
    let contrast = contrast_ratio(fg, bg);
    LabelPackVerdict {
        complete: missing.is_empty(),
        missing,
        contrast,
        contrast_passes_aa: contrast >= 4.5,
    }
}

// ----------------------------------------------------------------
// D18 undo/recovery: journal of digest snapshots; undo/redo and
// crash restore refuse a corrupted journal entry.
// ----------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UndoJournal {
    pub snapshots: Vec<(String, u64)>,
    pub cursor: usize,
}

impl UndoJournal {
    pub fn new(initial_label: &str, initial_digest: u64) -> Self {
        UndoJournal {
            snapshots: vec![(initial_label.to_string(), initial_digest)],
            cursor: 0,
        }
    }
    pub fn apply(&mut self, label: &str, digest: u64) {
        self.snapshots.truncate(self.cursor + 1);
        self.snapshots.push((label.to_string(), digest));
        self.cursor += 1;
    }
    pub fn undo(&mut self) -> Option<u64> {
        if self.cursor == 0 {
            return None;
        }
        self.cursor -= 1;
        Some(self.snapshots[self.cursor].1)
    }
    pub fn redo(&mut self) -> Option<u64> {
        if self.cursor + 1 >= self.snapshots.len() {
            return None;
        }
        self.cursor += 1;
        Some(self.snapshots[self.cursor].1)
    }
    pub fn current_digest(&self) -> u64 {
        self.snapshots[self.cursor].1
    }
    /// Serialised journal with a trailing checksum; restore
    /// verifies before trusting any snapshot.
    pub fn export(&self) -> String {
        let body: Vec<String> = self
            .snapshots
            .iter()
            .map(|(label, digest)| format!("{label}={digest}"))
            .collect();
        let joined = format!("{}|{}", self.cursor, body.join(";"));
        format!("{joined}|{}", fnv1a64(joined.as_bytes(), 0))
    }
    pub fn restore(text: &str) -> Result<UndoJournal, String> {
        let (joined, checksum) = text
            .rsplit_once('|')
            .ok_or_else(|| "journal missing checksum".to_string())?;
        let expected: u64 = checksum
            .parse()
            .map_err(|_| "journal checksum malformed".to_string())?;
        if fnv1a64(joined.as_bytes(), 0) != expected {
            return Err("journal checksum mismatch: refusing restore".to_string());
        }
        let (cursor_text, body) = joined
            .split_once('|')
            .ok_or_else(|| "journal missing cursor".to_string())?;
        let cursor: usize = cursor_text
            .parse()
            .map_err(|_| "journal cursor malformed".to_string())?;
        let mut snapshots = Vec::new();
        for entry in body.split(';').filter(|e| !e.is_empty()) {
            let (label, digest) = entry
                .rsplit_once('=')
                .ok_or_else(|| "journal entry malformed".to_string())?;
            snapshots.push((
                label.to_string(),
                digest
                    .parse::<u64>()
                    .map_err(|_| "journal digest malformed".to_string())?,
            ));
        }
        if snapshots.is_empty() || cursor >= snapshots.len() {
            return Err("journal cursor out of range".to_string());
        }
        Ok(UndoJournal { snapshots, cursor })
    }
}

// ----------------------------------------------------------------
// D19 collaboration/diff: semantic diff of two subject states
// (id -> digest) and a merge that surfaces conflicts instead
// of last-writer-wins.
// ----------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SemanticDiff {
    pub added: Vec<String>,
    pub removed: Vec<String>,
    pub modified: Vec<String>,
}

pub fn digest_map(subject: &Subject) -> BTreeMap<String, u64> {
    subject
        .items
        .iter()
        .map(|i| (i.id.clone(), i.digest))
        .collect()
}

pub fn semantic_diff(base: &BTreeMap<String, u64>, other: &BTreeMap<String, u64>) -> SemanticDiff {
    let mut diff = SemanticDiff::default();
    for (id, digest) in other {
        match base.get(id) {
            None => diff.added.push(id.clone()),
            Some(old) if old != digest => diff.modified.push(id.clone()),
            _ => {}
        }
    }
    for id in base.keys() {
        if !other.contains_key(id) {
            diff.removed.push(id.clone());
        }
    }
    diff
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MergeOutcome {
    pub merged: BTreeMap<String, u64>,
    pub conflicts: Vec<String>,
}

pub fn merge_states(
    base: &BTreeMap<String, u64>,
    left: &BTreeMap<String, u64>,
    right: &BTreeMap<String, u64>,
) -> MergeOutcome {
    let mut merged = base.clone();
    let mut conflicts = Vec::new();
    let mut ids: Vec<&String> = left.keys().chain(right.keys()).collect();
    ids.sort();
    ids.dedup();
    for id in ids {
        let (b, l, r) = (base.get(id), left.get(id), right.get(id));
        if l == r {
            match l {
                Some(v) => {
                    merged.insert(id.clone(), *v);
                }
                None => {
                    merged.remove(id);
                }
            }
        } else if l == b {
            match r {
                Some(v) => {
                    merged.insert(id.clone(), *v);
                }
                None => {
                    merged.remove(id);
                }
            }
        } else if r == b {
            match l {
                Some(v) => {
                    merged.insert(id.clone(), *v);
                }
                None => {
                    merged.remove(id);
                }
            }
        } else {
            conflicts.push(id.clone());
        }
    }
    MergeOutcome { merged, conflicts }
}

// ----------------------------------------------------------------
// D20 versioning/migration: v1 subject record -> v2 with
// explicit defaults; future versions and downgrade of a
// lossy field are refused, never guessed.
// ----------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VersionedRecord {
    pub schema_version: u32,
    pub workstream: String,
    pub artifact: String,
    pub item_ids: Vec<String>,
    pub subject_digest: u64,
    /// Added in v2; v1 records migrate with an empty note and
    /// the migration is reported so callers can audit it.
    pub migration_note: String,
}

pub fn migrate_record(
    record: &VersionedRecord,
    target_version: u32,
) -> Result<VersionedRecord, String> {
    if record.schema_version > 2 {
        return Err(format!(
            "record schema v{} is newer than supported v2: refusing",
            record.schema_version
        ));
    }
    if target_version < record.schema_version {
        return Err("downgrade would drop v2 fields: refusing".to_string());
    }
    if target_version > 2 {
        return Err(format!("no migration path to v{target_version}"));
    }
    let mut migrated = record.clone();
    if migrated.schema_version == 1 && target_version == 2 {
        migrated.schema_version = 2;
        if migrated.migration_note.is_empty() {
            migrated.migration_note = "migrated v1->v2: migration_note defaulted".to_string();
        }
    }
    Ok(migrated)
}

pub fn subject_record(subject: &Subject, schema_version: u32) -> VersionedRecord {
    VersionedRecord {
        schema_version,
        workstream: subject.workstream.clone(),
        artifact: subject.artifact.clone(),
        item_ids: subject.items.iter().map(|i| i.id.clone()).collect(),
        subject_digest: subject.subject_digest(),
        migration_note: String::new(),
    }
}

// ----------------------------------------------------------------
// D28 template/preset: instantiate with required params,
// deterministic instance id, unknown params refused.
// ----------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TemplateInstance {
    pub template: String,
    pub instance_id: String,
    pub params: BTreeMap<String, String>,
}

pub fn instantiate_template(
    profile: &Profile,
    params: &BTreeMap<String, String>,
) -> Result<TemplateInstance, String> {
    for required in profile.template_params {
        match params.get(*required) {
            Some(value) if !value.trim().is_empty() => {}
            _ => {
                return Err(format!(
                    "template {} missing param {required}",
                    profile.template_name
                ))
            }
        }
    }
    for key in params.keys() {
        if !profile.template_params.contains(&key.as_str()) {
            return Err(format!(
                "template {} has no param {key}",
                profile.template_name
            ));
        }
    }
    let seed = params
        .iter()
        .map(|(k, v)| format!("{k}={v}"))
        .collect::<Vec<_>>()
        .join(";");
    Ok(TemplateInstance {
        template: profile.template_name.to_string(),
        instance_id: format!(
            "{}-{:08x}",
            profile.template_name,
            fnv1a64(seed.as_bytes(), 0) as u32
        ),
        params: params.clone(),
    })
}

// ----------------------------------------------------------------
// D29 CLI surface (local host model): `rm agent <verb>` argv
// parsing with machine-readable plan output. Unknown flags and
// missing values are errors with stable codes; --dry-run never
// mutates. The real binary adapter must reuse this parser.
// ----------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CliPlan {
    pub verb: String,
    pub format_json: bool,
    pub dry_run: bool,
    pub target: Option<String>,
    pub exit_code: i32,
}

pub fn parse_cli(profile: &Profile, argv: &[&str]) -> Result<CliPlan, String> {
    let mut plan = CliPlan {
        verb: profile.cli_verb.to_string(),
        format_json: false,
        dry_run: false,
        target: None,
        exit_code: 0,
    };
    let mut iter = argv.iter();
    match iter.next() {
        Some(first) if *first == profile.cli_verb => {}
        Some(other) => return Err(format!("cli.unknown_verb: {other}")),
        None => return Err("cli.missing_verb".to_string()),
    }
    while let Some(arg) = iter.next() {
        match *arg {
            "--format" => match iter.next() {
                Some(&"json") => plan.format_json = true,
                Some(&"text") => plan.format_json = false,
                Some(other) => return Err(format!("cli.bad_format: {other}")),
                None => return Err("cli.missing_value: --format".to_string()),
            },
            "--dry-run" => plan.dry_run = true,
            "--target" => match iter.next() {
                Some(value) if !value.starts_with("--") => plan.target = Some(value.to_string()),
                _ => return Err("cli.missing_value: --target".to_string()),
            },
            other => return Err(format!("cli.unknown_flag: {other}")),
        }
    }
    Ok(plan)
}

pub fn cli_plan_json(subject: &Subject, plan: &CliPlan) -> String {
    serde_json::json!({
        "verb": plan.verb,
        "workstream": subject.workstream,
        "artifact": subject.artifact,
        "dry_run": plan.dry_run,
        "target": plan.target,
        "items": subject.items.len(),
        "subject_digest": subject.subject_digest(),
        "exit_code": plan.exit_code,
    })
    .to_string()
}

// ----------------------------------------------------------------
// D30 web runtime surface (local-first host model): feature
// tier decision with explicit degradation. The browser host
// reports capabilities; this decides the tier and what is
// degraded, and queues work offline instead of dropping it.
// ----------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WebTier {
    WebGpu,
    WebGl2,
    CpuFallback,
    OfflineQueued,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WebCapabilities {
    pub webgpu: bool,
    pub webgl2: bool,
    pub online: bool,
    pub storage_bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WebPlan {
    pub tier: WebTier,
    pub degraded: Vec<String>,
    pub fallback: String,
    pub queued_items: usize,
}

pub fn web_plan(profile: &Profile, subject: &Subject, caps: WebCapabilities) -> WebPlan {
    if !caps.online {
        return WebPlan {
            tier: WebTier::OfflineQueued,
            degraded: profile.web_degraded.iter().map(|s| s.to_string()).collect(),
            fallback: profile.web_fallback.to_string(),
            queued_items: subject.items.len(),
        };
    }
    if caps.webgpu && caps.storage_bytes >= subject.total_bytes() {
        return WebPlan {
            tier: WebTier::WebGpu,
            degraded: Vec::new(),
            fallback: profile.web_fallback.to_string(),
            queued_items: 0,
        };
    }
    if caps.webgl2 {
        return WebPlan {
            tier: WebTier::WebGl2,
            degraded: profile.web_degraded.iter().map(|s| s.to_string()).collect(),
            fallback: profile.web_fallback.to_string(),
            queued_items: 0,
        };
    }
    WebPlan {
        tier: WebTier::CpuFallback,
        degraded: profile.web_degraded.iter().map(|s| s.to_string()).collect(),
        fallback: profile.web_fallback.to_string(),
        queued_items: 0,
    }
}

// ----------------------------------------------------------------
// D32 distributed worker surface (local-first host model):
// weight-balanced chunking, leases with expiry, retry with a
// hard attempt cap, artifact digest verification before a
// chunk counts as done. A real transport carries these
// envelopes; it may not skip verification.
// ----------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Chunk {
    pub chunk_id: String,
    pub item_ids: Vec<String>,
    pub weight: u64,
    pub expected_digest: u64,
}

pub fn chunk_subject(subject: &Subject, workers: usize) -> Vec<Chunk> {
    let workers = workers.max(1).min(subject.items.len().max(1));
    let mut shards: Vec<Vec<&WorkItem>> = vec![Vec::new(); workers];
    let mut loads: Vec<u64> = vec![0; workers];
    let mut order: Vec<&WorkItem> = subject.items.iter().collect();
    order.sort_by(|a, b| b.weight.cmp(&a.weight).then_with(|| a.id.cmp(&b.id)));
    for item in order {
        let (idx, _) = loads
            .iter()
            .enumerate()
            .min_by_key(|(_, load)| *load)
            .expect("at least one worker");
        shards[idx].push(item);
        loads[idx] += item.weight;
    }
    shards
        .into_iter()
        .enumerate()
        .filter(|(_, shard)| !shard.is_empty())
        .map(|(idx, shard)| {
            let mut ids: Vec<String> = shard.iter().map(|i| i.id.clone()).collect();
            ids.sort();
            let digest = shard.iter().fold(0u64, |acc, i| acc ^ i.digest);
            Chunk {
                chunk_id: format!("{}-chunk-{idx}", subject.workstream.to_lowercase()),
                weight: shard.iter().map(|i| i.weight).sum(),
                item_ids: ids,
                expected_digest: digest,
            }
        })
        .collect()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChunkLease {
    pub chunk_id: String,
    pub worker: String,
    pub acquired_tick: u64,
    pub expires_tick: u64,
    pub attempts: u32,
}

pub const MAX_CHUNK_ATTEMPTS: u32 = 3;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LeaseOutcome {
    Granted(ChunkLease),
    HeldByOther { holder: String },
    AttemptsExhausted { chunk_id: String },
}

pub fn lease_chunk(
    existing: Option<&ChunkLease>,
    chunk_id: &str,
    worker: &str,
    now_tick: u64,
    ttl_ticks: u64,
) -> LeaseOutcome {
    if let Some(lease) = existing {
        if lease.expires_tick > now_tick && lease.worker != worker {
            return LeaseOutcome::HeldByOther {
                holder: lease.worker.clone(),
            };
        }
        if lease.attempts >= MAX_CHUNK_ATTEMPTS && lease.expires_tick <= now_tick {
            return LeaseOutcome::AttemptsExhausted {
                chunk_id: chunk_id.to_string(),
            };
        }
    }
    LeaseOutcome::Granted(ChunkLease {
        chunk_id: chunk_id.to_string(),
        worker: worker.to_string(),
        acquired_tick: now_tick,
        expires_tick: now_tick.saturating_add(ttl_ticks.max(1)),
        attempts: existing.map(|l| l.attempts + 1).unwrap_or(1),
    })
}

pub fn verify_chunk_artifact(chunk: &Chunk, reported_digest: u64) -> bool {
    reported_digest == chunk.expected_digest
}

// ----------------------------------------------------------------
// D33 cache/streaming: byte-bounded LRU with namespace
// invalidation and bounded streaming windows.
// ----------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BoundedCache {
    pub namespace: String,
    pub cap_bytes: u64,
    pub used_bytes: u64,
    /// (key, bytes, last_used_tick) in insertion order.
    pub entries: Vec<(String, u64, u64)>,
    pub evictions: u64,
}

impl BoundedCache {
    pub fn new(profile: &Profile) -> Self {
        BoundedCache {
            namespace: profile.cache_namespace.to_string(),
            cap_bytes: profile.cache_cap_bytes,
            used_bytes: 0,
            entries: Vec::new(),
            evictions: 0,
        }
    }
    pub fn put(&mut self, key: &str, bytes: u64, tick: u64) -> bool {
        if bytes > self.cap_bytes {
            return false; // oversize entries are never cached
        }
        if let Some(pos) = self.entries.iter().position(|(k, _, _)| k == key) {
            let (_, old_bytes, _) = self.entries.remove(pos);
            self.used_bytes -= old_bytes;
        }
        while self.used_bytes.saturating_add(bytes) > self.cap_bytes {
            let (lru_pos, _) = self
                .entries
                .iter()
                .enumerate()
                .min_by_key(|(_, (_, _, used))| *used)
                .expect("cache non-empty while over cap");
            let (_, evicted_bytes, _) = self.entries.remove(lru_pos);
            self.used_bytes -= evicted_bytes;
            self.evictions += 1;
        }
        self.entries.push((key.to_string(), bytes, tick));
        self.used_bytes += bytes;
        true
    }
    pub fn get(&mut self, key: &str, tick: u64) -> bool {
        match self.entries.iter_mut().find(|(k, _, _)| k == key) {
            Some(entry) => {
                entry.2 = tick;
                true
            }
            None => false,
        }
    }
    pub fn invalidate_prefix(&mut self, prefix: &str) -> usize {
        let before = self.entries.len();
        let mut freed = 0u64;
        self.entries.retain(|(k, bytes, _)| {
            if k.starts_with(prefix) {
                freed += bytes;
                false
            } else {
                true
            }
        });
        self.used_bytes -= freed;
        before - self.entries.len()
    }
}

/// Bounded streaming: split items into windows whose byte total
/// never exceeds `window_bytes` (a single oversize item forms
/// its own window and is flagged by exceeding the bound alone).
pub fn stream_windows(subject: &Subject, window_bytes: u64) -> Vec<Vec<String>> {
    let mut windows: Vec<Vec<String>> = Vec::new();
    let mut current: Vec<String> = Vec::new();
    let mut current_bytes = 0u64;
    for item in &subject.items {
        if !current.is_empty() && current_bytes.saturating_add(item.bytes) > window_bytes {
            windows.push(std::mem::take(&mut current));
            current_bytes = 0;
        }
        current.push(item.id.clone());
        current_bytes = current_bytes.saturating_add(item.bytes);
    }
    if !current.is_empty() {
        windows.push(current);
    }
    windows
}

// ----------------------------------------------------------------
// D34 low-resource fallback: explicit scale + named quality
// loss; the plan never claims full quality on a small device.
// ----------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LowResourcePlan {
    pub scale_milli: u32,
    pub quality_loss: String,
    pub resident_bytes: u64,
    pub within_budget: bool,
}

pub fn low_resource_plan(
    profile: &Profile,
    subject: &Subject,
    ram_budget_bytes: u64,
) -> LowResourcePlan {
    let needed = subject.total_bytes().max(1);
    if needed <= ram_budget_bytes {
        return LowResourcePlan {
            scale_milli: 1000,
            quality_loss: "none".to_string(),
            resident_bytes: needed,
            within_budget: true,
        };
    }
    // Scale down in fixed steps; floor at 250 milli so the
    // subject stays recognisable instead of vanishing.
    let ratio_milli = ((ram_budget_bytes as u128 * 1000) / needed as u128) as u32;
    let scale_milli = ratio_milli.clamp(250, 999);
    let resident = needed.saturating_mul(scale_milli as u64) / 1000;
    LowResourcePlan {
        scale_milli,
        quality_loss: profile.low_resource_loss.to_string(),
        resident_bytes: resident,
        within_budget: resident <= ram_budget_bytes,
    }
}

// ----------------------------------------------------------------
// D35 quality tiers: preview/review/final/archival settings
// with a promotion gate on the workstream's own metric.
// ----------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QualityTier {
    Preview,
    Review,
    Final,
    Archival,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TierSettings {
    pub tier: QualityTier,
    pub metric: String,
    pub min_metric_milli: u32,
    pub samples: u32,
}

pub fn tier_settings(profile: &Profile, tier: QualityTier) -> TierSettings {
    let final_threshold = profile.quality_final_threshold_milli;
    let (min_metric_milli, samples) = match tier {
        QualityTier::Preview => (final_threshold / 2, 4),
        QualityTier::Review => (final_threshold * 3 / 4, 16),
        QualityTier::Final => (final_threshold, 64),
        QualityTier::Archival => (final_threshold, 256),
    };
    TierSettings {
        tier,
        metric: profile.quality_metric.to_string(),
        min_metric_milli,
        samples,
    }
}

pub fn tier_promotion_allowed(profile: &Profile, tier: QualityTier, measured_milli: u32) -> bool {
    measured_milli >= tier_settings(profile, tier).min_metric_milli
}

// ----------------------------------------------------------------
// D36 opt-in telemetry (local-first spool model): default OFF,
// allowlisted event names only, content fields stripped,
// bounded local spool. Nothing leaves the machine in this
// model; a transport adapter may only drain the spool when
// `opted_in` is true, and the spool records that decision.
// ----------------------------------------------------------------

pub const TELEMETRY_SPOOL_CAP: usize = 256;
const CONTENT_FIELD_MARKERS: [&str; 8] = [
    "prompt", "scene", "title", "text", "path", "name", "content", "script",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TelemetryEvent {
    pub name: String,
    pub fields: BTreeMap<String, String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TelemetrySpool {
    pub opted_in: bool,
    pub events: Vec<TelemetryEvent>,
    pub dropped_not_opted_in: u64,
    pub dropped_not_allowlisted: u64,
    pub stripped_fields: u64,
}

impl TelemetrySpool {
    pub fn new() -> Self {
        TelemetrySpool {
            opted_in: false,
            events: Vec::new(),
            dropped_not_opted_in: 0,
            dropped_not_allowlisted: 0,
            stripped_fields: 0,
        }
    }
    pub fn record(
        &mut self,
        profile: &Profile,
        name: &str,
        fields: &BTreeMap<String, String>,
    ) -> bool {
        if !self.opted_in {
            self.dropped_not_opted_in += 1;
            return false;
        }
        if !profile.telemetry_events.contains(&name) {
            self.dropped_not_allowlisted += 1;
            return false;
        }
        let mut clean = BTreeMap::new();
        for (key, value) in fields {
            let lowered = key.to_lowercase();
            if CONTENT_FIELD_MARKERS.iter().any(|m| lowered.contains(m)) {
                self.stripped_fields += 1;
                continue;
            }
            clean.insert(key.clone(), value.chars().take(64).collect());
        }
        if self.events.len() >= TELEMETRY_SPOOL_CAP {
            self.events.remove(0);
        }
        self.events.push(TelemetryEvent {
            name: name.to_string(),
            fields: clean,
        });
        true
    }
    /// Drain for transport; refuses while opted out so a host
    /// adapter cannot send by accident.
    pub fn drain(&mut self) -> Result<Vec<TelemetryEvent>, String> {
        if !self.opted_in {
            return Err("telemetry opt-in is off: spool stays local".to_string());
        }
        Ok(std::mem::take(&mut self.events))
    }
}

impl Default for TelemetrySpool {
    fn default() -> Self {
        Self::new()
    }
}

// ----------------------------------------------------------------
// D37 cost controls: estimate, cap, approval threshold,
// kept/deferred split in subject order.
// ----------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CostPlan {
    pub estimated_units: u64,
    pub cap_units: u64,
    pub within_cap: bool,
    pub needs_approval: bool,
    pub kept_ids: Vec<String>,
    pub deferred_ids: Vec<String>,
}

pub fn cost_plan(subject: &Subject, cap_units: u64, approval_threshold_units: u64) -> CostPlan {
    let estimated = subject.total_cost();
    let mut spent = 0u64;
    let mut kept = Vec::new();
    let mut deferred = Vec::new();
    for item in &subject.items {
        if spent.saturating_add(item.cost_units) <= cap_units {
            spent += item.cost_units;
            kept.push(item.id.clone());
        } else {
            deferred.push(item.id.clone());
        }
    }
    CostPlan {
        estimated_units: estimated,
        cap_units,
        within_cap: estimated <= cap_units,
        needs_approval: estimated > approval_threshold_units,
        kept_ids: kept,
        deferred_ids: deferred,
    }
}

// ----------------------------------------------------------------
// D38 approval gates: destructive / expensive / external /
// publish actions gate; read-only never does.
// ----------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GateRisk {
    ReadOnly,
    Reversible,
    Expensive,
    Destructive,
    External,
    Publish,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GateDecision {
    Allow,
    RequireApproval { action: String, reason: String },
}

pub fn approval_gate(
    profile: &Profile,
    risk: GateRisk,
    estimated_cost_units: u64,
    approval_threshold_units: u64,
) -> GateDecision {
    let gated = matches!(
        risk,
        GateRisk::Destructive | GateRisk::External | GateRisk::Publish
    ) || (risk == GateRisk::Expensive
        && estimated_cost_units > approval_threshold_units);
    if gated {
        GateDecision::RequireApproval {
            action: profile.approval_action.to_string(),
            reason: format!("{risk:?} action at {estimated_cost_units} cost units"),
        }
    } else {
        GateDecision::Allow
    }
}

// ----------------------------------------------------------------
// D40 concurrency: compare-and-swap version guard with stale
// rejection and deterministic (tick, actor) ordering.
// ----------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VersionGuard {
    pub version: u64,
    pub last_actor: String,
    pub last_tick: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CasOutcome {
    Applied { new_version: u64 },
    StaleRejected { live_version: u64 },
}

impl VersionGuard {
    pub fn new(actor: &str, tick: u64) -> Self {
        VersionGuard {
            version: 1,
            last_actor: actor.to_string(),
            last_tick: tick,
        }
    }
    pub fn compare_and_swap(
        &mut self,
        expected_version: u64,
        actor: &str,
        tick: u64,
    ) -> CasOutcome {
        if expected_version != self.version {
            return CasOutcome::StaleRejected {
                live_version: self.version,
            };
        }
        self.version += 1;
        self.last_actor = actor.to_string();
        self.last_tick = tick;
        CasOutcome::Applied {
            new_version: self.version,
        }
    }
}

/// Deterministic ordering key for concurrent writers.
pub fn writer_order(tick: u64, actor: &str) -> (u64, String) {
    (tick, actor.to_string())
}

// ----------------------------------------------------------------
// D41 plugin/extension boundary: capability-scoped hooks with
// a compatibility window; ungranted hooks never run.
// ----------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PluginHook {
    pub name: String,
    pub required: Capability,
    pub api_major: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HookPlan {
    pub runnable: Vec<String>,
    pub blocked: Vec<(String, String)>,
}

pub const PLUGIN_API_MAJOR: u32 = 1;

pub fn hook_plan(profile: &Profile, hooks: &[PluginHook], granted: Capability) -> HookPlan {
    let mut runnable = Vec::new();
    let mut blocked = Vec::new();
    for hook in hooks {
        if !profile.plugin_hooks.contains(&hook.name.as_str()) {
            blocked.push((
                hook.name.clone(),
                "hook not in workstream boundary".to_string(),
            ));
        } else if hook.api_major != PLUGIN_API_MAJOR {
            blocked.push((
                hook.name.clone(),
                format!("plugin api v{} != host v{PLUGIN_API_MAJOR}", hook.api_major),
            ));
        } else if hook.required > granted {
            blocked.push((
                hook.name.clone(),
                format!("requires {:?}, granted {granted:?}", hook.required),
            ));
        } else {
            runnable.push(hook.name.clone());
        }
    }
    runnable.sort();
    HookPlan { runnable, blocked }
}

// ----------------------------------------------------------------
// D42 interoperability/DCC exchange (local envelope model):
// export to the workstream's external target with an explicit
// loss report; import validates identity preservation and
// refuses an envelope whose losses were not acknowledged.
// ----------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DccEnvelope {
    pub target: String,
    pub workstream: String,
    pub artifact: String,
    pub item_ids: Vec<String>,
    pub subject_digest: u64,
    pub losses: Vec<String>,
}

pub fn dcc_export(profile: &Profile, subject: &Subject) -> DccEnvelope {
    DccEnvelope {
        target: profile.dcc_target.to_string(),
        workstream: subject.workstream.clone(),
        artifact: subject.artifact.clone(),
        item_ids: subject.items.iter().map(|i| i.id.clone()).collect(),
        subject_digest: subject.subject_digest(),
        losses: profile.dcc_losses.iter().map(|s| s.to_string()).collect(),
    }
}

pub fn dcc_import_check(
    profile: &Profile,
    envelope: &DccEnvelope,
    losses_acknowledged: bool,
) -> Result<Vec<String>, String> {
    if envelope.target != profile.dcc_target {
        return Err(format!(
            "envelope target {} != expected {}",
            envelope.target, profile.dcc_target
        ));
    }
    if envelope.workstream != profile.workstream {
        return Err(format!(
            "envelope workstream {} != {}",
            envelope.workstream, profile.workstream
        ));
    }
    if !envelope.losses.is_empty() && !losses_acknowledged {
        return Err(format!(
            "exchange losses must be acknowledged: {}",
            envelope.losses.join(", ")
        ));
    }
    let mut ids = envelope.item_ids.clone();
    ids.sort();
    ids.dedup();
    if ids.len() != envelope.item_ids.len() {
        return Err("envelope item ids are not unique".to_string());
    }
    Ok(envelope.item_ids.clone())
}

// ----------------------------------------------------------------
// D43 asset pipeline: content identity, relink by hash after a
// move, derivative plan, license metadata is mandatory.
// ----------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssetRecord {
    pub asset_id: String,
    pub path: String,
    pub content_hash: u64,
    pub license_spdx: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssetPlan {
    pub relinked: Vec<(String, String)>,
    pub missing: Vec<String>,
    pub derivatives: Vec<String>,
    pub license_blocked: Vec<String>,
}

pub fn asset_plan(
    profile: &Profile,
    records: &[AssetRecord],
    present: &BTreeMap<String, u64>, // path -> content hash found on disk
) -> AssetPlan {
    let mut relinked = Vec::new();
    let mut missing = Vec::new();
    let mut license_blocked = Vec::new();
    for record in records {
        if record.license_spdx.as_deref().unwrap_or("").is_empty() {
            license_blocked.push(record.asset_id.clone());
        }
        if present.get(&record.path) == Some(&record.content_hash) {
            continue;
        }
        match present
            .iter()
            .find(|(_, hash)| **hash == record.content_hash)
            .map(|(path, _)| path.clone())
        {
            Some(new_path) => relinked.push((record.asset_id.clone(), new_path)),
            None => missing.push(record.asset_id.clone()),
        }
    }
    AssetPlan {
        relinked,
        missing,
        derivatives: profile
            .asset_derivatives
            .iter()
            .map(|s| s.to_string())
            .collect(),
        license_blocked,
    }
}

// ----------------------------------------------------------------
// D44 data privacy: minimisation, redaction, retention expiry,
// subject export and deletion over profile-named fields.
// ----------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrivacyRecord {
    pub record_id: String,
    pub age_days: u32,
    pub fields: BTreeMap<String, String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrivacyOutcome {
    pub retained_ids: Vec<String>,
    pub deleted_ids: Vec<String>,
    pub redacted_fields: usize,
}

pub fn privacy_sweep(
    profile: &Profile,
    records: &mut [PrivacyRecord],
    retention_days: u32,
) -> PrivacyOutcome {
    let mut retained = Vec::new();
    let mut deleted = Vec::new();
    let mut redacted = 0usize;
    for record in records.iter_mut() {
        if record.age_days > retention_days {
            deleted.push(record.record_id.clone());
            record.fields.clear();
            continue;
        }
        retained.push(record.record_id.clone());
        for field in profile.privacy_fields {
            if record.fields.contains_key(*field) {
                record
                    .fields
                    .insert(field.to_string(), "[redacted]".to_string());
                redacted += 1;
            }
        }
    }
    PrivacyOutcome {
        retained_ids: retained,
        deleted_ids: deleted,
        redacted_fields: redacted,
    }
}

// ----------------------------------------------------------------
// D45 API compatibility: surface diff with breaking-change
// classification and the semver bump it forces.
// ----------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApiSurfaceEntry {
    pub name: String,
    pub required_args: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompatVerdict {
    pub breaking: Vec<String>,
    pub additive: Vec<String>,
    pub required_bump: &'static str,
}

pub fn api_compat(old: &[ApiSurfaceEntry], new: &[ApiSurfaceEntry]) -> CompatVerdict {
    let mut breaking = Vec::new();
    let mut additive = Vec::new();
    for entry in old {
        match new.iter().find(|e| e.name == entry.name) {
            None => breaking.push(format!("removed {}", entry.name)),
            Some(current) => {
                for arg in &current.required_args {
                    if !entry.required_args.contains(arg) {
                        breaking.push(format!("{} gained required arg {arg}", entry.name));
                    }
                }
            }
        }
    }
    for entry in new {
        if !old.iter().any(|e| e.name == entry.name) {
            additive.push(format!("added {}", entry.name));
        }
    }
    let required_bump = if !breaking.is_empty() {
        "major"
    } else if !additive.is_empty() {
        "minor"
    } else {
        "patch"
    };
    CompatVerdict {
        breaking,
        additive,
        required_bump,
    }
}

pub fn profile_api_surface(profile: &Profile) -> Vec<ApiSurfaceEntry> {
    profile
        .api_surface
        .iter()
        .map(|name| ApiSurfaceEntry {
            name: name.to_string(),
            required_args: vec!["target".to_string()],
        })
        .collect()
}

// ----------------------------------------------------------------
// D46 deprecation: announced -> warning window -> removal;
// removal before the window closes is blocked, use inside the
// window warns with the migration hint.
// ----------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Deprecation {
    pub subject: String,
    pub announced_in: (u32, u32),
    pub removal_in: (u32, u32),
    pub hint: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DeprecationState {
    Active,
    Warning { hint: String },
    Removed,
    RemovalBlocked { hint: String },
}

pub fn deprecation_state(
    profile: &Profile,
    current: (u32, u32),
    removal_attempted: bool,
) -> DeprecationState {
    let dep = Deprecation {
        subject: profile.deprecated_subject.to_string(),
        announced_in: (1, 0),
        removal_in: (2, 0),
        hint: profile.deprecation_hint.to_string(),
    };
    if current < dep.announced_in {
        return DeprecationState::Active;
    }
    if current < dep.removal_in {
        if removal_attempted {
            return DeprecationState::RemovalBlocked { hint: dep.hint };
        }
        return DeprecationState::Warning { hint: dep.hint };
    }
    DeprecationState::Removed
}

// ----------------------------------------------------------------
// D47 release gate (local evidence model): every profile-named
// evidence item must be present and fresh, rollback plan is
// mandatory; the gate names what is missing instead of a bare
// boolean. CI/security sign-off arrive as evidence entries
// from the integrator; this model never fabricates them.
// ----------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReleaseEvidence {
    pub item: String,
    pub present: bool,
    pub age_days: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReleaseGateVerdict {
    pub passes: bool,
    pub missing: Vec<String>,
    pub stale: Vec<String>,
    pub rollback_plan: Option<String>,
}

pub const RELEASE_EVIDENCE_MAX_AGE_DAYS: u32 = 14;

pub fn release_gate(
    profile: &Profile,
    evidence: &[ReleaseEvidence],
    rollback_plan: Option<&str>,
) -> ReleaseGateVerdict {
    let mut missing = Vec::new();
    let mut stale = Vec::new();
    for required in profile.release_evidence {
        match evidence.iter().find(|e| e.item == *required) {
            Some(entry) if entry.present => {
                if entry.age_days > RELEASE_EVIDENCE_MAX_AGE_DAYS {
                    stale.push(required.to_string());
                }
            }
            _ => missing.push(required.to_string()),
        }
    }
    let rollback = rollback_plan
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    if rollback.is_none() {
        missing.push("rollback-plan".to_string());
    }
    ReleaseGateVerdict {
        passes: missing.is_empty() && stale.is_empty(),
        missing,
        stale,
        rollback_plan: rollback,
    }
}

pub fn full_release_evidence(profile: &Profile) -> Vec<ReleaseEvidence> {
    profile
        .release_evidence
        .iter()
        .map(|item| ReleaseEvidence {
            item: item.to_string(),
            present: true,
            age_days: 1,
        })
        .collect()
}

// ----------------------------------------------------------------
// D50 ownership/runbook: named owner, support path, escalation
// ladder and incident steps; completeness is validated and
// escalation is decided by severity + elapsed ticks.
// ----------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Runbook {
    pub workstream: String,
    pub owner: String,
    pub escalation: String,
    pub steps: Vec<String>,
}

pub fn runbook(profile: &Profile) -> Runbook {
    Runbook {
        workstream: profile.workstream.to_string(),
        owner: profile.owner.to_string(),
        escalation: profile.escalation.to_string(),
        steps: profile
            .runbook_steps
            .iter()
            .map(|s| s.to_string())
            .collect(),
    }
}

pub fn runbook_gaps(book: &Runbook) -> Vec<String> {
    let mut gaps = Vec::new();
    if book.owner.trim().is_empty() {
        gaps.push("owner".to_string());
    }
    if book.escalation.trim().is_empty() {
        gaps.push("escalation".to_string());
    }
    if book.steps.len() < 3 {
        gaps.push("incident-steps>=3".to_string());
    }
    gaps
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IncidentSeverity {
    Minor,
    Major,
    Critical,
}

pub fn escalation_decision(
    profile: &Profile,
    severity: IncidentSeverity,
    elapsed_ticks: u64,
) -> String {
    match severity {
        IncidentSeverity::Critical => format!("page {} now", profile.escalation),
        IncidentSeverity::Major if elapsed_ticks > 60 => {
            format!("escalate to {}", profile.escalation)
        }
        IncidentSeverity::Major => format!("{} owns, watch", profile.owner),
        IncidentSeverity::Minor => format!("{} triages in queue", profile.owner),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn demo_subject() -> Subject {
        Subject {
            workstream: "AXX".to_string(),
            artifact: "demo".to_string(),
            verdict: "ok".to_string(),
            items: vec![
                work_item("a", 3, 2, 100, true),
                work_item("b", 2, 2, 100, false),
                work_item("c", 1, 2, 100, false),
            ],
        }
    }

    #[test]
    fn common_engines_are_bounded_and_fail_closed() {
        let subject = demo_subject();
        let plan = memory_plan(&subject, 200);
        assert_eq!(plan.kept_ids.len() + plan.evicted_ids.len(), 3);
        assert!(plan.kept_ids.contains(&"a".to_string()), "pinned kept");
        let chunks = chunk_subject(&subject, 2);
        let chunked: usize = chunks.iter().map(|c| c.item_ids.len()).sum();
        assert_eq!(chunked, 3);
        assert!(verify_chunk_artifact(&chunks[0], chunks[0].expected_digest));
        assert!(!verify_chunk_artifact(
            &chunks[0],
            chunks[0].expected_digest ^ 1
        ));
        let mut journal = UndoJournal::new("start", 11);
        journal.apply("edit", 22);
        assert_eq!(journal.undo(), Some(11));
        assert_eq!(journal.redo(), Some(22));
        let exported = journal.export();
        assert_eq!(UndoJournal::restore(&exported).unwrap(), journal);
        assert!(UndoJournal::restore(&format!("{exported}x")).is_err());
        assert!(contrast_ratio((0, 0, 0), (255, 255, 255)) > 20.0);
        assert_eq!(text_direction("bn"), TextDirection::Ltr);
        assert_eq!(text_direction("ur"), TextDirection::Rtl);
    }
}
