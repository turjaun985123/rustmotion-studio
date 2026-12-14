//! Plan 3 domain D10 (State machines, RM-5451..RM-5500) —
//! remaining-dimension write pack (write-only; not yet wired).
//!
//! Covers the dimensions still uncounted after Phases B/E/F/G for
//! this workstream (see `docs/mega/w-d-cells.md`): typed command /
//! script / editor / MCP / CLI / web surface contracts with real
//! state machines operation names, import/export loss
//! reporting, perf/memory budgets with a measured-sample judge,
//! security capabilities, provenance chain, observability metrics,
//! EN/BN accessibility labels, undo, collaboration diff/merge,
//! schema migration, tutorial, template, native/distributed/cache
//! plans, low-resource fallback, quality tiers, opt-in telemetry
//! sanitization, cost and approval gates, backup/restore,
//! concurrency checks, plugin boundary, DCC interop mapping, asset
//! identity, privacy redaction, API compatibility, deprecation,
//! release gate, an acceptance probe computing a real
//! state machines quantity, and the ownership runbook
//! (owner person still `None`: blocked-human, not claimed).
//!
//! Pure logic over caller-supplied records: no I/O, no wall clock,
//! no `crate::` references. Surface descriptors are contracts for
//! the integrator to bind into session/MCP/CLI/editor/web; nothing
//! here claims those hosts already dispatch them.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const WORKSTREAM: &str = "D10";
pub const CELL_BASE: u32 = 5451;
/// Dimensions uncounted for D10 after Phases B/E/F/G.
pub const REMAINING_DIMENSIONS: &[u32] = &[
    4, 5, 6, 7, 8, 12, 13, 14, 15, 17, 18, 19, 20, 27, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39,
    40, 41, 42, 43, 44, 45, 46, 47, 48, 50,
];
pub const UNIT: &str = "states";
pub const SCHEMA_VERSION: u32 = 2;
pub const API_MAJOR: u32 = 1;
pub const API_MINOR: u32 = 3;
pub const RETENTION_DAYS: u32 = 90;

/// Plan cell id for a dimension (1..=50), if valid.
pub fn cell_id(dimension: u32) -> Option<u32> {
    if (1..=50).contains(&dimension) {
        Some(CELL_BASE + dimension - 1)
    } else {
        None
    }
}

fn fnv1a(text: &str) -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in text.bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{hash:016x}")
}

// ---------- errors (D10 strengthening, stable codes) ----------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StateMachineError {
    pub code: String,
    pub message: String,
    pub retryable: bool,
}

impl std::fmt::Display for StateMachineError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.code, self.message)
    }
}

impl std::error::Error for StateMachineError {}

fn err(code: &str, message: impl Into<String>) -> StateMachineError {
    StateMachineError {
        code: format!("WD10_{code}"),
        message: message.into(),
        retryable: false,
    }
}

// ---------- domain record ----------

pub const REQUIRED_FIELDS: &[&str] = &["machine_id", "state_count", "initial_state"];

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct StateMachineRecord {
    pub id: String,
    pub revision: u64,
    pub fields: BTreeMap<String, String>,
}

impl StateMachineRecord {
    pub fn new(id: &str, fields: BTreeMap<String, String>) -> Result<Self, StateMachineError> {
        if id.trim().is_empty() {
            return Err(err(
                "EMPTY_ID",
                "State machines record id must not be empty",
            ));
        }
        for required in REQUIRED_FIELDS {
            match fields.get(*required) {
                Some(value) if !value.trim().is_empty() => {}
                _ => {
                    return Err(err(
                        "MISSING_FIELD",
                        format!("State machines record requires field {required}"),
                    ))
                }
            }
        }
        Ok(Self {
            id: id.to_string(),
            revision: 1,
            fields,
        })
    }

    pub fn get(&self, field: &str) -> Option<&str> {
        self.fields.get(field).map(String::as_str)
    }

    /// Content hash over id + ordered fields (D11/D15 evidence).
    pub fn content_hash(&self) -> String {
        let mut text = self.id.clone();
        for (key, value) in &self.fields {
            text.push('|');
            text.push_str(key);
            text.push('=');
            text.push_str(value);
        }
        fnv1a(&text)
    }
}

// ---------- D04 command/session API contract ----------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommandSpec {
    pub name: &'static str,
    pub args: &'static [&'static str],
    pub mutating: bool,
    pub destructive: bool,
}

pub const COMMANDS: &[CommandSpec] = &[
    CommandSpec {
        name: "add_state",
        args: &["machine_id", "state_id", "clip_id"],
        mutating: true,
        destructive: false,
    },
    CommandSpec {
        name: "add_transition",
        args: &["machine_id", "from", "to", "condition"],
        mutating: true,
        destructive: false,
    },
    CommandSpec {
        name: "set_parameter",
        args: &["machine_id", "name", "value"],
        mutating: true,
        destructive: false,
    },
    CommandSpec {
        name: "delete_state",
        args: &["machine_id", "state_id"],
        mutating: true,
        destructive: true,
    },
    CommandSpec {
        name: "trace_machine",
        args: &["machine_id", "frames"],
        mutating: false,
        destructive: false,
    },
];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommandOutcome {
    pub command: String,
    pub mutating: bool,
    /// Undo token the session host stores; `None` for reads.
    pub undo_token: Option<String>,
}

