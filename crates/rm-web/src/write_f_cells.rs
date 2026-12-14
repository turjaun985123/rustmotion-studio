//! Write-all domain F, part 6: remaining-cell catalog for
//! F01..F20 (RM-7001..8000). New file only, unwired;
//! integrator declares `pub mod write_f_cells;` beside the
//! other `write_f_*` modules.
//!
//! Accounting (from PROGRAM_STATUS.md through Phase G,
//! main `84f89c2`): counted for E+F are D01, D03, D06, D09,
//! D10, D11, D17, D21, D24, D26, D30, D34 (12 dims) and D02
//! partially (catalog-only schemas excluded). Remaining are
//! the 38 dims in [`REMAINING_DIMS`] (D02 partial included).
//! This catalog maps every remaining F cell to the concrete
//! symbol(s) written in this write-all slice plus the host
//! proof still owed before any counting. It claims and
//! counts **nothing**: write-only phase, unverified, no CI.
//! Generic-envelope claims were audited to zero in Phase G;
//! the proof here is the per-workstream logic in
//! `write_f_core/player/runtime/interact/media`, this file
//! is only the index that keeps the mapping auditable.

use std::collections::BTreeMap;

/// Dimensions already counted for domain F through Phase G.
pub const COUNTED_DIMS: &[&str] = &[
    "D01", "D03", "D06", "D09", "D10", "D11", "D17", "D21", "D24", "D26", "D30", "D34",
];

/// Dimensions still remaining for domain F (D02 is partial:
/// counted only where the schema was already a real symbol).
pub const REMAINING_DIMS: &[&str] = &[
    "D02", "D04", "D05", "D07", "D08", "D12", "D13", "D14", "D15", "D16", "D18", "D19", "D20",
    "D22", "D23", "D25", "D27", "D28", "D29", "D31", "D32", "D33", "D35", "D36", "D37", "D38",
    "D39", "D40", "D41", "D42", "D43", "D44", "D45", "D46", "D47", "D48", "D49", "D50",
];

/// Host proof still owed per remaining dimension, before an
/// integrator may count the cell. Code in this slice is the
/// producer/gate/model; these are the executions and human
/// verdicts that code alone cannot supply.
pub fn dim_host_proof(dim: &str) -> &'static str {
    match dim {
        "D02" => "schema structs wired and exercised in CI",
        "D04" => "command dispatched through live session/runtime registry",
        "D05" => "RMScript binding executed or explicitly none-with-reason",
        "D07" => "MCP tool schema + approval gate exercised",
        "D08" => "import/export round-trip fixture run with loss report",
        "D12" => "measured samples on real browser/device (user hardware)",
        "D13" => "cache/memory bound enforced on the real surface",
        "D14" => "capability/CSP enforcement in served page or host",
        "D15" => "provenance chain recorded from a real run",
        "D16" => "status snapshot emitted by the live surface",
        "D18" => "undo/recovery drill executed end to end",
        "D19" => "concurrent-edit transport + merge exercised",
        "D20" => "migration fixture from previous version executed",
        "D22" => "integration test over real session/renderer/browser path",
        "D23" => "golden produced and judged (image goldens: human verdict)",
        "D25" => "CI green on the exact wired commit",
        "D27" => "tutorial executed/click-tested by a new user path",
        "D28" => "preset/template shipped and loaded",
        "D29" => "CLI command run with machine-readable output",
        "D31" => "native/Tauri real-display verdict (user)",
        "D32" => "worker host execution with leases/retries/artifacts",
        "D33" => "real cache/CDN invalidation behaviour observed",
        "D35" => "quality-tier pixels judged per tier",
        "D36" => "opt-in telemetry transport exists and is exercised",
        "D37" => "cost estimate/cap enforced on a real job",
        "D38" => "approval gate exercised end to end",
        "D39" => "backup/restore drill executed",
        "D40" => "concurrent execution + stale-state rejection proven",
        "D41" => "example plugin hosted through the boundary",
        "D42" => "converter fixture + comparison render judged",
        "D43" => "asset identity/hash/relink/license pipeline executed",
        "D44" => "redaction/retention enforced on the real surface",
        "D45" => "compatibility test suite against previous version",
        "D46" => "deprecated surface exercised through migration window",
        "D47" => "release gate run for a tagged release",
        "D48" => "acceptance demo executed end to end",
        "D49" => "proof bundle produced from a green run",
        "D50" => "named person owner assigned by the human + runbook drill",
        _ => "unknown dimension",
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Workstream {
    pub id: &'static str,
    pub title: &'static str,
    pub base: u32,
    pub module: &'static str,
    /// Concrete symbols written in this slice for this WS.
    pub symbols: &'static [&'static str],
    /// D04 command/session surface name.
    pub command: &'static str,
    /// D05 RMScript surface (or explicit none-with-reason).
    pub script: &'static str,
    /// D07 agent/MCP tool name.
    pub agent_tool: &'static str,
    /// D27 tutorial entry point.
    pub tutorial: &'static str,
    /// D28 preset/template name.
    pub preset: &'static str,
    /// D29 CLI invocation shape.
    pub cli: &'static str,
    /// D31 native surface note.
    pub native: &'static str,
    /// D32 distributed/worker note.
    pub distributed: &'static str,
    /// D41 plugin boundary note.
    pub plugin: &'static str,
    /// D44 privacy class + retention.
    pub privacy: &'static str,
    /// D50 owner role (a role, not a named person) + runbook.
    pub owner_role: &'static str,
    pub runbook: &'static str,
    /// Workstream-specific host proof headline.
    pub host_proof: &'static str,
}

