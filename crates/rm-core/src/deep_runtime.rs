//! Phase D deepening — Implement-phase engines: D11 determinism,
//! D12 performance budget, D13 memory budget, D14 security and
//! capability, D15 audit/provenance, D16 observability,
//! D17 accessibility/localization, D18 undo/recovery,
//! D19 collaboration/diff, D20 versioning/migration.
//! Pure decision logic over injected values; budgets are
//! ceilings a host enforces, never measured claims.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::deep_catalog::{fnv1a, profile_for, verdict, DeepVerdict, Workstream};

// ---- D11: determinism ----

/// SplitMix64: seeded, platform-identical stream.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SeededRng {
    state: u64,
}

impl SeededRng {
    pub fn new(seed: u64) -> Self {
        SeededRng { state: seed }
    }
    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    /// Deterministic shuffle (Fisher-Yates over the seeded stream).
    pub fn shuffle<T>(&mut self, items: &mut [T]) {
        for i in (1..items.len()).rev() {
            let j = (self.next_u64() % (i as u64 + 1)) as usize;
            items.swap(i, j);
        }
    }
}

/// Canonical form: sorted `key=value` lines, so map iteration
/// order can never change the hash.
pub fn canonical_hash(entries: &BTreeMap<String, String>) -> u64 {
    let mut buf = String::new();
    for (k, v) in entries {
        buf.push_str(k);
        buf.push('=');
        buf.push_str(v);
        buf.push('\n');
    }
    fnv1a(buf.as_bytes())
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeterminismSpec {
    pub seed: u64,
    pub ordered_inputs: Vec<String>,
    pub uses_wall_clock: bool,
    pub uses_ambient_randomness: bool,
    pub expected_hash: u64,
}

pub fn determinism_hash(spec: &DeterminismSpec) -> u64 {
    let mut rng = SeededRng::new(spec.seed);
    let mut items = spec.ordered_inputs.clone();
    rng.shuffle(&mut items);
    let map: BTreeMap<String, String> = items
        .iter()
        .enumerate()
        .map(|(i, v)| (format!("{i:04}"), v.clone()))
        .collect();
    canonical_hash(&map)
}

pub fn check_determinism(ws: &Workstream, spec: &DeterminismSpec) -> DeepVerdict {
    let mut issues = Vec::new();
    if spec.uses_wall_clock {
        issues.push("wall_clock_in_output".to_string());
    }
    if spec.uses_ambient_randomness {
        issues.push("ambient_randomness".to_string());
    }
    if spec.ordered_inputs.is_empty() {
        issues.push("no_inputs".to_string());
    }
    let sorted: BTreeSet<&String> = spec.ordered_inputs.iter().collect();
    if sorted.len() != spec.ordered_inputs.len() {
        issues.push("duplicate_inputs".to_string());
    }
    if determinism_hash(spec) != spec.expected_hash {
        issues.push("hash_mismatch".to_string());
    }
    // Replay must be identical.
    if determinism_hash(spec) != determinism_hash(spec) {
        issues.push("replay_diverged".to_string());
    }
    verdict(ws, 11, issues)
}

pub fn canonical_determinism(ws: &Workstream) -> DeterminismSpec {
    let mut spec = DeterminismSpec {
        seed: u64::from(ws.cell(11)),
        ordered_inputs: vec!["alpha".into(), "beta".into(), "gamma".into()],
        uses_wall_clock: false,
        uses_ambient_randomness: false,
        expected_hash: 0,
    };
    spec.expected_hash = determinism_hash(&spec);
    spec
}

// ---- D12: performance budget ----

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PerfSample {
    pub label: String,
    /// Caller-measured microseconds; this module measures nothing.
    pub micros: u64,
    pub hard: bool,
}

pub fn check_perf(ws: &Workstream, samples: &[PerfSample]) -> DeepVerdict {
    let budget = profile_for(ws).perf_budget_us;
    let mut issues = Vec::new();
    if samples.is_empty() {
        issues.push("no_samples".to_string());
    }
    for s in samples {
        if s.label.trim().is_empty() {
            issues.push("unlabeled_sample".to_string());
        }
        if s.hard && s.micros > budget {
            issues.push(format!("over_budget:{}", s.label));
        }
    }
    verdict(ws, 12, issues)
}

pub fn canonical_perf(ws: &Workstream) -> Vec<PerfSample> {
    vec![PerfSample {
        label: format!("{}-core-op", ws.code().to_lowercase()),
        micros: profile_for(ws).perf_budget_us / 2,
        hard: true,
    }]
}

// ---- D13: memory budget ----

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MemoryPlan {
    pub allocations: Vec<(String, u64)>,
    pub cache_bytes: u64,
    pub eviction: String,
}

pub fn check_memory(ws: &Workstream, plan: &MemoryPlan) -> DeepVerdict {
    let p = profile_for(ws);
    let mut issues = Vec::new();
    let total: u64 = plan
        .allocations
        .iter()
        .fold(0u64, |acc, (_, b)| acc.saturating_add(*b));
    if total > p.memory_budget_bytes {
        issues.push("over_memory_budget".to_string());
    }
    if plan.cache_bytes > p.cache_budget_bytes {
        issues.push("over_cache_budget".to_string());
    }
    if plan.cache_bytes > 0 && plan.eviction.trim().is_empty() {
        issues.push("cache_without_eviction".to_string());
    }
    let mut seen = BTreeSet::new();
    for (name, bytes) in &plan.allocations {
        if *bytes == 0 {
            issues.push(format!("zero_allocation:{name}"));
        }
        if !seen.insert(name.clone()) {
            issues.push(format!("duplicate_allocation:{name}"));
        }
    }
    verdict(ws, 13, issues)
}

pub fn canonical_memory(ws: &Workstream) -> MemoryPlan {
    let p = profile_for(ws);
    MemoryPlan {
        allocations: vec![("working-set".into(), p.memory_budget_bytes / 4)],
        cache_bytes: p.cache_budget_bytes / 2,
        eviction: "lru-byte-budget".to_string(),
    }
}

/// Bounded LRU byte cache model (D13/D33 shared semantics).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ByteLru {
    pub capacity_bytes: u64,
    /// key -> (bytes, last_access_tick)
    pub entries: BTreeMap<String, (u64, u64)>,
    pub tick: u64,
}