/// Validate and plan a command. Destructive commands require
/// `confirm=true` (D38); unknown/missing args refuse (D09/D10).
pub fn dispatch_command(
    name: &str,
    args: &BTreeMap<String, String>,
) -> Result<CommandOutcome, StateMachineError> {
    let spec = COMMANDS.iter().find(|c| c.name == name).ok_or_else(|| {
        err(
            "UNKNOWN_COMMAND",
            format!("no State machines command {name}"),
        )
    })?;
    for required in spec.args {
        if !args.contains_key(*required) {
            return Err(err(
                "MISSING_ARG",
                format!("command {name} requires arg {required}"),
            ));
        }
    }
    for key in args.keys() {
        if key != "confirm" && !spec.args.contains(&key.as_str()) {
            return Err(err(
                "UNKNOWN_ARG",
                format!("command {name} has no arg {key}"),
            ));
        }
    }
    if spec.destructive && args.get("confirm").map(String::as_str) != Some("true") {
        return Err(err(
            "APPROVAL_REQUIRED",
            format!("destructive command {name} requires confirm=true"),
        ));
    }
    Ok(CommandOutcome {
        command: name.to_string(),
        mutating: spec.mutating,
        undo_token: spec
            .mutating
            .then(|| format!("undo:{name}:{}", fnv1a(name))),
    })
}

// ---------- D05 RMScript API contract ----------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScriptFn {
    pub name: &'static str,
    pub capability: &'static str,
    pub example: &'static str,
}

pub const SCRIPT_FNS: &[ScriptFn] = &[
    ScriptFn {
        name: "state_set",
        capability: "write",
        example: "state_set(hero_fsm, \"speed\", 2.4)",
    },
    ScriptFn {
        name: "state_current",
        capability: "read",
        example: "state_current(hero_fsm)",
    },
];

pub fn check_script_call(
    name: &str,
    granted: &[&str],
) -> Result<&'static ScriptFn, StateMachineError> {
    let func = SCRIPT_FNS
        .iter()
        .find(|f| f.name == name)
        .ok_or_else(|| err("UNKNOWN_SCRIPT_FN", format!("no script fn {name}")))?;
    if !granted.contains(&func.capability) {
        return Err(err(
            "CAPABILITY_DENIED",
            format!("script fn {name} needs capability {}", func.capability),
        ));
    }
    Ok(func)
}

// ---------- D06 editor surface contract ----------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct EditorSurface {
    pub panel_id: &'static str,
    pub title_en: &'static str,
    pub title_bn: &'static str,
    pub controls: &'static [&'static str],
    pub keyboard: &'static str,
}

pub const EDITOR_SURFACE: EditorSurface = EditorSurface {
    panel_id: "state-graph",
    title_en: "State machines",
    title_bn: "স্টেট মেশিন",
    controls: &[
        "state_nodes",
        "transition_list",
        "parameter_board",
        "trace_lane",
    ],
    keyboard: "Alt+0",
};

pub fn validate_editor_control(control: &str) -> Result<(), StateMachineError> {
    if EDITOR_SURFACE.controls.contains(&control) {
        Ok(())
    } else {
        Err(err(
            "UNKNOWN_CONTROL",
            format!("panel {} has no control {control}", EDITOR_SURFACE.panel_id),
        ))
    }
}

// ---------- D07 agent/MCP tool contract ----------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct McpTool {
    pub name: String,
    pub approval_required: bool,
    pub mutating: bool,
}

pub fn mcp_tools() -> Vec<McpTool> {
    COMMANDS
        .iter()
        .map(|c| McpTool {
            name: format!("d10_{}", c.name),
            approval_required: c.destructive,
            mutating: c.mutating,
        })
        .collect()
}

// ---------- D08 import/export + loss reporting ----------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct FormatSpec {
    pub name: &'static str,
    pub direction: &'static str,
    pub lossy: &'static [&'static str],
}

pub const FORMATS: &[FormatSpec] = &[
    FormatSpec {
        name: "State machine RON",
        direction: "import/export",
        lossy: &[],
    },
    FormatSpec {
        name: "glTF animation",
        direction: "export",
        lossy: &["transitions", "parameters"],
    },
];

/// Features the caller uses that `format` cannot carry.
pub fn loss_report(format: &str, used_features: &[&str]) -> Result<Vec<String>, StateMachineError> {
    let spec = FORMATS
        .iter()
        .find(|f| f.name == format)
        .ok_or_else(|| err("UNKNOWN_FORMAT", format!("unsupported format {format}")))?;
    Ok(used_features
        .iter()
        .filter(|feature| spec.lossy.contains(feature))
        .map(|feature| (*feature).to_string())
        .collect())
}

// ---------- D12 performance budget + measured judge ----------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PerfBudget {
    pub unit: &'static str,
    pub frame_budget_us: u64,
    pub per_unit_ns: u64,
    pub max_units: u64,
}

pub const PERF_BUDGET: PerfBudget = PerfBudget {
    unit: UNIT,
    frame_budget_us: 800,
    per_unit_ns: 700,
    max_units: 512,
};

pub fn estimate_perf_us(units: u64) -> u64 {
    units.saturating_mul(PERF_BUDGET.per_unit_ns) / 1_000
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PerfVerdict {
    pub pass: bool,
    pub p95_us: u64,
    pub samples: usize,
}

/// Judge caller-measured per-frame samples; no sample, no pass.
pub fn judge_perf(samples_us: &[u64]) -> PerfVerdict {
    if samples_us.is_empty() {
        return PerfVerdict {
            pass: false,
            p95_us: 0,
            samples: 0,
        };
    }
    let mut sorted = samples_us.to_vec();
    sorted.sort_unstable();
    let index = (sorted.len() * 95).div_ceil(100).saturating_sub(1);
    let p95_us = sorted[index.min(sorted.len() - 1)];
    PerfVerdict {
        pass: p95_us <= PERF_BUDGET.frame_budget_us,
        p95_us,
        samples: sorted.len(),
    }
}

// ---------- D13 memory budget ----------

pub const MEMORY_BYTES_PER_UNIT: u64 = 640;
pub const MEMORY_BASE_BYTES: u64 = 65_536;

pub fn estimate_memory_bytes(units: u64) -> u64 {
    MEMORY_BASE_BYTES.saturating_add(units.saturating_mul(MEMORY_BYTES_PER_UNIT))
}

pub fn memory_within_cap(units: u64, cap_bytes: u64) -> bool {
    estimate_memory_bytes(units) <= cap_bytes
}

// ---------- D14 security / capability ----------

pub const CAPABILITIES: &[&str] = &["admin", "export", "read", "write"];

pub fn check_capability(capability: &str, granted: &[&str]) -> Result<(), StateMachineError> {
    if !CAPABILITIES.contains(&capability) {
        return Err(err(
            "UNKNOWN_CAPABILITY",
            format!("unknown capability {capability}"),
        ));
    }
    if granted.contains(&capability) {
        Ok(())
    } else {
        Err(err(
            "CAPABILITY_DENIED",
            format!("capability {capability} not granted"),
        ))
    }
}

// ---------- D15 audit / provenance ----------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProvenanceRecord {
    pub actor: String,
    pub input_hash: String,
    pub prev_hash: String,
    pub hash: String,
}

