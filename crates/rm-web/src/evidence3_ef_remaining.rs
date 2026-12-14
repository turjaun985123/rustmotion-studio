//! Phase G writer 3: Rust mirror of the E+F remaining-
//! dimension tranche (`editor/src/evidence3EfRemaining.ts`).
//! Claimed pending integrator `pub mod` + CI green: D13
//! memory budget, D15 provenance, D16 observability, D20
//! migration, D24 property sweep, D34 low-resource fallback,
//! D36 opt-in telemetry, D44 privacy (8 x 40 = 320 cells),
//! where this pure logic is itself the proof. The other 31
//! uncounted dimensions keep named blockers. New file only.

use crate::evidence2_ef_catalog::{cell_for, row_for, ROWS};
use crate::evidence2_ef_surface::{resolve_surface, Env, Host, Mount};
use crate::evidence3_ef_cells::evidence_hash;

pub const CLAIMED_G_DIMENSIONS: &[&str] = &["D13", "D15", "D16", "D20", "D24", "D34", "D36", "D44"];
pub const PRIOR_COUNTED_DIMENSIONS: &[&str] = &["D01", "D03", "D09", "D10", "D11", "D21", "D26"];
pub const SURFACE_DIMENSIONS_G: &[&str] = &["D06", "D17", "D30"];
/// Still uncounted after this tranche (31 dims; D02 is the
/// partial 28/40 dimension). Blockers live in the TS mirror
/// and `docs/mega/g-ef-evidence.md`.
pub const UNCOUNTED_DIMENSIONS: &[&str] = &[
    "D04", "D05", "D07", "D08", "D12", "D14", "D18", "D19", "D22", "D23", "D25", "D27", "D28",
    "D29", "D31", "D32", "D33", "D35", "D37", "D38", "D39", "D40", "D41", "D42", "D43", "D45",
    "D46", "D47", "D48", "D49", "D50",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Profile {
    pub ws: &'static str,
    /// D13 surface-state memory budget, KiB.
    pub memory_kib: u32,
    /// D44 retention of surface-local records, days.
    pub retention_days: u32,
    pub privacy_class: &'static str,
    pub telemetry_event: &'static str,
    pub low_resource_loss: &'static str,
}

/// Per-workstream concrete profile (mirrors TS PROFILES).
pub const PROFILES: &[Profile] = &[
    Profile {
        ws: "E01",
        memory_kib: 8192,
        retention_days: 0,
        privacy_class: "project",
        telemetry_event: "viewport-frame",
        low_resource_loss: "frame-stream preview at half rate, gizmo math unchanged",
    },
    Profile {
        ws: "E02",
        memory_kib: 2048,
        retention_days: 0,
        privacy_class: "project",
        telemetry_event: "outliner-filter",
        low_resource_loss: "flattened readonly tree, no drag-reparent",
    },
    Profile {
        ws: "E03",
        memory_kib: 1024,
        retention_days: 0,
        privacy_class: "project",
        telemetry_event: "inspector-commit",
        low_resource_loss: "readonly values, commits disabled without session",
    },
    Profile {
        ws: "E04",
        memory_kib: 4096,
        retention_days: 0,
        privacy_class: "project",
        telemetry_event: "timeline-scrub",
        low_resource_loss: "seek-only timeline, waveform lane dropped",
    },
    Profile {
        ws: "E05",
        memory_kib: 2048,
        retention_days: 0,
        privacy_class: "project",
        telemetry_event: "curve-edit",
        low_resource_loss: "readonly curve values, tangent handles hidden",
    },
    Profile {
        ws: "E06",
        memory_kib: 4096,
        retention_days: 0,
        privacy_class: "project",
        telemetry_event: "material-graph-validate",
        low_resource_loss: "WebGL2-safe subset only, dropped nodes reported",
    },
    Profile {
        ws: "E07",
        memory_kib: 2048,
        retention_days: 0,
        privacy_class: "project",
        telemetry_event: "rig-validate",
        low_resource_loss: "inspection-only bone tree, weight paint disabled",
    },
    Profile {
        ws: "E08",
        memory_kib: 8192,
        retention_days: 30,
        privacy_class: "project",
        telemetry_event: "asset-query",
        low_resource_loss: "manifest-hash list, thumbnails dropped",
    },
    Profile {
        ws: "E09",
        memory_kib: 4096,
        retention_days: 0,
        privacy_class: "user-content",
        telemetry_event: "script-diagnostic",
        low_resource_loss: "diagnostics list only, no script engine",
    },
    Profile {
        ws: "E10",
        memory_kib: 1024,
        retention_days: 7,
        privacy_class: "operational",
        telemetry_event: "console-filter",
        low_resource_loss: "bounded ring shrinks, oldest logs evicted first",
    },
    Profile {
        ws: "E11",
        memory_kib: 512,
        retention_days: 30,
        privacy_class: "operational",
        telemetry_event: "palette-open",
        low_resource_loss: "only dispatchable commands listed",
    },
    Profile {
        ws: "E12",
        memory_kib: 4096,
        retention_days: 0,
        privacy_class: "project",
        telemetry_event: "history-jump",
        low_resource_loss: "session inverse mirror, job history excluded",
    },
    Profile {
        ws: "E13",
        memory_kib: 1024,
        retention_days: 14,
        privacy_class: "project",
        telemetry_event: "recovery-prompt",
        low_resource_loss: "recovery candidates capped, hash match still wins",
    },
    Profile {
        ws: "E14",
        memory_kib: 512,
        retention_days: 90,
        privacy_class: "operational",
        telemetry_event: "layout-preset",
        low_resource_loss: "single-column layout below breakpoint",
    },
    Profile {
        ws: "E15",
        memory_kib: 512,
        retention_days: 0,
        privacy_class: "none",
        telemetry_event: "a11y-audit",
        low_resource_loss: "contrast/label audit stays, live preview dropped",
    },
    Profile {
        ws: "E16",
        memory_kib: 1024,
        retention_days: 90,
        privacy_class: "operational",
        telemetry_event: "locale-switch",
        low_resource_loss: "EN fallback for missing keys, key names never shown",
    },
    Profile {
        ws: "E17",
        memory_kib: 2048,
        retention_days: 180,
        privacy_class: "user-content",
        telemetry_event: "review-thread",
        low_resource_loss: "thread list readonly, presence dropped",
    },
    Profile {
        ws: "E18",
        memory_kib: 512,
        retention_days: 7,
        privacy_class: "operational",
        telemetry_event: "perf-stats",
        low_resource_loss: "stats as text table, charts dropped",
    },
    Profile {
        ws: "E19",
        memory_kib: 1024,
        retention_days: 30,
        privacy_class: "operational",
        telemetry_event: "plugin-toggle",
        low_resource_loss: "declarative panels only, subprocess native-only",
    },
    Profile {
        ws: "E20",
        memory_kib: 512,
        retention_days: 0,
        privacy_class: "none",
        telemetry_event: "onboarding-step",
        low_resource_loss: "tour text-only, telemetry stays opt-in",
    },
    Profile {
        ws: "F01",
        memory_kib: 16384,
        retention_days: 0,
        privacy_class: "operational",
        telemetry_event: "wasm-load",
        low_resource_loss: "zero-import raw ABI host, memory budget hard-capped",
    },
    Profile {
        ws: "F02",
        memory_kib: 8192,
        retention_days: 0,
        privacy_class: "operational",
        telemetry_event: "tier-select",
        low_resource_loss: "WebGPU>WebGL2>Canvas2D chain, pixels unproven",
    },
    Profile {
        ws: "F03",
        memory_kib: 4096,
        retention_days: 0,
        privacy_class: "operational",
        telemetry_event: "webgl2-fallback",
        low_resource_loss: "reduced feature set listed as text",
    },
    Profile {
        ws: "F04",
        memory_kib: 1024,
        retention_days: 0,
        privacy_class: "operational",
        telemetry_event: "api-call",
        low_resource_loss: "ES module over WASM ABI, examples still runnable",
    },
    Profile {
        ws: "F05",
        memory_kib: 4096,
        retention_days: 0,
        privacy_class: "project",
        telemetry_event: "player-seek",
        low_resource_loss: "sandboxed embed, captions and keyboard stay",
    },
    Profile {
        ws: "F06",
        memory_kib: 8192,
        retention_days: 0,
        privacy_class: "project",
        telemetry_event: "browser-edit",
        low_resource_loss: "heavy editing routes native, selection stays",
    },
    Profile {
        ws: "F07",
        memory_kib: 8192,
        retention_days: 7,
        privacy_class: "operational",
        telemetry_event: "asset-delivery",
        low_resource_loss: "range streaming with bounded retry, progress announced",
    },
    Profile {
        ws: "F08",
        memory_kib: 16384,
        retention_days: 30,
        privacy_class: "project",
        telemetry_event: "cache-evict",
        low_resource_loss: "OPFS>IndexedDB>memory, LRU eviction by bytes",
    },
    Profile {
        ws: "F09",
        memory_kib: 4096,
        retention_days: 0,
        privacy_class: "operational",
        telemetry_event: "worker-task",
        low_resource_loss: "main-thread fallback, queue stays bounded",
    },
    Profile {
        ws: "F10",
        memory_kib: 2048,
        retention_days: 0,
        privacy_class: "operational",
        telemetry_event: "quality-adapt",
        low_resource_loss: "thermal/battery ceilings hard-cap the tier",
    },
    Profile {
        ws: "F11",
        memory_kib: 512,
        retention_days: 0,
        privacy_class: "none",
        telemetry_event: "web-a11y-audit",
        low_resource_loss: "DOM-first controls over canvas, autoplay off",
    },
    Profile {
        ws: "F12",
        memory_kib: 512,
        retention_days: 30,
        privacy_class: "operational",
        telemetry_event: "csp-notice",
        low_resource_loss: "CSP baseline + sandbox tokens, notices plain text",
    },
    Profile {
        ws: "F13",
        memory_kib: 2048,
        retention_days: 0,
        privacy_class: "project",
        telemetry_event: "migration-report",
        low_resource_loss: "report table only, converter targets WASM player",
    },
    Profile {
        ws: "F14",
        memory_kib: 1024,
        retention_days: 0,
        privacy_class: "operational",
        telemetry_event: "adapter-mount",
        low_resource_loss: "thin wrappers over F04 API, focus restored",
    },
    Profile {
        ws: "F15",
        memory_kib: 2048,
        retention_days: 0,
        privacy_class: "project",
        telemetry_event: "pick",
        low_resource_loss: "main-thread input, keyboard picking alternative",
    },
    Profile {
        ws: "F16",
        memory_kib: 8192,
        retention_days: 0,
        privacy_class: "operational",
        telemetry_event: "xr-session",
        low_resource_loss: "non-XR player with identical content, no device claim",
    },
    Profile {
        ws: "F17",
        memory_kib: 4096,
        retention_days: 0,
        privacy_class: "project",
        telemetry_event: "caption-toggle",
        low_resource_loss: "WebAudio clock master, codec matrix owed",
    },
    Profile {
        ws: "F18",
        memory_kib: 4096,
        retention_days: 0,
        privacy_class: "operational",
        telemetry_event: "stream-health",
        low_resource_loss: "bitrate ladder drops first, latency shown as text",
    },
    Profile {
        ws: "F19",
        memory_kib: 1024,
        retention_days: 30,
        privacy_class: "operational",
        telemetry_event: "matrix-run",
        low_resource_loss: "headless WebGL2 matrix, device matrix owed",
    },
    Profile {
        ws: "F20",
        memory_kib: 1024,
        retention_days: 30,
        privacy_class: "operational",
        telemetry_event: "deploy-check",
        low_resource_loss: "static hosting + CDN, offline plan, plain-text errors",
    },
];

pub fn profile_for(ws: &str) -> Option<&'static Profile> {
    PROFILES.iter().find(|p| p.ws == ws)
}

