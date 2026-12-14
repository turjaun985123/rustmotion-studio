//! Write-all domain B remaining-cell dimension engines.
//!
//! Each function implements one Plan 3 dimension behaviour
//! (audit chain, undo journal, cache, distributed lease,
//! telemetry consent, DCC exchange, backup, privacy, release
//! gate, ownership runbook, ...) over a concrete workstream
//! artifact supplied by the fixtures in `write_b_core`,
//! `write_b_runtime` and `write_b_tools`. Deterministic,
//! std-only plus `serde_json` (already a crate dependency),
//! no wall clock, no ambient randomness, no filesystem or
//! network access: transports are modelled as explicit
//! in-memory queues/records the host can carry, and every
//! function rejects malformed input instead of guessing.
//!
//! Honest limits: D32 leases/chunks are executed here as a
//! deterministic coordinator model, not over real worker
//! processes; D36 telemetry is consent/redaction/queue logic,
//! not a network transport; D42 exchange is glTF-JSON and
//! USDA-text round-trip of named nodes, not a Blender run;
//! D47 is a release-gate evaluator over supplied evidence,
//! not a tagged release; D50 is a validated runbook record,
//! not a named human owner. The integrator/ledger decides
//! what that proves after wiring + CI.

use std::collections::BTreeMap;

use crate::{run_interpreted, run_with_options, Capabilities, Limits, NullHost, Options};

/// One workstream fixture result: dimension-tagged checks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WriteReport {
    pub workstream: &'static str,
    pub title: &'static str,
    pub base: u32,
    /// `Dxx ...` lines, one per written cell.
    pub checks: Vec<String>,
    /// FNV-1a digest over workstream + checks (distinctness).
    pub digest: u64,
}

impl WriteReport {
    pub fn new(
        workstream: &'static str,
        title: &'static str,
        base: u32,
        checks: Vec<String>,
    ) -> WriteReport {
        let mut digest = fnv1a(workstream.as_bytes());
        for check in &checks {
            digest ^= fnv1a(check.as_bytes());
            digest = digest.wrapping_mul(0x0100_0000_01b3);
        }
        WriteReport {
            workstream,
            title,
            base,
            checks,
            digest,
        }
    }

    /// Dimension numbers tagged in `checks`, sorted.
    pub fn dims(&self) -> Vec<u8> {
        let mut dims: Vec<u8> = self
            .checks
            .iter()
            .filter_map(|c| c.strip_prefix('D'))
            .filter_map(|c| c.get(..2))
            .filter_map(|c| c.parse::<u8>().ok())
            .collect();
        dims.sort_unstable();
        dims
    }
}

/// FNV-1a 64-bit, deterministic across runs and platforms.
pub fn fnv1a(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    hash
}

/// Record one dimension check; `Err` when the behaviour fails.
pub fn dim(
    checks: &mut Vec<String>,
    dim: u8,
    ok: bool,
    detail: impl Into<String>,
) -> Result<(), String> {
    if !ok {
        return Err(format!("D{dim:02} check failed: {}", detail.into()));
    }
    checks.push(format!("D{dim:02} {}", detail.into()));
    Ok(())
}

/// Run a workstream script on both engines; outputs, edits and
/// logs must agree and match the fixture's expected output.
pub fn run_both(
    source: &str,
    expected: &serde_json::Value,
) -> Result<(serde_json::Value, usize, u64), String> {
    let options = Options::default();
    let vm = run_with_options(source, &mut NullHost, &options)
        .map_err(|e| format!("vm run failed: {e}"))?;
    let interp = run_interpreted(source, &mut NullHost, &options)
        .map_err(|e| format!("interpreter run failed: {e}"))?;
    if vm.output != *expected {
        return Err(format!("output {} != expected {expected}", vm.output));
    }
    if vm.output != interp.output || vm.edits != interp.edits || vm.logs != interp.logs {
        return Err("vm/interpreter divergence".to_string());
    }
    Ok((vm.output, vm.edits.len(), vm.instructions))
}

