// Phase C registration mirror (F04): pack_* JSON bridge command
// catalog, TypeScript side of crates/rm-web/src/
// register_pack_commands.rs. Pure data + request builders;
// the host sends requests through the existing rm_call bridge.
// Erasable type syntax only (Node type-stripping compatible).

export interface PackCommandDescriptor {
  name: string;
  workstream: string;
  module: string;
  summary: string;
  requestFields: string[];
  mutating: boolean;
}

function cmd(
  name: string,
  workstream: string,
  module: string,
  summary: string,
  requestFields: string[],
): PackCommandDescriptor {
  return { name, workstream, module, summary, requestFields, mutating: false };
}

export const PACK_COMMANDS: PackCommandDescriptor[] = [
  cmd("pack_select_tier", "F02", "pack_capability", "Backend tier + fallback chain from a capability probe.", ["wasm", "webgpu_adapter", "webgl2_context", "canvas2d"]),
  cmd("pack_initial_quality", "F10", "pack_capability", "Starting quality tier for probe + backend.", ["tier", "device_memory_gib", "hardware_concurrency"]),
  cmd("pack_worker_plan", "F09", "pack_capability", "Which stages may run off the main thread.", ["web_worker", "offscreen_canvas", "wasm_threads", "shared_array_buffer"]),
  cmd("pack_drawing_buffer", "F02", "pack_capability", "Drawing-buffer size for CSS size, DPR, quality, tier.", ["css_w", "css_h", "dpr", "quality", "tier"]),
  cmd("pack_negotiate_abi", "F01", "pack_api", "Highest common ABI version or typed refusal.", ["host_versions", "core_versions"]),
  cmd("pack_deep_link_parse", "F05", "pack_api", "Parse a player deep-link hash.", ["hash"]),
  cmd("pack_deep_link_format", "F05", "pack_api", "Format a player deep-link hash.", ["scene", "at_seconds", "lang", "captions"]),
  cmd("pack_fixture_hash", "F19", "pack_api", "Fixture hash of a UTF-8 payload for golden checks.", ["text"]),
  cmd("pack_public_api", "F04", "pack_api", "Public JS/TS API inventory with stability.", []),
  cmd("pack_stream_plan", "F07", "pack_assets", "Byte-range plan for resumable asset streaming.", ["total", "chunk_bytes", "already_have"]),
  cmd("pack_retry_delay", "F07", "pack_assets", "Deterministic jittered retry delay.", ["attempt", "base_ms", "cap_ms", "seed"]),
  cmd("pack_choose_storage", "F08", "pack_assets", "OPFS vs IndexedDB vs memory-only choice.", ["opfs", "indexed_db", "largest_asset_bytes"]),
  cmd("pack_quota_admits", "F08", "pack_assets", "Whether an asset fits the storage quota reserve.", ["used", "quota", "incoming", "reserve_fraction"]),
  cmd("pack_cache_control", "F20", "pack_embed", "Cache-Control header for a deployment path.", ["path", "fingerprinted"]),
  cmd("pack_error_info", "F20", "pack_embed", "Retryable flag + hint for an error code.", ["code"]),
  cmd("pack_player_transition", "F05", "pack_player", "Player state-machine transition or typed refusal.", ["state", "command", "position_ms", "duration_ms"]),
  cmd("pack_caption_at", "F17", "pack_player", "Active caption cue at a position.", ["cues", "position_ms"]),
  cmd("pack_av_sync", "F17", "pack_player", "A/V drift + resync advice.", ["video_ms", "audio_ms"]),
  cmd("pack_key_action", "F11", "pack_player", "Keyboard shortcut to player action.", ["key"]),
  cmd("pack_contrast", "F11", "pack_player", "WCAG contrast ratio + AA verdicts.", ["fg", "bg"]),
  cmd("pack_xr_decide", "F16", "pack_xr", "XR session decision model (no device claim).", ["webxr_present", "immersive_vr", "immersive_ar", "local_floor", "bounded_floor", "hand_tracking", "layers", "prefer_ar"]),
  cmd("pack_stream_health", "F18", "pack_xr", "Live-stream health vs latency budget.", ["target_latency_ms", "max_latency_ms", "bitrate_kbps", "observed_latency_ms", "dropped_frames", "total_frames"]),
  cmd("pack_adapt_bitrate", "F18", "pack_xr", "Next bitrate for stream health.", ["current_kbps", "health", "min_kbps", "max_kbps"]),
  cmd("pack_pwa_missing", "F20", "pack_quality", "PWA installability gaps.", ["https", "has_manifest", "has_name", "has_start_url", "has_display_standalone", "has_icon_192", "has_icon_512", "has_service_worker"]),
  cmd("pack_offline_missing", "F20", "pack_quality", "Required assets missing from the offline cache.", ["required", "cached"]),
];