/// Claimed Phase G cell numbers: 8 dims x 40 = 320 unique.
pub fn claimed_g_cells() -> Vec<u32> {
    let mut out = Vec::with_capacity(320);
    for row in ROWS {
        for dim in CLAIMED_G_DIMENSIONS {
            if let Some(cell) = cell_for(row.id, dim) {
                out.push(cell);
            }
        }
    }
    out
}

pub fn audit_remaining() -> Vec<String> {
    let mut issues = Vec::new();
    let mut accounted: Vec<&str> = Vec::new();
    accounted.extend_from_slice(PRIOR_COUNTED_DIMENSIONS);
    accounted.push("D02");
    accounted.extend_from_slice(SURFACE_DIMENSIONS_G);
    accounted.extend_from_slice(CLAIMED_G_DIMENSIONS);
    accounted.extend_from_slice(UNCOUNTED_DIMENSIONS);
    let mut unique = accounted.clone();
    unique.sort_unstable();
    unique.dedup();
    if accounted.len() != 50 || unique.len() != 50 {
        issues.push(format!(
            "dimension accounting must be 50 unique, got {}",
            accounted.len()
        ));
    }
    if PROFILES.len() != 40 {
        issues.push(format!("expected 40 profiles, got {}", PROFILES.len()));
    }
    for profile in PROFILES {
        if row_for(profile.ws).is_none() {
            issues.push(format!("profile for unknown {}", profile.ws));
        }
        if !(256..=16384).contains(&profile.memory_kib) {
            issues.push(format!("{} memory_kib out of range", profile.ws));
        }
        if profile.retention_days > 365 {
            issues.push(format!("{} retention out of range", profile.ws));
        }
        if profile.privacy_class == "none" && profile.retention_days != 0 {
            issues.push(format!("{} privacy none with retention", profile.ws));
        }
        if profile.low_resource_loss.len() < 16 {
            issues.push(format!("{} low-resource loss too thin", profile.ws));
        }
    }
    let mut cells = claimed_g_cells();
    cells.sort_unstable();
    cells.dedup();
    if cells.len() != 320 {
        issues.push("claimed G cells must be 320 unique".to_string());
    }
    issues.sort();
    issues
}

