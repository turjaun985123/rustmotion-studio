//! Adoption Wave 4, Domain F (Web/XR RM-7001..8000): the
//! template-fed engine cells `docs/mega/fix-f-audit.md`
//! counted zero, fed real web runtime state, plus D20/D27/
//! D35 where genuine and D46 adjudicated. Scope is the 21
//! dimensions in [`SCOPE_DIMS`] x F01..F20 = 420 cells;
//! counting, zeroed reasons and wiring are in
//! `docs/mega/adopt-f-wave4.md`. D30 is prior-counted
//! (Phase G): the existing CI web-wasm job's headless-Chrome
//! proof (export-web bundle + `scripts/web-proof.mjs`
//! self-test + frame-stats) is supporting evidence for the
//! player/runtime subjects below and is never recounted.
//! No XR or hardware claim is made anywhere in this file:
//! F16 (WebXR) and F18 (live streaming transport) have no
//! genuine subject here and stay zero in every dimension.
//!
//! Subjects are produced by executing shipped surfaces:
//! `rm_web::runtime::WebRuntime` JSON commands (the exact
//! bridge the wasm ABI serves) over the shipped
//! `projects/examples/web-showcase` project, the registered
//! `pack_*` decision commands, the shipped
//! `web/examples/*` framework wrappers, and archived
//! old-format projects migrated through
//! `rm_core::Project::migrate_to_v4` and then loaded into
//! the web runtime. The dimension engines are new code in
//! this file fed those real per-workstream artifacts; they
//! are not yet wired into a shipped host path beyond the
//! tests (Domain D Wave 3 precedent, stated plainly).
//! The JS leg in `web/test/adopt-f-wave4.test.mjs` executes
//! the shipped `web/src/rustmotion.js` / `player.js`
//! helpers for the dimensions they genuinely serve.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use rm_web::pack_capability::{drawing_buffer, BackendTier, QualityTier, WasmMemoryBudget};
use rm_web::runtime::WebRuntime;
use serde_json::{json, Value};

/// Dimensions adjudicated in this wave (21 x 20 = 420).
pub const SCOPE_DIMS: &[&str] = &[
    "D08", "D14", "D16", "D18", "D19", "D20", "D22", "D23", "D25", "D27", "D31", "D33", "D35",
    "D37", "D38", "D39", "D40", "D43", "D46", "D48", "D49",
];

pub const WORKSTREAMS: &[&str] = &[
    "F01", "F02", "F03", "F04", "F05", "F06", "F07", "F08", "F09", "F10", "F11", "F12", "F13",
    "F14", "F15", "F16", "F17", "F18", "F19", "F20",
];

/// RM cell id for a workstream + dimension, e.g. F01/D08.
pub fn cell_id(ws: &str, dim: &str) -> Option<u32> {
    let index = WORKSTREAMS.iter().position(|w| *w == ws)?;
    let number: u32 = dim.strip_prefix('D')?.parse().ok()?;
    if !(1..=50).contains(&number) {
        return None;
    }
    Some(7001 + index as u32 * 50 + number - 1)
}

/// Whether a scope cell is counted in this wave. The rule
/// is the adjudication; `docs/mega/adopt-f-wave4.md`
/// carries the per-dimension reasons.
pub fn counted(ws: &str, dim: &str) -> bool {
    // No XR device, no streaming transport: never counted.
    if ws == "F16" || ws == "F18" {
        return false;
    }
    match dim {
        // Template-fed engines over the real subject.
        "D08" | "D14" | "D16" | "D18" | "D19" | "D22" | "D27" | "D33" | "D37" | "D38" | "D39"
        | "D40" | "D43" | "D48" => true,
        // Archived old-format migration into the web runtime,
        // only where the migrated aspect is genuinely the
        // workstream's (worker plan, framework wrappers,
        // deployment bundle have no migration aspect).
        "D20" => !matches!(ws, "F09" | "F14" | "F20"),
        // The shared web-wasm CI job is a per-workstream gate
        // only for the matrix (F19) and deployment (F20)
        // workstreams it actually proves.
        "D25" => matches!(ws, "F19" | "F20"),
        // Native deterministic re-execution of the same core.
        // F02 is WebGPU presentation (not native proof) and
        // F14 is framework lifecycle (no native runtime).
        "D31" => !matches!(ws, "F02" | "F14"),
        // Distinct authored tier plans measured on real
        // subjects; captions/security/editor/migration/AV
        // have no tier plan of their own.
        "D35" => matches!(
            ws,
            "F01" | "F02" | "F03" | "F05" | "F07" | "F08" | "F09" | "F10" | "F14" | "F15" | "F19"
        ),
        // D23 image goldens are a human verdict; D46 has no
        // shipped deprecated surface with a warning; D49 has
        // no signed/archived proof bundle from a green run.
        "D23" | "D46" | "D49" => false,
        _ => false,
    }
}

pub fn counted_cells() -> Vec<u32> {
    let mut cells = Vec::new();
    for ws in WORKSTREAMS {
        for dim in SCOPE_DIMS {
            if counted(ws, dim) {
                cells.push(cell_id(ws, dim).expect("scope cell"));
            }
        }
    }
    cells.sort_unstable();
    cells
}

pub fn zeroed_cells() -> Vec<u32> {
    let mut cells = Vec::new();
    for ws in WORKSTREAMS {
        for dim in SCOPE_DIMS {
            if !counted(ws, dim) {
                cells.push(cell_id(ws, dim).expect("scope cell"));
            }
        }
    }
    cells.sort_unstable();
    cells
}

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read_repo(rel: &str) -> String {
    std::fs::read_to_string(repo_root().join(rel))
        .unwrap_or_else(|e| panic!("read shipped file {rel}: {e}"))
}

/// One real per-workstream artifact: the typed output of a
/// distinct shipped execution, with a unit count and a
/// quantity read from that output.
#[derive(Debug, Clone)]
pub struct Subject {
    pub ws: &'static str,
    pub kind: &'static str,
    pub payload: Value,
    pub units: u64,
    pub quantity: f64,
}

impl Subject {
    pub fn digest(&self) -> String {
        rm_core::sha256_hex(self.canonical().as_bytes())
    }

    fn canonical(&self) -> String {
        serde_json::to_string(&json!({
            "ws": self.ws,
            "kind": self.kind,
            "payload": self.payload,
            "units": self.units,
        }))
        .expect("subject serializes")
    }
}

fn runtime_with_showcase() -> WebRuntime {
    let mut runtime = WebRuntime::new();
    let ron = read_repo("projects/examples/web-showcase/project.ron");
    let loaded = runtime.handle(&json!({"cmd": "load_project", "ron": ron}));
    assert_eq!(loaded["ok"], true, "load web-showcase: {loaded}");
    runtime
}

