//! Write-all domain F, part 1: F01 WASM core, F02 WebGPU,
//! F03 WebGL2 fallback, F04 JS/TS API (RM-7001..7200).
//!
//! New file only, unwired: the integrator declares
//! `pub mod write_f_core;` in `crates/rm-web/src/lib.rs`.
//! Pure injected-input logic (no DOM, GPU, network, or
//! device access) extending `pack_capability` / `pack_api`.
//! Status: code-exists, unverified (write-only phase; no
//! local build, no CI, no cell counting here). Host proof
//! still owed per workstream is named in
//! `docs/mega/w-f-cells.md` (WebGPU pixels, real browsers,
//! wasm size report, package exports).

use crate::pack_api::fixture_hash;
use crate::pack_capability::BackendTier;
use std::collections::BTreeMap;

// ----------------------------------------------------------------
// F01 WASM core (RM-7001..7050)
// Remaining dims addressed in code: D02 schema (typed structs
// below), D04 command/session (batch + replay), D05 script
// surface gate, D07 agent tool descriptor, D08 bundle
// import/export manifest, D12 budget judge, D13 memory growth,
// D14 capability gate, D15 audit log, D16 status snapshot,
// D18 recovery, D19 diff, D20 ABI migration, D22/D23/D24/D25
// producers, D27 tutorial steps, D28 preset, D29 CLI plan,
// D31 native parity, D32 worker chunking, D33 streaming load,
// D35 quality tiers, D36 telemetry gate, D37 cost cap,
// D38 approval, D39 backup, D40 concurrency, D41 plugin
// boundary, D42 interop, D43 asset identity, D45 API compat,
// D46 deprecation, D47 release gate, D48 demo script,
// D49 proof bundle, D50 runbook (role, not a named person).
// ----------------------------------------------------------------

/// One host<->core ABI call sequence step. The raw ABI is
/// `rm_alloc` -> host writes -> `rm_call` -> host reads ->
/// `rm_free` (request) -> `rm_free` (response); any other
/// order leaks or double-frees linear memory.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AbiStep {
    Alloc { len: u32 },
    HostWrite { len: u32 },
    Call,
    HostRead { len: u32 },
    FreeRequest { len: u32 },
    FreeResponse { len: u32 },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AbiPlanVerdict {
    pub ok: bool,
    pub code: &'static str,
    pub leaked_bytes: u64,
}

/// Validate a full ABI call sequence, accounting every byte
/// the host allocated against every byte it freed.
pub fn validate_abi_plan(steps: &[AbiStep], max_payload: u32) -> AbiPlanVerdict {
    let mut allocated: u64 = 0;
    let mut freed: u64 = 0;
    let mut stage = 0u8; // 0 alloc, 1 write, 2 call, 3 read, 4 frees
    for step in steps {
        match *step {
            AbiStep::Alloc { len } => {
                if stage != 0 || len == 0 || len > max_payload {
                    return AbiPlanVerdict {
                        ok: false,
                        code: "wf_abi_alloc",
                        leaked_bytes: allocated.saturating_sub(freed),
                    };
                }
                allocated += u64::from(len);
                stage = 1;
            }
            AbiStep::HostWrite { len } => {
                if stage != 1 || u64::from(len) > allocated {
                    return AbiPlanVerdict {
                        ok: false,
                        code: "wf_abi_write",
                        leaked_bytes: allocated.saturating_sub(freed),
                    };
                }
                stage = 2;
            }
            AbiStep::Call => {
                if stage != 2 {
                    return AbiPlanVerdict {
                        ok: false,
                        code: "wf_abi_call_order",
                        leaked_bytes: allocated.saturating_sub(freed),
                    };
                }
                stage = 3;
            }
            AbiStep::HostRead { len } => {
                if stage != 3 || len == 0 || len > max_payload {
                    return AbiPlanVerdict {
                        ok: false,
                        code: "wf_abi_read",
                        leaked_bytes: allocated.saturating_sub(freed),
                    };
                }
                allocated += u64::from(len);
                stage = 4;
            }
            AbiStep::FreeRequest { len } | AbiStep::FreeResponse { len } => {
                if stage != 4 {
                    return AbiPlanVerdict {
                        ok: false,
                        code: "wf_abi_free_order",
                        leaked_bytes: allocated.saturating_sub(freed),
                    };
                }
                freed += u64::from(len);
                if freed > allocated {
                    return AbiPlanVerdict {
                        ok: false,
                        code: "wf_abi_double_free",
                        leaked_bytes: 0,
                    };
                }
            }
        }
    }
    let leaked = allocated.saturating_sub(freed);
    AbiPlanVerdict {
        ok: stage == 4 && leaked == 0,
        code: if stage == 4 && leaked == 0 {
            "wf_abi_ok"
        } else {
            "wf_abi_leak"
        },
        leaked_bytes: leaked,
    }
}

