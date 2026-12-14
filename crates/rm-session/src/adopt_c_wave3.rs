//! Adoption Wave 3, Domain C (3D/Render RM-4001..5000):
//! template-fed engine cells zeroed in
//! `docs/mega/fix-c-audit.md`, re-fed real render state.
//! Counting: `docs/mega/adopt-c-wave3.md`.
//!
//! Subjects are not catalog strings: each workstream's
//! subject is the typed output of its distinct real
//! `COMMAND_REGISTRY` command from Wave 1
//! (`adopt_c_surfaces::SURFACE_CASES`, whose per-workstream
//! checks run here too) dispatched on a shipped example
//! project (scene-graph-showcase / material-studio /
//! sim-showcase / fox-dialogue, or the authored pack-inspect
//! values for C03/C12/C13/C15/C19). The subject is flattened
//! to sorted `path = leaf` entries; every engine below
//! (export/import, memory, observability, journal/undo,
//! diff/merge3, cache/streaming, asset pipeline, privacy,
//! acceptance, measured software bench) operates on those
//! real entries, so two workstreams never share a subject:
//! command, entries and SHA-256 hash are asserted distinct.
//!
//! D14 is not an in-file model at all: it executes the
//! subject command under a read-only `Capabilities` grant
//! and asserts the real dispatch path allows read-class
//! commands and denies write-class ones with
//! `capability_denied`. D45 pins the real registry surface
//! (checked by `adopt_a_surfaces::registry_compat_problems`).
//! D28 loads shipped preset/template content; D41 runs the
//! shipped subtitle-lint plugin through `plugin_run` (C18
//! only — the one workstream it genuinely serves).
//!
//! Honest limits: no GPU frame is rendered and no visual
//! quality is claimed; D12 samples measure subject-state
//! processing on CPU, labelled software, never GPU
//! performance (C19/C20 hardware legs stay blocked-human).

use std::collections::BTreeMap;

use serde_json::{json, Value};
use sha2::{Digest, Sha256};

use crate::adopt_a_surfaces::{PinnedCommand, RegistryPin};

/// One workstream's real render-state subject: the flattened
/// typed output of its Wave 1 registry command on a shipped
/// example project.
#[derive(Debug, Clone, PartialEq)]
pub struct Subject {
    pub workstream: &'static str,
    pub name: &'static str,
    pub command: &'static str,
    pub project: Option<&'static str>,
    /// Sorted `path -> leaf` entries (leaf rendered as JSON).
    pub entries: BTreeMap<String, String>,
    /// Numeric leaves only, for metrics/bench workloads.
    pub numeric: BTreeMap<String, f64>,
}

impl Subject {
    pub fn canonical(&self) -> String {
        canonical_entries(&self.entries)
    }

    pub fn hash(&self) -> String {
        sha256_hex(self.canonical().as_bytes())
    }

    pub fn byte_len(&self) -> u64 {
        self.entries
            .iter()
            .map(|(k, v)| (k.len() + v.len()) as u64)
            .sum()
    }
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    hasher
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

pub fn canonical_entries(entries: &BTreeMap<String, String>) -> String {
    let mut out = String::new();
    for (key, value) in entries {
        out.push_str(key);
        out.push('=');
        out.push_str(value);
        out.push('\n');
    }
    out
}

/// Flatten a typed command output to sorted leaf entries.
/// Arrays keep their index in the path, so node/pass/light
/// identity from the real scene survives flattening.
pub fn flatten(value: &Value) -> (BTreeMap<String, String>, BTreeMap<String, f64>) {
    fn walk(
        path: &str,
        value: &Value,
        entries: &mut BTreeMap<String, String>,
        numeric: &mut BTreeMap<String, f64>,
    ) {
        match value {
            Value::Object(map) => {
                if map.is_empty() {
                    entries.insert(path.to_string(), "{}".to_string());
                }
                for (key, child) in map {
                    let child_path = if path.is_empty() {
                        key.clone()
                    } else {
                        format!("{path}.{key}")
                    };
                    walk(&child_path, child, entries, numeric);
                }
            }
            Value::Array(items) => {
                if items.is_empty() {
                    entries.insert(path.to_string(), "[]".to_string());
                }
                for (index, child) in items.iter().enumerate() {
                    walk(&format!("{path}[{index}]"), child, entries, numeric);
                }
            }
            leaf => {
                entries.insert(path.to_string(), leaf.to_string());
                if let Some(number) = leaf.as_f64() {
                    numeric.insert(path.to_string(), number);
                }
            }
        }
    }
    let mut entries = BTreeMap::new();
    let mut numeric = BTreeMap::new();
    walk("", value, &mut entries, &mut numeric);
    (entries, numeric)
}

// ---- D08 import/export ----------------------------------------

/// Export a subject as a versioned JSON manifest. Named
/// losses are returned beside it: live session state (jobs,
/// selection, playhead) is not part of the exported render
/// state and is dropped, stated rather than silent.
pub fn export_manifest(subject: &Subject) -> (String, Vec<String>) {
    let manifest = json!({
        "format": "rustmotion-render-state",
        "version": 1,
        "workstream": subject.workstream,
        "command": subject.command,
        "project": subject.project,
        "sha256": subject.hash(),
        "entries": subject.entries,
    });
    let losses = vec![
        format!("{} live session jobs not exported", subject.command),
        "selection/playhead session state not exported".to_string(),
    ];
    (manifest.to_string(), losses)
}

/// Import a manifest produced by [`export_manifest`],
/// verifying format, version and the content hash against
/// the re-canonicalized entries. Tampering is rejected.
pub fn import_manifest(text: &str) -> Result<(String, BTreeMap<String, String>), String> {
    let value: Value = serde_json::from_str(text).map_err(|e| format!("manifest parse: {e}"))?;
    if value["format"] != "rustmotion-render-state" {
        return Err(format!("unknown manifest format {}", value["format"]));
    }
    if value["version"] != 1 {
        return Err(format!("unsupported manifest version {}", value["version"]));
    }
    let entries: BTreeMap<String, String> = serde_json::from_value(value["entries"].clone())
        .map_err(|e| format!("manifest entries: {e}"))?;
    let hash = sha256_hex(canonical_entries(&entries).as_bytes());
    if value["sha256"].as_str() != Some(hash.as_str()) {
        return Err("manifest hash mismatch (tampered or stale)".to_string());
    }
    let workstream = value["workstream"]
        .as_str()
        .ok_or("manifest missing workstream")?
        .to_string();
    Ok((workstream, entries))
}

// ---- D13 memory budget ----------------------------------------

/// Bounded resident set over real subject entries with LRU
/// eviction. Byte costs are the entries' actual key+value
/// lengths; the budget is enforced on every allocation.
#[derive(Debug, Clone)]
pub struct MemoryTracker {
    pub budget_bytes: u64,
    resident: BTreeMap<String, (u64, u64)>, // key -> (bytes, last touch)
    clock: u64,
    pub evicted: Vec<String>,
}

impl MemoryTracker {
    pub fn new(budget_bytes: u64) -> MemoryTracker {
        MemoryTracker {
            budget_bytes,
            resident: BTreeMap::new(),
            clock: 0,
            evicted: Vec::new(),
        }
    }

    pub fn resident_bytes(&self) -> u64 {
        self.resident.values().map(|(bytes, _)| *bytes).sum()
    }

    pub fn contains(&self, key: &str) -> bool {
        self.resident.contains_key(key)
    }

    pub fn touch(&mut self, key: &str) -> bool {
        self.clock += 1;
        match self.resident.get_mut(key) {
            Some((_, last)) => {
                *last = self.clock;
                true
            }
            None => false,
        }
    }

    /// Allocate one entry, evicting least-recently-touched
    /// residents until it fits. An entry larger than the
    /// whole budget is refused, never silently truncated.
    pub fn allocate(&mut self, key: &str, bytes: u64) -> Result<(), String> {
        if bytes > self.budget_bytes {
            return Err(format!(
                "entry {key} is {bytes} bytes, over the {} byte budget",
                self.budget_bytes
            ));
        }
        self.clock += 1;
        self.resident.insert(key.to_string(), (bytes, self.clock));
        while self.resident_bytes() > self.budget_bytes {
            let victim = self
                .resident
                .iter()
                .filter(|(k, _)| k.as_str() != key)
                .min_by_key(|(_, (_, last))| *last)
                .map(|(k, _)| k.clone())
                .ok_or("memory budget cannot be met")?;
            self.resident.remove(&victim);
            self.evicted.push(victim);
        }
        Ok(())
    }

    pub fn free(&mut self, key: &str) -> bool {
        self.resident.remove(key).is_some()
    }
}

// ---- D16 observability ----------------------------------------

/// Content-free metrics over a subject: entry/numeric counts,
/// byte size, numeric magnitude, and per-top-level-section
/// entry counts, all namespaced by the real command so a
/// scrape can tell workstreams apart. No entry values leak.
pub fn metrics(subject: &Subject) -> Vec<(String, f64)> {
    let prefix = subject.command;
    let mut out = vec![
        (format!("{prefix}.entries"), subject.entries.len() as f64),
        (
            format!("{prefix}.numeric_entries"),
            subject.numeric.len() as f64,
        ),
        (format!("{prefix}.bytes"), subject.byte_len() as f64),
        (
            format!("{prefix}.numeric_abs_sum"),
            subject.numeric.values().map(|v| v.abs()).sum(),
        ),
        (
            format!("{prefix}.numeric_abs_max"),
            subject
                .numeric
                .values()
                .map(|v| v.abs())
                .fold(0.0, f64::max),
        ),
    ];
    let mut sections: BTreeMap<&str, usize> = BTreeMap::new();
    for key in subject.entries.keys() {
        let section = key.split(['.', '[']).next().unwrap_or(key);
        *sections.entry(section).or_default() += 1;
    }
    for (section, count) in sections {
        out.push((format!("{prefix}.section.{section}"), count as f64));
    }
    out
}

pub fn status_line(subject: &Subject, ok: bool) -> String {
    format!(
        "{} {} {} entries={} sha256={}",
        subject.workstream,
        subject.command,
        if ok { "ok" } else { "degraded" },
        subject.entries.len(),
        &subject.hash()[..12]
    )
}

// ---- D18 undo/recovery ----------------------------------------

/// Checksummed journal of subject canonical states with
/// undo/redo and torn-write detection on restore.
#[derive(Debug, Clone, Default)]
pub struct Journal {
    states: Vec<String>,
    cursor: usize,
}

impl Journal {
    pub fn new(initial: String) -> Journal {
        Journal {
            states: vec![initial],
            cursor: 0,
        }
    }