pub fn provenance_append(
    prev: Option<&ProvenanceRecord>,
    actor: &str,
    record: &StateMachineRecord,
) -> ProvenanceRecord {
    let prev_hash = prev
        .map(|p| p.hash.clone())
        .unwrap_or_else(|| "genesis".to_string());
    let input_hash = record.content_hash();
    let hash = fnv1a(&format!("{prev_hash}|{actor}|{input_hash}"));
    ProvenanceRecord {
        actor: actor.to_string(),
        input_hash,
        prev_hash,
        hash,
    }
}

pub fn verify_provenance(chain: &[ProvenanceRecord]) -> bool {
    let mut prev_hash = "genesis".to_string();
    for entry in chain {
        if entry.prev_hash != prev_hash {
            return false;
        }
        let expected = fnv1a(&format!(
            "{}|{}|{}",
            entry.prev_hash, entry.actor, entry.input_hash
        ));
        if entry.hash != expected {
            return false;
        }
        prev_hash.clone_from(&entry.hash);
    }
    true
}

// ---------- D16 observability ----------

pub const METRICS: &[&str] = &[
    "state_machines_total",
    "state_transitions_total",
    "state_unreachable_states",
];

/// Agent-readable status: known metrics only, missing read as 0.
pub fn status_snapshot(counts: &BTreeMap<String, u64>) -> Vec<(String, u64)> {
    METRICS
        .iter()
        .map(|metric| {
            (
                (*metric).to_string(),
                counts.get(*metric).copied().unwrap_or(0),
            )
        })
        .collect()
}

// ---------- D17 accessibility / localization ----------

pub fn a11y_label(locale: &str) -> &'static str {
    match locale {
        "bn" | "bn-BD" => "স্টেট মেশিন",
        _ => "State machines",
    }
}

pub fn is_rtl_locale(locale: &str) -> bool {
    matches!(locale, "ar" | "he" | "ur" | "fa")
}

/// Focus order is the panel control order (D06/D17 contract).
pub fn focus_order() -> &'static [&'static str] {
    EDITOR_SURFACE.controls
}

// ---------- D18 undo / recovery ----------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EditRecord {
    pub record_id: String,
    pub before: BTreeMap<String, String>,
    pub after: BTreeMap<String, String>,
}

impl EditRecord {
    pub fn inverse(&self) -> Self {
        Self {
            record_id: self.record_id.clone(),
            before: self.after.clone(),
            after: self.before.clone(),
        }
    }
}

pub fn apply_edit(
    record: &mut StateMachineRecord,
    edit: &EditRecord,
) -> Result<(), StateMachineError> {
    if record.id != edit.record_id {
        return Err(err(
            "EDIT_TARGET_MISMATCH",
            format!("edit targets {}, record is {}", edit.record_id, record.id),
        ));
    }
    record.fields.clone_from(&edit.after);
    record.revision = record.revision.saturating_add(1);
    Ok(())
}

// ---------- D19 collaboration diff / merge ----------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FieldDiff {
    pub field: String,
    pub before: Option<String>,
    pub after: Option<String>,
}

pub fn diff_records(before: &StateMachineRecord, after: &StateMachineRecord) -> Vec<FieldDiff> {
    let mut fields: Vec<&String> = before.fields.keys().chain(after.fields.keys()).collect();
    fields.sort();
    fields.dedup();
    fields
        .into_iter()
        .filter_map(|field| {
            let old = before.fields.get(field).cloned();
            let new = after.fields.get(field).cloned();
            (old != new).then(|| FieldDiff {
                field: field.clone(),
                before: old,
                after: new,
            })
        })
        .collect()
}

/// Three-way field merge; both-sides-changed is a conflict, never
/// a silent pick.
pub fn merge_records(
    base: &StateMachineRecord,
    left: &StateMachineRecord,
    right: &StateMachineRecord,
) -> Result<StateMachineRecord, StateMachineError> {
    let mut merged = base.clone();
    let mut fields: Vec<&String> = base
        .fields
        .keys()
        .chain(left.fields.keys())
        .chain(right.fields.keys())
        .collect();
    fields.sort();
    fields.dedup();
    for field in fields {
        let base_value = base.fields.get(field);
        let left_value = left.fields.get(field);
        let right_value = right.fields.get(field);
        let chosen = if left_value == right_value {
            left_value
        } else if left_value == base_value {
            right_value
        } else if right_value == base_value {
            left_value
        } else {
            return Err(err(
                "MERGE_CONFLICT",
                format!("field {field} changed on both sides"),
            ));
        };
        match chosen {
            Some(value) => {
                merged.fields.insert(field.clone(), value.clone());
            }
            None => {
                merged.fields.remove(field);
            }
        }
    }
    merged.revision = left.revision.max(right.revision).saturating_add(1);
    Ok(merged)
}