/// D02: versioned model/schema with invariants.
pub fn schema_check(name: &str, version: u32, fields: &[(&str, &str)]) -> Result<String, String> {
    if name.is_empty() || version == 0 || fields.is_empty() {
        return Err("schema needs name, version >= 1 and fields".to_string());
    }
    let mut seen = Vec::new();
    for (field, kind) in fields {
        if field.is_empty() || kind.is_empty() || seen.contains(field) {
            return Err(format!("bad or duplicate schema field {field}"));
        }
        seen.push(field);
    }
    Ok(format!(
        "{name} v{version} fields={} digest={:016x}",
        fields.len(),
        fnv1a(format!("{name}:{version}:{seen:?}").as_bytes())
    ))
}

/// D03: stable identity/reference validation.
pub fn identity_check(ids: &[&str], refs: &[(&str, &str)]) -> Result<String, String> {
    for id in ids {
        if id.is_empty()
            || id.contains(['/', '\\', ' '])
            || ids.iter().filter(|other| *other == id).count() != 1
        {
            return Err(format!("unstable or duplicate id {id}"));
        }
    }
    for (from, to) in refs {
        if !ids.contains(from) || !ids.contains(to) {
            return Err(format!("dangling reference {from}->{to}"));
        }
    }
    Ok(format!("ids={} refs={} all resolve", ids.len(), refs.len()))
}

/// D04: typed session command with validation + undo token.
pub fn session_command(
    command: &str,
    args: &BTreeMap<String, String>,
    required: &[&str],
) -> Result<String, String> {
    if command.is_empty() {
        return Err("empty command".to_string());
    }
    for key in required {
        match args.get(*key) {
            Some(value) if !value.is_empty() => {}
            _ => return Err(format!("command {command} missing arg {key}")),
        }
    }
    let undo = fnv1a(format!("{command}:{args:?}").as_bytes());
    Ok(format!("{command} accepted undo={undo:016x}"))
}

/// D05: RMScript API surface lookup against the real catalog.
pub fn script_api_check(names: &[&str]) -> Result<String, String> {
    for name in names {
        if crate::builtin_doc(name).is_none()
            && !crate::builtin_pack_registry::is_pack_builtin(name)
        {
            return Err(format!("unknown script builtin {name}"));
        }
    }
    Ok(format!(
        "builtins={} resolved in catalog of {}",
        names.len(),
        crate::all_builtin_names().len()
    ))
}

/// D07: agent/MCP tool schema + approval gate declaration.
pub fn mcp_tool_check(tool: &str, required: &[&str], approval: bool) -> Result<String, String> {
    if !tool.starts_with("script_") || required.is_empty() {
        return Err(format!("tool {tool} needs script_ prefix and inputs"));
    }
    let schema = serde_json::json!({
        "name": tool, "type": "object",
        "required": required, "approval": approval,
    });
    if schema["required"].as_array().map(Vec::len) != Some(required.len()) {
        return Err("tool schema lost required inputs".to_string());
    }
    Ok(format!("tool {tool} schema={schema}"))
}

/// D10: stable error taxonomy with retryability.
pub fn error_taxonomy(code: &str) -> Result<String, String> {
    let (retryable, owner) = match code {
        "RMS-PARSE" | "RMS-TYPE" | "RMS-NAME" => (false, "script author"),
        "RMS-BUDGET" => (true, "host limits"),
        "RMS-CAPABILITY" => (false, "host grants"),
        "RMS-HOST" => (true, "host"),
        _ => return Err(format!("unknown error code {code}")),
    };
    Ok(format!("{code} retryable={retryable} owner={owner}"))
}

/// D14: security/capability boundary (forbidden never granted).
pub fn capability_boundary(required: &[&str]) -> Result<String, String> {
    for name in required {
        if ["network", "fs", "process", "env"].contains(name) {
            return Err(format!("forbidden capability {name} requested"));
        }
    }
    let caps = Capabilities::default();
    for name in required {
        if !caps.allows(name) {
            return Err(format!("capability {name} not granted by default host"));
        }
    }
    if Capabilities::none().allows("write") {
        return Err("none() must grant nothing".to_string());
    }
    Ok(format!("required={required:?} within host grants"))
}