// Catalog row constructor: one argument per catalog field,
// mirroring the Workstream struct (precedent: pack_timeline).
#[allow(clippy::too_many_arguments)]
const fn ws(
    id: &'static str,
    title: &'static str,
    base: u32,
    module: &'static str,
    symbols: &'static [&'static str],
    command: &'static str,
    script: &'static str,
    agent_tool: &'static str,
    tutorial: &'static str,
    preset: &'static str,
    cli: &'static str,
    native: &'static str,
    distributed: &'static str,
    plugin: &'static str,
    privacy: &'static str,
    owner_role: &'static str,
    runbook: &'static str,
    host_proof: &'static str,
) -> Workstream {
    Workstream {
        id,
        title,
        base,
        module,
        symbols,
        command,
        script,
        agent_tool,
        tutorial,
        preset,
        cli,
        native,
        distributed,
        plugin,
        privacy,
        owner_role,
        runbook,
        host_proof,
    }
}

pub const WORKSTREAMS: &[Workstream] = &[
    ws(
        "F01", "WASM core", 7001, "write_f_core",
        &["validate_abi_plan", "MemoryGrowth", "validate_batch", "batch_replay_hash", "WasmBundleManifest", "abi_compatibility", "SessionJournal"],
        "web_abi_batch", "web.memory_budget()", "web_abi_check",
        "load core, run one command batch, replay it",
        "wasm-core-default", "rustmotion web check --json",
        "same evaluation core as native rm-core",
        "batch chunks replay on worker hosts",
        "plugins never call the raw ABI directly",
        "operational, no retention",
        "web-runtime", "ABI mismatch: check host/core versions, fall back to poster+captions, escalate to runtime owner",
        "wasm build + size report + browser load proof",
    ),
    ws(
        "F02", "WebGPU runtime", 7051, "write_f_core",
        &["DeviceLimits::negotiate", "pipeline_cache_key", "validate_bind_group", "SubmitFence", "device_lost_decision", "feature_fallback"],
        "web_gpu_limits", "web.gpu_limits()", "web_gpu_probe",
        "probe adapter, negotiate limits, render one frame",
        "webgpu-balanced", "rustmotion web gpu --json",
        "wgpu native shares limit negotiation",
        "pipeline cache keys shared across workers",
        "shader plugins declare features for fallback",
        "operational, no retention",
        "web-gpu", "device lost: recreate twice, then WebGL2 tier, never loop",
        "WebGPU pixels on a real adapter (unproven in CI)",
    ),
    ws(
        "F03", "WebGL2 fallback", 7101, "write_f_core",
        &["webgl2_extension_plan", "shader_transpile_losses", "texture_format_fallback", "context_restore_order", "draw_merge_plan"],
        "web_gl2_plan", "web.gl2_losses()", "web_gl2_report",
        "force WebGL2 tier, read the loss report",
        "webgl2-safe", "rustmotion web gl2 --json",
        "native GL path shares format fallback table",
        "fallback renders chunk identically on workers",
        "material plugins declare WebGL2 substitutes",
        "operational, no retention",
        "web-gpu", "context lost: restore resources in dependency order, else poster",
        "fallback comparison report on real browsers",
    ),
    ws(
        "F04", "JS/TS API", 7151, "write_f_core",
        &["SemVer::compatibility", "EventRegistry", "CancelToken", "normalize_options", "api_error", "F04_TUTORIAL_STEPS", "api_preset"],
        "web_api_call", "player.setParameter(name, value)", "web_api_reference",
        "F04_TUTORIAL_STEPS load/play/seek/parameter/dispose",
        "embed-minimal / editor-full / kiosk", "rustmotion web api --json",
        "Tauri bridge mirrors the same result envelope",
        "API calls batch to worker hosts with seq numbers",
        "framework adapters are the plugin boundary",
        "operational, no retention",
        "web-api", "unknown option: refuse with name, never ignore typos",
        "typed reference generation + package exports wiring",
    ),
    ws(
        "F05", "Embed/player", 7201, "write_f_player",
        &["EmbedHandshake", "Playlist", "select_caption_track", "presentation_plan", "ResumeStore"],
        "web_embed_handshake", "player.playlist.next()", "web_embed_check",
        "embed in a page, handshake, play with Bangla captions",
        "embed-minimal", "rustmotion web embed --json",
        "native player shares playlist/caption selection",
        "playlist state syncs via session, not workers",
        "embed plugins get view scope only",
        "project resume positions, 30d expiry",
        "web-player", "origin denied: reject handshake, log origin only",
        "embeddable demo in a real host page",
    ),
    ws(
        "F06", "Browser editor", 7251, "write_f_player",
        &["EditTransaction", "Selection", "snap_value", "paste_remap", "AutosaveJournal"],
        "web_editor_transact", "editor.transact(label, ops)", "web_editor_session",
        "open scene, rename node, undo, recover after reload",
        "editor-full", "rustmotion web editor --json",
        "Tauri editor shares transaction/diff model",
        "heavy edits route to native/worker hosts",
        "editor plugins transact through the same journal",
        "project content, autosave until saved",
        "web-editor", "conflict: rebase prompt, never silent overwrite",
        "browser editor acceptance flow",
    ),
    ws(
        "F07", "Asset delivery", 7301, "write_f_player",
        &["cache_decision", "range_resume_plan", "delivery_order", "prefetch_plan", "signed_url_state", "negotiate_encoding"],
        "web_asset_plan", "assets.prefetch(ids, budget)", "web_asset_delivery",
        "load a scene over throttled HTTP, resume a dropped asset",
        "delivery-critical-path", "rustmotion web assets --json",
        "native downloader shares resume/hash rules",
        "range chunks fetch in parallel from workers",
        "asset plugins declare hashes + licenses",
        "operational URLs redacted to origin",
        "web-delivery", "hash mismatch: restart asset, quarantine prefix",
        "HTTP integration suite + real CDN behaviour",
    ),
    ws(
        "F08", "Storage and caching", 7351, "write_f_player",
        &["eviction_plan", "storage_migration_plan", "wal_recovery", "quarantine_scan", "backup_manifest", "verify_backup"],
        "web_storage_plan", "storage.usage()", "web_storage_audit",
        "fill cache, evict derived first, restore a backup",
        "storage-opfs-first", "rustmotion web storage --json",
        "Tauri file storage is authoritative for projects",
        "worker caches share the eviction classes",
        "plugins get a namespaced store quota",
        "project 30d, operational 7d, derived evictable",
        "web-storage", "corruption: quarantine + refetch/restore, never delete silently",
        "OPFS/IndexedDB lifecycle tests in browser",
    ),
    ws(
        "F09", "Web workers", 7401, "write_f_runtime",
        &["WorkerPool", "TransferLedger", "worker_restart_decision"],
        "web_worker_submit", "workers.run(kind, payload)", "web_worker_status",
        "parse a scene in a worker, cancel a queued task",
        "worker-pool-auto", "rustmotion web workers --json",
        "native thread pool shares task kinds/priorities",
        "this is the distributed surface: leases via pool slots",
        "plugin tasks run worker-side with capability scope",
        "operational, payloads not retained",
        "web-workers", "stale heartbeat: restart with backoff, requeue task, then main-thread fallback",
        "worker host wiring + benchmark + failure tests",
    ),
    ws(
        "F10", "Mobile performance", 7451, "write_f_runtime",
        &["classify_device", "mobile_start_plan", "ThermalGovernor", "recognize_gesture", "safe_rect"],
        "web_mobile_plan", "web.device_class()", "web_mobile_probe",
        "open on a low-end phone profile, watch tier ceilings",
        "mobile-low / mobile-mid / mobile-high", "rustmotion web mobile --json",
        "native mobile shell shares thermal ladder",
        "workers capped by device class",
        "plugins declare mobile cost class",
        "operational probe, no retention",
        "web-mobile", "thermal serious: cap tier+fps, hysteresis before recovery",
        "real device matrix + thermal behaviour (user hardware)",
    ),
    ws(
        "F11", "Web accessibility", 7501, "write_f_runtime",
        &["next_focus", "Announcer", "shortcut_conflicts", "motion_policy", "scene_summary", "caption_contrast_ok"],
        "web_a11y_audit", "a11y.announce(message)", "web_a11y_check",
        "keyboard-only playback with captions and announcements",
        "a11y-dom-first", "rustmotion web a11y --json",
        "Tauri surface shares focus/announcer contracts",
        "none: accessibility is main-thread DOM",
        "plugins must register focusable items + labels",
        "none retained",
        "web-a11y", "focus lost: restore to player region, announce",
        "screen-reader audit in real DOM (user verdict)",
    ),
    ws(
        "F12", "Security and CSP", 7551, "write_f_runtime",
        &["origin_allowed", "parse_csp_violation", "GrantLedger", "sandbox_audit", "RateLimiter", "html_sink_allowed"],
        "web_security_audit", "security.grants()", "web_csp_check",
        "embed untrusted scene, watch capability refusals",
        "csp-player-baseline", "rustmotion web security --json",
        "Tauri CSP mirrors the same baseline",
        "worker messages origin-checked per grant",
        "plugins are capability-scoped, single-use for destructive",
        "operational violations, origin only, 30d",
        "web-security", "CSP violation spike: check deploy headers first, then scene source",
        "CSP enforced in served pages + capability suite in browser",
    ),
    ws(
        "F13", "Three.js migration", 7601, "write_f_interact",
        &["map_three_node", "map_three_material", "map_animation_track", "migration_summary", "convert_position"],
        "web_migrate_three", "migrate.fromThree(scene)", "web_migration_report",
        "convert the three-migration example, read loss report",
        "migration-report-first", "rustmotion web migrate --json",
        "native importer shares mapping tables",
        "conversion chunks per subtree on workers",
        "custom shader plugins need manual port, named",
        "project content only",
        "web-migration", "unsupported node: block clean claim, list for human judgement",
        "converter fixtures + comparison renders",
    ),
    ws(
        "F14", "Framework adapters", 7651, "write_f_interact",
        &["Adapter", "diff_props", "hydration_plan", "error_boundary_plan"],
        "web_adapter_lifecycle", "none: framework lifecycle, not RMScript",
        "web_adapter_check",
        "mount in React strict mode, unmount, check leaks",
        "adapter-react / adapter-vue / adapter-svelte",
        "rustmotion web adapters --json",
        "Tauri webview uses the same lifecycle",
        "adapter owns one worker pool per mount",
        "this workstream is the plugin boundary owner",
        "operational, no retention",
        "web-adapters", "dispose leak: released list must equal registered list",
        "React/Vue/Svelte test apps + teardown checks",
    ),
    ws(
        "F15", "Real-time interaction", 7701, "write_f_interact",
        &["LatencyBudget", "pick_box", "picking_host", "DragMachine", "FramePacer", "keyboard_pick_cycle"],
        "web_pick", "interaction.pick(x, y)", "web_interaction_probe",
        "pick, drag, and keyboard-cycle objects at 60fps",
        "interaction-default", "rustmotion web interact --json",
        "native viewport shares drag/pick semantics",
        "large-scene picking moves to workers by cost model",
        "input plugins register gestures with conflicts audit",
        "operational, no retention",
        "web-interaction", "latency over budget: name the stage, drop quality before input",
        "interaction acceptance scene at interactive rates",
    ),
    ws(
        "F16", "XR and WebXR", 7751, "write_f_interact",
        &["reference_space_chain", "validate_hand", "comfort_vignette", "boundary_state", "xr_frame_plan", "input_profile_actions", "xr_fallback_gaps"],
        "web_xr_plan", "xr.session()", "web_xr_probe",
        "enter XR if supported, else identical flat player",
        "xr-comfort-default", "rustmotion web xr --json",
        "native XR shares comfort/boundary policy",
        "pose prediction stays on device, never workers",
        "XR plugins declare fallback gaps",
        "operational, no pose retention",
        "web-xr", "boundary outside: hard pause, flat fallback offered",
        "WebXR prototype on real hardware (no device claim here)",
    ),
    ws(
        "F17", "Web audio/video", 7801, "write_f_media",
        &["choose_codecs", "AudioBusPlan", "caption_offset_estimate", "capture_plan", "MediaSessionState"],
        "web_av_plan", "audio.bus('dialogue').gain(v)", "web_av_check",
        "play dialogue scene, toggle Bangla captions, duck music",
        "av-dialogue-first", "rustmotion web av --json",
        "native audio graph shares bus/ducking model",
        "decode may run in workers, clock stays main thread",
        "audio plugins declare bus + ceiling",
        "project media, camera never retained",
        "web-av", "sync drift over 250ms: resync, announce in status",
        "codec matrix + camera capture + sync proof in browser",
    ),
    ws(
        "F18", "Live streaming", 7851, "write_f_media",
        &["StreamLatency", "jitter_buffer_ms", "abr_select", "stream_token_allows", "reconnect_decision", "stream_health_alerts"],
        "web_stream_plan", "stream.health()", "web_stream_status",
        "join a review stream, drop network, resume session",
        "stream-review-720p", "rustmotion web stream --json",
        "native review client shares token scopes",
        "stream workers relay chunks with leases",
        "stream plugins get view/comment scope only",
        "operational health, no content retention",
        "web-streaming", "bitrate collapse: drop rung immediately, alert named metric",
        "streaming transport prototype + latency report",
    ),
    ws(
        "F19", "Web testing and matrix", 7901, "write_f_media",
        &["matrix_coverage", "VisualDiff", "flake_verdict", "FixtureRegistry", "perf_regression_verdict", "percentile_ms"],
        "web_matrix_report", "none: test infrastructure, not RMScript",
        "web_matrix_check",
        "run the matrix, read missing/stale/failing separately",
        "matrix-required-desktop-mobile", "rustmotion web matrix --json",
        "native matrix shares fixture registry",
        "matrix shards run on worker hosts",
        "plugins add matrix targets, never remove required ones",
        "operational results, 30d",
        "web-testing", "flaky test: quarantine with history, never retry into green",
        "browser/device matrix execution + fuzz runs",
    ),
    ws(
        "F20", "Web deployment and observability", 7951, "write_f_media",
        &["deployment_cache_header", "precache_diff", "SloWindow", "rollout_decision", "validate_observability_event", "DeploymentProof"],
        "web_deploy_check", "none: deployment surface, not RMScript",
        "web_deploy_status",
        "deploy canary, watch error budget, roll back",
        "deploy-static-cdn", "rustmotion web deploy --json",
        "native release shares proof-bundle shape",
        "CDN/worker rollout stages share health gates",
        "plugins ship through the same canary stages",
        "operational allowlisted fields only",
        "web-deployment", "budget exhausted: freeze releases, canary only, rollback one step",
        "deployment runbook + dashboard + real SW registration",
    ),
];