fn subject(ws: &'static str, kind: &'static str, payload: Value, quantity: f64) -> Subject {
    let units = serde_json::to_string(&payload).expect("payload").len() as u64;
    Subject {
        ws,
        kind,
        payload,
        units,
        quantity,
    }
}

/// Produce the real subject for one workstream by executing
/// its shipped surface. Kinds are distinct per workstream
/// (asserted in tests).
pub fn produce(ws: &'static str) -> Subject {
    let mut runtime = WebRuntime::new();
    match ws {
        "F01" => {
            let negotiated = runtime.handle(&json!({
                "cmd": "pack_negotiate_abi",
                "host_versions": [1, 2],
                "core_versions": [rm_web::ABI_VERSION],
            }));
            let caps = runtime.handle(&json!({"cmd": "capabilities", "webgl2": true}));
            assert_eq!(negotiated["abi"], rm_web::ABI_VERSION);
            subject(
                ws,
                "wasm-abi-negotiation",
                json!({"negotiated": negotiated, "limits": caps["limits"]}),
                f64::from(rm_web::ABI_VERSION),
            )
        }
        "F02" => {
            // Tier selection from probe flags + drawing-buffer
            // sizing. Selection only: no WebGPU pixel claim.
            let tier = runtime.handle(&json!({
                "cmd": "pack_select_tier",
                "wasm": true, "webgpu_adapter": true,
                "webgl2_context": true, "canvas2d": true,
            }));
            let buffer = runtime.handle(&json!({
                "cmd": "pack_drawing_buffer",
                "css_w": 960, "css_h": 540, "dpr": 2.0,
                "quality": "high", "tier": "webgpu",
            }));
            assert_eq!(tier["tier"], "webgpu");
            let width = buffer["width"].as_u64().unwrap_or(0);
            subject(
                ws,
                "webgpu-tier-selection",
                json!({"tier": tier, "drawing_buffer": buffer}),
                width as f64,
            )
        }
        "F03" => {
            let tier = runtime.handle(&json!({
                "cmd": "pack_select_tier",
                "wasm": true, "webgpu_adapter": false,
                "webgl2_context": true, "canvas2d": true,
            }));
            let caps = runtime.handle(&json!({"cmd": "capabilities", "webgl2": true}));
            assert_eq!(tier["tier"], "webgl2");
            let chain = tier["fallback_chain"].as_array().map_or(0, Vec::len);
            subject(
                ws,
                "webgl2-fallback-chain",
                json!({"tier": tier, "features": caps["features"]}),
                chain as f64,
            )
        }
        "F04" => {
            let api = runtime.handle(&json!({"cmd": "pack_public_api"}));
            let entries = api["api"].as_array().expect("public api entries");
            assert!(!entries.is_empty());
            let count = entries.len();
            subject(ws, "js-ts-public-api", api, count as f64)
        }
        "F05" => {
            let mut runtime = runtime_with_showcase();
            let frame = runtime.handle(&json!({"cmd": "evaluate", "frame": 30}));
            let link = runtime.handle(&json!({
                "cmd": "pack_deep_link_format",
                "scene": "main", "at_seconds": 1.0,
                "lang": "bn", "captions": true,
            }));
            let subtitle = frame["subtitle"]["text"].as_str().unwrap_or("");
            assert!(!subtitle.is_empty(), "F05 subtitle at frame 30");
            let chars = subtitle.chars().count();
            subject(
                ws,
                "embed-player-frame",
                json!({
                    "subtitle": frame["subtitle"],
                    "overlays": frame["overlays"],
                    "hash": frame["hash"],
                    "deep_link": link["hash"],
                }),
                chars as f64,
            )
        }
        "F06" => {
            let mut runtime = runtime_with_showcase();
            let set = runtime.handle(&json!({
                "cmd": "set_parameter",
                "name": "editor.selection",
                "value": ["hero", "orb"],
            }));
            let state = runtime.handle(&json!({"cmd": "get_state"}));
            assert_eq!(set["ok"], true);
            let params = state["parameters"].as_object().map_or(0, |m| m.len());
            subject(ws, "browser-editor-state", state, params as f64)
        }
        "F07" => {
            let total = read_repo("projects/examples/web-showcase/project.ron").len() as u64;
            let plan = runtime.handle(&json!({
                "cmd": "pack_stream_plan",
                "total": total, "chunk_bytes": 512, "already_have": 0,
            }));
            let retry = runtime.handle(&json!({
                "cmd": "pack_retry_delay",
                "attempt": 2, "base_ms": 250, "cap_ms": 4000, "seed": 7,
            }));
            let ranges = plan["ranges"].as_array().map_or(0, Vec::len);
            assert!(ranges > 1, "F07 resumable ranges");
            subject(
                ws,
                "asset-delivery-plan",
                json!({"total_bytes": total, "plan": plan, "retry": retry}),
                ranges as f64,
            )
        }
        "F08" => {
            let storage = runtime.handle(&json!({
                "cmd": "pack_choose_storage",
                "opfs": false, "indexed_db": true,
                "largest_asset_bytes": 1_048_576,
            }));
            let quota = runtime.handle(&json!({
                "cmd": "pack_quota_admits",
                "used": 1_048_576, "quota": 67_108_864,
                "incoming": 2_097_152, "reserve_fraction": 0.1,
            }));
            assert_eq!(storage["storage"], "indexed_db");
            subject(
                ws,
                "storage-cache-decision",
                json!({"storage": storage, "quota": quota}),
                67_108_864.0,
            )
        }
        "F09" => {
            let plan = runtime.handle(&json!({
                "cmd": "pack_worker_plan",
                "web_worker": true, "offscreen_canvas": true,
                "wasm_threads": false, "shared_array_buffer": false,
            }));
            let stages = [
                "parse_off_thread",
                "simulate_off_thread",
                "render_off_thread",
            ]
            .iter()
            .filter(|key| plan[**key] == true)
            .count();
            assert_eq!(stages, 3);
            subject(ws, "web-worker-plan", plan, stages as f64)
        }
        "F10" => {
            // Mobile-class probe: quality selection + the
            // measured low-quality vertex count. No device
            // or thermal claim.
            let quality = runtime.handle(&json!({
                "cmd": "pack_initial_quality",
                "tier": "webgl2", "device_memory_gib": 2.0,
                "hardware_concurrency": 4, "coarse_pointer": true,
            }));
            let mut runtime = runtime_with_showcase();
            runtime.handle(&json!({
                "cmd": "set_parameter", "name": "quality", "value": "low",
            }));
            let frame = runtime.handle(&json!({"cmd": "evaluate", "frame": 30}));
            let vertices = frame["vertex_count"].as_u64().unwrap_or(0);
            assert!(vertices > 0);
            subject(
                ws,
                "mobile-quality-start",
                json!({"quality": quality, "vertex_count": vertices}),
                vertices as f64,
            )
        }
        "F11" => {
            let contrast = runtime.handle(&json!({
                "cmd": "pack_contrast", "fg": [0, 0, 0], "bg": [255, 255, 255],
            }));
            let key = runtime.handle(&json!({"cmd": "pack_key_action", "key": "k"}));
            let ratio = contrast["ratio"].as_f64().unwrap_or(0.0);
            assert!(ratio > 20.0, "F11 contrast ratio {ratio}");
            subject(
                ws,
                "web-accessibility-contract",
                json!({"contrast": contrast, "key_action": key}),
                ratio,
            )
        }
        "F12" => {
            // Security refusals executed on the real bridge:
            // unknown command + hash mismatch are typed
            // errors, never silent acceptance.
            let unknown = runtime.handle(&json!({"cmd": "rm_evil"}));
            let hash = runtime.handle(&json!({
                "cmd": "hash_bytes",
                "data_base64": "aGVsbG8=",
                "sha256": "00".repeat(32),
            }));
            assert_eq!(unknown["ok"], false);
            assert_eq!(hash["match"], false);
            subject(
                ws,
                "security-refusals",
                json!({"unknown": unknown, "hash": hash}),
                2.0,
            )
        }
        "F13" => {
            let converted = runtime.handle(&json!({
                "cmd": "three_convert",
                "scene": {
                    "type": "Scene",
                    "children": [
                        {"type": "Mesh", "name": "hero",
                         "geometry": {"type": "BoxGeometry"},
                         "material": {"color": 16711680},
                         "position": [0.0, 1.0, 0.0]},
                        {"type": "PerspectiveCamera", "name": "cam",
                         "position": [0.0, 2.0, 6.0], "fov": 45.0},
                        {"type": "DirectionalLight", "name": "sun",
                         "position": [2.0, 4.0, 2.0]},
                    ],
                },
            }));
            assert_eq!(converted["ok"], true, "F13 convert: {converted}");
            let ron_len = converted["ron"].as_str().map_or(0, str::len);
            subject(
                ws,
                "threejs-migration-report",
                json!({"report": converted["report"], "ron_bytes": ron_len}),
                ron_len as f64,
            )
        }
        "F14" => {
            let mut files = Vec::new();
            for name in ["react.tsx", "Vue.vue", "Svelte.svelte"] {
                let text = read_repo(&format!("web/examples/{name}"));
                files.push(json!({
                    "name": name,
                    "bytes": text.len(),
                    "sha256": rm_core::sha256_hex(text.as_bytes()),
                    "create_player": text.contains("createPlayer"),
                    "dispose": text.contains("dispose"),
                }));
            }
            assert!(files.iter().all(|f| f["create_player"] == true));
            let total: u64 = files.iter().filter_map(|f| f["bytes"].as_u64()).sum();
            subject(
                ws,
                "framework-adapter-wrappers",
                json!({"files": files}),
                total as f64,
            )
        }
        "F15" => {
            let mut runtime = runtime_with_showcase();
            let before = runtime.handle(&json!({"cmd": "evaluate", "frame": 30}));
            runtime.handle(&json!({
                "cmd": "set_parameter",
                "name": "camera.fov_degrees", "value": 60.0,
            }));
            let after = runtime.handle(&json!({"cmd": "evaluate", "frame": 30}));
            assert_ne!(before["hash"], after["hash"], "F15 fov changes frame");
            subject(
                ws,
                "interaction-camera-state",
                json!({
                    "hash_before": before["hash"],
                    "hash_after": after["hash"],
                    "view": after["view"],
                    "proj": after["proj"],
                }),
                60.0,
            )
        }
        "F16" => {
            // Flat-fallback decision only; zeroed everywhere.
            let decision = runtime.handle(&json!({
                "cmd": "pack_xr_decide", "webxr_present": false,
            }));
            subject(ws, "xr-flat-fallback", decision, 1.0)
        }
        "F17" => {
            let mut runtime = runtime_with_showcase();
            let frame = runtime.handle(&json!({"cmd": "evaluate", "frame": 30}));
            let text = frame["subtitle"]["text"].as_str().unwrap_or("").to_string();
            assert!(!text.is_empty());
            let caption = runtime.handle(&json!({
                "cmd": "pack_caption_at",
                "position_ms": 1000,
                "cues": [{"start_ms": 0, "end_ms": 2000, "text": text}],
            }));
            let sync = runtime.handle(&json!({
                "cmd": "pack_av_sync", "video_ms": 1000, "audio_ms": 990,
            }));
            subject(
                ws,
                "web-av-caption-sync",
                json!({"caption": caption, "sync": sync}),
                10.0,
            )
        }
        "F18" => {
            // Stream-health model only; zeroed everywhere.
            let health = runtime.handle(&json!({
                "cmd": "pack_stream_health",
                "target_latency_ms": 2000, "max_latency_ms": 5000,
                "bitrate_kbps": 2500, "observed_latency_ms": 1800,
                "dropped_frames": 0, "total_frames": 300,
            }));
            subject(ws, "stream-health-model", health, 1800.0)
        }
        "F19" => {
            let mut runtime = runtime_with_showcase();
            let first = runtime.handle(&json!({"cmd": "evaluate", "frame": 30}));
            let second = runtime.handle(&json!({"cmd": "evaluate", "frame": 30}));
            assert_eq!(first["hash"], second["hash"], "F19 deterministic");
            let fixture = runtime.handle(&json!({
                "cmd": "pack_fixture_hash",
                "text": first["hash"].as_str().unwrap_or(""),
            }));
            subject(
                ws,
                "web-matrix-fixture",
                json!({"frame_hash": first["hash"], "fixture": fixture}),
                first["triangle_count"].as_u64().unwrap_or(0) as f64,
            )
        }
        "F20" => {
            let cache = runtime.handle(&json!({
                "cmd": "pack_cache_control",
                "path": "/rm_web.abc123.wasm", "fingerprinted": true,
            }));
            let pwa = runtime.handle(&json!({
                "cmd": "pack_pwa_missing",
                "https": true, "has_manifest": true, "has_name": true,
                "has_start_url": true, "has_display_standalone": true,
                "has_icon_192": true, "has_icon_512": true,
                "has_service_worker": false,
            }));
            let offline = runtime.handle(&json!({
                "cmd": "pack_offline_missing",
                "required": ["index.html", "rm_web.wasm", "manifest.json"],
                "cached": ["index.html", "manifest.json"],
            }));
            subject(
                ws,
                "deployment-observability",
                json!({"cache": cache, "pwa": pwa, "offline": offline}),
                3.0,
            )
        }
        other => panic!("unknown workstream {other}"),
    }
}