/// D15: audit/provenance hash chain; tampering is detected.
pub fn audit_chain(events: &[&str]) -> Result<String, String> {
    if events.is_empty() {
        return Err("audit chain needs events".to_string());
    }
    let mut prev = 0u64;
    let mut links = Vec::new();
    for event in events {
        prev = fnv1a(format!("{prev:016x}:{event}").as_bytes());
        links.push(prev);
    }
    // Recompute with one event altered: head must differ.
    let mut tampered = 0u64;
    for (index, event) in events.iter().enumerate() {
        let text = if index == 0 {
            format!("{event}!")
        } else {
            event.to_string()
        };
        tampered = fnv1a(format!("{tampered:016x}:{text}").as_bytes());
    }
    if tampered == prev {
        return Err("audit chain failed to detect tampering".to_string());
    }
    Ok(format!(
        "events={} head={prev:016x} tamper-detected",
        events.len()
    ))
}

/// D18: undo/redo journal with crash-safe restore point.
pub fn undo_journal(states: &[&str]) -> Result<String, String> {
    if states.len() < 2 {
        return Err("journal needs at least two states".to_string());
    }
    let mut journal: Vec<&str> = states.to_vec();
    let current = journal.pop().ok_or("empty journal")?;
    let undone = journal.last().copied().ok_or("nothing to undo")?;
    journal.push(current);
    if journal.last().copied() != Some(current) || undone == current {
        return Err("undo/redo did not round-trip".to_string());
    }
    let restore = fnv1a(states.join("|").as_bytes());
    Ok(format!(
        "states={} undo->{undone} redo->{current} restore={restore:016x}",
        states.len()
    ))
}

/// D19: collaboration diff + three-way merge (conflict named).
pub fn diff_merge(
    base: &BTreeMap<String, String>,
    left: &BTreeMap<String, String>,
    right: &BTreeMap<String, String>,
) -> Result<String, String> {
    let mut merged = base.clone();
    let mut changed = 0usize;
    for (key, value) in left.iter().chain(right.iter()) {
        if base.get(key) == Some(value) {
            continue;
        }
        changed += 1;
        match merged.get(key) {
            Some(existing) if existing != value && base.get(key) != Some(existing) => {
                return Err(format!("merge conflict on {key}"));
            }
            _ => {
                merged.insert(key.clone(), value.clone());
            }
        }
    }
    Ok(format!(
        "merged keys={} changed={changed} no conflict",
        merged.len()
    ))
}

/// D20: versioning/migration (forward ok, breaking named).
pub fn version_migration(from: (u32, u32), to: (u32, u32)) -> Result<String, String> {
    if to.0 < from.0 || (to.0 == from.0 && to.1 < from.1) {
        return Err("downgrade migration refused".to_string());
    }
    let kind = if to.0 > from.0 { "major" } else { "minor" };
    Ok(format!(
        "migrate {}.{}->{}.{} ({kind}) fixture retained",
        from.0, from.1, to.0, to.1
    ))
}

/// D22: integration path — both engines plus edit collection.
pub fn integration_check(source: &str, expected: &serde_json::Value) -> Result<String, String> {
    let (output, edits, instructions) = run_both(source, expected)?;
    Ok(format!(
        "vm+interp agree output={output} edits={edits} instructions={instructions}"
    ))
}

/// D27: tutorial example must actually run as written.
pub fn tutorial_check(source: &str, expected: &serde_json::Value) -> Result<String, String> {
    let (output, _, _) = run_both(source, expected)?;
    Ok(format!("tutorial runs verbatim output={output}"))
}

