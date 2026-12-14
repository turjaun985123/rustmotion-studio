//! Phase C registration registry: pack_* JSON bridge commands
//! (F01–F20 decision slice) catalogued and dispatched beside
//! the existing runtime commands. New file only; coordinator
//! declares the module and routes `WebRuntime::handle`
//! fallthrough to `handle_pack_command` in integration.
//!
//! Invariants enforced by `validate_registry` + tests:
//! - every command is `pack_`-prefixed and collides with
//!   neither a live runtime command nor `pack_api::KNOWN_COMMANDS`,
//! - every catalogued command is dispatchable,
//! - all commands are read-only decisions: no project state is
//!   mutated, no DOM/device/network access, deterministic.

use crate::pack_api::{
    format_deep_link, negotiate_abi, parse_deep_link, ApiStability, DeepLink, PUBLIC_API,
};
use crate::pack_assets::{
    choose_storage, quota_admits, retry_delay_ms, stream_plan, StorageBackend,
};
use crate::pack_capability::{
    drawing_buffer, initial_quality, select_tier, worker_plan, BackendTier, CapabilityProbe,
    QualityTier,
};
use crate::pack_embed::{cache_control, error_info};
use crate::register_pack_player::{err, get_bool, get_str, get_u64, handle_player_pack_command};
use serde_json::{json, Value};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PackCommand {
    pub name: &'static str,
    /// Plan 3 workstream, e.g. "F02".
    pub workstream: &'static str,
    /// Rust pack module implementing the decision.
    pub module: &'static str,
    pub summary: &'static str,
    /// Request fields the host sends beside `cmd`.
    pub request_fields: &'static [&'static str],
    /// Pack commands never mutate runtime/project state.
    pub mutating: bool,
}

const fn cmd(
    name: &'static str,
    workstream: &'static str,
    module: &'static str,
    summary: &'static str,
    request_fields: &'static [&'static str],
) -> PackCommand {
    PackCommand {
        name,
        workstream,
        module,
        summary,
        request_fields,
        mutating: false,
    }
}