    pub fn current(&self) -> &str {
        &self.states[self.cursor]
    }

    pub fn push(&mut self, state: String) {
        self.states.truncate(self.cursor + 1);
        self.states.push(state);
        self.cursor += 1;
    }

    pub fn undo(&mut self) -> Option<&str> {
        if self.cursor == 0 {
            return None;
        }
        self.cursor -= 1;
        Some(self.current())
    }

    pub fn redo(&mut self) -> Option<&str> {
        if self.cursor + 1 >= self.states.len() {
            return None;
        }
        self.cursor += 1;
        Some(self.current())
    }

    /// One `sha256 SP base64-ish-escaped-state` line per
    /// state plus the cursor; escaping keeps canonical
    /// newlines inside a single journal line.
    pub fn serialize(&self) -> String {
        let mut out = format!("cursor {}\n", self.cursor);
        for state in &self.states {
            let escaped = state.replace('\\', "\\\\").replace('\n', "\\n");
            out.push_str(&format!("{} {}\n", sha256_hex(state.as_bytes()), escaped));
        }
        out
    }

    pub fn restore(text: &str) -> Result<Journal, String> {
        let mut lines = text.lines();
        let cursor: usize = lines
            .next()
            .and_then(|l| l.strip_prefix("cursor "))
            .and_then(|n| n.parse().ok())
            .ok_or("journal missing cursor header")?;
        let mut states = Vec::new();
        for line in lines {
            let (hash, escaped) = line
                .split_once(' ')
                .ok_or("journal line missing checksum")?;
            let mut state = String::with_capacity(escaped.len());
            let mut chars = escaped.chars();
            while let Some(c) = chars.next() {
                if c == '\\' {
                    match chars.next() {
                        Some('n') => state.push('\n'),
                        Some('\\') => state.push('\\'),
                        _ => return Err("journal bad escape (torn write)".to_string()),
                    }
                } else {
                    state.push(c);
                }
            }
            if sha256_hex(state.as_bytes()) != hash {
                return Err("journal checksum mismatch (torn write)".to_string());
            }
            states.push(state);
        }
        if states.is_empty() || cursor >= states.len() {
            return Err("journal cursor out of range".to_string());
        }
        Ok(Journal { states, cursor })
    }
}

// ---- D19 collaboration/diff -----------------------------------

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Diff {
    pub added: Vec<String>,
    pub removed: Vec<String>,
    pub changed: Vec<String>,
}

pub fn diff(before: &BTreeMap<String, String>, after: &BTreeMap<String, String>) -> Diff {
    let mut out = Diff::default();
    for (key, value) in after {
        match before.get(key) {
            None => out.added.push(key.clone()),
            Some(old) if old != value => out.changed.push(key.clone()),
            _ => {}
        }
    }
    for key in before.keys() {
        if !after.contains_key(key) {
            out.removed.push(key.clone());
        }
    }
    out
}

/// Three-way merge over subject entries. Disjoint edits
/// merge; both sides changing the same real entry to
/// different values is a named conflict, never a silent pick.
pub fn merge3(
    base: &BTreeMap<String, String>,
    ours: &BTreeMap<String, String>,
    theirs: &BTreeMap<String, String>,
) -> Result<BTreeMap<String, String>, Vec<String>> {
    let mut merged = base.clone();
    let mut conflicts = Vec::new();
    let keys: std::collections::BTreeSet<&String> = base
        .keys()
        .chain(ours.keys())
        .chain(theirs.keys())
        .collect();
    for key in keys {
        let (b, o, t) = (base.get(key), ours.get(key), theirs.get(key));
        let picked = if o == t {
            o
        } else if o == b {
            t
        } else if t == b {
            o
        } else {
            conflicts.push(key.clone());
            continue;
        };
        match picked {
            Some(value) => {
                merged.insert(key.clone(), value.clone());
            }
            None => {
                merged.remove(key);
            }
        }
    }
    if conflicts.is_empty() {
        Ok(merged)
    } else {
        Err(conflicts)
    }
}

// ---- D33 cache/streaming --------------------------------------

/// Versioned content cache keyed by subject hash. A stale
/// version is a miss, not a silent serve of old render state.
#[derive(Debug, Clone)]
pub struct StateCache {
    pub version: u32,
    entries: BTreeMap<String, (u32, String)>,
    pub hits: u64,
    pub misses: u64,
}

impl StateCache {
    pub fn new(version: u32) -> StateCache {
        StateCache {
            version,
            entries: BTreeMap::new(),
            hits: 0,
            misses: 0,
        }
    }

    pub fn put(&mut self, subject: &Subject) {
        self.entries
            .insert(subject.hash(), (self.version, subject.canonical()));
    }

    pub fn get(&mut self, hash: &str) -> Option<String> {
        match self.entries.get(hash) {
            Some((version, state)) if *version == self.version => {
                self.hits += 1;
                Some(state.clone())
            }
            _ => {
                self.misses += 1;
                None
            }
        }
    }

    pub fn invalidate(&mut self) {
        self.entries.clear();
        self.version += 1;
    }
}

/// Stream a subject's canonical state in bounded entry
/// chunks; reassembly is byte-identical to the canonical form.
pub fn stream_chunks(subject: &Subject, entries_per_chunk: usize) -> Vec<String> {
    let per = entries_per_chunk.max(1);
    let lines: Vec<String> = subject
        .entries
        .iter()
        .map(|(k, v)| format!("{k}={v}\n"))
        .collect();
    lines.chunks(per).map(|chunk| chunk.concat()).collect()
}

// ---- D43 asset pipeline ---------------------------------------

/// One asset-pipeline record binding a workstream subject to
/// a real referenced asset of its project (path, size and
/// SHA-256 from the shipped `asset_list` inventory).
#[derive(Debug, Clone, PartialEq)]
pub struct AssetRecord {
    pub workstream: &'static str,
    pub subject_sha256: String,
    pub asset_path: String,
    pub asset_sha256: String,
    pub size_bytes: u64,
}

/// Relink: find the record whose asset hash matches, so a
/// moved/renamed asset is recovered by content, not by path.
pub fn relink<'a>(records: &'a [AssetRecord], asset_sha256: &str) -> Option<&'a AssetRecord> {
    records.iter().find(|r| r.asset_sha256 == asset_sha256)
}

// ---- D44 data privacy -----------------------------------------

/// Minimized, content-free summary: counts and hash only.
/// No node names, paths or string values leave the machine.
pub fn minimized_summary(subject: &Subject) -> Value {
    json!({
        "workstream": subject.workstream,
        "command": subject.command,
        "entries": subject.entries.len(),
        "numeric_entries": subject.numeric.len(),
        "bytes": subject.byte_len(),
        "sha256": subject.hash(),
    })
}

/// Redacted canonical state: numeric leaves (render
/// magnitudes) survive; every string leaf is replaced by a
/// short hash token so identity cannot be read back.
pub fn redact(subject: &Subject) -> String {
    let mut out = format!("subject=redacted:{}\n", &subject.hash()[..8]);
    for (key, value) in &subject.entries {
        if subject.numeric.contains_key(key) {
            out.push_str(&format!("{key}={value}\n"));
        } else {
            out.push_str(&format!(
                "{key}=redacted:{}\n",
                &sha256_hex(value.as_bytes())[..8]
            ));
        }
    }
    out
}

pub fn retention_expired(age_days: u32, retention_days: u32) -> bool {
    age_days > retention_days
}

// ---- D12 measured software samples ----------------------------

/// Measured CPU samples (ms) of subject-state processing —
/// canonicalize + hash + diff against a one-entry mutation —
/// after warmup. Labelled software by the caller; this is
/// never a GPU/render-frame measurement.
pub fn measure_subject(subject: &Subject, warmup: usize, samples: usize) -> Vec<f64> {
    let mut mutated = subject.entries.clone();
    if let Some((key, _)) = mutated.iter().next() {
        let key = key.clone();
        mutated.insert(key, "\"adopt-c-wave3-bench\"".to_string());
    }
    let run = || {
        let canonical = subject.canonical();
        let hash = sha256_hex(canonical.as_bytes());
        let d = diff(&subject.entries, &mutated);
        std::hint::black_box((hash, d.changed.len()));
    };
    for _ in 0..warmup {
        run();
    }
    (0..samples)
        .map(|_| {
            let start = std::time::Instant::now();
            run();
            start.elapsed().as_secs_f64() * 1000.0
        })
        .collect()
}

/// Provenance for a bench report line: real CI identity from
/// the environment when present, otherwise an explicit
/// unarchived-local label that must not be counted.
pub fn bench_provenance(subject: &Subject) -> String {
    let cpu = std::env::var("RM_BENCH_CPU").unwrap_or_else(|_| "unarchived-local-cpu".into());
    let commit = std::env::var("GITHUB_SHA").unwrap_or_else(|_| "unarchived-local".into());
    format!(
        "software cpu={cpu} commit={commit} workload=subject-state:{} project={}",
        subject.command,
        subject.project.unwrap_or("authored-pack-values")
    )
}