pub fn workstream(id: &str) -> Option<&'static Workstream> {
    WORKSTREAMS.iter().find(|w| w.id == id)
}

/// Cell id for a workstream + dimension, e.g. F01/D04 = 7004.
pub fn cell_id(ws_id: &str, dim: &str) -> Option<u32> {
    let entry = workstream(ws_id)?;
    let number: u32 = dim.strip_prefix('D')?.parse().ok()?;
    if !(1..=50).contains(&number) {
        return None;
    }
    Some(entry.base + number - 1)
}

pub fn is_remaining(dim: &str) -> bool {
    REMAINING_DIMS.contains(&dim)
}

/// Every remaining F cell as (cell_id, ws, dim), ordered.
pub fn remaining_cells() -> Vec<(u32, &'static str, &'static str)> {
    let mut out = Vec::new();
    for entry in WORKSTREAMS {
        for dim in REMAINING_DIMS {
            if let Some(cell) = cell_id(entry.id, dim) {
                out.push((cell, entry.id, *dim));
            }
        }
    }
    out.sort_by_key(|(cell, _, _)| *cell);
    out
}

/// Audit the catalog itself: dimension accounting is exact
/// and disjoint, every workstream carries concrete symbols
/// and surfaces, cell ids stay inside RM-7001..8000.
pub fn audit_catalog() -> Vec<String> {
    let mut issues = Vec::new();
    if COUNTED_DIMS.len() + REMAINING_DIMS.len() != 50 {
        issues.push(format!(
            "dimension accounting {}+{} != 50",
            COUNTED_DIMS.len(),
            REMAINING_DIMS.len()
        ));
    }
    for dim in REMAINING_DIMS {
        if COUNTED_DIMS.contains(dim) {
            issues.push(format!("{dim} both counted and remaining"));
        }
        if dim_host_proof(dim) == "unknown dimension" {
            issues.push(format!("{dim} has no host-proof note"));
        }
    }
    if WORKSTREAMS.len() != 20 {
        issues.push(format!("workstreams {} != 20", WORKSTREAMS.len()));
    }
    for (i, entry) in WORKSTREAMS.iter().enumerate() {
        let expected_base = 7001 + i as u32 * 50;
        if entry.base != expected_base {
            issues.push(format!(
                "{} base {} != {expected_base}",
                entry.id, entry.base
            ));
        }
        if entry.symbols.len() < 3 {
            issues.push(format!("{} has too few concrete symbols", entry.id));
        }
        for (field, value) in [
            ("command", entry.command),
            ("script", entry.script),
            ("agent_tool", entry.agent_tool),
            ("tutorial", entry.tutorial),
            ("preset", entry.preset),
            ("cli", entry.cli),
            ("owner_role", entry.owner_role),
            ("runbook", entry.runbook),
            ("host_proof", entry.host_proof),
        ] {
            if value.is_empty() {
                issues.push(format!("{} missing {field}", entry.id));
            }
        }
    }
    let cells = remaining_cells();
    if cells.len() != 20 * REMAINING_DIMS.len() {
        issues.push(format!("remaining cells {} unexpected", cells.len()));
    }
    if cells
        .iter()
        .any(|(cell, _, _)| !(7001..=8000).contains(cell))
    {
        issues.push("cell id outside RM-7001..8000".to_string());
    }
    issues
}