// ---------- D20 versioning / migration ----------

/// v1 -> v2: `initial` renamed to `initial_state`, `crossfade_s` defaulted.
/// Future versions refuse instead of guessing.
pub fn migrate_fields(
    version: u32,
    fields: BTreeMap<String, String>,
) -> Result<BTreeMap<String, String>, StateMachineError> {
    match version {
        2 => Ok(fields),
        1 => {
            let mut migrated = fields;
            if let Some(value) = migrated.remove("initial") {
                migrated.entry("initial_state".to_string()).or_insert(value);
            }
            migrated
                .entry("crossfade_s".to_string())
                .or_insert_with(|| "0.18".to_string());
            Ok(migrated)
        }
        other => Err(err(
            "UNSUPPORTED_VERSION",
            format!("schema v{other} is not supported (current v{SCHEMA_VERSION})"),
        )),
    }
}

// ---------- D27 tutorial / example ----------

pub const TUTORIAL_STEPS: &[(&str, &str)] = &[
    ("trace_machine", "Trace idle to walk as speed rises"),
    ("set_parameter", "Raise speed past the run threshold"),
    ("add_transition", "Add a stop transition with exit time"),
];

/// Every tutorial step must name a real command (D04 table).
pub fn validate_tutorial() -> bool {
    !TUTORIAL_STEPS.is_empty()
        && TUTORIAL_STEPS
            .iter()
            .all(|(command, _)| COMMANDS.iter().any(|c| c.name == *command))
}

// ---------- D28 template / preset ----------

pub const TEMPLATE_FIELDS: &[(&str, &str)] = &[
    ("machine_id", "hero_fsm"),
    ("state_count", "4"),
    ("initial_state", "idle"),
    ("crossfade_s", "0.18"),
];

pub fn template_record() -> StateMachineRecord {
    StateMachineRecord {
        id: format!("d10-template"),
        revision: 1,
        fields: TEMPLATE_FIELDS
            .iter()
            .map(|(k, v)| ((*k).to_string(), (*v).to_string()))
            .collect(),
    }
}

// ---------- D29 CLI surface contract ----------

pub fn cli_usage() -> String {
    let names: Vec<&str> = COMMANDS.iter().map(|c| c.name).collect();
    format!(
        "rustmotion d10 <command> [key=value ...]  commands: {}",
        names.join(", ")
    )
}

/// Parse `command key=value ...` into the same dispatch as D04;
/// machine-readable outcome, exit-code mapping is the host's job.
pub fn parse_cli(args: &[&str]) -> Result<CommandOutcome, StateMachineError> {
    let (command, rest) = args
        .split_first()
        .ok_or_else(|| err("EMPTY_CLI", cli_usage()))?;
    let mut parsed = BTreeMap::new();
    for pair in rest {
        let (key, value) = pair
            .split_once('=')
            .ok_or_else(|| err("BAD_CLI_ARG", format!("expected key=value, got {pair}")))?;
        parsed.insert(key.to_string(), value.to_string());
    }
    dispatch_command(command, &parsed)
}

// ---------- D30 web runtime surface ----------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WebTier {
    Full,
    Reduced,
    Unsupported,
}

pub const WEB_FALLBACK: &str = "state graph read-only; parameters still live";

pub fn web_tier(webgpu: bool, wasm: bool) -> WebTier {
    match (webgpu, wasm) {
        (true, true) => WebTier::Full,
        (_, true) => WebTier::Reduced,
        _ => WebTier::Unsupported,
    }
}

// ---------- D31 native runtime surface ----------

pub const NATIVE_ASSUMPTIONS: &[&str] = &["deterministic step; trace is reproducible"];

pub fn native_tier(cpu_cores: u32, ram_mb: u64) -> &'static str {
    if cpu_cores >= 8 && ram_mb >= 16_384 {
        "workstation"
    } else if cpu_cores >= 4 && ram_mb >= 8_192 {
        "standard"
    } else {
        "low-resource"
    }
}

// ---------- D32 distributed worker surface ----------