impl ByteLru {
    pub fn new(capacity_bytes: u64) -> Self {
        ByteLru {
            capacity_bytes,
            entries: BTreeMap::new(),
            tick: 0,
        }
    }
    pub fn used(&self) -> u64 {
        self.entries
            .values()
            .fold(0, |a, (b, _)| a.saturating_add(*b))
    }
    /// Insert; evicts least-recently-used until it fits.
    /// Returns evicted keys in eviction order. Oversize items
    /// are refused (empty vec + not stored).
    pub fn insert(&mut self, key: &str, bytes: u64) -> Vec<String> {
        self.tick += 1;
        if bytes > self.capacity_bytes {
            return Vec::new();
        }
        self.entries.insert(key.to_string(), (bytes, self.tick));
        let mut evicted = Vec::new();
        while self.used() > self.capacity_bytes {
            let victim = self
                .entries
                .iter()
                .filter(|(k, _)| k.as_str() != key)
                .min_by_key(|(_, (_, t))| *t)
                .map(|(k, _)| k.clone());
            match victim {
                Some(v) => {
                    self.entries.remove(&v);
                    evicted.push(v);
                }
                None => break,
            }
        }
        evicted
    }
    pub fn get(&mut self, key: &str) -> Option<u64> {
        self.tick += 1;
        let tick = self.tick;
        self.entries.get_mut(key).map(|(b, t)| {
            *t = tick;
            *b
        })
    }
}