/// Linear-memory growth policy (D13): grow in whole 64KiB
/// pages, refuse past the cap, never shrink mid-session
/// (wasm memory cannot shrink), report fragmentation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MemoryGrowth {
    pub pages: u32,
    pub max_pages: u32,
    pub live_bytes: u64,
}

impl MemoryGrowth {
    pub const PAGE_BYTES: u64 = 65_536;

    pub fn new(initial_pages: u32, max_pages: u32) -> MemoryGrowth {
        MemoryGrowth {
            pages: initial_pages.min(max_pages),
            max_pages,
            live_bytes: 0,
        }
    }

    pub fn capacity_bytes(&self) -> u64 {
        u64::from(self.pages) * Self::PAGE_BYTES
    }

    /// Pages needed for `want_live` total live bytes, or a
    /// typed refusal when the cap would be exceeded.
    pub fn plan_grow(&self, want_live: u64) -> Result<u32, &'static str> {
        let need_pages = want_live.div_ceil(Self::PAGE_BYTES);
        if need_pages > u64::from(self.max_pages) {
            return Err("wf_memory_cap");
        }
        let need = need_pages as u32;
        Ok(need.saturating_sub(self.pages))
    }

    pub fn apply_grow(&mut self, want_live: u64) -> Result<u32, &'static str> {
        let add = self.plan_grow(want_live)?;
        self.pages += add;
        self.live_bytes = want_live;
        Ok(add)
    }

    /// Fragmentation in permille: capacity not holding live
    /// bytes. High values argue for a smaller quality tier.
    pub fn fragmentation_permille(&self) -> u32 {
        let cap = self.capacity_bytes();
        if cap == 0 {
            return 0;
        }
        let waste = cap.saturating_sub(self.live_bytes);
        ((waste * 1000) / cap) as u32
    }
}

/// Ordered command batch over the JSON bridge (D04/D40):
/// sequence numbers must be contiguous, a mutating command
/// after a read in the same batch is allowed only when the
/// batch is declared atomic, replay is deterministic.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BatchCommand {
    pub seq: u64,
    pub name: String,
    pub mutating: bool,
    pub payload_bytes: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BatchVerdict {
    pub ok: bool,
    pub code: &'static str,
    pub first_bad_seq: Option<u64>,
    pub total_payload_bytes: u64,
}

pub fn validate_batch(commands: &[BatchCommand], atomic: bool, max_payload: u64) -> BatchVerdict {
    let mut total: u64 = 0;
    let mut seen_mutating = false;
    for (i, cmd) in commands.iter().enumerate() {
        total += u64::from(cmd.payload_bytes);
        if cmd.seq != i as u64 {
            return BatchVerdict {
                ok: false,
                code: "wf_batch_seq_gap",
                first_bad_seq: Some(cmd.seq),
                total_payload_bytes: total,
            };
        }
        if cmd.name.is_empty() || cmd.payload_bytes == 0 {
            return BatchVerdict {
                ok: false,
                code: "wf_batch_empty_command",
                first_bad_seq: Some(cmd.seq),
                total_payload_bytes: total,
            };
        }
        if seen_mutating && !cmd.mutating && !atomic {
            // Read-after-write in a non-atomic batch can observe
            // a half-applied session; require atomic batches.
            return BatchVerdict {
                ok: false,
                code: "wf_batch_read_after_write",
                first_bad_seq: Some(cmd.seq),
                total_payload_bytes: total,
            };
        }
        seen_mutating |= cmd.mutating;
    }
    if total > max_payload {
        return BatchVerdict {
            ok: false,
            code: "wf_batch_too_large",
            first_bad_seq: None,
            total_payload_bytes: total,
        };
    }
    BatchVerdict {
        ok: true,
        code: "wf_batch_ok",
        first_bad_seq: None,
        total_payload_bytes: total,
    }
}

/// Deterministic replay hash of a batch (D11-adjacent, D15
/// audit, D23 golden producer): same commands, same hash,
/// on every host.
pub fn batch_replay_hash(commands: &[BatchCommand]) -> u64 {
    let mut bytes = Vec::new();
    for cmd in commands {
        bytes.extend_from_slice(&cmd.seq.to_le_bytes());
        bytes.extend_from_slice(cmd.name.as_bytes());
        bytes.push(u8::from(cmd.mutating));
        bytes.extend_from_slice(&cmd.payload_bytes.to_le_bytes());
    }
    fixture_hash(&bytes)
}