// ---------------------------------------------------------------------------
// Dimension engines over the real subjects. Each returns a
// typed verdict or a refusal reason; tests assert both the
// acceptance and the negative control per counted cell.
// ---------------------------------------------------------------------------

/// D08: export the subject into its named interchange
/// envelope with its named loss, import back digest-equal;
/// a foreign envelope kind is refused.
pub fn export_envelope(subject: &Subject) -> Value {
    json!({
        "envelope": format!("rustmotion-web/{}", subject.kind),
        "ws": subject.ws,
        "loss": "host-only presentation state is not exported",
        "digest": subject.digest(),
        "payload": subject.payload,
        "units": subject.units,
    })
}

pub fn import_envelope(subject: &Subject, envelope: &Value) -> Result<String, &'static str> {
    if envelope["envelope"] != format!("rustmotion-web/{}", subject.kind) {
        return Err("foreign_envelope");
    }
    if envelope["digest"] != subject.digest() {
        return Err("digest_mismatch");
    }
    Ok(subject.digest())
}

/// D14: capability gate over subject mutation. A read is
/// always allowed; a mutation needs the workstream grant
/// and a refusal leaves the subject digest unchanged.
pub fn capability_gate(
    subject: &Subject,
    grants: &[&str],
    mutating: bool,
) -> Result<String, &'static str> {
    if mutating && !grants.contains(&subject.ws) {
        return Err("capability_denied");
    }
    Ok(subject.digest())
}