pub const PACK_COMMANDS: &[PackCommand] = &[
    cmd(
        "pack_select_tier",
        "F02",
        "pack_capability",
        "Backend tier + fallback chain from a capability probe.",
        &["wasm", "webgpu_adapter", "webgl2_context", "canvas2d"],
    ),
    cmd(
        "pack_initial_quality",
        "F10",
        "pack_capability",
        "Starting quality tier for probe + backend.",
        &["tier", "device_memory_gib", "hardware_concurrency"],
    ),
    cmd(
        "pack_worker_plan",
        "F09",
        "pack_capability",
        "Which stages may run off the main thread.",
        &[
            "web_worker",
            "offscreen_canvas",
            "wasm_threads",
            "shared_array_buffer",
        ],
    ),
    cmd(
        "pack_drawing_buffer",
        "F02",
        "pack_capability",
        "Drawing-buffer size for CSS size, DPR, quality, tier.",
        &["css_w", "css_h", "dpr", "quality", "tier"],
    ),
    cmd(
        "pack_negotiate_abi",
        "F01",
        "pack_api",
        "Highest common ABI version or typed refusal.",
        &["host_versions", "core_versions"],
    ),
    cmd(
        "pack_deep_link_parse",
        "F05",
        "pack_api",
        "Parse a player deep-link hash.",
        &["hash"],
    ),
    cmd(
        "pack_deep_link_format",
        "F05",
        "pack_api",
        "Format a player deep-link hash.",
        &["scene", "at_seconds", "lang", "captions"],
    ),
    cmd(
        "pack_fixture_hash",
        "F19",
        "pack_api",
        "Fixture hash of a UTF-8 payload for golden checks.",
        &["text"],
    ),
    cmd(
        "pack_public_api",
        "F04",
        "pack_api",
        "Public JS/TS API inventory with stability.",
        &[],
    ),
    cmd(
        "pack_stream_plan",
        "F07",
        "pack_assets",
        "Byte-range plan for resumable asset streaming.",
        &["total", "chunk_bytes", "already_have"],
    ),
    cmd(
        "pack_retry_delay",
        "F07",
        "pack_assets",
        "Deterministic jittered retry delay.",
        &["attempt", "base_ms", "cap_ms", "seed"],
    ),
    cmd(
        "pack_choose_storage",
        "F08",
        "pack_assets",
        "OPFS vs IndexedDB vs memory-only choice.",
        &["opfs", "indexed_db", "largest_asset_bytes"],
    ),
    cmd(
        "pack_quota_admits",
        "F08",
        "pack_assets",
        "Whether an asset fits the storage quota reserve.",
        &["used", "quota", "incoming", "reserve_fraction"],
    ),
    cmd(
        "pack_cache_control",
        "F20",
        "pack_embed",
        "Cache-Control header for a deployment path.",
        &["path", "fingerprinted"],
    ),
    cmd(
        "pack_error_info",
        "F20",
        "pack_embed",
        "Retryable flag + hint for an error code.",
        &["code"],
    ),
    cmd(
        "pack_player_transition",
        "F05",
        "pack_player",
        "Player state-machine transition or typed refusal.",
        &["state", "command", "position_ms", "duration_ms"],
    ),
    cmd(
        "pack_caption_at",
        "F17",
        "pack_player",
        "Active caption cue at a position.",
        &["cues", "position_ms"],
    ),
    cmd(
        "pack_av_sync",
        "F17",
        "pack_player",
        "A/V drift + resync advice.",
        &["video_ms", "audio_ms"],
    ),
    cmd(
        "pack_key_action",
        "F11",
        "pack_player",
        "Keyboard shortcut to player action.",
        &["key"],
    ),
    cmd(
        "pack_contrast",
        "F11",
        "pack_player",
        "WCAG contrast ratio + AA verdicts.",
        &["fg", "bg"],
    ),
    cmd(
        "pack_xr_decide",
        "F16",
        "pack_xr",
        "XR session decision model (no device claim).",
        &[
            "webxr_present",
            "immersive_vr",
            "immersive_ar",
            "local_floor",
            "bounded_floor",
            "hand_tracking",
            "layers",
            "prefer_ar",
        ],
    ),
    cmd(
        "pack_stream_health",
        "F18",
        "pack_xr",
        "Live-stream health vs latency budget.",
        &[
            "target_latency_ms",
            "max_latency_ms",
            "bitrate_kbps",
            "observed_latency_ms",
            "dropped_frames",
            "total_frames",
        ],
    ),
    cmd(
        "pack_adapt_bitrate",
        "F18",
        "pack_xr",
        "Next bitrate for stream health.",
        &["current_kbps", "health", "min_kbps", "max_kbps"],
    ),
    cmd(
        "pack_pwa_missing",
        "F20",
        "pack_quality",
        "PWA installability gaps.",
        &[
            "https",
            "has_manifest",
            "has_name",
            "has_start_url",
            "has_display_standalone",
            "has_icon_192",
            "has_icon_512",
            "has_service_worker",
        ],
    ),
    cmd(
        "pack_offline_missing",
        "F20",
        "pack_quality",
        "Required assets missing from the offline cache.",
        &["required", "cached"],
    ),
];

/// Live runtime commands (`runtime::WebRuntime::handle`) the
/// pack registry must never shadow.
pub const RUNTIME_COMMANDS: &[&str] = &[
    "capabilities",
    "load_project",
    "evaluate",
    "set_parameter",
    "get_state",
    "hash_bytes",
    "three_convert",
    "run_script",
    "check_script",
    "run_script",
    "check_script",
    "dispose",
];

pub fn lookup_pack_command(name: &str) -> Option<&'static PackCommand> {
    PACK_COMMANDS.iter().find(|entry| entry.name == name)
}

pub fn is_pack_command(name: &str) -> bool {
    lookup_pack_command(name).is_some()
}