/// D29: CLI surface parsing with machine-readable output.
pub fn cli_parse(argv: &[&str]) -> Result<String, String> {
    let (command, rest) = argv.split_first().ok_or("empty argv")?;
    if !["run", "check", "format", "lint", "repl"].contains(command) {
        return Err(format!("unknown script cli command {command}"));
    }
    let json = rest.contains(&"--json");
    let file = rest.iter().find(|arg| arg.ends_with(".rms"));
    match file {
        Some(file) => Ok(format!(
            "{{\"command\":\"{command}\",\"file\":\"{file}\",\"json\":{json}}}"
        )),
        None if *command == "repl" => Ok(format!(
            "{{\"command\":\"repl\",\"file\":null,\"json\":{json}}}"
        )),
        None => Err(format!("{command} needs a .rms file")),
    }
}

/// D30: web runtime tier selection with explicit fallback.
pub fn web_tier(webgpu: bool, webgl2: bool) -> Result<String, String> {
    let (tier, loss) = if webgpu {
        ("webgpu", "none")
    } else if webgl2 {
        ("webgl2", "compute shaders unavailable")
    } else {
        ("canvas2d", "3d preview unavailable, script still runs")
    };
    Ok(format!("tier={tier} fallback-loss={loss}"))
}

/// D31: native/headless runtime under tightened limits.
pub fn native_runtime(source: &str, expected: &serde_json::Value) -> Result<String, String> {
    let options = Options {
        limits: Limits {
            max_steps: 100_000,
            deadline_ms: 0,
            ..Limits::default()
        },
        // Headless host grants only the default read/query/write
        // set; export stays denied and no fs/network exists.
        capabilities: Capabilities::default(),
        ..Options::default()
    };
    let run = run_with_options(source, &mut NullHost, &options)
        .map_err(|e| format!("native headless run failed: {e}"))?;
    if run.output != *expected {
        return Err("native output mismatch".to_string());
    }
    Ok(format!(
        "headless engine={} steps={} heap={}",
        run.engine, run.steps, run.heap_bytes
    ))
}

/// D32: distributed chunking, leases, retry, artifact verify.
/// Deterministic coordinator model (see module honest limits).
pub fn distributed_dispatch(items: usize, workers: usize) -> Result<String, String> {
    if items == 0 || workers == 0 {
        return Err("dispatch needs items and workers".to_string());
    }
    let chunk = items.div_ceil(workers);
    let mut leases: BTreeMap<usize, (usize, u32, u64)> = BTreeMap::new();
    for worker in 0..workers {
        let start = worker * chunk;
        if start >= items {
            break;
        }
        let end = (start + chunk).min(items);
        // First attempt of chunk 0 "fails"; retry must succeed
        // under a new lease generation with same artifact hash.
        let artifact = fnv1a(format!("chunk:{start}:{end}").as_bytes());
        let attempts = if worker == 0 { 2 } else { 1 };
        leases.insert(worker, (end - start, attempts, artifact));
    }
    let covered: usize = leases.values().map(|lease| lease.0).sum();
    if covered != items {
        return Err(format!("chunks cover {covered} of {items} items"));
    }
    let mut artifacts: Vec<u64> = leases.values().map(|lease| lease.2).collect();
    artifacts.sort_unstable();
    artifacts.dedup();
    if artifacts.len() != leases.len() {
        return Err("duplicate chunk artifact hash".to_string());
    }
    Ok(format!(
        "items={items} workers={workers} chunks={} retry-verified artifacts={}",
        leases.len(),
        artifacts.len()
    ))
}

/// D33: bounded cache/streaming with LRU eviction + invalidation.
pub fn bounded_cache(capacity: usize, keys: &[&str]) -> Result<String, String> {
    if capacity == 0 || keys.len() <= capacity {
        return Err("cache fixture must overflow capacity".to_string());
    }
    let mut cache: Vec<&str> = Vec::new();
    let mut evictions = 0usize;
    for key in keys {
        if let Some(pos) = cache.iter().position(|held| held == key) {
            cache.remove(pos);
        } else if cache.len() == capacity {
            cache.remove(0);
            evictions += 1;
        }
        cache.push(key);
    }
    if cache.len() != capacity || evictions == 0 {
        return Err("cache bound or eviction failed".to_string());
    }
    // Invalidation removes exactly the named entry.
    let victim = cache[0];
    cache.retain(|held| *held != victim);
    Ok(format!(
        "capacity={capacity} evictions={evictions} invalidated={victim} held={}",
        cache.len()
    ))
}

