// Phase C registration mirror (F04/F05/F11/F16/F18): typed
// request builders for the player/XR/quality pack commands,
// TypeScript side of crates/rm-web/src/register_pack_player.rs.
// Builders only — sending stays with the host bridge.
// Erasable type syntax only (Node type-stripping compatible).

import { buildPackRequest } from "./register-pack-commands.ts";
import type { PackRequest } from "./register-pack-commands.ts";

export type PlayerStateName =
  | "idle"
  | "loading"
  | "ready"
  | "playing"
  | "paused"
  | "seeking"
  | "buffering"
  | "ended"
  | "error";

export type PlayerCommandName =
  | "load"
  | "play"
  | "pause"
  | "seek"
  | "buffer_start"
  | "buffer_end"
  | "ended"
  | "fail"
  | "reset";

export function playerTransitionRequest(
  state: PlayerStateName,
  command: PlayerCommandName,
  positionMs = 0,
  durationMs = 0,
): PackRequest {
  return buildPackRequest("pack_player_transition", {
    state,
    command,
    position_ms: positionMs,
    duration_ms: durationMs,
  });
}

export interface CaptionCueInput {
  start_ms: number;
  end_ms: number;
  text: string;
  lang: string;
}

export function captionAtRequest(cues: CaptionCueInput[], positionMs: number): PackRequest {
  return buildPackRequest("pack_caption_at", { cues, position_ms: positionMs });
}

export function avSyncRequest(videoMs: number, audioMs: number): PackRequest {
  return buildPackRequest("pack_av_sync", { video_ms: videoMs, audio_ms: audioMs });
}

export function keyActionRequest(key: string): PackRequest {
  return buildPackRequest("pack_key_action", { key });
}

export type Rgb = [number, number, number];

export function contrastRequest(fg: Rgb, bg: Rgb): PackRequest {
  return buildPackRequest("pack_contrast", { fg, bg });
}

export interface XrProbeInput {
  webxr_present: boolean;
  immersive_vr: boolean;
  immersive_ar: boolean;
  local_floor: boolean;
  bounded_floor: boolean;
  hand_tracking: boolean;
  layers: boolean;
  prefer_ar: boolean;
}

/** Decision model only: a mode here is not a device claim. */
export function xrDecideRequest(probe: XrProbeInput): PackRequest {
  return buildPackRequest("pack_xr_decide", { ...probe });
}

export interface StreamHealthInput {
  target_latency_ms: number;
  max_latency_ms: number;
  bitrate_kbps: number;
  observed_latency_ms: number;
  dropped_frames: number;
  total_frames: number;
}

export function streamHealthRequest(input: StreamHealthInput): PackRequest {
  return buildPackRequest("pack_stream_health", { ...input });
}

export type StreamHealthName = "healthy" | "degraded" | "over_budget";

export function adaptBitrateRequest(
  currentKbps: number,
  health: StreamHealthName,
  minKbps: number,
  maxKbps: number,
): PackRequest {
  return buildPackRequest("pack_adapt_bitrate", {
    current_kbps: currentKbps,
    health,
    min_kbps: minKbps,
    max_kbps: maxKbps,
  });
}

export interface PwaCriteriaInput {
  https: boolean;
  has_manifest: boolean;
  has_name: boolean;
  has_start_url: boolean;
  has_display_standalone: boolean;
  has_icon_192: boolean;
  has_icon_512: boolean;
  has_service_worker: boolean;
}

export function pwaMissingRequest(criteria: PwaCriteriaInput): PackRequest {
  return buildPackRequest("pack_pwa_missing", { ...criteria });
}

export function offlineMissingRequest(required: string[], cached: string[]): PackRequest {
  return buildPackRequest("pack_offline_missing", { required, cached });
}

export interface CapabilityProbeInput {
  wasm: boolean;
  wasm_simd: boolean;
  wasm_threads: boolean;
  webgpu_adapter: boolean;
  webgl2_context: boolean;
  canvas2d: boolean;
  offscreen_canvas: boolean;
  web_worker: boolean;
  shared_array_buffer: boolean;
  device_memory_gib: number | null;
  hardware_concurrency: number;
  max_texture_dim: number;
  device_pixel_ratio: number;
  touch: boolean;
  coarse_pointer: boolean;
}

export function selectTierRequest(probe: CapabilityProbeInput): PackRequest {
  return buildPackRequest("pack_select_tier", { ...probe });
}

export function workerPlanRequest(probe: CapabilityProbeInput): PackRequest {
  return buildPackRequest("pack_worker_plan", { ...probe });
}

export type BackendTierName = "unsupported" | "canvas2d" | "webgl2" | "webgpu";
export type QualityTierName = "low" | "medium" | "high" | "ultra";

export function initialQualityRequest(
  probe: CapabilityProbeInput,
  tier: BackendTierName,
): PackRequest {
  return buildPackRequest("pack_initial_quality", { ...probe, tier });
}

export function drawingBufferRequest(
  cssW: number,
  cssH: number,
  dpr: number,
  quality: QualityTierName,
  tier: BackendTierName,
): PackRequest {
  return buildPackRequest("pack_drawing_buffer", {
    css_w: cssW,
    css_h: cssH,
    dpr,
    quality,
    tier,
  });
}