// ---- D13 memory budget: bounded LRU cache ----

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CacheStats {
    pub entries: usize,
    pub bytes: usize,
    pub evictions: usize,
    pub rejections: usize,
}

/// Bounded LRU cache: entry and byte caps both enforced;
/// oversize values are rejected, never stored unbounded.
#[derive(Debug)]
pub struct BoundedCache {
    cap_entries: usize,
    cap_bytes: usize,
    entries: Vec<(String, String, usize)>,
    bytes: usize,
    evictions: usize,
    rejections: usize,
}

impl BoundedCache {
    pub fn new(cap_entries: usize, cap_bytes: usize) -> Self {
        Self {
            cap_entries,
            cap_bytes,
            entries: Vec::new(),
            bytes: 0,
            evictions: 0,
            rejections: 0,
        }
    }

    pub fn put(&mut self, key: &str, value: &str, bytes: usize) -> bool {
        if bytes > self.cap_bytes || self.cap_entries < 1 {
            self.rejections += 1;
            return false;
        }
        if let Some(pos) = self.entries.iter().position(|(k, _, _)| k == key) {
            let (_, _, old_bytes) = self.entries.remove(pos);
            self.bytes -= old_bytes;
        }
        self.entries
            .push((key.to_string(), value.to_string(), bytes));
        self.bytes += bytes;
        while self.entries.len() > self.cap_entries || self.bytes > self.cap_bytes {
            let (_, _, evicted_bytes) = self.entries.remove(0);
            self.bytes -= evicted_bytes;
            self.evictions += 1;
        }
        true
    }