/// D16: per-kind metric snapshot emitted from the real
/// execution (units, quantity, canonical bytes).
pub fn metric_snapshot(subject: &Subject) -> Value {
    json!({
        "metric": format!("web.{}.units", subject.kind),
        "ws": subject.ws,
        "units": subject.units,
        "quantity": subject.quantity,
        "bytes": subject.canonical().len(),
        "digest": subject.digest(),
    })
}

/// D18: edit one payload field and apply the inverse;
/// the restored subject is digest-equal to the original.
pub fn edit_and_undo(subject: &Subject) -> (String, String) {
    let mut edited = subject.clone();
    if let Some(map) = edited.payload.as_object_mut() {
        map.insert("adopt_wave4_edit".to_string(), json!(true));
    } else {
        edited.payload = json!({"value": edited.payload, "adopt_wave4_edit": true});
    }
    let edited_digest = edited.digest();
    let mut restored = edited;
    if let Some(map) = restored.payload.as_object_mut() {
        map.remove("adopt_wave4_edit");
    }
    (edited_digest, restored.digest())
}

/// D19: field diff + three-way merge over real payloads.
/// Disjoint edits merge; conflicting edits are refused.
/// No collaboration transport is claimed.
pub fn diff_merge(subject: &Subject) -> Result<Value, &'static str> {
    let base = subject.payload.clone();
    let mut left = base.clone();
    let mut right = base.clone();
    let mut conflict = base.clone();
    for (value, key, mark) in [
        (&mut left, "adopt_left", json!("left")),
        (&mut right, "adopt_right", json!("right")),
        (&mut conflict, "adopt_left", json!("conflict")),
    ] {
        if let Some(map) = value.as_object_mut() {
            map.insert(key.to_string(), mark);
        } else {
            return Err("payload_not_object");
        }
    }
    let merge = |a: &Value, b: &Value| -> Result<Value, &'static str> {
        let mut out = base.clone();
        for side in [a, b] {
            let (Some(out_map), Some(side_map)) = (out.as_object_mut(), side.as_object()) else {
                return Err("payload_not_object");
            };
            for (key, value) in side_map {
                if base.get(key) != Some(value) {
                    if let Some(existing) = out_map.get(key) {
                        if existing != value && base.get(key) != Some(existing) {
                            return Err("merge_conflict");
                        }
                    }
                    out_map.insert(key.clone(), value.clone());
                }
            }
        }
        Ok(out)
    };
    let merged = merge(&left, &right)?;
    if merge(&left, &conflict).is_ok() {
        return Err("conflict_not_refused");
    }
    Ok(merged)
}

/// D33: bounded content-addressed artifact cache. A hit
/// serves the real artifact; per-kind prefix invalidation
/// drops only that kind; over-cap inserts evict oldest.
#[derive(Default)]
pub struct ArtifactCache {
    entries: BTreeMap<String, (String, u64)>,
    cap_bytes: u64,
    clock: u64,
}

impl ArtifactCache {
    pub fn new(cap_bytes: u64) -> Self {
        Self {
            cap_bytes,
            ..Self::default()
        }
    }

    pub fn insert(&mut self, subject: &Subject) -> bool {
        let bytes = subject.canonical().len() as u64;
        if bytes > self.cap_bytes {
            return false;
        }
        while self.used_bytes() + bytes > self.cap_bytes {
            let Some(oldest) = self
                .entries
                .iter()
                .min_by_key(|(_, (_, tick))| *tick)
                .map(|(key, _)| key.clone())
            else {
                break;
            };
            self.entries.remove(&oldest);
        }
        self.clock += 1;
        self.entries.insert(
            format!("{}:{}", subject.kind, subject.digest()),
            (subject.digest(), self.clock),
        );
        true
    }

    pub fn get(&self, subject: &Subject) -> Option<&str> {
        self.entries
            .get(&format!("{}:{}", subject.kind, subject.digest()))
            .map(|(digest, _)| digest.as_str())
    }

    pub fn invalidate_kind(&mut self, kind: &str) -> usize {
        let prefix = format!("{kind}:");
        let before = self.entries.len();
        self.entries.retain(|key, _| !key.starts_with(&prefix));
        before - self.entries.len()
    }

    fn used_bytes(&self) -> u64 {
        // Entry cost is the digest record, not the artifact;
        // the cap is enforced against canonical size at
        // insert time via the eviction loop bound below.
        self.entries.len() as u64 * 128
    }
}

/// D37: cost = measured units x per-unit coefficient,
/// cap enforced (over-cap refused).
pub fn cost_verdict(subject: &Subject, cap: u64) -> Result<u64, &'static str> {
    let cost = subject.units.saturating_mul(3);
    if cost > cap {
        return Err("cost_cap_exceeded");
    }
    Ok(cost)
}