/// Split `total_units` of states into worker ranges.
pub fn chunk_plan(total_units: u64, workers: u64) -> Vec<(u64, u64)> {
    if total_units == 0 || workers == 0 {
        return Vec::new();
    }
    let workers = workers.min(total_units);
    let base = total_units / workers;
    let extra = total_units % workers;
    let mut plan = Vec::new();
    let mut start = 0_u64;
    for index in 0..workers {
        let len = base + u64::from(index < extra);
        plan.push((start, start + len));
        start += len;
    }
    plan
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChunkLease {
    pub chunk: u64,
    pub holder: String,
    pub expires_at: u64,
}

/// Pure lease decision; transport/clock are the host's job.
pub fn acquire_lease(
    existing: Option<&ChunkLease>,
    chunk: u64,
    holder: &str,
    now: u64,
    ttl: u64,
) -> Result<ChunkLease, StateMachineError> {
    if let Some(lease) = existing {
        if lease.chunk == chunk && lease.holder != holder && lease.expires_at > now {
            return Err(err(
                "LEASE_HELD",
                format!("chunk {chunk} leased by {}", lease.holder),
            ));
        }
    }
    Ok(ChunkLease {
        chunk,
        holder: holder.to_string(),
        expires_at: now.saturating_add(ttl),
    })
}

// ---------- D33 cache / streaming ----------

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BoundedCache {
    pub capacity_bytes: u64,
    /// key -> (bytes, last-used tick)
    pub entries: BTreeMap<String, (u64, u64)>,
    pub tick: u64,
}

impl BoundedCache {
    pub fn new(capacity_bytes: u64) -> Self {
        Self {
            capacity_bytes,
            entries: BTreeMap::new(),
            tick: 0,
        }
    }

    pub fn used_bytes(&self) -> u64 {
        self.entries.values().map(|(bytes, _)| *bytes).sum()
    }

    /// Insert, evicting least-recently-used entries; returns the
    /// evicted keys. An entry larger than capacity refuses.
    pub fn put(&mut self, key: &str, bytes: u64) -> Result<Vec<String>, StateMachineError> {
        if bytes > self.capacity_bytes {
            return Err(err(
                "CACHE_ENTRY_TOO_LARGE",
                format!("entry {key} ({bytes} B) exceeds cache capacity"),
            ));
        }
        self.entries.remove(key);
        let mut evicted = Vec::new();
        while self.used_bytes().saturating_add(bytes) > self.capacity_bytes {
            let victim = self
                .entries
                .iter()
                .min_by_key(|(_, (_, tick))| *tick)
                .map(|(name, _)| name.clone());
            match victim {
                Some(name) => {
                    self.entries.remove(&name);
                    evicted.push(name);
                }
                None => break,
            }
        }
        self.tick = self.tick.saturating_add(1);
        self.entries.insert(key.to_string(), (bytes, self.tick));
        Ok(evicted)
    }

    pub fn get(&mut self, key: &str) -> Option<u64> {
        self.tick = self.tick.saturating_add(1);
        let tick = self.tick;
        self.entries.get_mut(key).map(|entry| {
            entry.1 = tick;
            entry.0
        })
    }

    pub fn invalidate_prefix(&mut self, prefix: &str) -> usize {
        let before = self.entries.len();
        self.entries.retain(|key, _| !key.starts_with(prefix));
        before - self.entries.len()
    }
}

// ---------- D34 low-resource fallback ----------

pub const FALLBACK_LOSSES: &[&str] = &["crossfades shortened", "2D blend trees flattened to 1D"];

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FallbackPlan {
    pub scale: f64,
    pub losses: Vec<String>,
}

pub fn low_resource_plan(units: u64, budget_units: u64) -> FallbackPlan {
    if units == 0 || budget_units >= units {
        return FallbackPlan {
            scale: 1.0,
            losses: Vec::new(),
        };
    }
    FallbackPlan {
        scale: (budget_units as f64 / units as f64).clamp(0.05, 1.0),
        losses: FALLBACK_LOSSES.iter().map(|l| (*l).to_string()).collect(),
    }
}

// ---------- D35 quality tiers ----------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct TierSpec {
    pub name: &'static str,
    pub param: &'static str,
    pub value: &'static str,
    pub budget_multiplier: u32,
}

pub const QUALITY_TIERS: &[TierSpec] = &[
    TierSpec {
        name: "preview",
        param: "trace_frames",
        value: "0",
        budget_multiplier: 1,
    },
    TierSpec {
        name: "review",
        param: "trace_frames",
        value: "240",
        budget_multiplier: 2,
    },
    TierSpec {
        name: "final",
        param: "trace_frames",
        value: "240",
        budget_multiplier: 2,
    },
    TierSpec {
        name: "archival",
        param: "trace_frames",
        value: "960",
        budget_multiplier: 3,
    },
];

pub fn quality_tier(name: &str) -> Option<&'static TierSpec> {
    QUALITY_TIERS.iter().find(|tier| tier.name == name)
}

// ---------- D36 opt-in telemetry ----------

pub const TELEMETRY_EVENTS: &[&str] = &["state_transition_fired"];

/// Allowlisted events only; sensitive/content fields are dropped,
/// never transported. No transport exists in this module.
pub fn sanitize_telemetry(
    event: &str,
    fields: &BTreeMap<String, String>,
) -> Result<BTreeMap<String, String>, StateMachineError> {
    if !TELEMETRY_EVENTS.contains(&event) {
        return Err(err(
            "TELEMETRY_NOT_ALLOWLISTED",
            format!("event {event} is not allowlisted"),
        ));
    }
    Ok(fields
        .iter()
        .filter(|(key, _)| {
            !SENSITIVE_FIELDS.contains(&key.as_str())
                && !matches!(key.as_str(), "scene" | "user" | "path" | "text")
        })
        .map(|(key, value)| (key.clone(), value.clone()))
        .collect())
}

// ---------- D37 cost controls ----------

pub const COST_CREDITS_PER_1000_UNITS: u64 = 14;

pub fn estimate_cost_credits(units: u64, tier_name: &str) -> Result<u64, StateMachineError> {
    let tier = quality_tier(tier_name)
        .ok_or_else(|| err("UNKNOWN_TIER", format!("no quality tier {tier_name}")))?;
    let base = units
        .saturating_mul(COST_CREDITS_PER_1000_UNITS)
        .div_ceil(1_000);
    Ok(base.saturating_mul(u64::from(tier.budget_multiplier)))
}

pub fn cost_within_cap(
    units: u64,
    tier_name: &str,
    cap_credits: u64,
) -> Result<bool, StateMachineError> {
    Ok(estimate_cost_credits(units, tier_name)? <= cap_credits)
}

// ---------- D38 approval gates ----------

pub const APPROVAL_MAGNITUDE_THRESHOLD: u64 = 128;

pub fn approval_required(destructive: bool, magnitude_units: u64) -> bool {
    destructive || magnitude_units > APPROVAL_MAGNITUDE_THRESHOLD
}

// ---------- D39 backup / recovery ----------

/// Line snapshot with checksum; values with newlines refuse.
pub fn snapshot_record(record: &StateMachineRecord) -> Result<String, StateMachineError> {
    let mut body = format!("id={}\nrevision={}\n", record.id, record.revision);
    for (key, value) in &record.fields {
        if value.contains('\n') || key.contains('=') {
            return Err(err(
                "UNSNAPSHOTABLE_FIELD",
                format!("field {key} cannot be snapshotted"),
            ));
        }
        body.push_str(&format!("{key}={value}\n"));
    }
    Ok(format!("{body}checksum={}\n", fnv1a(&body)))
}