    pub fn get(&mut self, key: &str) -> Option<String> {
        let pos = self.entries.iter().position(|(k, _, _)| k == key)?;
        let entry = self.entries.remove(pos);
        let value = entry.1.clone();
        self.entries.push(entry);
        Some(value)
    }

    pub fn stats(&self) -> CacheStats {
        CacheStats {
            entries: self.entries.len(),
            bytes: self.bytes,
            evictions: self.evictions,
            rejections: self.rejections,
        }
    }
}

/// D13 admission against the per-workstream budget.
pub fn budget_admission(ws: &str, payload_bytes: usize) -> (bool, usize) {
    match profile_for(ws) {
        Some(profile) => {
            let budget = profile.memory_kib as usize * 1024;
            (payload_bytes <= budget, budget)
        }
        None => (false, 0),
    }
}

// ---- D15 audit / provenance: hash-chained records ----

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProvenanceRecord {
    pub ws: String,
    pub dim: String,
    pub actor_role: String,
    pub input_hash: String,
    pub index: usize,
    pub prev_hash: String,
    pub hash: String,
}

pub fn chain_provenance(inputs: &[(&str, &str, &str, &str)]) -> Vec<ProvenanceRecord> {
    let mut out = Vec::with_capacity(inputs.len());
    let mut prev_hash = "genesis".to_string();
    for (index, (ws, dim, actor_role, input_hash)) in inputs.iter().enumerate() {
        let index_text = index.to_string();
        let hash = evidence_hash(&[&prev_hash, &index_text, ws, dim, actor_role, input_hash]);
        out.push(ProvenanceRecord {
            ws: (*ws).to_string(),
            dim: (*dim).to_string(),
            actor_role: (*actor_role).to_string(),
            input_hash: (*input_hash).to_string(),
            index,
            prev_hash: prev_hash.clone(),
            hash: hash.clone(),
        });
        prev_hash = hash;
    }
    out
}