fn probe(request: &Value) -> CapabilityProbe {
    CapabilityProbe {
        wasm: get_bool(request, "wasm"),
        wasm_simd: get_bool(request, "wasm_simd"),
        wasm_threads: get_bool(request, "wasm_threads"),
        webgpu_adapter: get_bool(request, "webgpu_adapter"),
        webgl2_context: get_bool(request, "webgl2_context"),
        canvas2d: get_bool(request, "canvas2d"),
        offscreen_canvas: get_bool(request, "offscreen_canvas"),
        web_worker: get_bool(request, "web_worker"),
        shared_array_buffer: get_bool(request, "shared_array_buffer"),
        device_memory_gib: request
            .get("device_memory_gib")
            .and_then(Value::as_f64)
            .map(|v| v as f32),
        hardware_concurrency: get_u64(request, "hardware_concurrency").min(u32::MAX as u64) as u32,
        max_texture_dim: get_u64(request, "max_texture_dim").min(u32::MAX as u64) as u32,
        device_pixel_ratio: request
            .get("device_pixel_ratio")
            .and_then(Value::as_f64)
            .unwrap_or(1.0) as f32,
        touch: get_bool(request, "touch"),
        coarse_pointer: get_bool(request, "coarse_pointer"),
    }
}

fn backend_tier(name: &str) -> Option<BackendTier> {
    Some(match name {
        "unsupported" => BackendTier::Unsupported,
        "canvas2d" => BackendTier::Canvas2d,
        "webgl2" => BackendTier::WebGl2,
        "webgpu" => BackendTier::WebGpu,
        _ => return None,
    })
}

fn quality_tier(name: &str) -> Option<QualityTier> {
    Some(match name {
        "low" => QualityTier::Low,
        "medium" => QualityTier::Medium,
        "high" => QualityTier::High,
        "ultra" => QualityTier::Ultra,
        _ => return None,
    })
}

fn u32_list(request: &Value, key: &str) -> Vec<u32> {
    request
        .get(key)
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(Value::as_u64)
                .map(|v| v.min(u32::MAX as u64) as u32)
                .collect()
        })
        .unwrap_or_default()
}