// ---- D45 API compatibility pins -------------------------------

/// Two real registry commands pinned per workstream (the
/// subject command plus its sibling), transcribed from
/// `registry.rs` / `cmdpack_*.rs` at main `8e700a8` and
/// checked by `adopt_a_surfaces::registry_compat_problems`.
pub const D45_PINS_C: &[RegistryPin] = &[
    RegistryPin {
        workstream: "C01",
        rm: "RM-4045",
        commands: &[
            PinnedCommand {
                name: "scene_nodes",
                category: "scene-graph",
                mutating: false,
                journaled: false,
                capability: "read",
                approval: "none",
                confirm_arg: None,
                args: &[],
            },
            PinnedCommand {
                name: "node_query",
                category: "scene-graph",
                mutating: false,
                journaled: false,
                capability: "read",
                approval: "none",
                confirm_arg: None,
                args: &[],
            },
        ],
    },
    RegistryPin {
        workstream: "C02",
        rm: "RM-4095",
        commands: &[
            PinnedCommand {
                name: "node_world_transform",
                category: "scene-graph",
                mutating: false,
                journaled: false,
                capability: "read",
                approval: "none",
                confirm_arg: None,
                args: &[],
            },
            PinnedCommand {
                name: "node_get",
                category: "scene-graph",
                mutating: false,
                journaled: false,
                capability: "read",
                approval: "none",
                confirm_arg: None,
                args: &[],
            },
        ],
    },
    RegistryPin {
        workstream: "C03",
        rm: "RM-4145",
        commands: &[
            PinnedCommand {
                name: "asset_inspect",
                category: "project",
                mutating: false,
                journaled: false,
                capability: "read",
                approval: "none",
                confirm_arg: None,
                args: &[],
            },
            PinnedCommand {
                name: "asset_list",
                category: "project",
                mutating: false,
                journaled: false,
                capability: "read",
                approval: "none",
                confirm_arg: None,
                args: &[],
            },
        ],
    },
    RegistryPin {
        workstream: "C04",
        rm: "RM-4195",
        commands: &[
            PinnedCommand {
                name: "material_inspect",
                category: "material",
                mutating: false,
                journaled: false,
                capability: "read",
                approval: "none",
                confirm_arg: None,
                args: &[],
            },
            PinnedCommand {
                name: "material_presets",
                category: "material",
                mutating: false,
                journaled: false,
                capability: "read",
                approval: "none",
                confirm_arg: None,
                args: &[],
            },
        ],
    },
    RegistryPin {
        workstream: "C05",
        rm: "RM-4245",
        commands: &[
            PinnedCommand {
                name: "visual_validate",
                category: "material",
                mutating: false,
                journaled: false,
                capability: "read",
                approval: "none",
                confirm_arg: None,
                args: &[],
            },
            PinnedCommand {
                name: "asset_deps",
                category: "assets",
                mutating: false,
                journaled: false,
                capability: "read",
                approval: "none",
                confirm_arg: None,
                args: &[],
            },
        ],
    },
    RegistryPin {
        workstream: "C06",
        rm: "RM-4295",
        commands: &[
            PinnedCommand {
                name: "light_mixer",
                category: "material",
                mutating: false,
                journaled: false,
                capability: "read",
                approval: "none",
                confirm_arg: None,
                args: &[],
            },
            PinnedCommand {
                name: "lighting_preset_apply",
                category: "material",
                mutating: true,
                journaled: true,
                capability: "write",
                approval: "none",
                confirm_arg: None,
                args: &[],
            },
        ],
    },
    RegistryPin {
        workstream: "C07",
        rm: "RM-4345",
        commands: &[
            PinnedCommand {
                name: "light_mixer_set",
                category: "material",
                mutating: true,
                journaled: true,
                capability: "write",
                approval: "none",
                confirm_arg: None,
                args: &[],
            },
            PinnedCommand {
                name: "render_pack_shadow_inspect",
                category: "render",
                mutating: false,
                journaled: false,
                capability: "read",
                approval: "none",
                confirm_arg: None,
                args: &[
                    ("near", "number", true),
                    ("far", "number", true),
                    ("cascades", "integer", false),
                    ("map_size", "integer", false),
                ],
            },
        ],
    },
    RegistryPin {
        workstream: "C08",
        rm: "RM-4395",
        commands: &[
            PinnedCommand {
                name: "viewport_frame",
                category: "viewport",
                mutating: true,
                journaled: true,
                capability: "write",
                approval: "none",
                confirm_arg: None,
                args: &[],
            },
            PinnedCommand {
                name: "render_pack_camera_inspect",
                category: "render",
                mutating: false,
                journaled: false,
                capability: "read",
                approval: "none",
                confirm_arg: None,
                args: &[
                    ("focal_mm", "number", true),
                    ("sensor_height_mm", "number", false),
                    ("aspect", "number", false),
                    ("subject_radius", "number", false),
                    ("subject_height_fraction", "number", false),
                ],
            },
        ],
    },
    RegistryPin {
        workstream: "C09",
        rm: "RM-4445",
        commands: &[
            PinnedCommand {
                name: "viewport_marquee",
                category: "viewport",
                mutating: false,
                journaled: false,
                capability: "read",
                approval: "none",
                confirm_arg: None,
                args: &[],
            },
            PinnedCommand {
                name: "node_bounds",
                category: "scene-graph",
                mutating: false,
                journaled: false,
                capability: "read",
                approval: "none",
                confirm_arg: None,
                args: &[],
            },
        ],
    },
    RegistryPin {
        workstream: "C10",
        rm: "RM-4495",
        commands: &[
            PinnedCommand {
                name: "viewport_stats",
                category: "viewport",
                mutating: false,
                journaled: false,
                capability: "read",
                approval: "none",
                confirm_arg: None,
                args: &[],
            },
            PinnedCommand {
                name: "scene_stats",
                category: "scene-graph",
                mutating: false,
                journaled: false,
                capability: "read",
                approval: "none",
                confirm_arg: None,
                args: &[],
            },
        ],
    },
    RegistryPin {
        workstream: "C11",
        rm: "RM-4545",
        commands: &[
            PinnedCommand {
                name: "render_graph",
                category: "renderer",
                mutating: false,
                journaled: false,
                capability: "read",
                approval: "none",
                confirm_arg: None,
                args: &[],
            },
            PinnedCommand {
                name: "pass_outputs",
                category: "material",
                mutating: true,
                journaled: false,
                capability: "export",
                approval: "none",
                confirm_arg: None,
                args: &[],
            },
        ],
    },
    RegistryPin {
        workstream: "C12",
        rm: "RM-4595",
        commands: &[
            PinnedCommand {
                name: "web_capabilities",
                category: "web",
                mutating: false,
                journaled: false,
                capability: "read",
                approval: "none",
                confirm_arg: None,
                args: &[],
            },
            PinnedCommand {
                name: "web_bundle_plan",
                category: "web",
                mutating: false,
                journaled: false,
                capability: "read",
                approval: "none",
                confirm_arg: None,
                args: &[],
            },
        ],
    },
    RegistryPin {
        workstream: "C13",
        rm: "RM-4645",
        commands: &[
            PinnedCommand {
                name: "renderer_contract",
                category: "renderer",
                mutating: false,
                journaled: false,
                capability: "read",
                approval: "none",
                confirm_arg: None,
                args: &[],
            },
            PinnedCommand {
                name: "renderer_capabilities",
                category: "renderer",
                mutating: false,
                journaled: false,
                capability: "read",
                approval: "none",
                confirm_arg: None,
                args: &[],
            },
        ],
    },
    RegistryPin {
        workstream: "C14",
        rm: "RM-4695",
        commands: &[
            PinnedCommand {
                name: "post_stack_set",
                category: "material",
                mutating: true,
                journaled: true,
                capability: "write",
                approval: "none",
                confirm_arg: None,
                args: &[],
            },
            PinnedCommand {
                name: "render_pack_settings_apply",
                category: "render",
                mutating: true,
                journaled: true,
                capability: "write",
                approval: "none",
                confirm_arg: None,
                args: &[
                    ("tone_mapper", "string", true),
                    ("exposure", "number", false),
                ],
            },
        ],
    },
    RegistryPin {
        workstream: "C15",
        rm: "RM-4745",
        commands: &[
            PinnedCommand {
                name: "render_pack_color_inspect",
                category: "render",
                mutating: false,
                journaled: false,
                capability: "read",
                approval: "none",
                confirm_arg: None,
                args: &[
                    ("rgb", "array", true),
                    ("tone_mapper", "string", false),
                    ("exposure", "number", false),
                ],
            },
            PinnedCommand {
                name: "shader_inspect",
                category: "material",
                mutating: false,
                journaled: false,
                capability: "read",
                approval: "none",
                confirm_arg: None,
                args: &[],
            },
        ],
    },
    RegistryPin {
        workstream: "C16",
        rm: "RM-4795",
        commands: &[
            PinnedCommand {
                name: "sim_emitter_set",
                category: "sim",
                mutating: true,
                journaled: true,
                capability: "write",
                approval: "none",
                confirm_arg: None,
                args: &[],
            },
            PinnedCommand {
                name: "sim_state",
                category: "sim",
                mutating: false,
                journaled: false,
                capability: "read",
                approval: "none",
                confirm_arg: None,
                args: &[],
            },
        ],
    },
    RegistryPin {
        workstream: "C17",
        rm: "RM-4845",
        commands: &[
            PinnedCommand {
                name: "sim_ground",
                category: "sim",
                mutating: false,
                journaled: false,
                capability: "read",
                approval: "none",
                confirm_arg: None,
                args: &[],
            },
            PinnedCommand {
                name: "sim_inspect",
                category: "sim",
                mutating: false,
                journaled: false,
                capability: "read",
                approval: "none",
                confirm_arg: None,
                args: &[],
            },
        ],
    },
    RegistryPin {
        workstream: "C18",
        rm: "RM-4895",
        commands: &[
            PinnedCommand {
                name: "finish_caption_qa",
                category: "finishing",
                mutating: false,
                journaled: false,
                capability: "read",
                approval: "none",
                confirm_arg: None,
                args: &[],
            },
            PinnedCommand {
                name: "subtitles_list",
                category: "audio",
                mutating: false,
                journaled: false,
                capability: "read",
                approval: "none",
                confirm_arg: None,
                args: &[],
            },
        ],
    },
    RegistryPin {
        workstream: "C19",
        rm: "RM-4945",
        commands: &[
            PinnedCommand {
                name: "perf_frame_budget_inspect",
                category: "perf",
                mutating: false,
                journaled: false,
                capability: "read",
                approval: "none",
                confirm_arg: None,
                args: &[("mode", "string", true), ("frame_ms", "number", false)],
            },
            PinnedCommand {
                name: "perf_profiles_inspect",
                category: "perf",
                mutating: false,
                journaled: false,
                capability: "read",
                approval: "none",
                confirm_arg: None,
                args: &[],
            },
        ],
    },
    RegistryPin {
        workstream: "C20",
        rm: "RM-4995",
        commands: &[
            PinnedCommand {
                name: "scene_snapshot",
                category: "scene-graph",
                mutating: false,
                journaled: false,
                capability: "read",
                approval: "none",
                confirm_arg: None,
                args: &[],
            },
            PinnedCommand {
                name: "project_validate",
                category: "project",
                mutating: false,
                journaled: false,
                capability: "read",
                approval: "none",
                confirm_arg: None,
                args: &[],
            },
        ],
    },
];
/// RM ids counted by this module (262; D12 x16 conditional
/// on a Pass verdict in the archived CI bench report — see
/// docs/mega/adopt-c-wave3.md). Partition against the
/// in-scope zeroed pool is asserted in tests.
pub const COUNTED_IDS_C3: &[&str] = &[
    "RM-4008", "RM-4058", "RM-4108", "RM-4158", "RM-4208", "RM-4258", "RM-4308", "RM-4358",
    "RM-4408", "RM-4458", "RM-4508", "RM-4558", "RM-4608", "RM-4658", "RM-4708", "RM-4758",
    "RM-4808", "RM-4858", "RM-4908", "RM-4958", "RM-4012", "RM-4062", "RM-4112", "RM-4162",
    "RM-4212", "RM-4262", "RM-4312", "RM-4362", "RM-4512", "RM-4562", "RM-4612", "RM-4662",
    "RM-4712", "RM-4762", "RM-4812", "RM-4862", "RM-4013", "RM-4063", "RM-4113", "RM-4163",
    "RM-4263", "RM-4313", "RM-4363", "RM-4563", "RM-4613", "RM-4663", "RM-4713", "RM-4763",
    "RM-4813", "RM-4863", "RM-4963", "RM-4014", "RM-4064", "RM-4114", "RM-4164", "RM-4214",
    "RM-4264", "RM-4314", "RM-4364", "RM-4414", "RM-4464", "RM-4514", "RM-4564", "RM-4614",
    "RM-4664", "RM-4714", "RM-4764", "RM-4814", "RM-4864", "RM-4914", "RM-4964", "RM-4016",
    "RM-4066", "RM-4116", "RM-4166", "RM-4216", "RM-4266", "RM-4316", "RM-4366", "RM-4416",
    "RM-4466", "RM-4516", "RM-4566", "RM-4616", "RM-4666", "RM-4716", "RM-4766", "RM-4816",
    "RM-4866", "RM-4916", "RM-4966", "RM-4018", "RM-4068", "RM-4118", "RM-4168", "RM-4218",
    "RM-4268", "RM-4318", "RM-4368", "RM-4418", "RM-4468", "RM-4518", "RM-4568", "RM-4618",
    "RM-4668", "RM-4718", "RM-4768", "RM-4818", "RM-4868", "RM-4918", "RM-4968", "RM-4019",
    "RM-4069", "RM-4119", "RM-4169", "RM-4219", "RM-4269", "RM-4319", "RM-4369", "RM-4419",
    "RM-4469", "RM-4519", "RM-4569", "RM-4619", "RM-4669", "RM-4719", "RM-4769", "RM-4819",
    "RM-4869", "RM-4919", "RM-4969", "RM-4027", "RM-4077", "RM-4127", "RM-4177", "RM-4227",
    "RM-4277", "RM-4327", "RM-4377", "RM-4427", "RM-4477", "RM-4527", "RM-4577", "RM-4627",
    "RM-4677", "RM-4727", "RM-4777", "RM-4827", "RM-4877", "RM-4927", "RM-4977", "RM-4028",
    "RM-4178", "RM-4278", "RM-4378", "RM-4528", "RM-4678", "RM-4828", "RM-4878", "RM-4928",
    "RM-4978", "RM-4033", "RM-4083", "RM-4133", "RM-4183", "RM-4233", "RM-4283", "RM-4333",
    "RM-4383", "RM-4433", "RM-4483", "RM-4533", "RM-4583", "RM-4633", "RM-4683", "RM-4733",
    "RM-4783", "RM-4833", "RM-4883", "RM-4933", "RM-4983", "RM-4891", "RM-4043", "RM-4093",
    "RM-4143", "RM-4193", "RM-4243", "RM-4293", "RM-4343", "RM-4393", "RM-4443", "RM-4493",
    "RM-4543", "RM-4593", "RM-4643", "RM-4693", "RM-4743", "RM-4793", "RM-4843", "RM-4893",
    "RM-4943", "RM-4993", "RM-4044", "RM-4094", "RM-4144", "RM-4194", "RM-4244", "RM-4294",
    "RM-4344", "RM-4394", "RM-4444", "RM-4494", "RM-4544", "RM-4594", "RM-4644", "RM-4694",
    "RM-4744", "RM-4794", "RM-4844", "RM-4894", "RM-4944", "RM-4994", "RM-4045", "RM-4095",
    "RM-4145", "RM-4195", "RM-4245", "RM-4295", "RM-4345", "RM-4395", "RM-4445", "RM-4495",
    "RM-4545", "RM-4595", "RM-4645", "RM-4695", "RM-4745", "RM-4795", "RM-4845", "RM-4895",
    "RM-4945", "RM-4995", "RM-4048", "RM-4098", "RM-4148", "RM-4198", "RM-4248", "RM-4298",
    "RM-4348", "RM-4398", "RM-4448", "RM-4498", "RM-4548", "RM-4598", "RM-4648", "RM-4698",
    "RM-4748", "RM-4798", "RM-4848", "RM-4898", "RM-4948", "RM-4998",
];