pub fn verify_provenance_chain(records: &[ProvenanceRecord]) -> Vec<String> {
    let mut issues = Vec::new();
    let mut prev_hash = "genesis".to_string();
    for (i, record) in records.iter().enumerate() {
        if record.index != i {
            issues.push(format!("record {i} index {} (reordered?)", record.index));
        }
        if record.prev_hash != prev_hash {
            issues.push(format!("record {i} prev_hash broken"));
        }
        let index_text = record.index.to_string();
        let expected = evidence_hash(&[
            &record.prev_hash,
            &index_text,
            &record.ws,
            &record.dim,
            &record.actor_role,
            &record.input_hash,
        ]);
        if record.hash != expected {
            issues.push(format!("record {i} hash mismatch (tampered?)"));
        }
        prev_hash = record.hash.clone();
    }
    issues.sort();
    issues
}

// ---- D16 observability: status snapshot ----

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatusSnapshot {
    pub total: usize,
    pub panel: usize,
    pub readonly: usize,
    pub blocked: usize,
    pub blocked_workstreams: Vec<String>,
}

pub fn status_snapshot_browser() -> StatusSnapshot {
    let (mut panel, mut readonly, mut blocked) = (0, 0, 0);
    let mut blocked_workstreams = Vec::new();
    for row in ROWS {
        let plan = resolve_surface(
            row.id,
            &Env {
                host: Host::Browser,
                lang: "en",
                reduced_motion: false,
                session: false,
                tier: "webgl2",
                xr_supported: false,
            },
        );
        match plan.mount {
            Mount::Panel => panel += 1,
            Mount::Readonly => readonly += 1,
            Mount::Blocked => {
                blocked += 1;
                blocked_workstreams.push(row.id.to_string());
            }
        }
    }
    StatusSnapshot {
        total: ROWS.len(),
        panel,
        readonly,
        blocked,
        blocked_workstreams,
    }
}

// ---- D20 versioning / migration: evidence v2 -> v3 ----

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EvidenceV3 {
    pub ws: String,
    pub dim: String,
    pub cell: u32,
    pub proof_kind: &'static str,
    pub hash: String,
}

pub fn migrate_evidence_v2_to_v3(
    version: u32,
    ws: &str,
    dim: &str,
    cell: u32,
) -> Result<EvidenceV3, String> {
    if version != 2 {
        return Err(format!("unsupported evidence version {version}"));
    }
    if row_for(ws).is_none() {
        return Err(format!("unknown workstream {ws}"));
    }
    match cell_for(ws, dim) {
        Some(expected) if expected == cell => {}
        other => return Err(format!("cell {cell} != catalog math {other:?}")),
    }
    let proof_kind = if SURFACE_DIMENSIONS_G.contains(&dim) {
        "cell-grade"
    } else if CLAIMED_G_DIMENSIONS.contains(&dim) {
        "logic-proof"
    } else {
        "described"
    };
    let cell_text = cell.to_string();
    Ok(EvidenceV3 {
        ws: ws.to_string(),
        dim: dim.to_string(),
        cell,
        proof_kind,
        hash: evidence_hash(&[ws, dim, &cell_text, proof_kind]),
    })
}

// ---- D24 fuzz / property: seeded invariant sweep ----

/// xorshift64*: deterministic PRNG, seed is the fixture.
pub struct SeededRandom(u64);