/// Unified pack-command dispatch. `None` = not a pack command;
/// the runtime answers with its own unknown-command refusal.
pub fn handle_pack_command(request: &Value) -> Option<Value> {
    if let Some(out) = handle_player_pack_command(request) {
        return Some(out);
    }
    let cmd_name = get_str(request, "cmd");
    Some(match cmd_name {
        "pack_select_tier" => {
            let decision = select_tier(&probe(request));
            json!({
                "ok": true,
                "tier": decision.tier.name(),
                "reasons": decision.reasons,
                "fallback_chain": decision
                    .fallback_chain
                    .iter()
                    .map(|tier| tier.name())
                    .collect::<Vec<_>>(),
            })
        }
        "pack_initial_quality" => {
            let Some(tier) = backend_tier(get_str(request, "tier")) else {
                return Some(err(
                    "invalid_tier",
                    format!("unknown backend tier '{}'", get_str(request, "tier")),
                ));
            };
            json!({"ok": true, "quality": initial_quality(&probe(request), tier).name()})
        }
        "pack_worker_plan" => {
            let plan = worker_plan(&probe(request));
            json!({
                "ok": true,
                "parse_off_thread": plan.parse_off_thread,
                "simulate_off_thread": plan.simulate_off_thread,
                "render_off_thread": plan.render_off_thread,
                "threaded_wasm": plan.threaded_wasm,
            })
        }
        "pack_drawing_buffer" => {
            let (Some(quality), Some(tier)) = (
                quality_tier(get_str(request, "quality")),
                backend_tier(get_str(request, "tier")),
            ) else {
                return Some(err("invalid_tier", "unknown quality or backend tier"));
            };
            let dpr = request.get("dpr").and_then(Value::as_f64).unwrap_or(1.0) as f32;
            let (width, height) = drawing_buffer(
                get_u64(request, "css_w").min(u32::MAX as u64) as u32,
                get_u64(request, "css_h").min(u32::MAX as u64) as u32,
                dpr,
                quality,
                tier,
            );
            json!({"ok": true, "width": width, "height": height})
        }
        "pack_negotiate_abi" => {
            match negotiate_abi(
                &u32_list(request, "host_versions"),
                &u32_list(request, "core_versions"),
            ) {
                Ok(version) => json!({"ok": true, "abi": version}),
                Err(code) => err(code, "no common ABI version"),
            }
        }
        "pack_deep_link_parse" => {
            let link = parse_deep_link(get_str(request, "hash"));
            json!({
                "ok": true,
                "scene": link.scene,
                "at_seconds": link.at_seconds,
                "lang": link.lang,
                "captions": link.captions,
            })
        }
        "pack_deep_link_format" => {
            let link = DeepLink {
                scene: request
                    .get("scene")
                    .and_then(Value::as_str)
                    .map(|s| s.to_string()),
                at_seconds: request
                    .get("at_seconds")
                    .and_then(Value::as_f64)
                    .map(|v| v as f32),
                lang: request
                    .get("lang")
                    .and_then(Value::as_str)
                    .map(|s| s.to_string()),
                captions: request.get("captions").and_then(Value::as_bool),
            };
            json!({"ok": true, "hash": format_deep_link(&link)})
        }
        "pack_fixture_hash" => json!({
            "ok": true,
            "hash": crate::pack_api::fixture_hash_hex(get_str(request, "text").as_bytes()),
        }),
        "pack_public_api" => json!({
            "ok": true,
            "api": PUBLIC_API
                .iter()
                .map(|entry| json!({
                    "name": entry.name,
                    "since_major": entry.since_major,
                    "stability": match entry.stability {
                        ApiStability::Stable => "stable",
                        ApiStability::Experimental => "experimental",
                        ApiStability::Deprecated { .. } => "deprecated",
                    },
                }))
                .collect::<Vec<_>>(),
        }),
        "pack_stream_plan" => {
            let ranges = stream_plan(
                get_u64(request, "total"),
                get_u64(request, "chunk_bytes"),
                get_u64(request, "already_have"),
            );
            if ranges.len() > 100_000 {
                return Some(err("plan_too_large", "stream plan exceeds 100000 ranges"));
            }
            json!({
                "ok": true,
                "ranges": ranges
                    .iter()
                    .map(|range| json!({
                        "start": range.start,
                        "end_inclusive": range.end_inclusive,
                    }))
                    .collect::<Vec<_>>(),
            })
        }
        "pack_retry_delay" => json!({
            "ok": true,
            "delay_ms": retry_delay_ms(
                get_u64(request, "attempt").min(u32::MAX as u64) as u32,
                get_u64(request, "base_ms"),
                get_u64(request, "cap_ms"),
                get_u64(request, "seed"),
            ),
        }),
        "pack_choose_storage" => json!({
            "ok": true,
            "storage": match choose_storage(
                get_bool(request, "opfs"),
                get_bool(request, "indexed_db"),
                get_u64(request, "largest_asset_bytes"),
            ) {
                StorageBackend::Opfs => "opfs",
                StorageBackend::IndexedDb => "indexed_db",
                StorageBackend::MemoryOnly => "memory_only",
            },
        }),
        "pack_quota_admits" => {
            let reserve = request
                .get("reserve_fraction")
                .and_then(Value::as_f64)
                .unwrap_or(0.1) as f32;
            json!({
                "ok": true,
                "admits": quota_admits(
                    get_u64(request, "used"),
                    get_u64(request, "quota"),
                    get_u64(request, "incoming"),
                    reserve,
                ),
            })
        }
        "pack_cache_control" => json!({
            "ok": true,
            "cache_control": cache_control(
                get_str(request, "path"),
                get_bool(request, "fingerprinted"),
            ),
        }),
        "pack_error_info" => {
            let info = error_info(get_str(request, "code"));
            json!({
                "ok": true,
                "code": info.code,
                "retryable": info.retryable,
                "hint": info.hint,
            })
        }
        _ => return None,
    })
}