/** Live runtime commands the pack registry must never shadow. */
export const RUNTIME_COMMANDS: string[] = [
  "capabilities",
  "load_project",
  "evaluate",
  "set_parameter",
  "get_state",
  "hash_bytes",
  "three_convert",
  "dispose",
];

export function lookupPackCommand(name: string): PackCommandDescriptor | null {
  return PACK_COMMANDS.find((entry) => entry.name === name) ?? null;
}

export function isPackCommand(name: string): boolean {
  return lookupPackCommand(name) !== null;
}

/** Catalog self-check mirroring the Rust validate_registry. */
export function validatePackCommands(): string[] {
  const problems: string[] = [];
  const seen = new Set<string>();
  for (const entry of PACK_COMMANDS) {
    if (seen.has(entry.name)) problems.push(`duplicate pack command '${entry.name}'`);
    seen.add(entry.name);
    if (!entry.name.startsWith("pack_")) {
      problems.push(`pack command '${entry.name}' lacks pack_ prefix`);
    }
    if (RUNTIME_COMMANDS.includes(entry.name)) {
      problems.push(`pack command '${entry.name}' shadows a runtime command`);
    }
    if (entry.mutating) problems.push(`pack command '${entry.name}' must be read-only`);
    if (!entry.summary) problems.push(`pack command '${entry.name}' lacks a summary`);
  }
  return problems;
}

export type PackRequest = { cmd: string } & Record<string, unknown>;

export interface PackError {
  code: string;
  message: string;
}

export type PackResponse =
  | ({ ok: true } & Record<string, unknown>)
  | { ok: false; error: PackError };

/**
 * Build a bridge request, rejecting unknown commands and
 * fields outside the descriptor so typos fail on the host
 * instead of silently reaching the core.
 */
export function buildPackRequest(
  name: string,
  fields: Record<string, unknown> = {},
): PackRequest {
  const descriptor = lookupPackCommand(name);
  if (!descriptor) throw new Error(`unknown pack command '${name}'`);
  for (const key of Object.keys(fields)) {
    if (!descriptor.requestFields.includes(key) && !OPTIONAL_FIELDS.includes(key)) {
      throw new Error(`pack command '${name}' has no field '${key}'`);
    }
  }
  return { cmd: name, ...fields };
}

/** Probe fields every capability command may carry. */
const OPTIONAL_FIELDS: string[] = [
  "wasm",
  "wasm_simd",
  "wasm_threads",
  "webgpu_adapter",
  "webgl2_context",
  "canvas2d",
  "offscreen_canvas",
  "web_worker",
  "shared_array_buffer",
  "device_memory_gib",
  "hardware_concurrency",
  "max_texture_dim",
  "device_pixel_ratio",
  "touch",
  "coarse_pointer",
];

export function isPackError(response: PackResponse): response is { ok: false; error: PackError } {
  return response.ok === false;
}

/** Narrow an unknown bridge payload to a PackResponse. */
export function asPackResponse(value: unknown): PackResponse | null {
  if (typeof value !== "object" || value === null) return null;
  const record = value as Record<string, unknown>;
  if (record.ok === true) return record as PackResponse;
  if (record.ok === false) {
    const error = record.error as Record<string, unknown> | undefined;
    if (error && typeof error.code === "string" && typeof error.message === "string") {
      return { ok: false, error: { code: error.code, message: error.message } };
    }
  }
  return null;
}