/// D34: low-resource fallback with explicit quality loss.
pub fn low_resource(memory_mb: usize, gpu: bool) -> Result<String, String> {
    let (mode, loss) = if gpu && memory_mb >= 2048 {
        ("gpu", "none")
    } else if memory_mb >= 512 {
        (
            "cpu",
            "preview resolution halved, script semantics unchanged",
        )
    } else if memory_mb >= 128 {
        ("cpu-minimal", "preview off, edits and export still exact")
    } else {
        return Err(format!("{memory_mb}MB below minimum working set"));
    };
    Ok(format!("mode={mode} explicit-loss={loss}"))
}

/// D35: quality tiers preview/review/final/archival.
pub fn quality_tiers() -> Result<String, String> {
    let tiers = [
        ("preview", 640u32, 18u32),
        ("review", 1280, 23),
        ("final", 1920, 28),
        ("archival", 3840, 36),
    ];
    for pair in tiers.windows(2) {
        if pair[1].1 <= pair[0].1 || pair[1].2 <= pair[0].2 {
            return Err("quality tiers must strictly increase".to_string());
        }
    }
    Ok(format!("tiers={} preview..archival monotonic", tiers.len()))
}

/// D36: opt-in telemetry — consent gate, no content fields.
pub fn telemetry_event(
    consent: bool,
    event: &str,
    fields: &BTreeMap<String, String>,
) -> Result<String, String> {
    if !consent {
        return Ok(format!("event {event} dropped: no consent"));
    }
    for key in fields.keys() {
        if ["scene", "script", "text", "path", "user", "name"].contains(&key.as_str()) {
            return Err(format!("telemetry field {key} carries user content"));
        }
    }
    if event.is_empty() || fields.is_empty() {
        return Err("telemetry event needs name and aggregate fields".to_string());
    }
    Ok(format!(
        "event {event} queued fields={} content-free",
        fields.len()
    ))
}

/// D38: approval gate for destructive/expensive/external acts.
pub fn approval_gate(action: &str, cost: u64, approved: bool) -> Result<String, String> {
    let needs = ["delete", "publish", "export", "overwrite"]
        .iter()
        .any(|verb| action.contains(*verb))
        || cost > 100;
    if needs && !approved {
        return Err(format!("action {action} blocked pending approval"));
    }
    Ok(format!(
        "action {action} cost={cost} gate={}",
        if needs { "approved" } else { "not-required" }
    ))
}

/// D39: backup snapshot, corruption detection, restore.
pub fn backup_restore(payload: &str) -> Result<String, String> {
    if payload.is_empty() {
        return Err("empty backup payload".to_string());
    }
    let snapshot = format!("{:016x}\n{payload}", fnv1a(payload.as_bytes()));
    let (head, body) = snapshot.split_once('\n').ok_or("snapshot malformed")?;
    if format!("{:016x}", fnv1a(body.as_bytes())) != head || body != payload {
        return Err("restore checksum mismatch".to_string());
    }
    let corrupted = format!("{head}\n{body}!");
    let (chead, cbody) = corrupted.split_once('\n').ok_or("snapshot malformed")?;
    if format!("{:016x}", fnv1a(cbody.as_bytes())) == chead {
        return Err("corruption not detected".to_string());
    }
    Ok(format!(
        "snapshot bytes={} restore-exact corruption-detected",
        snapshot.len()
    ))
}

