// Write-all domain F (F01-F04): TypeScript mirror of
// crates/rm-web/src/write_f_core.rs pure logic. Erasable
// type syntax only; no DOM/GPU/network access. Code-exists,
// unverified (write-only phase). Integrator wires exports.

export type AbiStep =
  | { kind: "alloc"; len: number }
  | { kind: "hostWrite"; len: number }
  | { kind: "call" }
  | { kind: "hostRead"; len: number }
  | { kind: "freeRequest"; len: number }
  | { kind: "freeResponse"; len: number };

export interface AbiPlanVerdict {
  ok: boolean;
  code: string;
  leakedBytes: number;
}

export function validateAbiPlan(steps: AbiStep[], maxPayload: number): AbiPlanVerdict {
  let allocated = 0;
  let freed = 0;
  let stage = 0;
  for (const step of steps) {
    if (step.kind === "alloc") {
      if (stage !== 0 || step.len === 0 || step.len > maxPayload) {
        return { ok: false, code: "wf_abi_alloc", leakedBytes: allocated - freed };
      }
      allocated += step.len;
      stage = 1;
    } else if (step.kind === "hostWrite") {
      if (stage !== 1 || step.len > allocated) {
        return { ok: false, code: "wf_abi_write", leakedBytes: allocated - freed };
      }
      stage = 2;
    } else if (step.kind === "call") {
      if (stage !== 2) return { ok: false, code: "wf_abi_call_order", leakedBytes: allocated - freed };
      stage = 3;
    } else if (step.kind === "hostRead") {
      if (stage !== 3 || step.len === 0 || step.len > maxPayload) {
        return { ok: false, code: "wf_abi_read", leakedBytes: allocated - freed };
      }
      allocated += step.len;
      stage = 4;
    } else {
      if (stage !== 4) return { ok: false, code: "wf_abi_free_order", leakedBytes: allocated - freed };
      freed += step.len;
      if (freed > allocated) return { ok: false, code: "wf_abi_double_free", leakedBytes: 0 };
    }
  }
  const leaked = allocated - freed;
  return { ok: stage === 4 && leaked === 0, code: leaked === 0 && stage === 4 ? "wf_abi_ok" : "wf_abi_leak", leakedBytes: leaked };
}

export interface MemoryGrowth {
  pages: number;
  maxPages: number;
  liveBytes: number;
}

export const WASM_PAGE_BYTES = 65536;

export function planMemoryGrow(mem: MemoryGrowth, wantLive: number): number | null {
  const needPages = Math.ceil(wantLive / WASM_PAGE_BYTES);
  if (needPages > mem.maxPages) return null;
  return Math.max(0, needPages - mem.pages);
}

export interface BatchCommand {
  seq: number;
  name: string;
  mutating: boolean;
  payloadBytes: number;
}

export function validateBatch(
  commands: BatchCommand[],
  atomic: boolean,
  maxPayload: number,
): { ok: boolean; code: string; totalPayloadBytes: number } {
  let total = 0;
  let seenMutating = false;
  for (let i = 0; i < commands.length; i++) {
    const cmd = commands[i];
    total += cmd.payloadBytes;
    if (cmd.seq !== i) return { ok: false, code: "wf_batch_seq_gap", totalPayloadBytes: total };
    if (cmd.name === "" || cmd.payloadBytes === 0) {
      return { ok: false, code: "wf_batch_empty_command", totalPayloadBytes: total };
    }
    if (seenMutating && !cmd.mutating && !atomic) {
      return { ok: false, code: "wf_batch_read_after_write", totalPayloadBytes: total };
    }
    seenMutating = seenMutating || cmd.mutating;
  }
  if (total > maxPayload) return { ok: false, code: "wf_batch_too_large", totalPayloadBytes: total };
  return { ok: true, code: "wf_batch_ok", totalPayloadBytes: total };
}

export function abiCompatibility(host: number, core: number): string {
  if (host === 0 || core === 0) return "wf_abi_invalid";
  if (host === core) return "wf_abi_exact";
  if (host + 1 === core) return "wf_abi_host_one_behind";
  if (core + 1 === host) return "wf_abi_host_one_ahead";
  return "wf_abi_incompatible";
}

export interface DeviceLimits {
  maxTextureDimension2d: number;
  maxBufferBytes: number;
  maxBindGroups: number;
  maxColorAttachments: number;
  maxComputeWorkgroupSizeX: number;
}

export const WEBGPU_BASELINE: DeviceLimits = {
  maxTextureDimension2d: 8192,
  maxBufferBytes: 256 * 1024 * 1024,
  maxBindGroups: 4,
  maxColorAttachments: 8,
  maxComputeWorkgroupSizeX: 256,
};