/// In-scope cells that stay zero in this wave, with reasons.
pub const ZEROED_C3: &[(&str, &str)] = &[
    ("RM-4412", "prior-counted in Phase G; not recounted"),
    ("RM-4462", "prior-counted in Phase G; not recounted"),
    (
        "RM-4912",
        "blocked-human: Vega 7 / real-browser hardware samples; software rejected",
    ),
    (
        "RM-4962",
        "blocked-human: Vega 7 / real-browser hardware samples; software rejected",
    ),
    ("RM-4213", "prior-counted in Phase F; not recounted"),
    ("RM-4413", "prior-counted in Phase F; not recounted"),
    ("RM-4463", "prior-counted in Phase F; not recounted"),
    ("RM-4513", "prior-counted in Phase F; not recounted"),
    ("RM-4913", "prior-counted in Phase F; not recounted"),
    (
        "RM-4017",
        "no mounted a11y surface / screen-reader verdict (user)",
    ),
    (
        "RM-4067",
        "no mounted a11y surface / screen-reader verdict (user)",
    ),
    (
        "RM-4117",
        "no mounted a11y surface / screen-reader verdict (user)",
    ),
    (
        "RM-4167",
        "no mounted a11y surface / screen-reader verdict (user)",
    ),
    (
        "RM-4217",
        "no mounted a11y surface / screen-reader verdict (user)",
    ),
    (
        "RM-4267",
        "no mounted a11y surface / screen-reader verdict (user)",
    ),
    (
        "RM-4317",
        "no mounted a11y surface / screen-reader verdict (user)",
    ),
    (
        "RM-4367",
        "no mounted a11y surface / screen-reader verdict (user)",
    ),
    (
        "RM-4417",
        "no mounted a11y surface / screen-reader verdict (user)",
    ),
    (
        "RM-4467",
        "no mounted a11y surface / screen-reader verdict (user)",
    ),
    (
        "RM-4517",
        "no mounted a11y surface / screen-reader verdict (user)",
    ),
    (
        "RM-4567",
        "no mounted a11y surface / screen-reader verdict (user)",
    ),
    (
        "RM-4617",
        "no mounted a11y surface / screen-reader verdict (user)",
    ),
    (
        "RM-4667",
        "no mounted a11y surface / screen-reader verdict (user)",
    ),
    (
        "RM-4717",
        "no mounted a11y surface / screen-reader verdict (user)",
    ),
    (
        "RM-4767",
        "no mounted a11y surface / screen-reader verdict (user)",
    ),
    (
        "RM-4817",
        "no mounted a11y surface / screen-reader verdict (user)",
    ),
    (
        "RM-4867",
        "no mounted a11y surface / screen-reader verdict (user)",
    ),
    (
        "RM-4917",
        "no mounted a11y surface / screen-reader verdict (user)",
    ),
    (
        "RM-4967",
        "no mounted a11y surface / screen-reader verdict (user)",
    ),
    (
        "RM-4078",
        "no shipped preset/template content tied to this workstream",
    ),
    (
        "RM-4128",
        "no shipped preset/template content tied to this workstream",
    ),
    (
        "RM-4228",
        "no shipped preset/template content tied to this workstream",
    ),
    (
        "RM-4328",
        "no shipped preset/template content tied to this workstream",
    ),
    (
        "RM-4428",
        "no shipped preset/template content tied to this workstream",
    ),
    (
        "RM-4478",
        "no shipped preset/template content tied to this workstream",
    ),
    (
        "RM-4578",
        "no shipped preset/template content tied to this workstream",
    ),
    (
        "RM-4628",
        "no shipped preset/template content tied to this workstream",
    ),
    (
        "RM-4728",
        "no shipped preset/template content tied to this workstream",
    ),
    (
        "RM-4778",
        "no shipped preset/template content tied to this workstream",
    ),
    (
        "RM-4031",
        "reference math not adopted into renderer runtime; real-display verdict is user's",
    ),
    (
        "RM-4081",
        "reference math not adopted into renderer runtime; real-display verdict is user's",
    ),
    (
        "RM-4131",
        "reference math not adopted into renderer runtime; real-display verdict is user's",
    ),
    (
        "RM-4181",
        "reference math not adopted into renderer runtime; real-display verdict is user's",
    ),
    (
        "RM-4231",
        "reference math not adopted into renderer runtime; real-display verdict is user's",
    ),
    (
        "RM-4281",
        "reference math not adopted into renderer runtime; real-display verdict is user's",
    ),
    (
        "RM-4331",
        "reference math not adopted into renderer runtime; real-display verdict is user's",
    ),
    (
        "RM-4381",
        "reference math not adopted into renderer runtime; real-display verdict is user's",
    ),
    (
        "RM-4431",
        "reference math not adopted into renderer runtime; real-display verdict is user's",
    ),
    (
        "RM-4481",
        "reference math not adopted into renderer runtime; real-display verdict is user's",
    ),
    (
        "RM-4531",
        "reference math not adopted into renderer runtime; real-display verdict is user's",
    ),
    (
        "RM-4581",
        "reference math not adopted into renderer runtime; real-display verdict is user's",
    ),
    (
        "RM-4631",
        "reference math not adopted into renderer runtime; real-display verdict is user's",
    ),
    (
        "RM-4681",
        "reference math not adopted into renderer runtime; real-display verdict is user's",
    ),
    (
        "RM-4731",
        "reference math not adopted into renderer runtime; real-display verdict is user's",
    ),
    (
        "RM-4781",
        "reference math not adopted into renderer runtime; real-display verdict is user's",
    ),
    (
        "RM-4831",
        "reference math not adopted into renderer runtime; real-display verdict is user's",
    ),
    (
        "RM-4881",
        "reference math not adopted into renderer runtime; real-display verdict is user's",
    ),
    (
        "RM-4931",
        "reference math not adopted into renderer runtime; real-display verdict is user's",
    ),
    (
        "RM-4981",
        "reference math not adopted into renderer runtime; real-display verdict is user's",
    ),
    (
        "RM-4037",
        "no real run cost measured; formula would be profile-pin",
    ),
    (
        "RM-4087",
        "no real run cost measured; formula would be profile-pin",
    ),
    (
        "RM-4137",
        "no real run cost measured; formula would be profile-pin",
    ),
    (
        "RM-4187",
        "no real run cost measured; formula would be profile-pin",
    ),
    (
        "RM-4237",
        "no real run cost measured; formula would be profile-pin",
    ),
    (
        "RM-4287",
        "no real run cost measured; formula would be profile-pin",
    ),
    (
        "RM-4337",
        "no real run cost measured; formula would be profile-pin",
    ),
    (
        "RM-4387",
        "no real run cost measured; formula would be profile-pin",
    ),
    (
        "RM-4437",
        "no real run cost measured; formula would be profile-pin",
    ),
    (
        "RM-4487",
        "no real run cost measured; formula would be profile-pin",
    ),
    (
        "RM-4537",
        "no real run cost measured; formula would be profile-pin",
    ),
    (
        "RM-4587",
        "no real run cost measured; formula would be profile-pin",
    ),
    (
        "RM-4637",
        "no real run cost measured; formula would be profile-pin",
    ),
    (
        "RM-4687",
        "no real run cost measured; formula would be profile-pin",
    ),
    (
        "RM-4737",
        "no real run cost measured; formula would be profile-pin",
    ),
    (
        "RM-4787",
        "no real run cost measured; formula would be profile-pin",
    ),
    (
        "RM-4837",
        "no real run cost measured; formula would be profile-pin",
    ),
    (
        "RM-4887",
        "no real run cost measured; formula would be profile-pin",
    ),
    (
        "RM-4937",
        "no real run cost measured; formula would be profile-pin",
    ),
    (
        "RM-4987",
        "no real run cost measured; formula would be profile-pin",
    ),
    ("RM-4038", "approval quorum not consulted in command path"),
    ("RM-4088", "approval quorum not consulted in command path"),
    ("RM-4138", "approval quorum not consulted in command path"),
    ("RM-4188", "approval quorum not consulted in command path"),
    ("RM-4238", "approval quorum not consulted in command path"),
    ("RM-4288", "approval quorum not consulted in command path"),
    ("RM-4338", "approval quorum not consulted in command path"),
    ("RM-4388", "approval quorum not consulted in command path"),
    ("RM-4438", "approval quorum not consulted in command path"),
    ("RM-4488", "approval quorum not consulted in command path"),
    ("RM-4538", "approval quorum not consulted in command path"),
    ("RM-4588", "approval quorum not consulted in command path"),
    ("RM-4638", "approval quorum not consulted in command path"),
    ("RM-4688", "approval quorum not consulted in command path"),
    ("RM-4738", "approval quorum not consulted in command path"),
    ("RM-4788", "approval quorum not consulted in command path"),
    ("RM-4838", "approval quorum not consulted in command path"),
    ("RM-4888", "approval quorum not consulted in command path"),
    ("RM-4938", "approval quorum not consulted in command path"),
    ("RM-4988", "approval quorum not consulted in command path"),
    (
        "RM-4039",
        "snapshot of subject state is D18 journal here; no backup/restore surface executed",
    ),
    (
        "RM-4089",
        "snapshot of subject state is D18 journal here; no backup/restore surface executed",
    ),
    (
        "RM-4139",
        "snapshot of subject state is D18 journal here; no backup/restore surface executed",
    ),
    (
        "RM-4189",
        "snapshot of subject state is D18 journal here; no backup/restore surface executed",
    ),
    (
        "RM-4239",
        "snapshot of subject state is D18 journal here; no backup/restore surface executed",
    ),
    (
        "RM-4289",
        "snapshot of subject state is D18 journal here; no backup/restore surface executed",
    ),
    (
        "RM-4339",
        "snapshot of subject state is D18 journal here; no backup/restore surface executed",
    ),
    (
        "RM-4389",
        "snapshot of subject state is D18 journal here; no backup/restore surface executed",
    ),
    (
        "RM-4439",
        "snapshot of subject state is D18 journal here; no backup/restore surface executed",
    ),
    (
        "RM-4489",
        "snapshot of subject state is D18 journal here; no backup/restore surface executed",
    ),
    (
        "RM-4539",
        "snapshot of subject state is D18 journal here; no backup/restore surface executed",
    ),
    (
        "RM-4589",
        "snapshot of subject state is D18 journal here; no backup/restore surface executed",
    ),
    (
        "RM-4639",
        "snapshot of subject state is D18 journal here; no backup/restore surface executed",
    ),
    (
        "RM-4689",
        "snapshot of subject state is D18 journal here; no backup/restore surface executed",
    ),
    (
        "RM-4739",
        "snapshot of subject state is D18 journal here; no backup/restore surface executed",
    ),
    (
        "RM-4789",
        "snapshot of subject state is D18 journal here; no backup/restore surface executed",
    ),
    (
        "RM-4839",
        "snapshot of subject state is D18 journal here; no backup/restore surface executed",
    ),
    (
        "RM-4889",
        "snapshot of subject state is D18 journal here; no backup/restore surface executed",
    ),
    (
        "RM-4939",
        "snapshot of subject state is D18 journal here; no backup/restore surface executed",
    ),
    (
        "RM-4989",
        "snapshot of subject state is D18 journal here; no backup/restore surface executed",
    ),
    (
        "RM-4040",
        "lease/CAS model over subject keys would be template-fed; no concurrent writer executed",
    ),
    (
        "RM-4090",
        "lease/CAS model over subject keys would be template-fed; no concurrent writer executed",
    ),
    (
        "RM-4140",
        "lease/CAS model over subject keys would be template-fed; no concurrent writer executed",
    ),
    (
        "RM-4190",
        "lease/CAS model over subject keys would be template-fed; no concurrent writer executed",
    ),
    (
        "RM-4240",
        "lease/CAS model over subject keys would be template-fed; no concurrent writer executed",
    ),
    (
        "RM-4290",
        "lease/CAS model over subject keys would be template-fed; no concurrent writer executed",
    ),
    (
        "RM-4340",
        "lease/CAS model over subject keys would be template-fed; no concurrent writer executed",
    ),
    (
        "RM-4390",
        "lease/CAS model over subject keys would be template-fed; no concurrent writer executed",
    ),
    (
        "RM-4440",
        "lease/CAS model over subject keys would be template-fed; no concurrent writer executed",
    ),
    (
        "RM-4490",
        "lease/CAS model over subject keys would be template-fed; no concurrent writer executed",
    ),
    (
        "RM-4540",
        "lease/CAS model over subject keys would be template-fed; no concurrent writer executed",
    ),
    (
        "RM-4590",
        "lease/CAS model over subject keys would be template-fed; no concurrent writer executed",
    ),
    (
        "RM-4640",
        "lease/CAS model over subject keys would be template-fed; no concurrent writer executed",
    ),
    (
        "RM-4690",
        "lease/CAS model over subject keys would be template-fed; no concurrent writer executed",
    ),
    (
        "RM-4740",
        "lease/CAS model over subject keys would be template-fed; no concurrent writer executed",
    ),
    (
        "RM-4790",
        "lease/CAS model over subject keys would be template-fed; no concurrent writer executed",
    ),
    (
        "RM-4840",
        "lease/CAS model over subject keys would be template-fed; no concurrent writer executed",
    ),
    (
        "RM-4890",
        "lease/CAS model over subject keys would be template-fed; no concurrent writer executed",
    ),
    (
        "RM-4940",
        "lease/CAS model over subject keys would be template-fed; no concurrent writer executed",
    ),
    (
        "RM-4990",
        "lease/CAS model over subject keys would be template-fed; no concurrent writer executed",
    ),
    (
        "RM-4041",
        "only runnable plugin is subtitle-lint; no genuine hook point for this workstream",
    ),
    (
        "RM-4091",
        "only runnable plugin is subtitle-lint; no genuine hook point for this workstream",
    ),
    (
        "RM-4141",
        "only runnable plugin is subtitle-lint; no genuine hook point for this workstream",
    ),
    (
        "RM-4191",
        "only runnable plugin is subtitle-lint; no genuine hook point for this workstream",
    ),
    (
        "RM-4241",
        "only runnable plugin is subtitle-lint; no genuine hook point for this workstream",
    ),
    (
        "RM-4291",
        "only runnable plugin is subtitle-lint; no genuine hook point for this workstream",
    ),
    (
        "RM-4341",
        "only runnable plugin is subtitle-lint; no genuine hook point for this workstream",
    ),
    (
        "RM-4391",
        "only runnable plugin is subtitle-lint; no genuine hook point for this workstream",
    ),
    (
        "RM-4441",
        "only runnable plugin is subtitle-lint; no genuine hook point for this workstream",
    ),
    (
        "RM-4491",
        "only runnable plugin is subtitle-lint; no genuine hook point for this workstream",
    ),
    (
        "RM-4541",
        "only runnable plugin is subtitle-lint; no genuine hook point for this workstream",
    ),
    (
        "RM-4591",
        "only runnable plugin is subtitle-lint; no genuine hook point for this workstream",
    ),
    (
        "RM-4641",
        "only runnable plugin is subtitle-lint; no genuine hook point for this workstream",
    ),
    (
        "RM-4691",
        "only runnable plugin is subtitle-lint; no genuine hook point for this workstream",
    ),
    (
        "RM-4741",
        "only runnable plugin is subtitle-lint; no genuine hook point for this workstream",
    ),
    (
        "RM-4791",
        "only runnable plugin is subtitle-lint; no genuine hook point for this workstream",
    ),
    (
        "RM-4841",
        "only runnable plugin is subtitle-lint; no genuine hook point for this workstream",
    ),
    (
        "RM-4941",
        "only runnable plugin is subtitle-lint; no genuine hook point for this workstream",
    ),
    (
        "RM-4991",
        "only runnable plugin is subtitle-lint; no genuine hook point for this workstream",
    ),
    (
        "RM-4046",
        "no shipped deprecated API or deprecation warning exists to execute",
    ),
    (
        "RM-4096",
        "no shipped deprecated API or deprecation warning exists to execute",
    ),
    (
        "RM-4146",
        "no shipped deprecated API or deprecation warning exists to execute",
    ),
    (
        "RM-4196",
        "no shipped deprecated API or deprecation warning exists to execute",
    ),
    (
        "RM-4246",
        "no shipped deprecated API or deprecation warning exists to execute",
    ),
    (
        "RM-4296",
        "no shipped deprecated API or deprecation warning exists to execute",
    ),
    (
        "RM-4346",
        "no shipped deprecated API or deprecation warning exists to execute",
    ),
    (
        "RM-4396",
        "no shipped deprecated API or deprecation warning exists to execute",
    ),
    (
        "RM-4446",
        "no shipped deprecated API or deprecation warning exists to execute",
    ),
    (
        "RM-4496",
        "no shipped deprecated API or deprecation warning exists to execute",
    ),
    (
        "RM-4546",
        "no shipped deprecated API or deprecation warning exists to execute",
    ),
    (
        "RM-4596",
        "no shipped deprecated API or deprecation warning exists to execute",
    ),
    (
        "RM-4646",
        "no shipped deprecated API or deprecation warning exists to execute",
    ),
    (
        "RM-4696",
        "no shipped deprecated API or deprecation warning exists to execute",
    ),
    (
        "RM-4746",
        "no shipped deprecated API or deprecation warning exists to execute",
    ),
    (
        "RM-4796",
        "no shipped deprecated API or deprecation warning exists to execute",
    ),
    (
        "RM-4846",
        "no shipped deprecated API or deprecation warning exists to execute",
    ),
    (
        "RM-4896",
        "no shipped deprecated API or deprecation warning exists to execute",
    ),
    (
        "RM-4946",
        "no shipped deprecated API or deprecation warning exists to execute",
    ),
    (
        "RM-4996",
        "no shipped deprecated API or deprecation warning exists to execute",
    ),
];