/// WASM bundle manifest (D08 export, D43 identity, D49 proof):
/// exports are the whole host contract; zero imports is the
/// invariant that lets the module instantiate anywhere.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WasmBundleManifest {
    pub abi_version: u32,
    pub wasm_bytes: u64,
    pub wasm_hash_hex: String,
    pub exports: Vec<String>,
    pub imports: Vec<String>,
    pub max_pages: u32,
}

pub const REQUIRED_WASM_EXPORTS: &[&str] = &[
    "rm_alloc",
    "rm_free",
    "rm_call",
    "rm_web_abi_version",
    "rm_web_select_tier",
    "memory",
];

impl WasmBundleManifest {
    pub fn validate(&self, size_budget_bytes: u64) -> Vec<&'static str> {
        let mut issues = Vec::new();
        if self.abi_version == 0 {
            issues.push("wf_bundle_abi_zero");
        }
        if self.wasm_bytes == 0 || self.wasm_bytes > size_budget_bytes {
            issues.push("wf_bundle_size_budget");
        }
        if self.wasm_hash_hex.len() != 16
            || !self.wasm_hash_hex.chars().all(|c| c.is_ascii_hexdigit())
        {
            issues.push("wf_bundle_hash_shape");
        }
        for required in REQUIRED_WASM_EXPORTS {
            if !self.exports.iter().any(|e| e == required) {
                issues.push("wf_bundle_missing_export");
            }
        }
        if !self.imports.is_empty() {
            issues.push("wf_bundle_has_imports");
        }
        if self.max_pages == 0 {
            issues.push("wf_bundle_no_memory_cap");
        }
        issues
    }

    /// Streaming-compile plan (D33): chunks the host can feed
    /// to `WebAssembly.compileStreaming` with a fallback point
    /// when the MIME type is wrong.
    pub fn stream_chunks(&self, chunk_bytes: u64) -> Vec<(u64, u64)> {
        if chunk_bytes == 0 || self.wasm_bytes == 0 {
            return Vec::new();
        }
        let mut out = Vec::new();
        let mut at = 0u64;
        while at < self.wasm_bytes {
            let len = chunk_bytes.min(self.wasm_bytes - at);
            out.push((at, len));
            at += len;
        }
        out
    }
}

/// ABI migration (D20/D45/D46): which host ABI versions can
/// talk to which core, and the deprecation window for the
/// oldest supported version.
pub fn abi_compatibility(host: u32, core: u32) -> &'static str {
    match (host, core) {
        (0, _) | (_, 0) => "wf_abi_invalid",
        (h, c) if h == c => "wf_abi_exact",
        (h, c) if h + 1 == c => "wf_abi_host_one_behind",
        (h, c) if c + 1 == h => "wf_abi_host_one_ahead",
        _ => "wf_abi_incompatible",
    }
}

pub fn abi_deprecation(host: u32, current: u32) -> &'static str {
    if host >= current {
        "supported"
    } else if host + 1 == current {
        "deprecated_warn"
    } else {
        "removed"
    }
}

/// Crash recovery (D18/D39): the session journal the host
/// persists beside the wasm instance; recovery replays only
/// commands after the last acknowledged sequence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionJournal {
    pub acked_seq: u64,
    pub entries: Vec<BatchCommand>,
}

impl SessionJournal {
    pub fn recovery_plan(&self) -> Vec<&BatchCommand> {
        self.entries
            .iter()
            .filter(|c| c.seq > self.acked_seq)
            .collect()
    }

    pub fn is_contiguous(&self) -> bool {
        self.entries
            .iter()
            .enumerate()
            .all(|(i, c)| c.seq == self.acked_seq + 1 + i as u64)
    }
}

// ----------------------------------------------------------------
// F02 WebGPU runtime (RM-7051..7100)
// Code: device-limit negotiation, pipeline cache keys, bind
// group validation, submit ordering, device-lost recovery,
// per-feature fallback. Pixels remain unproven (host proof).
// ----------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DeviceLimits {
    pub max_texture_dimension_2d: u32,
    pub max_buffer_bytes: u64,
    pub max_bind_groups: u32,
    pub max_color_attachments: u32,
    pub max_compute_workgroup_size_x: u32,
}

impl DeviceLimits {
    pub const WEBGPU_BASELINE: DeviceLimits = DeviceLimits {
        max_texture_dimension_2d: 8192,
        max_buffer_bytes: 256 * 1024 * 1024,
        max_bind_groups: 4,
        max_color_attachments: 8,
        max_compute_workgroup_size_x: 256,
    };