/// Registry self-check for integration/CI.
pub fn validate_registry() -> Vec<String> {
    let mut problems = Vec::new();
    let mut seen: Vec<&str> = Vec::new();
    for entry in PACK_COMMANDS {
        if seen.contains(&entry.name) {
            problems.push(format!("duplicate pack command '{}'", entry.name));
        }
        seen.push(entry.name);
        if !entry.name.starts_with("pack_") {
            problems.push(format!("pack command '{}' lacks pack_ prefix", entry.name));
        }
        if RUNTIME_COMMANDS.contains(&entry.name) {
            problems.push(format!(
                "pack command '{}' shadows a runtime command",
                entry.name
            ));
        }
        if crate::pack_api::KNOWN_COMMANDS.contains(&entry.name) {
            problems.push(format!(
                "pack command '{}' shadows a KNOWN_COMMANDS entry",
                entry.name
            ));
        }
        if entry.mutating {
            problems.push(format!("pack command '{}' must be read-only", entry.name));
        }
        if entry.summary.is_empty() {
            problems.push(format!("pack command '{}' lacks a summary", entry.name));
        }
        if handle_pack_command(&json!({"cmd": entry.name})).is_none() {
            problems.push(format!("pack command '{}' is not dispatchable", entry.name));
        }
    }
    problems
}

/// JSON catalog for the JS host / docs (D04/D26 surface).
pub fn registry_json() -> Value {
    json!({
        "commands": PACK_COMMANDS
            .iter()
            .map(|entry| json!({
                "name": entry.name,
                "workstream": entry.workstream,
                "module": entry.module,
                "summary": entry.summary,
                "request_fields": entry.request_fields,
                "mutating": entry.mutating,
            }))
            .collect::<Vec<_>>(),
        "runtime_commands": RUNTIME_COMMANDS,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn call(request: Value) -> Value {
        handle_pack_command(&request).expect("registered")
    }

    #[test]
    fn registry_is_consistent() {
        let problems = validate_registry();
        assert!(problems.is_empty(), "{problems:?}");
        assert_eq!(PACK_COMMANDS.len(), 25);
    }

    #[test]
    fn tier_and_quality_decisions() {
        let out = call(json!({
            "cmd": "pack_select_tier", "wasm": true,
            "webgpu_adapter": true, "webgl2_context": true, "canvas2d": true
        }));
        assert_eq!(out["tier"], json!("webgpu"));
        let no_wasm = call(json!({"cmd": "pack_select_tier", "webgpu_adapter": true}));
        assert_eq!(no_wasm["tier"], json!("unsupported"));
        let bad = call(json!({"cmd": "pack_initial_quality", "tier": "metal"}));
        assert_eq!(bad["ok"], json!(false));
    }

    #[test]
    fn abi_and_deep_links() {
        let abi = call(json!({
            "cmd": "pack_negotiate_abi",
            "host_versions": [1, 2], "core_versions": [2, 3]
        }));
        assert_eq!(abi["abi"], json!(2));
        let none = call(json!({
            "cmd": "pack_negotiate_abi",
            "host_versions": [1], "core_versions": [2]
        }));
        assert_eq!(none["ok"], json!(false));
        let parsed = call(json!({"cmd": "pack_deep_link_parse", "hash": "#scene=intro&t=1.500"}));
        assert_eq!(parsed["scene"], json!("intro"));
        let formatted = call(json!({
            "cmd": "pack_deep_link_format", "scene": "intro", "at_seconds": 1.5
        }));
        assert!(formatted["hash"]
            .as_str()
            .expect("hash")
            .contains("scene=intro"));
    }

    #[test]
    fn assets_and_deployment() {
        let plan = call(json!({
            "cmd": "pack_stream_plan", "total": 100, "chunk_bytes": 30, "already_have": 0
        }));
        assert_eq!(plan["ranges"].as_array().expect("ranges").len(), 4);
        let storage = call(json!({
            "cmd": "pack_choose_storage", "opfs": true,
            "indexed_db": true, "largest_asset_bytes": 2097152
        }));
        assert_eq!(storage["storage"], json!("opfs"));
        let cache = call(json!({"cmd": "pack_cache_control", "path": "index.html"}));
        assert_eq!(cache["cache_control"], json!("no-cache"));
    }

    #[test]
    fn unknown_and_catalog() {
        assert!(handle_pack_command(&json!({"cmd": "evaluate"})).is_none());
        assert!(is_pack_command("pack_select_tier"));
        assert!(!is_pack_command("evaluate"));
        let catalog = registry_json();
        assert_eq!(
            catalog["commands"].as_array().expect("commands").len(),
            PACK_COMMANDS.len()
        );
    }
}