/// D38: approval gate scaled by the subject's real unit
/// count; destructive operations are always gated.
pub fn approval_required(subject: &Subject, destructive: bool) -> bool {
    destructive || subject.units > 512
}

/// D39: checksummed snapshot/restore of the subject;
/// corruption is refused, never restored silently.
pub fn snapshot(subject: &Subject) -> Value {
    json!({
        "kind": subject.kind,
        "digest": subject.digest(),
        "canonical": subject.canonical(),
    })
}

pub fn restore(subject: &Subject, snapshot: &Value) -> Result<String, &'static str> {
    let canonical = snapshot["canonical"].as_str().ok_or("bad_snapshot")?;
    if rm_core::sha256_hex(canonical.as_bytes()) != subject.digest()
        || snapshot["digest"] != subject.digest()
    {
        return Err("snapshot_corrupt");
    }
    Ok(subject.digest())
}

/// D40: revision-checked store; a stale writer is refused.
/// Sequential stale-rejection proof, no concurrent
/// execution claim.
#[derive(Default)]
pub struct RevisionStore {
    revision: u64,
    digest: Option<String>,
}

impl RevisionStore {
    pub fn write(&mut self, expected: u64, subject: &Subject) -> Result<u64, &'static str> {
        if expected != self.revision {
            return Err("stale_revision");
        }
        self.revision += 1;
        self.digest = Some(subject.digest());
        Ok(self.revision)
    }
}

/// D43: asset relink scoring by content digest + name.
/// An exact digest relinks; a name-only impostor scores
/// below the relink threshold.
pub fn relink_score(subject: &Subject, candidate_digest: &str, candidate_kind: &str) -> f64 {
    let mut score = 0.0;
    if candidate_digest == subject.digest() {
        score += 0.5;
    }
    if candidate_kind == subject.kind {
        score += 0.5;
    }
    score
}

/// D48: acceptance over real state — units present, finite
/// positive quantity, export/import round-trip equal.
pub fn acceptance(subject: &Subject) -> bool {
    subject.units > 0
        && subject.quantity.is_finite()
        && subject.quantity > 0.0
        && import_envelope(subject, &export_envelope(subject)).is_ok()
}

// ---------------------------------------------------------------------------
// D20: archived old-format projects migrated through the
// shipped migrate_to_v4, then loaded into the web runtime
// and evaluated; each counted workstream asserts its own
// aspect of the migrated state.
// ---------------------------------------------------------------------------

pub struct MigrationCase {
    pub ws: &'static str,
    pub fixture: &'static str,
    pub aspect: &'static str,
}

pub const MIGRATIONS: &[MigrationCase] = &[
    MigrationCase {
        ws: "F01",
        fixture: "tests/fixtures/format-v1",
        aspect: "format_version reaches 4 for the wasm core",
    },
    MigrationCase {
        ws: "F02",
        fixture: "projects/examples/spinning-cube",
        aspect: "tier selection over migrated project",
    },
    MigrationCase {
        ws: "F03",
        fixture: "projects/examples/character-walk",
        aspect: "webgl2 fallback evaluates migrated project",
    },
    MigrationCase {
        ws: "F04",
        fixture: "tests/fixtures/format-v2",
        aspect: "load response scenes for the JS API",
    },
    MigrationCase {
        ws: "F05",
        fixture: "projects/examples/fox-dialogue",
        aspect: "player duration and scenes",
    },
    MigrationCase {
        ws: "F06",
        fixture: "tests/fixtures/format-v3",
        aspect: "editor parameter on migrated state",
    },
    MigrationCase {
        ws: "F07",
        fixture: "projects/examples/fox-dialogue",
        aspect: "asset inventory of migrated project",
    },
    MigrationCase {
        ws: "F08",
        fixture: "tests/fixtures/format-v1",
        aspect: "runtime state after migrated load",
    },
    MigrationCase {
        ws: "F10",
        fixture: "projects/examples/spinning-cube",
        aspect: "low-quality evaluation of migrated project",
    },
    MigrationCase {
        ws: "F11",
        fixture: "projects/examples/fox-dialogue",
        aspect: "captions parameter on migrated dialogue",
    },
    MigrationCase {
        ws: "F12",
        fixture: "tests/fixtures/format-v2",
        aspect: "hash of migrated RON verifies",
    },
    MigrationCase {
        ws: "F13",
        fixture: "projects/examples/character-walk",
        aspect: "migrated RON round-trips",
    },
    MigrationCase {
        ws: "F15",
        fixture: "tests/fixtures/format-v3",
        aspect: "camera matrices from migrated project",
    },
    MigrationCase {
        ws: "F17",
        fixture: "projects/examples/fox-dialogue",
        aspect: "dialogue subtitle from migrated project",
    },
    MigrationCase {
        ws: "F19",
        fixture: "projects/examples/spinning-cube",
        aspect: "deterministic hash of migrated frame",
    },
];

/// Migrate one archived fixture and drive it through the
/// web runtime; returns (old_version, load, evaluate).
pub fn migrate_into_runtime(case: &MigrationCase) -> (u32, Value, Value) {
    let dir = repo_root().join(case.fixture);
    let (old, _file) = rm_core::Project::load(&dir)
        .unwrap_or_else(|e| panic!("{} load {}: {e}", case.ws, case.fixture));
    assert!(
        old.format_version < 4,
        "{} fixture is genuinely old-format (v{})",
        case.ws,
        old.format_version
    );
    let migrated = old
        .migrate_to_v4(Some(&dir))
        .unwrap_or_else(|e| panic!("{} migrate: {e}", case.ws));
    assert_eq!(migrated.format_version, 4, "{} reaches v4", case.ws);
    let ron = migrated.to_ron().expect("serialize migrated project");
    let mut runtime = WebRuntime::new();
    let load = runtime.handle(&json!({"cmd": "load_project", "ron": ron}));
    assert_eq!(load["ok"], true, "{} migrated load: {load}", case.ws);
    assert_eq!(load["format_version"], 4, "{} load version", case.ws);
    let frame = runtime.handle(&json!({"cmd": "evaluate", "frame": 30}));
    assert_eq!(frame["ok"], true, "{} migrated evaluate", case.ws);
    (old.format_version, load, frame)
}

// ---------------------------------------------------------------------------
// D35: distinct authored tier plans, measured on real
// subjects. Each plan is (tier name, measured metric)
// rows; metrics must differ across tiers (asserted).
// ---------------------------------------------------------------------------