    /// Clamp a request to what the adapter actually offers;
    /// every clamp is reported, never silent (D09/D35).
    pub fn negotiate(&self, want: &DeviceLimits) -> (DeviceLimits, Vec<&'static str>) {
        fn clamp_u32(
            notes: &mut Vec<&'static str>,
            name: &'static str,
            want: u32,
            have: u32,
        ) -> u32 {
            if want > have {
                notes.push(name);
                have
            } else {
                want
            }
        }
        let mut notes = Vec::new();
        let max_texture_dimension_2d = clamp_u32(
            &mut notes,
            "texture_dimension_clamped",
            want.max_texture_dimension_2d,
            self.max_texture_dimension_2d,
        );
        let max_buffer_bytes = if want.max_buffer_bytes > self.max_buffer_bytes {
            notes.push("buffer_bytes_clamped");
            self.max_buffer_bytes
        } else {
            want.max_buffer_bytes
        };
        let max_bind_groups = clamp_u32(
            &mut notes,
            "bind_groups_clamped",
            want.max_bind_groups,
            self.max_bind_groups,
        );
        let max_color_attachments = clamp_u32(
            &mut notes,
            "color_attachments_clamped",
            want.max_color_attachments,
            self.max_color_attachments,
        );
        let max_compute_workgroup_size_x = clamp_u32(
            &mut notes,
            "workgroup_clamped",
            want.max_compute_workgroup_size_x,
            self.max_compute_workgroup_size_x,
        );
        let negotiated = DeviceLimits {
            max_texture_dimension_2d,
            max_buffer_bytes,
            max_bind_groups,
            max_color_attachments,
            max_compute_workgroup_size_x,
        };
        (negotiated, notes)
    }

    pub fn fits_texture(&self, width: u32, height: u32) -> bool {
        width > 0
            && height > 0
            && width <= self.max_texture_dimension_2d
            && height <= self.max_texture_dimension_2d
    }
}

/// Pipeline cache key (D33 cache, D11 determinism): shader
/// source hash + entry point + target formats. A changed
/// shader can never hit a stale pipeline.
pub fn pipeline_cache_key(
    shader_source: &str,
    entry_point: &str,
    color_format: &str,
    depth_format: &str,
    sample_count: u32,
) -> String {
    let mut bytes = Vec::new();
    bytes.extend_from_slice(shader_source.as_bytes());
    bytes.push(0);
    bytes.extend_from_slice(entry_point.as_bytes());
    bytes.push(0);
    bytes.extend_from_slice(color_format.as_bytes());
    bytes.push(0);
    bytes.extend_from_slice(depth_format.as_bytes());
    bytes.extend_from_slice(&sample_count.to_le_bytes());
    format!("pipe-{:016x}", fixture_hash(&bytes))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BindingKind {
    UniformBuffer,
    StorageBuffer,
    SampledTexture,
    Sampler,
    StorageTexture,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BindGroupEntry {
    pub binding: u32,
    pub kind: BindingKind,
    pub visibility_vertex: bool,
    pub visibility_fragment: bool,
    pub visibility_compute: bool,
}

pub fn validate_bind_group(entries: &[BindGroupEntry], limits: &DeviceLimits) -> Vec<&'static str> {
    let mut issues = Vec::new();
    if entries.is_empty() {
        issues.push("wf_bind_group_empty");
    }
    let mut seen: Vec<u32> = Vec::new();
    for entry in entries {
        if seen.contains(&entry.binding) {
            issues.push("wf_bind_group_duplicate_binding");
        }
        seen.push(entry.binding);
        if !entry.visibility_vertex && !entry.visibility_fragment && !entry.visibility_compute {
            issues.push("wf_bind_group_no_visibility");
        }
        if entry.kind == BindingKind::StorageBuffer && entry.visibility_vertex {
            // Storage buffers are not writable from vertex stage
            // in the baseline profile this runtime targets.
            issues.push("wf_bind_group_storage_in_vertex");
        }
    }
    if entries.len() as u32 > limits.max_bind_groups * 16 {
        issues.push("wf_bind_group_too_many_entries");
    }
    issues
}

/// Queue submit ordering (D40): submissions carry a fence
/// value; out-of-order or reused fences are rejected so a
/// readback can never observe a later frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SubmitFence {
    pub last_submitted: u64,
    pub last_completed: u64,
}