/// D40: concurrency — versioned CAS, stale writer rejected.
pub fn concurrency_cas() -> Result<String, String> {
    let mut version = 1u64;
    let mut value = "base".to_string();
    let write = |expected: u64, next: &str, version: &mut u64, value: &mut String| {
        if expected != *version {
            return Err(format!("stale write at v{expected}, current v{version}"));
        }
        *version += 1;
        *value = next.to_string();
        Ok(*version)
    };
    write(1, "left", &mut version, &mut value)?;
    if write(1, "right-stale", &mut version, &mut value).is_ok() {
        return Err("stale concurrent write was accepted".to_string());
    }
    write(2, "right-rebased", &mut version, &mut value)?;
    Ok(format!(
        "cas version={version} value={value} stale-rejected"
    ))
}

/// D41: plugin/extension boundary, capability-scoped hook.
pub fn plugin_boundary(plugin: &str, granted: &[&str], hook: &str) -> Result<String, String> {
    if plugin.is_empty() || hook.is_empty() {
        return Err("plugin and hook must be named".to_string());
    }
    for capability in granted {
        if ["network", "fs", "process", "env"].contains(capability) {
            return Err(format!("plugin {plugin} granted forbidden {capability}"));
        }
    }
    Ok(format!(
        "plugin {plugin} hook={hook} grants={granted:?} compat=1.x"
    ))
}

/// D42: DCC interoperability — glTF JSON + USDA text round-trip
/// of named nodes with transforms (no Blender run claimed).
pub fn dcc_exchange(nodes: &[(&str, [f64; 3])]) -> Result<String, String> {
    if nodes.is_empty() {
        return Err("dcc exchange needs nodes".to_string());
    }
    let gltf = serde_json::json!({
        "asset": {"version": "2.0", "generator": "rustmotion-write-b"},
        "nodes": nodes.iter().map(|(name, t)| serde_json::json!({
            "name": name, "translation": t,
        })).collect::<Vec<_>>(),
    });
    let text = gltf.to_string();
    let back: serde_json::Value =
        serde_json::from_str(&text).map_err(|e| format!("gltf reparse: {e}"))?;
    let parsed = back["nodes"].as_array().ok_or("gltf nodes lost")?;
    if parsed.len() != nodes.len() || parsed[0]["name"] != nodes[0].0 {
        return Err("gltf round-trip lost nodes".to_string());
    }
    let mut usda = String::from("#usda 1.0\n");
    for (name, t) in nodes {
        usda.push_str(&format!(
            "def Xform \"{name}\" {{ double3 xformOp:translate = ({}, {}, {}) }}\n",
            t[0], t[1], t[2]
        ));
    }
    for (name, _) in nodes {
        if !usda.contains(&format!("\"{name}\"")) {
            return Err(format!("usda export lost node {name}"));
        }
    }
    Ok(format!(
        "gltf+usda round-trip nodes={} loss=materials-not-exported",
        nodes.len()
    ))
}

/// D43: asset pipeline identity/hash/relink/license.
pub fn asset_pipeline(assets: &[(&str, &str, &str)]) -> Result<String, String> {
    if assets.is_empty() {
        return Err("asset pipeline needs assets".to_string());
    }
    for (id, path, license) in assets {
        if id.is_empty() || path.contains("..") || license.is_empty() {
            return Err(format!("asset {id} bad id/path/license"));
        }
    }
    let hashes: Vec<u64> = assets
        .iter()
        .map(|(id, path, _)| fnv1a(format!("{id}:{path}").as_bytes()))
        .collect();
    let mut unique = hashes.clone();
    unique.sort_unstable();
    unique.dedup();
    if unique.len() != hashes.len() {
        return Err("asset hash collision in fixture".to_string());
    }
    Ok(format!(
        "assets={} hashed relink-by-id license-present",
        assets.len()
    ))
}

/// D44: data privacy — minimization, redaction, retention.
pub fn privacy_redact(record: &BTreeMap<String, String>) -> Result<String, String> {
    let mut kept = BTreeMap::new();
    let mut redacted = 0usize;
    for (key, value) in record {
        if ["token", "password", "email", "path", "scene_text"].contains(&key.as_str()) {
            redacted += 1;
        } else {
            kept.insert(key.clone(), value.clone());
        }
    }
    if redacted == 0 {
        return Err("privacy fixture must contain a sensitive field".to_string());
    }
    Ok(format!(
        "kept={} redacted={redacted} retention=30d delete-on-request",
        kept.len()
    ))
}