/// D44 redaction for observability/status records leaving
/// the surface: allowlisted keys survive, everything else
/// is dropped and reported by name (never by value).
pub fn redact_record(
    record: &BTreeMap<String, String>,
    allowlist: &[&str],
) -> (BTreeMap<String, String>, Vec<String>) {
    let mut kept = BTreeMap::new();
    let mut dropped = Vec::new();
    for (key, value) in record {
        if allowlist.contains(&key.as_str()) {
            kept.insert(key.clone(), value.clone());
        } else {
            dropped.push(key.clone());
        }
    }
    (kept, dropped)
}

/// D15/D16 status snapshot over the catalog: counts by
/// module, deterministic ordering, agent-readable.
pub fn catalog_status() -> BTreeMap<String, u32> {
    let mut status = BTreeMap::new();
    status.insert("workstreams".to_string(), WORKSTREAMS.len() as u32);
    status.insert("remaining_dims".to_string(), REMAINING_DIMS.len() as u32);
    status.insert(
        "remaining_cells".to_string(),
        remaining_cells().len() as u32,
    );
    for entry in WORKSTREAMS {
        *status
            .entry(format!("module:{}", entry.module))
            .or_insert(0) += 1;
    }
    status
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dimension_accounting_is_exact() {
        assert_eq!(COUNTED_DIMS.len(), 12);
        assert_eq!(REMAINING_DIMS.len(), 38);
        assert!(audit_catalog().is_empty(), "{:?}", audit_catalog());
    }

    #[test]
    fn cell_ids_match_plan_ranges() {
        assert_eq!(cell_id("F01", "D01"), Some(7001));
        assert_eq!(cell_id("F01", "D50"), Some(7050));
        assert_eq!(cell_id("F20", "D50"), Some(8000));
        assert_eq!(cell_id("F20", "D51"), None);
        assert_eq!(remaining_cells().len(), 760);
        assert!(is_remaining("D44"));
        assert!(!is_remaining("D34"));
    }

    #[test]
    fn redaction_drops_by_name_never_value() {
        let record: BTreeMap<String, String> = [
            ("event".into(), "tier-select".into()),
            ("scene_title".into(), "secret project".into()),
        ]
        .into_iter()
        .collect();
        let (kept, dropped) = redact_record(&record, &["event", "tier"]);
        assert_eq!(kept.len(), 1);
        assert_eq!(dropped, vec!["scene_title".to_string()]);
        assert_eq!(catalog_status().get("remaining_cells"), Some(&760));
    }
}