impl SeededRandom {
    pub fn new(seed: u64) -> Self {
        Self(seed.max(1))
    }
    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    pub fn below(&mut self, n: usize) -> usize {
        (self.next_u64() % n as u64) as usize
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PropertySweep {
    pub cases: usize,
    pub failures: Vec<String>,
    pub min_coverage: usize,
}

/// Random environments must never drop a surface, hide a
/// fallback/code, or break dir/reduced-motion rules.
pub fn property_sweep(seed: u64, cases: usize) -> PropertySweep {
    let mut rand = SeededRandom::new(seed);
    let hosts = [Host::Tauri, Host::Browser, Host::Embed];
    let tiers = ["webgpu", "webgl2", "canvas2d", "none"];
    let langs = ["en", "bn", "ar-EG", "he", "ur-PK", "fr"];
    let mut failures = Vec::new();
    let mut coverage = [0usize; 40];
    for i in 0..cases {
        let row_index = rand.below(ROWS.len());
        let row = &ROWS[row_index];
        let lang = langs[rand.below(langs.len())];
        let reduced_motion = rand.below(2) == 0;
        let plan = resolve_surface(
            row.id,
            &Env {
                host: hosts[rand.below(hosts.len())],
                lang,
                reduced_motion,
                session: rand.below(2) == 0,
                tier: tiers[rand.below(tiers.len())],
                xr_supported: rand.below(2) == 0,
            },
        );
        coverage[row_index] += 1;
        let base = lang.split('-').next().unwrap_or("en");
        let expect_dir = if ["ar", "he", "ur"].contains(&base) {
            "rtl"
        } else {
            "ltr"
        };
        if plan.mount != Mount::Panel && (plan.code.is_none() || plan.fallback.is_empty()) {
            failures.push(format!("case {i} {} without code/fallback", row.id));
        }
        if plan.mount == Mount::Panel && plan.code.is_some() {
            failures.push(format!("case {i} {} panel with code", row.id));
        }
        if plan.dir != expect_dir {
            failures.push(format!("case {i} {} dir {} for {lang}", row.id, plan.dir));
        }
        if plan.motion_ms != if reduced_motion { 0 } else { 160 } {
            failures.push(format!("case {i} {} motion_ms", row.id));
        }
    }
    failures.sort();
    PropertySweep {
        cases,
        failures,
        min_coverage: coverage.iter().copied().min().unwrap_or(0),
    }
}

// ---- D34 low-resource fallback ----

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LowResourcePlan {
    pub mode: &'static str,
    pub losses: Vec<String>,
    pub fallback: String,
}

pub fn low_resource_plan(
    ws: &str,
    tier: &str,
    battery_low: bool,
    memory_pressure: bool,
) -> LowResourcePlan {
    let (Some(row), Some(profile)) = (row_for(ws), profile_for(ws)) else {
        return LowResourcePlan {
            mode: "fallback-only",
            losses: vec!["unknown workstream".to_string()],
            fallback: "Use E01..E20 or F01..F20".to_string(),
        };
    };
    let mut losses = Vec::new();
    if tier == "none" {
        losses.push("no render tier: poster/text only".to_string());
    }
    if tier == "canvas2d" {
        losses.push(profile.low_resource_loss.to_string());
    }
    if battery_low {
        losses.push("animation and polling paused".to_string());
    }
    if memory_pressure {
        losses.push(format!(
            "surface cache capped at {} KiB, LRU eviction",
            profile.memory_kib
        ));
    }
    let mode = if tier == "none" {
        "fallback-only"
    } else if losses.is_empty() {
        "full"
    } else {
        "reduced"
    };
    LowResourcePlan {
        mode,
        losses,
        fallback: if mode == "full" {
            String::new()
        } else {
            row.web_fallback.to_string()
        },
    }
}

// ---- D36 opt-in telemetry / D44 privacy ----

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TelemetryEvent {
    pub event: &'static str,
    pub ws: &'static str,
    pub duration_bucket: &'static str,
    pub outcome: &'static str,
}

/// No opt-in, no event; content never survives bucketing.
pub fn telemetry_event(
    ws: &str,
    opt_in: bool,
    duration_ms: u64,
    outcome: &str,
) -> Option<TelemetryEvent> {
    let profile = profile_for(ws)?;
    if !opt_in {
        return None;
    }
    let duration_bucket = if duration_ms < 100 {
        "lt100ms"
    } else if duration_ms < 1000 {
        "lt1s"
    } else if duration_ms < 10000 {
        "lt10s"
    } else {
        "gte10s"
    };
    let outcome = match outcome {
        "ok" => "ok",
        "readonly" => "readonly",
        "blocked" => "blocked",
        _ => "error",
    };
    Some(TelemetryEvent {
        event: profile.telemetry_event,
        ws: profile.ws,
        duration_bucket,
        outcome,
    })
}

/// D44 allowlisted keys per privacy class.
pub fn allowed_keys(privacy_class: &str) -> &'static [&'static str] {
    match privacy_class {
        "operational" => &["ws", "count", "code", "durationBucket"],
        "project" => &["ws", "count", "code", "cell"],
        _ => &["ws", "count"],
    }
}

/// Allowlist redaction: other keys never leave the surface.
pub fn redact_keys<'a>(ws: &str, keys: &[&'a str]) -> Vec<&'a str> {
    let Some(profile) = profile_for(ws) else {
        return Vec::new();
    };
    let allowed = allowed_keys(profile.privacy_class);
    keys.iter()
        .copied()
        .filter(|key| allowed.contains(key))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accounting_and_claimed_cells() {
        assert_eq!(audit_remaining(), Vec::<String>::new());
        assert_eq!(claimed_g_cells().len(), 320);
        assert_eq!(UNCOUNTED_DIMENSIONS.len(), 31);
        assert_eq!(PROFILES.len(), 40);
    }

    #[test]
    fn bounded_cache_and_budget() {
        let mut cache = BoundedCache::new(2, 100);
        assert!(cache.put("a", "A", 40));
        assert!(cache.put("b", "B", 40));
        assert_eq!(cache.get("a").as_deref(), Some("A"));
        assert!(cache.put("c", "C", 40));
        assert_eq!(cache.get("b"), None);
        assert_eq!(
            cache.stats(),
            CacheStats {
                entries: 2,
                bytes: 80,
                evictions: 1,
                rejections: 0
            }
        );
        assert!(!cache.put("huge", "H", 101));
        assert_eq!(budget_admission("E11", 512 * 1024), (true, 512 * 1024));
        assert!(!budget_admission("E11", 512 * 1024 + 1).0);
        assert!(!budget_admission("X99", 1).0);
    }

    #[test]
    fn provenance_snapshot_migration() {
        let chain = chain_provenance(&[
            ("E01", "D15", "editor-surface", "abcd1234"),
            ("E02", "D15", "editor-surface", "abcd1234"),
        ]);
        assert_eq!(verify_provenance_chain(&chain), Vec::<String>::new());
        let mut tampered = chain.clone();
        tampered[1].actor_role = "someone-else".to_string();
        assert!(verify_provenance_chain(&tampered)
            .join(" ")
            .contains("tampered"));
        let snapshot = status_snapshot_browser();
        assert_eq!(snapshot.total, 40);
        assert_eq!(snapshot.blocked_workstreams, vec!["F16".to_string()]);
        assert_eq!(snapshot.panel + snapshot.readonly + snapshot.blocked, 40);
        for row in ROWS {
            let cell = cell_for(row.id, "D20").expect("cell");
            let migrated = migrate_evidence_v2_to_v3(2, row.id, "D20", cell).expect("migrate");
            assert_eq!(migrated.proof_kind, "logic-proof");
        }
        assert!(migrate_evidence_v2_to_v3(9, "E01", "D20", 6020).is_err());
        assert!(migrate_evidence_v2_to_v3(2, "E01", "D20", 9999).is_err());
    }

    #[test]
    fn sweep_low_resource_telemetry_privacy() {
        let sweep = property_sweep(20261214, 4000);
        assert_eq!(sweep.failures, Vec::<String>::new());
        assert!(sweep.min_coverage > 0);
        assert_eq!(property_sweep(20261214, 4000), sweep);
        assert_eq!(
            low_resource_plan("E01", "webgl2", false, false).mode,
            "full"
        );
        let reduced = low_resource_plan("F10", "canvas2d", true, true);
        assert_eq!(reduced.mode, "reduced");
        assert!(reduced.losses.join(" ").contains("2048 KiB"));
        assert_eq!(
            low_resource_plan("F16", "none", false, false).mode,
            "fallback-only"
        );
        assert!(telemetry_event("E01", false, 5, "ok").is_none());
        let event = telemetry_event("E01", true, 250, "scene title").expect("event");
        assert_eq!(event.event, "viewport-frame");
        assert_eq!(event.outcome, "error");
        assert_eq!(
            redact_keys("E17", &["ws", "count", "comment", "path"]),
            vec!["ws", "count"]
        );
        assert!(redact_keys("X99", &["ws"]).is_empty());
    }
}