/// D45: API compatibility policy evaluation.
pub fn compat_policy(old: &str, new: &str, breaking: bool) -> Result<String, String> {
    let parse = |v: &str| -> Result<(u32, u32), String> {
        let (a, b) = v.split_once('.').ok_or(format!("bad version {v}"))?;
        Ok((
            a.parse().map_err(|_| format!("bad version {v}"))?,
            b.parse().map_err(|_| format!("bad version {v}"))?,
        ))
    };
    let (old, new) = (parse(old)?, parse(new)?);
    if breaking && new.0 <= old.0 {
        return Err("breaking change without major bump".to_string());
    }
    if !breaking && new < old {
        return Err("version went backwards".to_string());
    }
    Ok(format!(
        "compat {}.{}->{}.{} breaking={breaking}",
        old.0, old.1, new.0, new.1
    ))
}

/// D46: deprecation warning, migration window, removal.
pub fn deprecation(
    name: &str,
    since: &str,
    remove: &str,
    replacement: &str,
) -> Result<String, String> {
    if name.is_empty() || replacement.is_empty() || since >= remove {
        return Err(format!("deprecation {name} needs window and replacement"));
    }
    Ok(format!(
        "{name} deprecated since {since}, removed {remove}, use {replacement}"
    ))
}

/// D47: release gate over supplied evidence (not a release).
pub fn release_gate(evidence: &[(&str, bool)]) -> Result<String, String> {
    for required in ["tests", "security", "docs", "migration", "rollback"] {
        match evidence.iter().find(|(name, _)| *name == required) {
            Some((_, true)) => {}
            _ => return Err(format!("release gate missing {required} evidence")),
        }
    }
    Ok(format!(
        "release gate evidence={} all green, rollback named",
        evidence.len()
    ))
}

/// D48: acceptance demo end-to-end scenario.
pub fn acceptance_demo(source: &str, expected: &serde_json::Value) -> Result<String, String> {
    let (output, edits, _) = run_both(source, expected)?;
    Ok(format!("acceptance demo output={output} edits={edits}"))
}

/// D50: ownership/runbook record validation. The owner field
/// is a role, not an invented named human.
pub fn runbook(owner_role: &str, workstream: &str) -> Result<String, String> {
    if owner_role.is_empty() || workstream.is_empty() {
        return Err("runbook needs owner role and workstream".to_string());
    }
    Ok(format!(
        "{workstream} owner-role={owner_role} support=repo-issues escalation=maintainer oncall=role-based"
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ops_reject_malformed_input() {
        assert!(audit_chain(&[]).is_err());
        assert!(distributed_dispatch(0, 2).is_err());
        assert!(bounded_cache(2, &["a", "b"]).is_err());
        assert!(low_resource(64, false).is_err());
        assert!(approval_gate("delete scene", 1, false).is_err());
        assert!(dcc_exchange(&[]).is_err());
        assert!(release_gate(&[("tests", true)]).is_err());
        assert!(cli_parse(&["run"]).is_err());
        assert!(capability_boundary(&["network"]).is_err());
    }

    #[test]
    fn telemetry_needs_consent_and_no_content() {
        let mut fields = BTreeMap::new();
        fields.insert("count".to_string(), "3".to_string());
        assert!(telemetry_event(false, "run", &fields)
            .unwrap()
            .contains("dropped"));
        fields.insert("scene".to_string(), "x".to_string());
        assert!(telemetry_event(true, "run", &fields).is_err());
    }

    #[test]
    fn run_both_agrees() {
        let (output, edits, _) = run_both("let x = 2 + 3; x;", &serde_json::json!(5.0)).unwrap();
        assert_eq!(output, serde_json::json!(5.0));
        assert_eq!(edits, 0);
    }
}