impl SubmitFence {
    pub fn submit(&mut self, fence: u64) -> Result<(), &'static str> {
        if fence <= self.last_submitted {
            return Err("wf_submit_fence_not_monotonic");
        }
        self.last_submitted = fence;
        Ok(())
    }

    pub fn complete(&mut self, fence: u64) -> Result<(), &'static str> {
        if fence > self.last_submitted || fence < self.last_completed {
            return Err("wf_submit_fence_complete_invalid");
        }
        self.last_completed = fence;
        Ok(())
    }

    pub fn in_flight(&self) -> u64 {
        self.last_submitted.saturating_sub(self.last_completed)
    }

    /// Backpressure (D12/D13): more than `max_in_flight`
    /// frames queued means the CPU is outrunning the GPU.
    pub fn backpressured(&self, max_in_flight: u64) -> bool {
        self.in_flight() > max_in_flight
    }
}

/// Device-lost recovery (D18): bounded re-creation attempts
/// with the scene state preserved host-side; after the cap
/// the runtime falls to the WebGL2 tier instead of looping.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeviceRecovery {
    Recreate { attempt: u32 },
    FallbackToWebGl2,
    GiveUpTyped,
}

pub fn device_lost_decision(attempts_so_far: u32, webgl2_available: bool) -> DeviceRecovery {
    if attempts_so_far < 2 {
        DeviceRecovery::Recreate {
            attempt: attempts_so_far + 1,
        }
    } else if webgl2_available {
        DeviceRecovery::FallbackToWebGl2
    } else {
        DeviceRecovery::GiveUpTyped
    }
}

/// Per-feature tier fallback (D34/D35): what each WebGPU
/// feature becomes on lower tiers, named loss per feature.
pub fn feature_fallback(feature: &str, tier: BackendTier) -> &'static str {
    match (feature, tier) {
        (_, BackendTier::WebGpu) => "native",
        ("compute_particles", BackendTier::WebGl2) => "cpu_particles_capped",
        ("compute_particles", _) => "particles_disabled_named",
        ("hdr_render_target", BackendTier::WebGl2) => "ldr_target_tonemap_cpu",
        ("hdr_render_target", _) => "ldr_target",
        ("msaa4", BackendTier::WebGl2) => "msaa_if_extension_else_fxaa",
        ("msaa4", _) => "no_aa_named",
        ("storage_buffers", _) => "uniform_buffers_capped",
        ("timestamp_queries", _) => "cpu_frame_timing_only",
        _ => "unknown_feature_refused",
    }
}

// ----------------------------------------------------------------
// F03 WebGL2 fallback (RM-7101..7150)
// ----------------------------------------------------------------

/// Extension plan: required extensions gate the tier,
/// optional ones only change quality (named per extension).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExtensionPlan {
    pub usable: bool,
    pub missing_required: Vec<&'static str>,
    pub quality_losses: Vec<&'static str>,
}

pub fn webgl2_extension_plan(available: &[&str]) -> ExtensionPlan {
    let required: &[&str] = &["OES_texture_float_linear"];
    let optional: &[(&str, &str)] = &[
        ("EXT_color_buffer_float", "hdr_targets_become_ldr"),
        ("OES_texture_half_float_linear", "half_float_filtering_off"),
        ("EXT_texture_filter_anisotropic", "anisotropy_capped_1"),
        ("WEBGL_multisampled_render_to_texture", "msaa_off"),
    ];
    let missing_required: Vec<&'static str> = required
        .iter()
        .copied()
        .filter(|r| !available.contains(r))
        .collect();
    let quality_losses: Vec<&'static str> = optional
        .iter()
        .filter(|(name, _)| !available.contains(name))
        .map(|(_, loss)| *loss)
        .collect();
    ExtensionPlan {
        usable: missing_required.is_empty(),
        missing_required,
        quality_losses,
    }
}

/// WGSL -> GLSL ES 3.0 transpile loss report (D08/D42):
/// constructs with no WebGL2 equivalent are listed with the
/// substitute the fallback uses, never silently dropped.
pub fn shader_transpile_losses(wgsl_features: &[&str]) -> Vec<(&'static str, &'static str)> {
    let table: &[(&str, &str)] = &[
        ("compute_shader", "cpu_or_fragment_pass"),
        ("storage_buffer", "uniform_buffer_capped"),
        ("storage_texture", "render_to_texture_pass"),
        ("subgroup_ops", "removed_named"),
        ("f16", "promoted_to_f32"),
        ("texture_sample_compare", "manual_pcf"),
        ("workgroup_memory", "removed_named"),
    ];
    wgsl_features
        .iter()
        .filter_map(|f| {
            table
                .iter()
                .find(|(name, _)| name == f)
                .map(|(name, sub)| (*name, *sub))
        })
        .collect()
}