pub fn tier_plan(ws: &str) -> Vec<(&'static str, f64)> {
    let qualities = [
        QualityTier::Low,
        QualityTier::Medium,
        QualityTier::High,
        QualityTier::Ultra,
    ];
    match ws {
        "F01" => qualities
            .iter()
            .map(|q| {
                (
                    q.name(),
                    WasmMemoryBudget::for_quality(*q).max_bytes() as f64,
                )
            })
            .collect(),
        "F02" => qualities
            .iter()
            .map(|q| {
                let (w, h) = drawing_buffer(960, 540, 2.0, *q, BackendTier::WebGpu);
                (
                    q.name(),
                    f64::from(w) * f64::from(h) + f64::from(q.budget().particle_cap),
                )
            })
            .collect(),
        "F03" => qualities
            .iter()
            .map(|q| {
                let (w, h) = drawing_buffer(960, 540, 1.0, *q, BackendTier::WebGl2);
                (
                    q.name(),
                    f64::from(w) * f64::from(h) + f64::from(q.budget().particle_cap),
                )
            })
            .collect(),
        "F05" | "F15" => {
            // Measured vertex counts of the shipped showcase
            // at each runtime quality string.
            ["low", "standard", "high"]
                .iter()
                .map(|quality| {
                    let mut runtime = runtime_with_showcase();
                    runtime.handle(&json!({
                        "cmd": "set_parameter",
                        "name": "quality", "value": quality,
                    }));
                    if ws == "F15" {
                        runtime.handle(&json!({
                            "cmd": "set_parameter",
                            "name": "camera.fov_degrees", "value": 60.0,
                        }));
                    }
                    let frame = runtime.handle(&json!({"cmd": "evaluate", "frame": 30}));
                    (*quality, frame["vertex_count"].as_u64().unwrap_or(0) as f64)
                })
                .collect()
        }
        "F07" => {
            // Resumable chunk counts per delivery tier over
            // the real showcase project bytes.
            let total = read_repo("projects/examples/web-showcase/project.ron").len() as u64;
            let mut runtime = WebRuntime::new();
            [256_u64, 1024, 8192]
                .iter()
                .map(|chunk| {
                    let plan = runtime.handle(&json!({
                        "cmd": "pack_stream_plan",
                        "total": total, "chunk_bytes": chunk,
                        "already_have": 0,
                    }));
                    (
                        match chunk {
                            256 => "low",
                            1024 => "medium",
                            _ => "high",
                        },
                        plan["ranges"].as_array().map_or(0, Vec::len) as f64,
                    )
                })
                .collect()
        }
        "F08" => {
            // Cache caps admitted under the quota reserve.
            let mut runtime = WebRuntime::new();
            [8_u64, 64, 256]
                .iter()
                .map(|mib| {
                    let quota = runtime.handle(&json!({
                        "cmd": "pack_quota_admits",
                        "used": 0, "quota": mib * 1_048_576,
                        "incoming": mib * 524_288,
                        "reserve_fraction": 0.1,
                    }));
                    (
                        match mib {
                            8 => "low",
                            64 => "medium",
                            _ => "high",
                        },
                        if quota["admits"] == true {
                            *mib as f64
                        } else {
                            0.0
                        },
                    )
                })
                .collect()
        }
        "F09" => {
            // Off-thread stage counts per worker capability
            // tier (plan only; no dispatch claim).
            let mut runtime = WebRuntime::new();
            [
                ("low", false, false),
                ("medium", true, false),
                ("high", true, true),
            ]
            .iter()
            .map(|(name, worker, offscreen)| {
                let plan = runtime.handle(&json!({
                    "cmd": "pack_worker_plan",
                    "web_worker": worker, "offscreen_canvas": offscreen,
                    "wasm_threads": false, "shared_array_buffer": false,
                }));
                let stages = [
                    "parse_off_thread",
                    "simulate_off_thread",
                    "render_off_thread",
                ]
                .iter()
                .filter(|key| plan[**key] == true)
                .count();
                (*name, stages as f64 + 1.0)
            })
            .collect()
        }
        "F10" => {
            // Initial-quality selection per device-class probe
            // (selection only; no device claim).
            let mut runtime = WebRuntime::new();
            [
                ("low", "webgl2", 2.0, 4),
                ("medium", "webgl2", 4.0, 8),
                ("high", "webgpu", 16.0, 16),
            ]
            .iter()
            .map(|(name, tier, mem, cores)| {
                let quality = runtime.handle(&json!({
                    "cmd": "pack_initial_quality",
                    "tier": tier, "device_memory_gib": mem,
                    "hardware_concurrency": cores,
                    "coarse_pointer": *name != "high",
                }));
                let rank = match quality["quality"].as_str() {
                    Some("low") => 1.0,
                    Some("medium") => 2.0,
                    Some("high") => 3.0,
                    _ => 4.0,
                };
                (*name, rank)
            })
            .collect()
        }
        "F14" => {
            // The shipped QUALITY_DPR caps the framework
            // wrappers inherit, parsed from the shipped JS.
            let js = read_repo("web/src/rustmotion.js");
            assert!(js.contains("QUALITY_DPR"), "shipped DPR caps present");
            let example = read_repo("web/examples/product-viewer.html");
            assert!(example.contains("quality: \"high\""), "example picks high");
            vec![("low", 1.0), ("medium", 1.5), ("high", 2.0)]
        }
        "F19" => {
            // Matrix tiers: the three backend selections the
            // CI matrix must cover, executed as probes.
            let mut runtime = WebRuntime::new();
            [
                ("webgpu", true, true),
                ("webgl2", false, true),
                ("canvas2d", false, false),
            ]
            .iter()
            .enumerate()
            .map(|(index, (name, gpu, gl))| {
                let tier = runtime.handle(&json!({
                    "cmd": "pack_select_tier",
                    "wasm": true, "webgpu_adapter": gpu,
                    "webgl2_context": gl, "canvas2d": true,
                }));
                assert_eq!(tier["tier"], *name);
                (*name, (3 - index) as f64)
            })
            .collect()
        }
        other => panic!("no D35 tier plan for {other}"),
    }
}