#[cfg(test)]
fn repo_root() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

#[cfg(test)]
fn manager() -> crate::SessionManager {
    let mut config = crate::SessionConfig::new(repo_root());
    config.force_fallback_adapter = true;
    crate::SessionManager::new(config).expect("session manager")
}

#[cfg(test)]
fn dispatch(mgr: &mut crate::SessionManager, command: &str, args: Value) -> Value {
    mgr.dispatch(command, &args)
        .unwrap_or_else(|e| panic!("{command} failed: [{}] {}", e.code, e.message))
}

/// Collect the 20 real subjects once per test process: each
/// Wave 1 case dispatched on its shipped example, its typed
/// check asserted, output flattened to entries.
#[cfg(test)]
fn subjects() -> &'static [Subject] {
    static SUBJECTS: std::sync::OnceLock<Vec<Subject>> = std::sync::OnceLock::new();
    SUBJECTS.get_or_init(|| {
        crate::adopt_c_surfaces::SURFACE_CASES
            .iter()
            .map(|case| {
                let mut mgr = manager();
                if let Some(project) = case.project {
                    dispatch(&mut mgr, "project_open", json!({"path": project}));
                }
                let out = dispatch(&mut mgr, case.command, (case.args)());
                (case.check)(&out);
                let (entries, numeric) = flatten(&out);
                assert!(
                    entries.len() >= 3,
                    "{} {} subject too thin: {entries:?}",
                    case.workstream,
                    case.command
                );
                Subject {
                    workstream: case.workstream,
                    name: case.name,
                    command: case.command,
                    project: case.project,
                    entries,
                    numeric,
                }
            })
            .collect()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn subjects_are_distinct_real_render_state() {
        let subjects = subjects();
        assert_eq!(subjects.len(), 20);
        let mut commands = BTreeSet::new();
        let mut hashes = BTreeSet::new();
        for subject in subjects {
            assert!(commands.insert(subject.command), "dup {}", subject.command);
            assert!(
                hashes.insert(subject.hash()),
                "dup subject {}",
                subject.workstream
            );
            assert!(
                crate::registry::COMMAND_REGISTRY
                    .iter()
                    .any(|info| info.name == subject.command),
                "{} not registered",
                subject.command
            );
        }
    }

    #[test]
    fn d08_manifest_round_trip_per_workstream() {
        for subject in subjects() {
            let (manifest, losses) = export_manifest(subject);
            assert!(!losses.is_empty(), "{} named losses", subject.workstream);
            let (ws, entries) = import_manifest(&manifest)
                .unwrap_or_else(|e| panic!("{} import: {e}", subject.workstream));
            assert_eq!(ws, subject.workstream);
            assert_eq!(
                entries, subject.entries,
                "{} round-trip",
                subject.workstream
            );
            // Tamper: flip one entry value, hash must reject.
            let tampered = manifest.replacen(
                &subject.entries.values().next().expect("entry").clone(),
                "tampered",
                1,
            );
            if tampered != manifest {
                assert!(
                    import_manifest(&tampered).is_err(),
                    "{} tampered manifest accepted",
                    subject.workstream
                );
            }
        }
    }

    #[test]
    fn d13_memory_budget_over_real_entries() {
        // Prior-counted in Phase F: C05/C09/C10/C11/C19.
        for subject in subjects()
            .iter()
            .filter(|s| !matches!(s.workstream, "C05" | "C09" | "C10" | "C11" | "C19"))
        {
            let total = subject.byte_len();
            let budget = (total * 3 / 4).max(64);
            let mut tracker = MemoryTracker::new(budget);
            for (key, value) in &subject.entries {
                // Entries individually over budget are refused
                // by design; skip only those, count the rest.
                let _ = tracker.allocate(key, (key.len() + value.len()) as u64);
                assert!(
                    tracker.resident_bytes() <= budget,
                    "{} resident over budget",
                    subject.workstream
                );
            }
            assert!(
                !tracker.evicted.is_empty() || tracker.resident_bytes() < total,
                "{} budget never bit",
                subject.workstream
            );
            // Touch protects from LRU eviction; free releases.
            if let Some(key) = subject.entries.keys().next() {
                let _ = tracker.allocate(key, 8);
                assert!(tracker.touch(key));
                assert!(tracker.free(key));
                assert!(!tracker.contains(key));
            }
            assert!(tracker.allocate("oversize", budget + 1).is_err());
        }
    }

    #[test]
    fn d14_read_only_capability_enforced_per_workstream() {
        for case in crate::adopt_c_surfaces::SURFACE_CASES {
            let row = crate::registry::COMMAND_REGISTRY
                .iter()
                .find(|info| info.name == case.command)
                .expect("registered");
            let mut config = crate::SessionConfig::new(repo_root());
            config.force_fallback_adapter = true;
            config.capabilities = crate::Capabilities::read_only();
            let mut mgr = crate::SessionManager::new(config).expect("manager");
            if let Some(project) = case.project {
                dispatch(&mut mgr, "project_open", json!({"path": project}));
            }
            let mut case_args = (case.args)();
            if case.command == "viewport_frame" {
                case_args["apply"] = json!(true);
            }
            let result = mgr.dispatch(case.command, &case_args);
            if row.capability.as_str() == "read" {
                let out = result.unwrap_or_else(|e| {
                    panic!(
                        "{} read command denied: [{}] {}",
                        case.workstream, e.code, e.message
                    )
                });
                (case.check)(&out);
            } else {
                let err = result.expect_err("write command must be denied read-only");
                assert_eq!(err.code, "capability_denied", "{} D14", case.workstream);
            }
        }
    }

    #[test]
    fn d16_metrics_and_status_per_workstream() {
        let mut names = BTreeSet::new();
        for subject in subjects() {
            let metrics = metrics(subject);
            assert!(metrics.len() >= 6, "{} metrics", subject.workstream);
            for (name, value) in &metrics {
                assert!(name.starts_with(subject.command), "{name} namespaced");
                assert!(value.is_finite() && *value >= 0.0, "{name}={value}");
            }
            assert!(names.insert(metrics[0].0.clone()), "metric names distinct");
            let entries_metric = metrics
                .iter()
                .find(|(n, _)| n.ends_with(".entries"))
                .expect("entries metric");
            assert_eq!(entries_metric.1, subject.entries.len() as f64);
            let line = status_line(subject, true);
            assert!(line.contains(subject.workstream) && line.contains("ok"));
            assert!(status_line(subject, false).contains("degraded"));
        }
    }

    #[test]
    fn d18_journal_undo_redo_recovery_per_workstream() {
        for subject in subjects() {
            let original = subject.canonical();
            let mut mutated = subject.entries.clone();
            let key = mutated.keys().next().expect("entry").clone();
            mutated.insert(key, "\"adopt-c-wave3-edit\"".to_string());
            let edited = canonical_entries(&mutated);
            assert_ne!(edited, original);

            let mut journal = Journal::new(original.clone());
            journal.push(edited.clone());
            assert_eq!(journal.current(), edited);
            assert_eq!(journal.undo(), Some(original.as_str()));
            assert_eq!(journal.redo(), Some(edited.as_str()));

            let restored = Journal::restore(&journal.serialize())
                .unwrap_or_else(|e| panic!("{} restore: {e}", subject.workstream));
            assert_eq!(restored.current(), edited);
            // Torn write: corrupt one checksum digit.
            let mut torn = journal.serialize();
            let pos = torn.find('\n').expect("header") + 1;
            torn.replace_range(
                pos..pos + 1,
                if torn[pos..].starts_with('0') {
                    "1"
                } else {
                    "0"
                },
            );
            assert!(
                Journal::restore(&torn).is_err(),
                "{} torn journal",
                subject.workstream
            );
        }
    }

    #[test]
    fn d19_diff_and_merge3_per_workstream() {
        for subject in subjects() {
            let base = &subject.entries;
            let mut ours = base.clone();
            let first = ours.keys().next().expect("entry").clone();
            ours.insert(first.clone(), "\"ours\"".to_string());
            ours.insert("adopt.ours_only".to_string(), "1".to_string());
            let mut theirs = base.clone();
            let last = theirs.keys().next_back().expect("entry").clone();
            if last != first {
                theirs.insert(last.clone(), "\"theirs\"".to_string());
            }
            theirs.remove(&first.clone());
            // theirs removed `first`, ours changed it: conflict
            // is expected only when both touched the same entry.
            match merge3(base, &ours, &theirs) {
                Err(conflicts) => {
                    assert!(
                        conflicts.contains(&first),
                        "{} conflict named",
                        subject.workstream
                    );
                }
                Ok(_) => panic!("{} merge should conflict on {first}", subject.workstream),
            }
            // Disjoint merge: ours edits first, theirs adds new.
            let mut theirs2 = base.clone();
            theirs2.insert("adopt.theirs_only".to_string(), "2".to_string());
            let merged = merge3(base, &ours, &theirs2).unwrap_or_else(|c| {
                panic!("{} disjoint merge conflicts {c:?}", subject.workstream)
            });
            assert_eq!(merged.get(&first).map(String::as_str), Some("\"ours\""));
            assert!(merged.contains_key("adopt.theirs_only"));

            let d = diff(base, &merged);
            assert!(d.added.contains(&"adopt.ours_only".to_string()));
            assert!(d.changed.contains(&first));
            assert!(d.removed.is_empty());
        }
    }

    #[test]
    fn d33_cache_and_streaming_per_workstream() {
        for subject in subjects() {
            let mut cache = StateCache::new(1);
            assert!(cache.get(&subject.hash()).is_none(), "cold miss");
            cache.put(subject);
            assert_eq!(
                cache.get(&subject.hash()).as_deref(),
                Some(subject.canonical().as_str())
            );
            assert_eq!((cache.hits, cache.misses), (1, 1));
            cache.invalidate();
            assert!(cache.get(&subject.hash()).is_none(), "stale version miss");

            let chunks = stream_chunks(subject, 4);
            assert!(!chunks.is_empty());
            assert_eq!(
                chunks.concat(),
                subject.canonical(),
                "{} stream",
                subject.workstream
            );
        }
    }

    #[test]
    fn d43_asset_pipeline_per_workstream() {
        let mut records = Vec::new();
        for subject in subjects() {
            // No-project subjects bind to their nearest shipped
            // example (Fox.glb geometry, material color/perf,
            // web tier on the scene-graph project).
            let project = subject.project.unwrap_or(match subject.workstream {
                "C15" | "C19" => "projects/examples/material-studio",
                _ => "projects/examples/scene-graph-showcase",
            });
            let mut mgr = manager();
            dispatch(&mut mgr, "project_open", json!({"path": project}));
            let out = dispatch(&mut mgr, "asset_list", json!({}));
            let assets = out["assets"].as_array().expect("assets");
            let asset = assets
                .iter()
                .find(|a| a["exists"] == true && a["sha256"].is_string())
                .unwrap_or_else(|| {
                    panic!(
                        "{} no existing asset in {project}: {out}",
                        subject.workstream
                    )
                });
            let path = asset["path"].as_str().expect("asset path").to_string();
            let bytes = std::fs::read(repo_root().join(project).join(&path))
                .unwrap_or_else(|e| panic!("{} read asset {path}: {e}", subject.workstream));
            // Inventory hash/size verified against real bytes.
            assert_eq!(sha256_hex(&bytes), asset["sha256"].as_str().expect("sha"));
            assert_eq!(
                bytes.len() as u64,
                asset["size_bytes"].as_u64().expect("size")
            );
            records.push(AssetRecord {
                workstream: subject.workstream,
                subject_sha256: subject.hash(),
                asset_path: path,
                asset_sha256: asset["sha256"].as_str().expect("sha").to_string(),
                size_bytes: bytes.len() as u64,
            });
        }
        assert_eq!(records.len(), 20);
        for record in &records {
            let found = relink(&records, &record.asset_sha256).expect("relink by hash");
            assert_eq!(found.asset_sha256, record.asset_sha256);
        }
        assert!(
            relink(&records, &"0".repeat(64)).is_none(),
            "unknown hash no relink"
        );
    }

    #[test]
    fn d44_privacy_minimize_redact_retention_per_workstream() {
        for subject in subjects() {
            let summary = minimized_summary(subject);
            let text = summary.to_string();
            assert_eq!(summary["sha256"], subject.hash());
            // No string leaf value leaks into the summary.
            for (key, value) in &subject.entries {
                if !subject.numeric.contains_key(key) && value.len() > 12 && key != "command" {
                    assert!(
                        !text.contains(value.trim_matches('"')),
                        "{} summary leaks {key}={value}",
                        subject.workstream
                    );
                }
            }
            let redacted = redact(subject);
            assert!(
                redacted.contains("redacted:"),
                "{} redaction",
                subject.workstream
            );
            for (key, value) in &subject.entries {
                if subject.numeric.contains_key(key) {
                    assert!(
                        redacted.contains(&format!("{key}={value}")),
                        "{} numeric kept",
                        subject.workstream
                    );
                }
            }
            assert!(!retention_expired(30, 30));
            assert!(retention_expired(31, 30));
        }
    }

    #[test]
    fn d48_acceptance_scenario_per_workstream() {
        // End-to-end on real state: export -> import -> cache
        // -> journal edit/undo -> metrics; final hash must be
        // the original subject hash.
        for subject in subjects() {
            let (manifest, _losses) = export_manifest(subject);
            let (_ws, entries) = import_manifest(&manifest).expect("import");
            assert_eq!(
                sha256_hex(canonical_entries(&entries).as_bytes()),
                subject.hash()
            );

            let mut cache = StateCache::new(1);
            cache.put(subject);
            assert_eq!(
                cache.get(&subject.hash()).as_deref(),
                Some(subject.canonical().as_str())
            );

            let mut journal = Journal::new(subject.canonical());
            let mut edited = subject.entries.clone();
            edited.insert("adopt.acceptance".to_string(), "true".to_string());
            journal.push(canonical_entries(&edited));
            assert_eq!(journal.undo(), Some(subject.canonical().as_str()));
            assert_eq!(sha256_hex(journal.current().as_bytes()), subject.hash());
            assert!(!metrics(subject).is_empty());
            assert!(status_line(subject, true).contains("ok"));
        }
    }

    #[test]
    fn d27_tutorial_steps_execute_per_workstream() {
        // The tutorial in docs/mega/adopt-c-wave3.md: open the
        // shipped example, run the workstream command, verify
        // the typed result. Executed here exactly as written.
        for case in crate::adopt_c_surfaces::SURFACE_CASES {
            let mut mgr = manager();
            if let Some(project) = case.project {
                dispatch(&mut mgr, "project_open", json!({"path": project}));
            }
            let out = dispatch(&mut mgr, case.command, (case.args)());
            (case.check)(&out);
        }
    }

    #[test]
    fn d28_shipped_presets_and_templates() {
        let mut mgr = manager();
        // C01 scene graph: dialogue-scene template validates.
        let out = dispatch(
            &mut mgr,
            "template_validate",
            json!({"template_id": "dialogue-scene"}),
        );
        assert_eq!(out["id"], "dialogue-scene", "C01 D28 template");
        // C18 text/overlays: bangla-lesson template + variables.
        let out = dispatch(
            &mut mgr,
            "template_validate",
            json!({"template_id": "bangla-lesson"}),
        );
        assert_eq!(out["id"], "bangla-lesson", "C18 D28 template");
        // C20 verification: whole shipped catalog validates.
        let out = dispatch(&mut mgr, "template_validate", json!({}));
        assert_eq!(out["valid"], true, "C20 D28 catalog");
        assert_eq!(out["templates"].as_array().expect("templates").len(), 6);
        // C19 perf: shipped named device profiles (budget data).
        let out = dispatch(&mut mgr, "perf_profiles_inspect", json!({}));
        assert!(
            !out["report"]["profiles"]
                .as_array()
                .expect("profiles")
                .is_empty(),
            "C19 D28"
        );

        dispatch(
            &mut mgr,
            "project_open",
            json!({"path": "projects/examples/material-studio"}),
        );
        // C04 materials: nine shipped preset definitions.
        let out = dispatch(&mut mgr, "material_presets", json!({}));
        let presets = out["presets"].as_array().expect("presets");
        assert_eq!(presets.len(), 9, "C04 D28 presets");
        assert!(presets
            .iter()
            .any(|p| p["name"] == "metal" && p["material"].is_object()));
        // C11 render graph: shipped pass-output preset names.
        let passes = out["pass_outputs"].as_array().expect("pass outputs");
        assert!(passes.len() >= 3, "C11 D28 pass presets: {passes:?}");
        // C14 post: shipped debug-view preset names.
        let views = out["debug_views"].as_array().expect("debug views");
        assert!(views.len() >= 3, "C14 D28 debug views: {views:?}");
        // C06 lighting: golden-hour preset applied.
        let out = dispatch(
            &mut mgr,
            "lighting_preset_apply",
            json!({"lighting": "golden-hour"}),
        );
        assert_eq!(out["dirty"], true, "C06 D28 lighting preset");
        // C17 environment: daylight environment preset applied.
        let out = dispatch(
            &mut mgr,
            "lighting_preset_apply",
            json!({"environment": "daylight", "intensity": 1.15, "show_background": true}),
        );
        assert_eq!(out["dirty"], true, "C17 D28 environment preset");

        // C08 cameras: product framing preset changes the fit.
        dispatch(
            &mut mgr,
            "project_open",
            json!({"path": "projects/examples/scene-graph-showcase"}),
        );
        let plain = dispatch(&mut mgr, "viewport_frame", json!({"uids": ["orb"]}));
        let preset = dispatch(
            &mut mgr,
            "viewport_frame",
            json!({"uids": ["orb"], "preset": "product"}),
        );
        assert_eq!(preset["preset"], "product", "C08 D28 framing preset");
        assert!(
            plain["camera"]["distance"] != preset["camera"]["distance"]
                || plain["camera"]["fov_deg"] != preset["camera"]["fov_deg"],
            "C08 preset must change fit: {plain} vs {preset}"
        );
    }

    #[test]
    fn d41_subtitle_lint_hook_c18() {
        // Temp workspace: copied fox project + shipped plugin.
        let root = std::env::temp_dir().join(format!("adopt-c-wave3-d41-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let project_dir = root.join("fox");
        std::fs::create_dir_all(&project_dir).expect("project dir");
        std::fs::copy(
            repo_root().join("projects/examples/fox-dialogue/project.ron"),
            project_dir.join("project.ron"),
        )
        .expect("copy project");
        let plugin_dir = root.join("plugins/subtitle-lint");
        std::fs::create_dir_all(&plugin_dir).expect("plugin dir");
        for file in ["plugin.json", "subtitle_lint.py"] {
            std::fs::copy(
                repo_root().join("plugins/subtitle-lint").join(file),
                plugin_dir.join(file),
            )
            .expect("copy plugin");
        }
        let mut config = crate::SessionConfig::new(root.clone());
        config.force_fallback_adapter = true;
        let mut mgr = crate::SessionManager::new(config).expect("manager");
        dispatch(&mut mgr, "project_open", json!({"path": "fox"}));
        let lenient = dispatch(
            &mut mgr,
            "plugin_run",
            json!({"id": "subtitle-lint", "args": {"max_chars": 10000, "max_chars_per_second": 10000.0}}),
        );
        assert_eq!(lenient["result"]["ok"], true, "C18 D41 lenient lint passes");
        let strict = dispatch(
            &mut mgr,
            "plugin_run",
            json!({"id": "subtitle-lint", "args": {"max_chars": 5}}),
        );
        assert!(
            strict["result"]["cues_checked"].as_u64().unwrap_or(0) >= 4,
            "C18 real cues"
        );
        assert_eq!(strict["result"]["ok"], false, "C18 D41 strict lint fails");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn d45_registry_pins_compatible() {
        assert_eq!(D45_PINS_C.len(), 20);
        let problems = crate::adopt_a_surfaces::registry_compat_problems(D45_PINS_C);
        assert!(problems.is_empty(), "D45 pin drift: {problems:?}");
        // Negative control: a drifted pin is reported.
        let mut drifted = D45_PINS_C[0].commands.to_vec();
        drifted[0].category = "drifted";
        let drifted_pin = [RegistryPin {
            workstream: "C01",
            rm: "RM-4045",
            commands: Box::leak(drifted.into_boxed_slice()),
        }];
        assert!(
            !crate::adopt_a_surfaces::registry_compat_problems(&drifted_pin).is_empty(),
            "drifted pin must be reported"
        );
    }

    #[test]
    fn d12_measured_software_samples_shape() {
        // 16 workstreams (C09/C10 prior-counted Phase G;
        // C19/C20 hardware-blocked). Samples are measured in
        // this run and judged by the shipped write_c judge;
        // Pass is NOT asserted here (runner load must not
        // flake the gate — Phase G shape). Counting requires
        // the archived CI bench report to show Pass with real
        // provenance (RM_BENCH_CPU + GITHUB_SHA).
        let mut judged = 0;
        for subject in subjects()
            .iter()
            .filter(|s| !matches!(s.workstream, "C09" | "C10" | "C19" | "C20"))
        {
            let samples = measure_subject(subject, 5, 60);
            assert_eq!(samples.len(), 60);
            assert!(samples.iter().all(|s| s.is_finite() && *s >= 0.0));
            let provenance = bench_provenance(subject);
            assert!(provenance.starts_with("software "), "{provenance}");
            let report = rm_render::write_c_runtime::write_c_judge_perf(
                subject.workstream,
                &samples,
                rm_render::write_c_runtime::WriteCSampleKind::Software,
                &provenance,
            )
            .expect("judge report");
            eprintln!(
                "adopt-c-wave3-bench ws={} verdict={:?} p95_ms={:.3} budget_ms={} samples={} {}",
                subject.workstream,
                report.verdict,
                report.p95_ms,
                report.budget_ms,
                report.samples,
                provenance
            );
            assert!(
                !matches!(
                    report.verdict,
                    rm_render::write_c_runtime::WriteCPerfVerdict::NotCountable(_)
                ),
                "{} bench not countable shape: {:?}",
                subject.workstream,
                report.verdict
            );
            judged += 1;
        }
        assert_eq!(judged, 16, "D12 x16 software workstreams");
        // Hardware legs reject software samples in code.
        for ws in ["C19", "C20"] {
            let report = rm_render::write_c_runtime::write_c_judge_perf(
                ws,
                &[1.0; 60],
                rm_render::write_c_runtime::WriteCSampleKind::Software,
                "software test",
            )
            .expect("judge");
            assert!(
                matches!(
                    report.verdict,
                    rm_render::write_c_runtime::WriteCPerfVerdict::NotCountable(_)
                ),
                "{ws} software must be rejected"
            );
        }
    }

    #[test]
    fn counted_ids_partition_against_in_scope_pool() {
        let mut pool: BTreeSet<String> = BTreeSet::new();
        for ws in 1..=20u32 {
            for dim in [
                8u32, 12, 13, 14, 16, 17, 18, 19, 27, 28, 31, 33, 37, 38, 39, 40, 41, 43, 44, 45,
                46, 48,
            ] {
                pool.insert(format!("RM-{}", 4000 + (ws - 1) * 50 + dim));
            }
        }
        assert_eq!(pool.len(), 440, "in-scope pool");
        let counted: BTreeSet<&str> = COUNTED_IDS_C3.iter().copied().collect();
        assert_eq!(counted.len(), COUNTED_IDS_C3.len(), "counted distinct");
        assert_eq!(counted.len(), 262, "262 counted (D12 x16 conditional)");
        let zeroed: BTreeSet<&str> = ZEROED_C3.iter().map(|(id, _)| *id).collect();
        assert_eq!(zeroed.len(), ZEROED_C3.len(), "zeroed distinct");
        assert_eq!(zeroed.len(), 178, "178 zeroed");
        for id in counted.iter().chain(zeroed.iter()) {
            assert!(pool.contains(*id), "{id} outside in-scope pool");
        }
        assert!(counted.is_disjoint(&zeroed));
        assert_eq!(
            counted.len() + zeroed.len(),
            pool.len(),
            "partition exhaustive"
        );
        for (id, reason) in ZEROED_C3 {
            assert!(!reason.is_empty(), "{id} zeroed without reason");
        }
    }
}