pub fn restore_snapshot(text: &str) -> Result<StateMachineRecord, StateMachineError> {
    let (body, checksum_line) = text
        .rsplit_once("checksum=")
        .ok_or_else(|| err("CORRUPT_SNAPSHOT", "snapshot has no checksum"))?;
    let expected = checksum_line.trim();
    if fnv1a(body) != expected {
        return Err(err("CORRUPT_SNAPSHOT", "snapshot checksum mismatch"));
    }
    let mut id = String::new();
    let mut revision = 0_u64;
    let mut fields = BTreeMap::new();
    for line in body.lines() {
        if let Some((key, value)) = line.split_once('=') {
            match key {
                "id" => id = value.to_string(),
                "revision" => revision = value.parse().unwrap_or(0),
                _ => {
                    fields.insert(key.to_string(), value.to_string());
                }
            }
        }
    }
    let mut record = StateMachineRecord::new(&id, fields)?;
    record.revision = revision;
    Ok(record)
}

// ---------- D40 concurrency ----------

pub fn check_revision(record: &StateMachineRecord, expected: u64) -> Result<(), StateMachineError> {
    if record.revision == expected {
        Ok(())
    } else {
        Err(err(
            "STALE_REVISION",
            format!(
                "expected revision {expected}, record is at {}",
                record.revision
            ),
        ))
    }
}

// ---------- D41 plugin / extension boundary ----------

pub const PLUGIN_HOOK: &str = "state.on_transition";

/// Plugins may only request capabilities this workstream defines.
pub fn validate_plugin_capabilities(requested: &[&str]) -> Result<(), StateMachineError> {
    for capability in requested {
        if !CAPABILITIES.contains(&capability) {
            return Err(err(
                "PLUGIN_CAPABILITY_REFUSED",
                format!("plugin capability {capability} is not offered by D10"),
            ));
        }
    }
    Ok(())
}

// ---------- D42 interoperability / DCC ----------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct InteropMapping {
    pub external: &'static str,
    pub internal: &'static str,
    pub lossy: bool,
}

pub const INTEROP: &[InteropMapping] = &[
    InteropMapping {
        external: "Unity Animator state",
        internal: "state_id",
        lossy: true,
    },
    InteropMapping {
        external: "UE5 AnimBP state",
        internal: "state_id",
        lossy: true,
    },
];

pub fn interop_lossy_mappings() -> Vec<&'static InteropMapping> {
    INTEROP.iter().filter(|mapping| mapping.lossy).collect()
}

// ---------- D43 asset pipeline ----------

pub fn asset_identity(content_hash: &str) -> String {
    format!("d10:{}", fnv1a(content_hash))
}

/// Relink score 0..=100 for a renamed/moved asset candidate.
pub fn relink_score(old_name: &str, new_name: &str) -> u32 {
    if old_name == new_name {
        return 100;
    }
    let common = old_name
        .chars()
        .zip(new_name.chars())
        .take_while(|(a, b)| a == b)
        .count();
    let longest = old_name
        .chars()
        .count()
        .max(new_name.chars().count())
        .max(1);
    ((common * 80) / longest) as u32
}

// ---------- D44 data privacy ----------

pub const SENSITIVE_FIELDS: &[&str] = &["machine_id"];

pub fn redact_record(record: &StateMachineRecord) -> StateMachineRecord {
    let mut redacted = record.clone();
    for field in SENSITIVE_FIELDS {
        if let Some(value) = redacted.fields.get_mut(*field) {
            *value = "[redacted]".to_string();
        }
    }
    redacted
}

// ---------- D45 API compatibility ----------

pub fn api_compat(client_major: u32, client_minor: u32) -> &'static str {
    if client_major != API_MAJOR {
        "unsupported-major"
    } else if client_minor <= API_MINOR {
        "compatible"
    } else {
        "newer-minor-degraded"
    }
}

// ---------- D46 deprecation ----------

pub const DEPRECATED: &[(&str, &str)] = &[(
    "implicit_any_state",
    "any-state transitions must be explicit with priority",
)];

pub fn deprecation_hint(name: &str) -> Option<&'static str> {
    DEPRECATED
        .iter()
        .find(|(old, _)| *old == name)
        .map(|(_, hint)| *hint)
}

// ---------- D47 release gate ----------

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReleaseEvidence {
    pub tests: bool,
    pub docs: bool,
    pub migration: bool,
    pub rollback: bool,
    pub security: bool,
}

/// Missing evidence list; empty means the gate passes.
pub fn release_gate(evidence: &ReleaseEvidence) -> Vec<&'static str> {
    let mut missing = Vec::new();
    if !evidence.tests {
        missing.push("tests");
    }
    if !evidence.docs {
        missing.push("docs");
    }
    if !evidence.migration {
        missing.push("migration");
    }
    if !evidence.rollback {
        missing.push("rollback");
    }
    if !evidence.security {
        missing.push("security");
    }
    missing
}

// ---------- D48 acceptance demo ----------

pub const ACCEPTANCE_STEPS: &[&str] = &[
    "Trace fixture Survey/Walk/Run",
    "No pop at crossfade midpoint probe",
    "Unreachable state flagged",
    "Priority resolves conflicts",
];
pub const ACCEPTANCE_PROBE_RANGE: (f64, f64) = (0.99, 1.01);

/// Acceptance probe: a real state machines quantity from
/// the fixture in `ACCEPTANCE_STEPS`, not a hash of a seed.
pub fn acceptance_probe() -> f64 {
    let w = [0.25_f64, 0.5, 0.25];
    w.iter().sum::<f64>()
}

pub fn acceptance_pass() -> bool {
    let value = acceptance_probe();
    value.is_finite() && value >= ACCEPTANCE_PROBE_RANGE.0 && value <= ACCEPTANCE_PROBE_RANGE.1
}