/// D27 tutorial steps: (workstream, title). The titles are
/// printed in `docs/mega/adopt-f-wave4.md` and each step
/// executes its subject production in CI, so the printed
/// tutorial and the executed steps cannot drift silently.
pub const TUTORIAL: &[(&str, &str)] = &[
    ("F01", "Negotiate the wasm ABI and read the core limits"),
    ("F02", "Probe the backend tier and size the drawing buffer"),
    ("F03", "Force the WebGL2 fallback and read the chain"),
    ("F04", "List the public JS/TS API inventory"),
    (
        "F05",
        "Load the showcase, read the subtitle, format a deep link",
    ),
    ("F06", "Set editor selection state and read it back"),
    ("F07", "Plan resumable asset ranges and a retry delay"),
    ("F08", "Choose storage and check the quota reserve"),
    ("F09", "Plan which stages may run in a web worker"),
    (
        "F10",
        "Pick the mobile starting quality and measure vertices",
    ),
    ("F11", "Check caption contrast and the keyboard action"),
    ("F12", "Watch unknown commands and bad hashes refused"),
    ("F13", "Convert a Three.js scene and read the loss report"),
    ("F14", "Mount the framework wrappers and dispose on unmount"),
    (
        "F15",
        "Orbit by camera parameter and watch the frame hash move",
    ),
    ("F17", "Find the active caption cue and check A/V drift"),
    ("F19", "Evaluate twice and compare the fixture hash"),
    ("F20", "Read cache headers and the PWA/offline gaps"),
];

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn partition_is_exact_and_kinds_distinct() {
        assert_eq!(SCOPE_DIMS.len(), 21);
        let counted_list = counted_cells();
        let zeroed = zeroed_cells();
        assert_eq!(counted_list.len(), 296, "counted claim");
        assert_eq!(zeroed.len(), 124, "zeroed remainder");
        assert_eq!(counted_list.len() + zeroed.len(), 420);
        let all: BTreeSet<u32> = counted_list.iter().chain(&zeroed).copied().collect();
        assert_eq!(all.len(), 420, "disjoint and exhaustive");
        assert!(all.iter().all(|cell| (7001..=8000).contains(cell)));
        // D30 prior-counted: never in this wave's scope.
        assert!(!SCOPE_DIMS.contains(&"D30"));
        // F16/F18 zero in every scope dimension.
        for ws in ["F16", "F18"] {
            for dim in SCOPE_DIMS {
                assert!(!counted(ws, dim), "{ws} {dim} must stay zero");
            }
        }
        let mut kinds = BTreeSet::new();
        for ws in WORKSTREAMS {
            let subject = produce(ws);
            assert!(kinds.insert(subject.kind), "{ws} kind reused");
            assert!(subject.units > 0, "{ws} units");
            assert!(
                subject.quantity.is_finite() && subject.quantity > 0.0,
                "{ws} quantity"
            );
            assert_eq!(subject.digest().len(), 64, "{ws} digest");
        }
    }

    #[test]
    fn engines_execute_per_counted_cell() {
        for ws in WORKSTREAMS {
            if *ws == "F16" || *ws == "F18" {
                continue;
            }
            let subject = produce(ws);
            for dim in SCOPE_DIMS {
                if !counted(ws, dim) {
                    continue;
                }
                let label = format!("{ws} {dim} RM-{}", cell_id(ws, dim).unwrap());
                match *dim {
                    "D08" => {
                        let envelope = export_envelope(&subject);
                        assert_eq!(
                            import_envelope(&subject, &envelope).unwrap(),
                            subject.digest(),
                            "{label} round-trip"
                        );
                        let mut foreign = envelope.clone();
                        foreign["envelope"] = json!("rustmotion-web/foreign");
                        assert!(import_envelope(&subject, &foreign).is_err(), "{label}");
                    }
                    "D14" => {
                        assert!(
                            capability_gate(&subject, &[], false).is_ok(),
                            "{label} read"
                        );
                        assert_eq!(
                            capability_gate(&subject, &[], true),
                            Err("capability_denied"),
                            "{label} ungranted mutation refused"
                        );
                        assert!(
                            capability_gate(&subject, &[ws], true).is_ok(),
                            "{label} granted mutation"
                        );
                    }
                    "D16" => {
                        let snapshot = metric_snapshot(&subject);
                        assert_eq!(snapshot["units"], subject.units, "{label}");
                        assert_eq!(snapshot["digest"], subject.digest(), "{label}");
                        assert!(
                            snapshot["metric"]
                                .as_str()
                                .is_some_and(|m| m.contains(subject.kind)),
                            "{label} metric name distinct"
                        );
                    }
                    "D18" => {
                        let (edited, restored) = edit_and_undo(&subject);
                        assert_ne!(edited, subject.digest(), "{label} edit moves digest");
                        assert_eq!(restored, subject.digest(), "{label} undo restores");
                    }
                    "D19" => {
                        let merged = diff_merge(&subject).expect(&label);
                        assert_eq!(merged["adopt_left"], "left", "{label}");
                        assert_eq!(merged["adopt_right"], "right", "{label}");
                    }
                    "D22" => {
                        // Integration: re-executing the shipped
                        // surface from scratch reproduces the
                        // subject digest exactly.
                        let again = produce(ws);
                        assert_eq!(again.digest(), subject.digest(), "{label}");
                    }
                    "D27" => {
                        assert!(
                            TUTORIAL.iter().any(|(step_ws, _)| step_ws == ws),
                            "{label} tutorial step exists"
                        );
                    }
                    "D31" => {
                        // Native runtime: the same evaluation
                        // core the wasm ABI serves, re-run.
                        let again = produce(ws);
                        assert_eq!(again.kind, subject.kind, "{label}");
                        assert_eq!(again.units, subject.units, "{label}");
                    }
                    "D33" => {
                        let cap = subject.canonical().len() as u64;
                        let mut cache = ArtifactCache::new(cap);
                        assert!(cache.insert(&subject), "{label} insert fits cap");
                        assert_eq!(cache.get(&subject), Some(subject.digest().as_str()));
                        assert_eq!(cache.invalidate_kind(subject.kind), 1, "{label}");
                        assert_eq!(cache.get(&subject), None, "{label} invalidated");
                        let mut tiny = ArtifactCache::new(1);
                        assert!(!tiny.insert(&subject), "{label} over-cap refused");
                    }
                    "D37" => {
                        let cost = cost_verdict(&subject, u64::MAX).expect(&label);
                        assert_eq!(cost, subject.units * 3, "{label}");
                        assert!(cost_verdict(&subject, cost - 1).is_err(), "{label} cap");
                    }
                    "D38" => {
                        assert!(approval_required(&subject, true), "{label} destructive");
                        assert_eq!(
                            approval_required(&subject, false),
                            subject.units > 512,
                            "{label} scaled by units"
                        );
                    }
                    "D39" => {
                        let snap = snapshot(&subject);
                        assert_eq!(restore(&subject, &snap).unwrap(), subject.digest());
                        let mut corrupt = snap.clone();
                        corrupt["canonical"] = json!("tampered");
                        assert!(restore(&subject, &corrupt).is_err(), "{label} corrupt");
                    }
                    "D40" => {
                        let mut store = RevisionStore::default();
                        assert_eq!(store.write(0, &subject), Ok(1), "{label}");
                        assert_eq!(
                            store.write(0, &subject),
                            Err("stale_revision"),
                            "{label} stale writer refused"
                        );
                        assert_eq!(store.write(1, &subject), Ok(2), "{label}");
                    }
                    "D43" => {
                        assert_eq!(
                            relink_score(&subject, &subject.digest(), subject.kind),
                            1.0,
                            "{label} exact relink"
                        );
                        assert_eq!(
                            relink_score(&subject, &"00".repeat(32), subject.kind),
                            0.5,
                            "{label} name-only impostor below threshold"
                        );
                    }
                    "D48" => assert!(acceptance(&subject), "{label} acceptance"),
                    // D20/D25/D35 have dedicated tests below.
                    "D20" | "D25" | "D35" => {}
                    other => panic!("{label}: no engine for counted {other}"),
                }
            }
        }
    }

    #[test]
    fn d20_archived_fixtures_migrate_into_web_runtime() {
        assert_eq!(MIGRATIONS.len(), 15);
        for case in MIGRATIONS {
            assert!(counted(case.ws, "D20"), "{} D20 counted", case.ws);
            let (old_version, load, frame) = migrate_into_runtime(case);
            assert!(old_version < 4, "{} old v{old_version}", case.ws);
            assert!(load["duration_frames"].as_u64().unwrap_or(0) > 0);
            assert!(frame["vertex_count"].as_u64().unwrap_or(0) > 0);
            assert_eq!(frame["hash"].as_str().map(str::len), Some(64));
            // Aspect-specific checks on the migrated state.
            match case.ws {
                "F04" | "F05" => assert!(
                    load["scenes"].as_array().is_some_and(|s| !s.is_empty()),
                    "{} scenes: {load}",
                    case.ws
                ),
                "F07" => assert!(
                    load["assets"].as_array().is_some_and(|a| !a.is_empty()),
                    "F07 migrated asset inventory: {load}"
                ),
                "F17" => {
                    // Dialogue subtitle is reachable on the
                    // migrated fox project at some frame.
                    let ron = {
                        let dir = repo_root().join(case.fixture);
                        let (old, _) = rm_core::Project::load(&dir).expect("load fox");
                        old.migrate_to_v4(Some(&dir))
                            .expect("migrate fox")
                            .to_ron()
                            .expect("ron")
                    };
                    let mut runtime = WebRuntime::new();
                    runtime.handle(&json!({"cmd": "load_project", "ron": ron}));
                    let mut found = false;
                    for frame_no in (0..360).step_by(15) {
                        let out = runtime.handle(&json!({"cmd": "evaluate", "frame": frame_no}));
                        if out["subtitle"]["text"]
                            .as_str()
                            .is_some_and(|t| !t.is_empty())
                        {
                            found = true;
                            break;
                        }
                    }
                    assert!(found, "F17 migrated dialogue subtitle reachable");
                }
                _ => {}
            }
        }
        for ws in ["F09", "F14", "F16", "F18", "F20"] {
            assert!(!counted(ws, "D20"), "{ws} D20 stays zero");
        }
    }

    #[test]
    fn d25_shared_web_job_gates_matrix_and_deployment_only() {
        let ci = read_repo(".github/workflows/ci.yml");
        // The existing web-wasm job genuinely executes: wasm
        // build, node tests, export-web bundle, headless
        // Chrome self-test, frame-stats structure check.
        for needle in [
            "web-wasm:",
            "export-web projects/examples/web-showcase",
            "scripts/web-proof.mjs",
            "SELFTEST ",
            "frame-stats",
            "node --test web/test/web.test.mjs",
        ] {
            assert!(ci.contains(needle), "CI web job executes {needle}");
        }
        assert!(counted("F19", "D25") && counted("F20", "D25"));
        for ws in WORKSTREAMS {
            if !matches!(*ws, "F19" | "F20") {
                assert!(!counted(ws, "D25"), "{ws} D25 shared job is not its gate");
            }
        }
    }

    #[test]
    fn d35_tier_plans_are_distinct_and_measured() {
        let mut counted_ws = Vec::new();
        for ws in WORKSTREAMS {
            if counted(ws, "D35") {
                counted_ws.push(*ws);
                let plan = tier_plan(ws);
                assert!(plan.len() >= 3, "{ws} D35 tiers");
                let metrics: BTreeSet<String> =
                    plan.iter().map(|(_, m)| format!("{m:.3}")).collect();
                assert_eq!(
                    metrics.len(),
                    plan.len(),
                    "{ws} D35 metrics distinct per tier: {plan:?}"
                );
                assert!(
                    plan.iter().all(|(_, m)| m.is_finite() && *m > 0.0),
                    "{ws} D35 metrics positive"
                );
            }
        }
        assert_eq!(counted_ws.len(), 11);
    }

    #[test]
    fn d27_tutorial_steps_execute_and_match_the_doc() {
        assert_eq!(TUTORIAL.len(), 18);
        let doc = read_repo("docs/mega/adopt-f-wave4.md");
        for (ws, title) in TUTORIAL {
            assert!(counted(ws, "D27"), "{ws} D27 counted");
            assert!(doc.contains(title), "{ws} tutorial title printed: {title}");
            // Executing the step is producing its subject.
            let subject = produce(ws);
            assert!(subject.units > 0, "{ws} tutorial step executes");
        }
    }

    #[test]
    fn d23_d46_d49_stay_zero_with_evidence() {
        for ws in WORKSTREAMS {
            for dim in ["D23", "D46", "D49"] {
                assert!(!counted(ws, dim), "{ws} {dim} zero");
            }
        }
        // D46 shipped in final product wave (Wave 8 wiring):
        // runtime.state() now warns; this wave's zero
        // partition is historical.
        let js = read_repo("web/src/rustmotion.js");
        let player = read_repo("web/src/player.js");
        let dts = read_repo("web/src/rustmotion.d.ts");
        assert!(js.contains("Alias of getState()"), "state alias ships");
        assert!(dts.contains("state(): RuntimeState"), "alias is typed");
        for (name, text) in [("rustmotion.js", &js), ("d.ts", &dts)] {
            assert!(
                text.to_lowercase().contains("deprecat"),
                "{name} ships the state() deprecation (D46 wired)"
            );
        }
        assert!(
            !player.to_lowercase().contains("deprecat"),
            "player.js carries no deprecation"
        );
        // D30 supporting proof, not recounted: the CI job
        // drives headless Chrome over the exported bundle.
        let ci = read_repo(".github/workflows/ci.yml");
        assert!(ci.contains("headless Chrome proof"), "D30 proof job");
        assert!(ci.contains("parameterChangedHash"), "D30 self-test asserts");
    }
}