// ---- D14: security and capability ----

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Capability {
    Read = 0,
    Write = 1,
    Export = 2,
    Destructive = 3,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CapabilityRequest {
    pub capability: Capability,
    pub granted: BTreeSet<String>,
    pub requested: BTreeSet<String>,
    pub approved: bool,
    pub path: Option<String>,
}

/// Path confinement: relative, no `..`, no absolute/drive/backslash.
pub fn confined_path(path: &str) -> bool {
    !path.is_empty()
        && !path.starts_with('/')
        && !path.starts_with('\\')
        && !path.contains('\\')
        && !path.split('/').any(|seg| seg == ".." || seg.is_empty())
        && !path.chars().nth(1).is_some_and(|c| c == ':')
}

pub fn check_capability(ws: &Workstream, req: &CapabilityRequest) -> DeepVerdict {
    let p = profile_for(ws);
    let mut issues = Vec::new();
    for r in &req.requested {
        if !req.granted.contains(r) {
            issues.push(format!("ungranted:{r}"));
        }
    }
    if (req.capability as u8) > p.unapproved_capability && !req.approved {
        issues.push("approval_required".to_string());
    }
    if let Some(path) = &req.path {
        if !confined_path(path) {
            issues.push("path_escape".to_string());
        }
    }
    verdict(ws, 14, issues)
}

pub fn canonical_capability(ws: &Workstream) -> CapabilityRequest {
    let _ = ws;
    CapabilityRequest {
        capability: Capability::Write,
        granted: ["scene".to_string()].into_iter().collect(),
        requested: ["scene".to_string()].into_iter().collect(),
        approved: true,
        path: Some("projects/demo/project.ron".to_string()),
    }
}

// ---- D15: audit and provenance ----

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuditEntry {
    pub seq: u64,
    pub actor: String,
    pub action: String,
    pub input_hash: u64,
    pub prev_hash: u64,
    pub hash: u64,
}

pub fn audit_hash(seq: u64, actor: &str, action: &str, input_hash: u64, prev_hash: u64) -> u64 {
    fnv1a(format!("{seq}|{actor}|{action}|{input_hash}|{prev_hash}").as_bytes())
}

pub fn append_audit(log: &mut Vec<AuditEntry>, actor: &str, action: &str, input_hash: u64) -> u64 {
    let seq = log.len() as u64 + 1;
    let prev_hash = log.last().map_or(0, |e| e.hash);
    let hash = audit_hash(seq, actor, action, input_hash, prev_hash);
    log.push(AuditEntry {
        seq,
        actor: actor.to_string(),
        action: action.to_string(),
        input_hash,
        prev_hash,
        hash,
    });
    hash
}

pub fn check_audit(ws: &Workstream, log: &[AuditEntry]) -> DeepVerdict {
    let mut issues = Vec::new();
    if log.is_empty() {
        issues.push("empty_audit".to_string());
    }
    let mut prev = 0u64;
    for (i, e) in log.iter().enumerate() {
        if e.seq != i as u64 + 1 {
            issues.push(format!("seq_gap:{}", e.seq));
        }
        if e.prev_hash != prev {
            issues.push(format!("chain_break:{}", e.seq));
        }
        if e.hash != audit_hash(e.seq, &e.actor, &e.action, e.input_hash, e.prev_hash) {
            issues.push(format!("hash_mismatch:{}", e.seq));
        }
        if e.actor.trim().is_empty() || e.action.trim().is_empty() {
            issues.push(format!("unattributed:{}", e.seq));
        }
        prev = e.hash;
    }
    verdict(ws, 15, issues)
}

pub fn canonical_audit(ws: &Workstream) -> Vec<AuditEntry> {
    let mut log = Vec::new();
    append_audit(&mut log, "operator", &format!("{}-open", ws.code()), 42);
    append_audit(&mut log, "operator", &format!("{}-apply", ws.code()), 43);
    log
}

// ---- D16: observability ----

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Span {
    pub name: String,
    pub parent: Option<String>,
    pub micros: u64,
    pub labels: BTreeMap<String, String>,
}

pub fn check_observability(ws: &Workstream, spans: &[Span]) -> DeepVerdict {
    let mut issues = Vec::new();
    if spans.is_empty() {
        issues.push("no_spans".to_string());
    }
    let names: BTreeSet<&str> = spans.iter().map(|s| s.name.as_str()).collect();
    for s in spans {
        if let Some(parent) = &s.parent {
            if !names.contains(parent.as_str()) {
                issues.push(format!("orphan_span:{}", s.name));
            }
            // Child cannot exceed parent duration.
            if let Some(p) = spans.iter().find(|x| &x.name == parent) {
                if s.micros > p.micros {
                    issues.push(format!("child_exceeds_parent:{}", s.name));
                }
            }
        }
        for (k, v) in &s.labels {
            // Labels must never carry paths or secret-shaped values.
            if v.contains('/') || v.to_lowercase().contains("token") || k == "path" {
                issues.push(format!("unsafe_label:{}:{k}", s.name));
            }
        }
    }
    verdict(ws, 16, issues)
}

pub fn canonical_spans(ws: &Workstream) -> Vec<Span> {
    vec![
        Span {
            name: format!("{}-op", ws.code().to_lowercase()),
            parent: None,
            micros: 1000,
            labels: [("domain".into(), ws.domain.letter().to_string())]
                .into_iter()
                .collect(),
        },
        Span {
            name: "validate".into(),
            parent: Some(format!("{}-op", ws.code().to_lowercase())),
            micros: 400,
            labels: BTreeMap::new(),
        },
    ]
}

// ---- D17: accessibility and localization ----

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct A11ySpec {
    pub label: String,
    pub label_bn: String,
    pub contrast_x100: u32,
    pub focus_order: Vec<String>,
    pub reduced_motion: bool,
    pub rtl_safe: bool,
}

/// Bengali block check (U+0980..U+09FF) for the BN label.
pub fn has_bengali(text: &str) -> bool {
    text.chars().any(|c| ('\u{0980}'..='\u{09ff}').contains(&c))
}

pub fn check_a11y(ws: &Workstream, spec: &A11ySpec) -> DeepVerdict {
    let p = profile_for(ws);
    let mut issues = Vec::new();
    if spec.label.trim().is_empty() {
        issues.push("missing_label".to_string());
    }
    if !has_bengali(&spec.label_bn) {
        issues.push("missing_bangla_label".to_string());
    }
    if spec.contrast_x100 < p.min_contrast_x100 {
        issues.push("contrast_below_floor".to_string());
    }
    if spec.focus_order.is_empty() {
        issues.push("no_focus_order".to_string());
    }
    let uniq: BTreeSet<&String> = spec.focus_order.iter().collect();
    if uniq.len() != spec.focus_order.len() {
        issues.push("duplicate_focus_target".to_string());
    }
    if !spec.reduced_motion {
        issues.push("reduced_motion_unsupported".to_string());
    }
    if !spec.rtl_safe {
        issues.push("not_rtl_safe".to_string());
    }
    verdict(ws, 17, issues)
}

pub fn canonical_a11y(ws: &Workstream) -> A11ySpec {
    A11ySpec {
        label: ws.name.to_string(),
        label_bn: "কাজ".to_string(),
        contrast_x100: 700,
        focus_order: vec!["primary".into(), "secondary".into()],
        reduced_motion: true,
        rtl_safe: true,
    }
}

// ---- D18: undo and recovery ----

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UndoStack {
    pub undo: Vec<(String, u64)>,
    pub redo: Vec<(String, u64)>,
    pub cap: usize,
    pub checkpoint_hash: u64,
}

impl UndoStack {
    pub fn new(cap: usize, checkpoint_hash: u64) -> Self {
        UndoStack {
            undo: Vec::new(),
            redo: Vec::new(),
            cap,
            checkpoint_hash,
        }
    }
    pub fn push(&mut self, label: &str, state_hash: u64) {
        self.undo.push((label.to_string(), state_hash));
        if self.undo.len() > self.cap {
            self.undo.remove(0);
        }
        self.redo.clear();
    }
    pub fn undo(&mut self, current_hash: u64) -> Option<(String, u64)> {
        let entry = self.undo.pop()?;
        self.redo.push(("redo".to_string(), current_hash));
        Some(entry)
    }
    pub fn redo(&mut self, current_hash: u64) -> Option<(String, u64)> {
        let entry = self.redo.pop()?;
        self.undo.push(("undo".to_string(), current_hash));
        Some(entry)
    }
}

pub fn check_undo(ws: &Workstream, stack: &UndoStack) -> DeepVerdict {
    let mut issues = Vec::new();
    if stack.cap == 0 {
        issues.push("zero_undo_cap".to_string());
    }
    if stack.undo.len() > stack.cap {
        issues.push("undo_over_cap".to_string());
    }
    if stack.checkpoint_hash == 0 {
        issues.push("no_recovery_checkpoint".to_string());
    }
    if stack.undo.iter().any(|(l, _)| l.trim().is_empty()) {
        issues.push("unlabeled_undo_entry".to_string());
    }
    verdict(ws, 18, issues)
}

pub fn canonical_undo(ws: &Workstream) -> UndoStack {
    let mut stack = UndoStack::new(100, fnv1a(ws.code().as_bytes()));
    stack.push("apply", 111);
    stack.push("apply-2", 222);
    stack
}

// ---- D19: collaboration and diff ----

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiffEntry {
    pub key: String,
    pub before: Option<String>,
    pub after: Option<String>,
}

pub fn semantic_diff(
    before: &BTreeMap<String, String>,
    after: &BTreeMap<String, String>,
) -> Vec<DiffEntry> {
    let keys: BTreeSet<&String> = before.keys().chain(after.keys()).collect();
    keys.into_iter()
        .filter_map(|k| {
            let b = before.get(k).cloned();
            let a = after.get(k).cloned();
            if b == a {
                None
            } else {
                Some(DiffEntry {
                    key: k.clone(),
                    before: b,
                    after: a,
                })
            }
        })
        .collect()
}

/// Three-way merge: disjoint changes merge, same-key divergent
/// changes are reported as conflicts (never last-writer-wins).
pub fn three_way_merge(
    base: &BTreeMap<String, String>,
    ours: &BTreeMap<String, String>,
    theirs: &BTreeMap<String, String>,
) -> (BTreeMap<String, String>, Vec<String>) {
    let mut merged = base.clone();
    let mut conflicts = Vec::new();
    let keys: BTreeSet<&String> = base
        .keys()
        .chain(ours.keys())
        .chain(theirs.keys())
        .collect();
    for k in keys {
        let (b, o, t) = (base.get(k), ours.get(k), theirs.get(k));
        let chosen = if o == t {
            o
        } else if o == b {
            t
        } else if t == b {
            o
        } else {
            conflicts.push(k.clone());
            b
        };
        match chosen {
            Some(v) => {
                merged.insert(k.clone(), v.clone());
            }
            None => {
                merged.remove(k);
            }
        }
    }
    (merged, conflicts)
}

pub fn check_collab(
    ws: &Workstream,
    base: &BTreeMap<String, String>,
    ours: &BTreeMap<String, String>,
    theirs: &BTreeMap<String, String>,
) -> DeepVerdict {
    let (_, conflicts) = three_way_merge(base, ours, theirs);
    let issues: Vec<String> = conflicts
        .into_iter()
        .map(|k| format!("merge_conflict:{k}"))
        .collect();
    verdict(ws, 19, issues)
}

pub fn canonical_collab(
    ws: &Workstream,
) -> (
    BTreeMap<String, String>,
    BTreeMap<String, String>,
    BTreeMap<String, String>,
) {
    let base: BTreeMap<String, String> = [("title".into(), ws.name.into())].into_iter().collect();
    let mut ours = base.clone();
    ours.insert("ours-note".into(), "a".into());
    let mut theirs = base.clone();
    theirs.insert("theirs-note".into(), "b".into());
    (base, ours, theirs)
}

// ---- D20: versioning and migration ----

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Version {
    pub major: u32,
    pub minor: u32,
    pub patch: u32,
}

impl Version {
    pub fn parse(text: &str) -> Option<Version> {
        let mut parts = text.split('.');
        let major: u32 = parts.next()?.parse().ok()?;
        let minor: u32 = parts.next()?.parse().ok()?;
        let patch: u32 = parts.next()?.parse().ok()?;
        if parts.next().is_some() {
            return None;
        }
        Some(Version {
            major,
            minor,
            patch,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MigrationSpec {
    pub from: Version,
    pub to: Version,
    pub steps: Vec<String>,
    pub reversible: bool,
    pub fixture_hash: u64,
}

pub fn check_migration(ws: &Workstream, spec: &MigrationSpec) -> DeepVerdict {
    let mut issues = Vec::new();
    if spec.to <= spec.from {
        issues.push("not_a_forward_migration".to_string());
    }
    if spec.steps.is_empty() || spec.steps.iter().any(|s| s.trim().is_empty()) {
        issues.push("missing_migration_steps".to_string());
    }
    if spec.to.major > spec.from.major && !spec.reversible {
        issues.push("irreversible_major_migration".to_string());
    }
    if spec.fixture_hash == 0 {
        issues.push("no_migration_fixture".to_string());
    }
    verdict(ws, 20, issues)
}

pub fn canonical_migration(ws: &Workstream) -> MigrationSpec {
    MigrationSpec {
        from: Version {
            major: 1,
            minor: 0,
            patch: 0,
        },
        to: Version {
            major: 1,
            minor: 1,
            patch: 0,
        },
        steps: vec![format!("add {} defaults", ws.code())],
        reversible: true,
        fixture_hash: fnv1a(ws.code().as_bytes()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::deep_catalog::WORKSTREAMS;

    #[test]
    fn canonical_inputs_pass_for_all_workstreams() {
        for ws in WORKSTREAMS.iter() {
            assert!(
                check_determinism(ws, &canonical_determinism(ws)).ok,
                "{}",
                ws.code()
            );
            assert!(check_perf(ws, &canonical_perf(ws)).ok, "{}", ws.code());
            assert!(check_memory(ws, &canonical_memory(ws)).ok, "{}", ws.code());
            assert!(
                check_capability(ws, &canonical_capability(ws)).ok,
                "{}",
                ws.code()
            );
            assert!(check_audit(ws, &canonical_audit(ws)).ok, "{}", ws.code());
            assert!(
                check_observability(ws, &canonical_spans(ws)).ok,
                "{}",
                ws.code()
            );
            assert!(check_a11y(ws, &canonical_a11y(ws)).ok, "{}", ws.code());
            assert!(check_undo(ws, &canonical_undo(ws)).ok, "{}", ws.code());
            let (b, o, t) = canonical_collab(ws);
            assert!(check_collab(ws, &b, &o, &t).ok, "{}", ws.code());
            assert!(
                check_migration(ws, &canonical_migration(ws)).ok,
                "{}",
                ws.code()
            );
        }
    }

    #[test]
    fn negative_cases_are_rejected() {
        let ws = &WORKSTREAMS[0];
        let mut spec = canonical_determinism(ws);
        spec.uses_wall_clock = true;
        assert!(!check_determinism(ws, &spec).ok);
        let mut perf = canonical_perf(ws);
        perf[0].micros = u64::MAX;
        assert!(!check_perf(ws, &perf).ok);
        let mut mem = canonical_memory(ws);
        mem.cache_bytes = u64::MAX;
        assert!(!check_memory(ws, &mem).ok);
        let mut cap = canonical_capability(ws);
        cap.path = Some("../escape".into());
        assert!(!check_capability(ws, &cap).ok);
        assert!(!confined_path("/abs/path"));
        assert!(!confined_path("a\\b"));
        let mut log = canonical_audit(ws);
        log[1].action = "tampered".into();
        assert!(!check_audit(ws, &log).ok);
        let mut spans = canonical_spans(ws);
        spans[1].micros = 9999;
        assert!(!check_observability(ws, &spans).ok);
        let mut a11y = canonical_a11y(ws);
        a11y.contrast_x100 = 100;
        a11y.label_bn = "no bangla".into();
        assert!(!check_a11y(ws, &a11y).ok);
        let (b, mut o, mut t) = canonical_collab(ws);
        o.insert("title".into(), "ours".into());
        t.insert("title".into(), "theirs".into());
        assert!(!check_collab(ws, &b, &o, &t).ok);
        let mut mig = canonical_migration(ws);
        mig.to.major = 2;
        mig.reversible = false;
        assert!(!check_migration(ws, &mig).ok);
        assert_eq!(Version::parse("1.2.3").unwrap().minor, 2);
        assert!(Version::parse("1.2").is_none());
    }

    #[test]
    fn undo_and_lru_semantics() {
        let mut stack = UndoStack::new(2, 7);
        stack.push("a", 1);
        stack.push("b", 2);
        stack.push("c", 3);
        assert_eq!(stack.undo.len(), 2);
        assert_eq!(stack.undo(9).unwrap().0, "c");
        assert!(stack.redo(3).is_some());
        let mut cache = ByteLru::new(100);
        cache.insert("a", 60);
        cache.insert("b", 60);
        assert!(cache.used() <= 100);
        assert!(cache.get("b").is_some());
        cache.insert("huge", 101);
        assert!(cache.get("huge").is_none());
    }
}