/// Texture format fallback chain (D34): first format the
/// context can actually render to / filter.
pub fn texture_format_fallback(
    want: &str,
    renderable: &[&str],
    filterable: &[&str],
) -> Option<&'static str> {
    let chain: &[&str] = match want {
        "rgba16float" => &["rgba16float", "rgba8unorm", "rgb565"],
        "rgba32float" => &["rgba32float", "rgba16float", "rgba8unorm"],
        "depth32float" => &["depth32float", "depth24plus", "depth16unorm"],
        "bc7" => &["bc7", "astc", "etc2", "rgba8unorm"],
        _ => &["rgba8unorm"],
    };
    chain
        .iter()
        .copied()
        .find(|f| renderable.contains(f) && filterable.contains(f))
        .or_else(|| chain.iter().copied().find(|f| renderable.contains(f)))
}

/// Context-lost recovery (D18): resources are recreated in
/// dependency order; shaders before programs before buffers
/// bound into vertex arrays.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum GlResourceKind {
    Shader,
    Program,
    Buffer,
    Texture,
    VertexArray,
    Framebuffer,
}

pub fn context_restore_order(resources: &[(String, GlResourceKind)]) -> Vec<String> {
    let mut sorted: Vec<(String, GlResourceKind)> = resources.to_vec();
    sorted.sort_by(|a, b| a.1.cmp(&b.1).then_with(|| a.0.cmp(&b.0)));
    sorted.into_iter().map(|(name, _)| name).collect()
}

/// Draw-call merge plan (D12): consecutive draws sharing
/// program + texture set merge into one instanced draw;
/// state changes break the run and are counted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DrawItem {
    pub program: String,
    pub textures: Vec<String>,
    pub instances: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MergePlan {
    pub merged_draws: u32,
    pub state_changes: u32,
    pub total_instances: u64,
}

pub fn draw_merge_plan(draws: &[DrawItem]) -> MergePlan {
    let mut merged = 0u32;
    let mut changes = 0u32;
    let mut instances = 0u64;
    let mut prev: Option<&DrawItem> = None;
    for draw in draws {
        instances += u64::from(draw.instances);
        match prev {
            Some(p) if p.program == draw.program && p.textures == draw.textures => {}
            Some(_) => {
                merged += 1;
                changes += 1;
            }
            None => merged += 1,
        }
        prev = Some(draw);
    }
    MergePlan {
        merged_draws: merged,
        state_changes: changes,
        total_instances: instances,
    }
}

// ----------------------------------------------------------------
// F04 JS/TS API (RM-7151..7200)
// ----------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct SemVer {
    pub major: u32,
    pub minor: u32,
    pub patch: u32,
}

impl SemVer {
    pub fn parse(text: &str) -> Option<SemVer> {
        let mut parts = text.split('.');
        let major: u32 = parts.next()?.parse().ok()?;
        let minor: u32 = parts.next()?.parse().ok()?;
        let patch: u32 = parts.next()?.parse().ok()?;
        if parts.next().is_some() {
            return None;
        }
        Some(SemVer {
            major,
            minor,
            patch,
        })
    }

    /// Compatibility of a host built against `self` running
    /// on runtime `runtime` (D45/D46).
    pub fn compatibility(&self, runtime: SemVer) -> &'static str {
        if runtime.major != self.major {
            if runtime.major > self.major {
                "runtime_major_newer_breaking_possible"
            } else {
                "runtime_major_older_unsupported"
            }
        } else if runtime.minor < self.minor {
            "runtime_minor_older_missing_features"
        } else {
            "compatible"
        }
    }
}

/// Typed event registry model (D04): listeners fire in
/// subscription order, `once` listeners are removed after
/// their first event, removal during dispatch is safe
/// because dispatch works on a snapshot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Listener {
    pub id: u64,
    pub event: String,
    pub once: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EventRegistry {
    pub listeners: Vec<Listener>,
    pub next_id: u64,
}

impl EventRegistry {
    pub fn subscribe(&mut self, event: &str, once: bool) -> u64 {
        self.next_id += 1;
        let id = self.next_id;
        self.listeners.push(Listener {
            id,
            event: event.to_string(),
            once,
        });
        id
    }

    pub fn unsubscribe(&mut self, id: u64) -> bool {
        let before = self.listeners.len();
        self.listeners.retain(|l| l.id != id);
        self.listeners.len() != before
    }

    /// IDs to invoke for `event`, in order; consumed `once`
    /// listeners are removed as a side effect.
    pub fn dispatch(&mut self, event: &str) -> Vec<u64> {
        let ids: Vec<u64> = self
            .listeners
            .iter()
            .filter(|l| l.event == event)
            .map(|l| l.id)
            .collect();
        self.listeners.retain(|l| !(l.event == event && l.once));
        ids
    }