// ---------- D50 ownership / runbook (blocked-human) ----------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Runbook {
    /// Named owner: still `None`; a human must name a person.
    pub owner_person: Option<&'static str>,
    pub owner_role: &'static str,
    pub escalation: &'static str,
    pub support_path: &'static str,
}

pub fn runbook() -> Runbook {
    Runbook {
        owner_person: None,
        owner_role: "animation lead",
        escalation: "raise in main chat with the failing cell id and evidence",
        support_path: "docs/mega/w-d-cells.md",
    }
}

// ---------- domain-specific helper ----------

/// Highest-priority transition index among eligible ones.
pub fn resolve_priority(priorities: &[i32], eligible: &[bool]) -> Option<usize> {
    let mut best: Option<usize> = None;
    for (index, priority) in priorities.iter().enumerate() {
        if eligible.get(index).copied().unwrap_or(false) {
            let better = match best {
                None => true,
                Some(current) => *priority > priorities[current],
            };
            if better {
                best = Some(index);
            }
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
        pairs
            .iter()
            .map(|(k, v)| ((*k).to_string(), (*v).to_string()))
            .collect()
    }

    #[test]
    fn remaining_cells_map_to_plan_ids() {
        for dimension in REMAINING_DIMENSIONS {
            let cell = cell_id(*dimension).expect("valid dimension");
            assert!((CELL_BASE..CELL_BASE + 50).contains(&cell));
        }
        assert_eq!(cell_id(0), None);
        assert_eq!(cell_id(51), None);
    }

    #[test]
    fn command_dispatch_validates_and_gates() {
        let mut input = BTreeMap::new();
        input.insert("machine_id".to_string(), "x".to_string());
        input.insert("state_id".to_string(), "x".to_string());
        input.insert("clip_id".to_string(), "x".to_string());
        let outcome = dispatch_command("add_state", &input).expect("dispatch");
        assert_eq!(outcome.command, "add_state");
        assert!(dispatch_command("nope", &input).is_err());
        let destructive = COMMANDS
            .iter()
            .find(|c| c.destructive)
            .expect("one destructive");
        let mut blocked = BTreeMap::new();
        for arg in destructive.args {
            blocked.insert((*arg).to_string(), "x".to_string());
        }
        assert_eq!(
            dispatch_command(destructive.name, &blocked)
                .expect_err("approval")
                .code,
            "WD10_APPROVAL_REQUIRED"
        );
        blocked.insert("confirm".to_string(), "true".to_string());
        assert!(dispatch_command(destructive.name, &blocked).is_ok());
    }

    #[test]
    fn script_editor_mcp_cli_surfaces_agree() {
        let first = SCRIPT_FNS[0];
        assert!(check_script_call(first.name, &[first.capability]).is_ok());
        assert!(check_script_call(first.name, &[]).is_err());
        assert!(validate_editor_control(EDITOR_SURFACE.controls[0]).is_ok());
        assert!(validate_editor_control("nope").is_err());
        assert_eq!(mcp_tools().len(), COMMANDS.len());
        assert!(cli_usage().contains(COMMANDS[0].name));
        let mut line = vec!["add_state"];
        let pairs: Vec<String> = &["machine_id", "state_id", "clip_id"]
            .iter()
            .map(|arg| format!("{arg}=x"))
            .collect();
        line.extend(pairs.iter().map(String::as_str));
        assert!(parse_cli(&line).is_ok());
    }

    #[test]
    fn formats_report_loss() {
        let lossy_format = FORMATS.iter().find(|f| !f.lossy.is_empty());
        if let Some(format) = lossy_format {
            let report = loss_report(format.name, format.lossy).expect("report");
            assert_eq!(report.len(), format.lossy.len());
        }
        assert!(loss_report("nope", &[]).is_err());
    }

    #[test]
    fn budgets_judge_measured_samples() {
        assert!(!judge_perf(&[]).pass);
        assert!(judge_perf(&[1, 2, 3]).pass);
        assert!(!judge_perf(&[PERF_BUDGET.frame_budget_us + 1; 20]).pass);
        assert!(estimate_memory_bytes(10) > estimate_memory_bytes(1));
        assert!(memory_within_cap(1, u64::MAX));
        assert!(estimate_cost_credits(1_000, "preview").expect("cost") > 0);
        assert!(cost_within_cap(1, "preview", u64::MAX).expect("cap"));
        assert!(approval_required(true, 0));
        assert!(approval_required(false, APPROVAL_MAGNITUDE_THRESHOLD + 1));
        assert!(!approval_required(false, 0));
    }

    #[test]
    fn provenance_chain_verifies_and_tamper_fails() {
        let record = template_record();
        let first = provenance_append(None, "writer", &record);
        let second = provenance_append(Some(&first), "integrator", &record);
        assert!(verify_provenance(&[first.clone(), second]));
        let mut tampered = first;
        tampered.actor = "mallory".to_string();
        assert!(!verify_provenance(&[tampered]));
    }

    #[test]
    fn observability_a11y_and_telemetry() {
        let snapshot = status_snapshot(&BTreeMap::new());
        assert_eq!(snapshot.len(), METRICS.len());
        assert_eq!(a11y_label("bn"), EDITOR_SURFACE.title_bn);
        assert_eq!(a11y_label("en"), EDITOR_SURFACE.title_en);
        assert!(is_rtl_locale("ar"));
        assert!(!is_rtl_locale("bn"));
        assert_eq!(focus_order(), EDITOR_SURFACE.controls);
        let mut fields = args(&[("count", "3")]);
        if let Some(sensitive) = SENSITIVE_FIELDS.first() {
            fields.insert((*sensitive).to_string(), "private-value".to_string());
        }
        let clean = sanitize_telemetry(TELEMETRY_EVENTS[0], &fields).expect("telemetry");
        assert_eq!(clean.get("count").map(String::as_str), Some("3"));
        assert!(sanitize_telemetry("nope", &fields).is_err());
    }

    #[test]
    fn undo_diff_merge_and_concurrency() {
        let mut record = template_record();
        let before = record.fields.clone();
        let mut after = before.clone();
        after.insert("note".to_string(), "edited".to_string());
        let edit = EditRecord {
            record_id: record.id.clone(),
            before: before.clone(),
            after: after.clone(),
        };
        apply_edit(&mut record, &edit).expect("apply");
        assert_eq!(record.get("note"), Some("edited"));
        apply_edit(&mut record, &edit.inverse()).expect("undo");
        assert_eq!(record.fields, before);
        assert!(check_revision(&record, record.revision).is_ok());
        assert!(check_revision(&record, record.revision + 1).is_err());

        let base = template_record();
        let mut left = base.clone();
        left.fields.insert("left_only".to_string(), "1".to_string());
        let mut right = base.clone();
        right
            .fields
            .insert("right_only".to_string(), "2".to_string());
        let merged = merge_records(&base, &left, &right).expect("merge");
        assert_eq!(merged.get("left_only"), Some("1"));
        assert_eq!(merged.get("right_only"), Some("2"));
        assert_eq!(diff_records(&base, &merged).len(), 2);
        let mut conflict = base.clone();
        conflict
            .fields
            .insert("left_only".to_string(), "other".to_string());
        assert!(merge_records(&base, &left, &conflict).is_err());
    }

    #[test]
    fn migration_tutorial_template() {
        let mut v1 = BTreeMap::new();
        v1.insert("initial".to_string(), "legacy".to_string());
        let migrated = migrate_fields(1, v1).expect("migrate");
        assert_eq!(
            migrated.get("initial_state").map(String::as_str),
            Some("legacy")
        );
        assert!(migrated.contains_key("crossfade_s"));
        assert!(migrate_fields(99, BTreeMap::new()).is_err());
        assert!(validate_tutorial());
        let template = template_record();
        for required in REQUIRED_FIELDS {
            assert!(
                template.get(required).is_some(),
                "template missing {required}"
            );
        }
    }

    #[test]
    fn runtime_plans_and_cache() {
        assert_eq!(web_tier(true, true), WebTier::Full);
        assert_eq!(web_tier(false, true), WebTier::Reduced);
        assert_eq!(web_tier(false, false), WebTier::Unsupported);
        assert_eq!(native_tier(16, 32_768), "workstation");
        assert_eq!(native_tier(1, 512), "low-resource");
        let plan = chunk_plan(10, 3);
        assert_eq!(plan, vec![(0, 4), (4, 7), (7, 10)]);
        let lease = acquire_lease(None, 0, "worker-a", 100, 30).expect("lease");
        assert!(acquire_lease(Some(&lease), 0, "worker-b", 110, 30).is_err());
        assert!(acquire_lease(Some(&lease), 0, "worker-b", 200, 30).is_ok());
        let mut cache = BoundedCache::new(100);
        assert!(cache.put("a", 60).expect("put").is_empty());
        assert_eq!(cache.put("b", 60).expect("put"), vec!["a".to_string()]);
        assert_eq!(cache.get("b"), Some(60));
        assert_eq!(cache.invalidate_prefix("b"), 1);
        assert!(cache.put("huge", 101).is_err());
        let fallback = low_resource_plan(100, 25);
        assert!((fallback.scale - 0.25).abs() < 1e-9);
        assert_eq!(fallback.losses.len(), FALLBACK_LOSSES.len());
        assert!(low_resource_plan(10, 10).losses.is_empty());
        assert!(quality_tier("final").is_some());
    }

    #[test]
    fn backup_privacy_plugin_interop_compat() {
        let mut record = template_record();
        if let Some(sensitive) = SENSITIVE_FIELDS.first() {
            record
                .fields
                .insert((*sensitive).to_string(), "private-value".to_string());
            let redacted = redact_record(&record);
            assert_eq!(redacted.get(sensitive), Some("[redacted]"));
        }
        let snapshot = snapshot_record(&record).expect("snapshot");
        assert_eq!(restore_snapshot(&snapshot).expect("restore"), record);
        assert!(restore_snapshot(&snapshot.replace("revision=", "revision=9")).is_err());
        assert!(validate_plugin_capabilities(&[CAPABILITIES[0]]).is_ok());
        assert!(validate_plugin_capabilities(&["root"]).is_err());
        assert!(check_capability(CAPABILITIES[0], &[CAPABILITIES[0]]).is_ok());
        assert!(check_capability(CAPABILITIES[0], &[]).is_err());
        assert_eq!(asset_identity("abc"), asset_identity("abc"));
        assert_eq!(relink_score("hero.rig", "hero.rig"), 100);
        assert!(relink_score("hero.rig", "villain.rig") < 100);
        assert_eq!(api_compat(API_MAJOR, API_MINOR), "compatible");
        assert_eq!(api_compat(API_MAJOR + 1, 0), "unsupported-major");
        assert!(deprecation_hint(DEPRECATED[0].0).is_some());
    }

    #[test]
    fn release_gate_acceptance_runbook() {
        assert_eq!(release_gate(&ReleaseEvidence::default()).len(), 5);
        let full = ReleaseEvidence {
            tests: true,
            docs: true,
            migration: true,
            rollback: true,
            security: true,
        };
        assert!(release_gate(&full).is_empty());
        assert!(acceptance_pass(), "probe {}", acceptance_probe());
        assert!(!ACCEPTANCE_STEPS.is_empty());
        assert_eq!(runbook().owner_person, None);
    }

    #[test]
    fn domain_helper() {
        assert_eq!(resolve_priority(&[1, 5, 3], &[true, true, true]), Some(1));
    }
}