export function negotiateLimits(
  adapter: DeviceLimits,
  want: DeviceLimits,
): { limits: DeviceLimits; notes: string[] } {
  const notes: string[] = [];
  const clamp = (name: string, w: number, have: number): number => {
    if (w > have) {
      notes.push(name);
      return have;
    }
    return w;
  };
  return {
    limits: {
      maxTextureDimension2d: clamp("texture_dimension_clamped", want.maxTextureDimension2d, adapter.maxTextureDimension2d),
      maxBufferBytes: clamp("buffer_bytes_clamped", want.maxBufferBytes, adapter.maxBufferBytes),
      maxBindGroups: clamp("bind_groups_clamped", want.maxBindGroups, adapter.maxBindGroups),
      maxColorAttachments: clamp("color_attachments_clamped", want.maxColorAttachments, adapter.maxColorAttachments),
      maxComputeWorkgroupSizeX: clamp("workgroup_clamped", want.maxComputeWorkgroupSizeX, adapter.maxComputeWorkgroupSizeX),
    },
    notes,
  };
}

export function deviceLostDecision(attemptsSoFar: number, webgl2Available: boolean): string {
  if (attemptsSoFar < 2) return `recreate:${attemptsSoFar + 1}`;
  return webgl2Available ? "fallback_webgl2" : "give_up_typed";
}

export function featureFallback(feature: string, tier: string): string {
  if (tier === "webgpu") return "native";
  if (feature === "compute_particles") return tier === "webgl2" ? "cpu_particles_capped" : "particles_disabled_named";
  if (feature === "hdr_render_target") return tier === "webgl2" ? "ldr_target_tonemap_cpu" : "ldr_target";
  if (feature === "msaa4") return tier === "webgl2" ? "msaa_if_extension_else_fxaa" : "no_aa_named";
  if (feature === "storage_buffers") return "uniform_buffers_capped";
  if (feature === "timestamp_queries") return "cpu_frame_timing_only";
  return "unknown_feature_refused";
}

export function webgl2ExtensionPlan(available: string[]): {
  usable: boolean;
  missingRequired: string[];
  qualityLosses: string[];
} {
  const required = ["OES_texture_float_linear"];
  const optional: Array<[string, string]> = [
    ["EXT_color_buffer_float", "hdr_targets_become_ldr"],
    ["OES_texture_half_float_linear", "half_float_filtering_off"],
    ["EXT_texture_filter_anisotropic", "anisotropy_capped_1"],
    ["WEBGL_multisampled_render_to_texture", "msaa_off"],
  ];
  const missingRequired = required.filter((r) => !available.includes(r));
  return {
    usable: missingRequired.length === 0,
    missingRequired,
    qualityLosses: optional.filter(([name]) => !available.includes(name)).map(([, loss]) => loss),
  };
}

export function textureFormatFallback(
  want: string,
  renderable: string[],
  filterable: string[],
): string | null {
  const chains: Record<string, string[]> = {
    rgba16float: ["rgba16float", "rgba8unorm", "rgb565"],
    rgba32float: ["rgba32float", "rgba16float", "rgba8unorm"],
    depth32float: ["depth32float", "depth24plus", "depth16unorm"],
    bc7: ["bc7", "astc", "etc2", "rgba8unorm"],
  };
  const chain = chains[want] ?? ["rgba8unorm"];
  return (
    chain.find((f) => renderable.includes(f) && filterable.includes(f)) ??
    chain.find((f) => renderable.includes(f)) ??
    null
  );
}

export interface SemVer {
  major: number;
  minor: number;
  patch: number;
}

export function parseSemVer(text: string): SemVer | null {
  const parts = text.split(".");
  if (parts.length !== 3) return null;
  const nums = parts.map((p) => Number(p));
  if (nums.some((n) => !Number.isInteger(n) || n < 0)) return null;
  return { major: nums[0], minor: nums[1], patch: nums[2] };
}

export function semVerCompatibility(host: SemVer, runtime: SemVer): string {
  if (runtime.major !== host.major) {
    return runtime.major > host.major
      ? "runtime_major_newer_breaking_possible"
      : "runtime_major_older_unsupported";
  }
  if (runtime.minor < host.minor) return "runtime_minor_older_missing_features";
  return "compatible";
}

export function normalizeOptions(
  input: Record<string, string>,
  known: string[],
  deprecated: Array<[string, string]>,
): { values: Record<string, string>; warnings: string[] } | { error: string } {
  const values: Record<string, string> = {};
  const warnings: string[] = [];
  for (const [key, value] of Object.entries(input)) {
    const dep = deprecated.find(([old]) => old === key);
    if (dep) {
      warnings.push(`option ${key} deprecated, use ${dep[1]}`);
      values[dep[1]] = value;
    } else if (known.includes(key)) {
      values[key] = value;
    } else {
      return { error: `wf_unknown_option:${key}` };
    }
  }
  return { values, warnings };
}

export const F04_TUTORIAL_STEPS: Array<[string, string, string]> = [
  ["load", "createPlayer(canvas, sceneUrl)", "player state ready"],
  ["play", "player.play()", "state playing, frame advances"],
  ["seek", "player.seek(2.5)", "position 2500ms, caption updates"],
  ["parameter", "player.setParameter('title', 'Hi')", "frame hash changes"],
  ["dispose", "player.dispose()", "listeners and buffers released"],
];