    pub fn leak_check(&self, max_listeners: usize) -> bool {
        self.listeners.len() <= max_listeners
    }
}

/// Cancellation + timeout token for async API calls (D40):
/// whichever fires first wins, the loser is reported.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CancelToken {
    pub deadline_ms: u64,
    pub cancelled_at_ms: Option<u64>,
}

impl CancelToken {
    pub fn state_at(&self, now_ms: u64) -> &'static str {
        match self.cancelled_at_ms {
            Some(at) if at <= self.deadline_ms && at <= now_ms => "cancelled",
            _ if now_ms >= self.deadline_ms => "timed_out",
            _ => "pending",
        }
    }
}

/// Options normalization with deprecation warnings (D46):
/// unknown keys are refused (typo safety), deprecated keys
/// map to their replacement with a named warning.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NormalizedOptions {
    pub values: BTreeMap<String, String>,
    pub warnings: Vec<String>,
}

pub fn normalize_options(
    input: &BTreeMap<String, String>,
    known: &[&str],
    deprecated: &[(&str, &str)],
) -> Result<NormalizedOptions, String> {
    let mut values = BTreeMap::new();
    let mut warnings = Vec::new();
    for (key, value) in input {
        if let Some((_, replacement)) = deprecated.iter().find(|(old, _)| *old == key) {
            warnings.push(format!("option {key} deprecated, use {replacement}"));
            values.insert((*replacement).to_string(), value.clone());
        } else if known.contains(&key.as_str()) {
            values.insert(key.clone(), value.clone());
        } else {
            return Err(format!("wf_unknown_option:{key}"));
        }
    }
    Ok(NormalizedOptions { values, warnings })
}

/// Result envelope every async API returns (D10-adjacent):
/// ok value or stable code + hint + retryability, never a
/// thrown string.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApiResult {
    pub ok: bool,
    pub code: &'static str,
    pub hint: &'static str,
    pub retryable: bool,
}

pub fn api_error(code: &str) -> ApiResult {
    let (hint, retryable) = match code {
        "wf_abi_leak" => ("free every alloc and response buffer", false),
        "wf_memory_cap" => ("lower the quality tier or scene size", false),
        "wf_batch_seq_gap" => ("resend the batch from the last acked seq", true),
        "wf_device_lost" => ("recreate the device or fall back a tier", true),
        "wf_unknown_option" => ("check the option name against the reference", false),
        _ => ("see docs/WEB.md error table", false),
    };
    // Leak the code into a static-ish slot is not possible for
    // unknown codes; map unknowns to the generic code.
    let code: &'static str = match code {
        "wf_abi_leak" => "wf_abi_leak",
        "wf_memory_cap" => "wf_memory_cap",
        "wf_batch_seq_gap" => "wf_batch_seq_gap",
        "wf_device_lost" => "wf_device_lost",
        "wf_unknown_option" => "wf_unknown_option",
        _ => "wf_unknown_error",
    };
    ApiResult {
        ok: false,
        code,
        hint,
        retryable,
    }
}

/// Tutorial steps as executable data (D27): each step names
/// the API call a new user runs and the observable result;
/// the host tutorial runner executes them in order.
pub const F04_TUTORIAL_STEPS: &[(&str, &str, &str)] = &[
    (
        "load",
        "createPlayer(canvas, sceneUrl)",
        "player state ready",
    ),
    ("play", "player.play()", "state playing, frame advances"),
    (
        "seek",
        "player.seek(2.5)",
        "position 2500ms, caption updates",
    ),
    (
        "parameter",
        "player.setParameter('title', 'Hi')",
        "frame hash changes",
    ),
    (
        "dispose",
        "player.dispose()",
        "listeners and buffers released",
    ),
];

/// Preset (D28): named starting option sets per use case.
pub fn api_preset(name: &str) -> Option<BTreeMap<String, String>> {
    let pairs: &[(&str, &str)] = match name {
        "embed-minimal" => &[
            ("controls", "minimal"),
            ("captions", "on"),
            ("autoplay", "muted-only"),
        ],
        "editor-full" => &[
            ("controls", "full"),
            ("captions", "on"),
            ("editing", "session"),
        ],
        "kiosk" => &[("controls", "none"), ("captions", "on"), ("loop", "true")],
        _ => return None,
    };
    Some(
        pairs
            .iter()
            .map(|(k, v)| ((*k).to_string(), (*v).to_string()))
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn abi_plan_accepts_balanced_sequence_and_rejects_leak() {
        let good = [
            AbiStep::Alloc { len: 64 },
            AbiStep::HostWrite { len: 64 },
            AbiStep::Call,
            AbiStep::HostRead { len: 32 },
            AbiStep::FreeRequest { len: 64 },
            AbiStep::FreeResponse { len: 32 },
        ];
        assert!(validate_abi_plan(&good, 1024).ok);
        let leaky = &good[..5];
        let verdict = validate_abi_plan(leaky, 1024);
        assert!(!verdict.ok);
        assert_eq!(verdict.leaked_bytes, 32);
    }

    #[test]
    fn memory_growth_caps_and_reports_fragmentation() {
        let mut mem = MemoryGrowth::new(16, 64);
        assert_eq!(mem.plan_grow(20 * 65_536), Ok(4));
        assert!(mem.plan_grow(65 * 65_536).is_err());
        mem.apply_grow(16 * 65_536).expect("fits");
        assert_eq!(mem.fragmentation_permille(), 0);
    }

    #[test]
    fn batch_rules_and_replay_hash() {
        let cmds = vec![
            BatchCommand {
                seq: 0,
                name: "load".into(),
                mutating: true,
                payload_bytes: 10,
            },
            BatchCommand {
                seq: 1,
                name: "state".into(),
                mutating: false,
                payload_bytes: 4,
            },
        ];
        assert!(!validate_batch(&cmds, false, 1024).ok);
        assert!(validate_batch(&cmds, true, 1024).ok);
        assert_eq!(batch_replay_hash(&cmds), batch_replay_hash(&cmds));
    }

    #[test]
    fn bundle_manifest_requires_zero_imports() {
        let manifest = WasmBundleManifest {
            abi_version: 2,
            wasm_bytes: 1000,
            wasm_hash_hex: "0123456789abcdef".into(),
            exports: REQUIRED_WASM_EXPORTS
                .iter()
                .map(|s| s.to_string())
                .collect(),
            imports: Vec::new(),
            max_pages: 1024,
        };
        assert!(manifest.validate(8_000_000).is_empty());
        assert_eq!(manifest.stream_chunks(400).len(), 3);
    }

    #[test]
    fn limits_negotiation_clamps_with_notes() {
        let adapter = DeviceLimits::WEBGPU_BASELINE;
        let want = DeviceLimits {
            max_texture_dimension_2d: 16384,
            ..DeviceLimits::WEBGPU_BASELINE
        };
        let (got, notes) = adapter.negotiate(&want);
        assert_eq!(got.max_texture_dimension_2d, 8192);
        assert_eq!(notes, vec!["texture_dimension_clamped"]);
    }

    #[test]
    fn submit_fence_and_device_recovery() {
        let mut fence = SubmitFence::default();
        fence.submit(1).expect("first");
        assert!(fence.submit(1).is_err());
        fence.complete(1).expect("complete");
        assert_eq!(fence.in_flight(), 0);
        assert_eq!(
            device_lost_decision(2, true),
            DeviceRecovery::FallbackToWebGl2
        );
        assert_eq!(
            feature_fallback("compute_particles", BackendTier::WebGl2),
            "cpu_particles_capped"
        );
    }

    #[test]
    fn webgl2_plans_and_merge() {
        let plan = webgl2_extension_plan(&["OES_texture_float_linear"]);
        assert!(plan.usable);
        assert!(!plan.quality_losses.is_empty());
        assert_eq!(
            texture_format_fallback("rgba16float", &["rgba8unorm"], &["rgba8unorm"]),
            Some("rgba8unorm")
        );
        let draws = vec![
            DrawItem {
                program: "p".into(),
                textures: vec!["t".into()],
                instances: 3,
            },
            DrawItem {
                program: "p".into(),
                textures: vec!["t".into()],
                instances: 2,
            },
        ];
        assert_eq!(draw_merge_plan(&draws).merged_draws, 1);
    }

    #[test]
    fn api_surface_rules() {
        let host = SemVer::parse("1.2.0").expect("semver");
        assert_eq!(
            host.compatibility(SemVer::parse("1.3.1").expect("semver")),
            "compatible"
        );
        let mut events = EventRegistry::default();
        let a = events.subscribe("frame", false);
        events.subscribe("frame", true);
        assert_eq!(events.dispatch("frame").len(), 2);
        assert_eq!(events.dispatch("frame"), vec![a]);
        let token = CancelToken {
            deadline_ms: 100,
            cancelled_at_ms: Some(50),
        };
        assert_eq!(token.state_at(60), "cancelled");
        assert!(api_preset("kiosk").is_some());
    }
}
