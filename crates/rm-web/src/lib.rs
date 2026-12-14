//! Web runtime tier (Wave 10 RM-1203/1204/1231/1232;
//! Wave 19 RM-1651..1700).
//!
//! The shared deterministic evaluation core lives in
//! [`runtime`]: load a project, evaluate any frame into a
//! flat-shaded draw list, present it from JS through WebGPU,
//! WebGL2, or Canvas2D (`web/src/rustmotion.js`). Browser
//! rendering is proven in CI by headless Chrome screenshot +
//! self-test DOM assertions (web-wasm job). Character meshes
//! render as placement proxies in this tier; see docs/WEB.md
//! for the exact native-vs-web differences.
#![deny(unsafe_code)]

pub mod budget;
pub mod runtime;
pub mod script;

// Phase B wiring: mega write-all modules (docs/mega/*-cells.md).
pub mod pack_api;
pub mod pack_assets;
pub mod pack_capability;
pub mod pack_embed;
pub mod pack_player;
pub mod pack_quality;
pub mod pack_xr;

// Phase C wiring: pack command registration (docs/mega/c-scriptweb-cells.md).
pub mod evidence_ef_catalog;
pub mod evidence_ef_context;

// Phase F wiring: E+F catalog + surface logic (docs/mega/f-ef-cells.md).
pub mod evidence2_ef_catalog;
pub mod evidence2_ef_surface;

// Phase G wiring: E+F cell-grade + remaining tranche
// (docs/mega/g-ef-cells.md).
pub mod evidence3_ef_cells;
pub mod evidence3_ef_remaining;
pub mod register_pack_commands;
pub mod register_pack_player;

// Fix phase Domain C wiring: Phase H E+F enforcement slice
// merged whole with mega/h-cdef; wired but UNCOUNTED pending
// the Domain E/F audits (docs/mega/fix-c-audit.md).
pub mod proof_cdef_enforce;

// Fix phase Domain F wiring: write-all F modules
// (docs/mega/w-f-cells.md) + partition registry. Logic is
// unmounted infrastructure; counting is adjudicated in
// docs/mega/fix-f-audit.md, not by declaration here.
pub mod domain_f_registry;
pub mod write_f_cells;
pub mod write_f_core;
pub mod write_f_interact;
pub mod write_f_media;
pub mod write_f_player;
pub mod write_f_runtime;

use rm_core::render_graph::{
    feature_matrix, graph_for_project, select_web_tier, BackendTier, RendererContract,
};
use rm_core::Project;
use serde::{Deserialize, Serialize};

/// ABI version of the wasm exports below. v2 adds the JSON
/// command bridge (`rm_alloc`/`rm_free`/`rm_call`).
pub const ABI_VERSION: u32 = 2;

thread_local! {
    static RUNTIME: std::cell::RefCell<runtime::WebRuntime> =
        std::cell::RefCell::new(runtime::WebRuntime::new());
}

/// Allocate `len` bytes in wasm linear memory for a request.
/// The host must return the buffer with `rm_free(ptr, len)`.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn rm_alloc(len: u32) -> u32 {
    let buffer = vec![0u8; len as usize].into_boxed_slice();
    let ptr = buffer.as_ptr();
    std::mem::forget(buffer);
    ptr as u32
}

/// Free a buffer from `rm_alloc` or a `rm_call` response.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn rm_free(ptr: u32, len: u32) {
    if ptr == 0 || len == 0 {
        return;
    }
    // SAFETY: ptr/len come from rm_alloc or a rm_call response,
    // both leaked boxed slices of exactly `len` bytes.
    unsafe {
        drop(Box::from_raw(std::ptr::slice_from_raw_parts_mut(
            ptr as *mut u8,
            len as usize,
        )));
    }
}

/// Run one JSON command (see `runtime::WebRuntime::handle`).
/// Returns packed `(out_ptr << 32) | out_len`; the host reads
/// the UTF-8 JSON response and frees it with `rm_free`.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn rm_call(ptr: u32, len: u32) -> u64 {
    // SAFETY: host wrote `len` initialized bytes at `ptr`.
    let request = unsafe { std::slice::from_raw_parts(ptr as *const u8, len as usize) };
    let text = String::from_utf8_lossy(request).into_owned();
    let response = RUNTIME.with(|runtime| runtime.borrow_mut().handle_json(&text));
    let bytes = response.into_bytes().into_boxed_slice();
    let out_len = bytes.len() as u64;
    let out_ptr = bytes.as_ptr() as u64;
    std::mem::forget(bytes);
    (out_ptr << 32) | out_len
}

#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn rm_web_abi_version() -> u32 {
    ABI_VERSION
}

/// Tier selection for a browser: 1 = WebGPU, 2 = WebGL2,
/// 0 = unsupported (typed refusal at the JS boundary).
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn rm_web_select_tier(webgpu_available: u32, webgl2_available: u32) -> u32 {
    match select_web_tier(webgpu_available != 0, webgl2_available != 0) {
        Some(BackendTier::WebGpu) => 1,
        Some(BackendTier::WebGl2) => 2,
        _ => 0,
    }
}

/// Canvas presentation descriptor (RM-1231): what the JS host
/// must provide. `offscreen` requests an OffscreenCanvas so
/// rendering can move to a worker (RM-1232).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CanvasDescriptor {
    pub width: u32,
    pub height: u32,
    pub device_pixel_ratio: f32,
    pub offscreen: bool,
    pub alpha_mode: String,
    pub color_space: String,
}

impl CanvasDescriptor {
    pub fn new(width: u32, height: u32, offscreen: bool) -> CanvasDescriptor {
        CanvasDescriptor {
            width,
            height,
            device_pixel_ratio: 1.0,
            offscreen,
            alpha_mode: "premultiplied".into(),
            color_space: "srgb".into(),
        }
    }

    /// Drawing-buffer size after DPR scaling, capped by the
    /// renderer contract resolution bound.
    pub fn buffer_size(&self) -> (u32, u32) {
        let scale = self.device_pixel_ratio.clamp(0.25, 4.0);
        (
            ((self.width as f32 * scale) as u32).clamp(1, 7680),
            ((self.height as f32 * scale) as u32).clamp(1, 4320),
        )
    }
}

/// Worker rendering protocol (RM-1232): the main thread posts
/// these messages; the worker owns the canvas + renderer.
/// Frame production itself is pending browser proof (see crate
/// docs), but the protocol is fixed and tested.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum WorkerMessage {
    Init {
        canvas: CanvasDescriptor,
        tier: BackendTier,
    },
    LoadProject {
        project_ron: String,
    },
    RenderFrame {
        frame: u64,
    },
    Resize {
        width: u32,
        height: u32,
    },
    Shutdown,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum WorkerReply {
    Ready { tier: BackendTier },
    FrameRendered { frame: u64, draw_calls: u32 },
    Error { code: String, message: String },
}

/// Validate a contract for a web tier and return the render
/// graph JSON for a project — the exact planning the native
/// renderer executes, proving web/native parity of the graph
/// and contract layers.
pub fn plan_web_render(
    project: &Project,
    frame: u64,
    tier: BackendTier,
    width: u32,
    height: u32,
) -> Result<String, String> {
    let lights = project.effective_lights(frame);
    let mut contract = RendererContract::from_look(&project.look, &lights, width, height);
    contract.backend = tier;
    contract.validate().map_err(|e| e.to_string())?;
    let graph = graph_for_project(project, frame, width, height).map_err(|e| e.to_string())?;
    serde_json::to_string(&graph).map_err(|e| e.to_string())
}

/// Feature matrix JSON for the JS host / docs.
pub fn feature_matrix_json() -> String {
    serde_json::to_string(&feature_matrix()).unwrap_or_else(|_| "{}".into())
}

// Presentation is the JS host's job (WebGPU/WebGL2/Canvas2D in
// web/src/rustmotion.js). The wasm core deliberately has no
// wgpu/wasm-bindgen dependency: raw ABI, zero imports, small
// bundle, instantiates anywhere.

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tier_selection_and_abi() {
        assert_eq!(rm_web_abi_version(), 2);
        assert_eq!(rm_web_select_tier(1, 1), 1);
        assert_eq!(rm_web_select_tier(0, 1), 2);
        assert_eq!(rm_web_select_tier(0, 0), 0);
    }

    #[test]
    fn canvas_buffer_size_caps() {
        let mut canvas = CanvasDescriptor::new(640, 360, true);
        assert_eq!(canvas.buffer_size(), (640, 360));
        canvas.device_pixel_ratio = 2.0;
        assert_eq!(canvas.buffer_size(), (1280, 720));
        canvas.device_pixel_ratio = 100.0;
        assert_eq!(canvas.buffer_size(), (2560, 1440));
    }

    #[test]
    fn worker_protocol_round_trips() {
        let message = WorkerMessage::Init {
            canvas: CanvasDescriptor::new(640, 360, true),
            tier: BackendTier::WebGpu,
        };
        let json = serde_json::to_string(&message).expect("serialize");
        let back: WorkerMessage = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(message, back);
    }

    #[test]
    fn web_plan_matches_native_graph_and_contract() {
        let project = Project::from_ron(
            "(format_version: 4, name: \"x\", width: 640, height: 360, fps: 30, duration_frames: 60, look: (pbr_enabled: true))",
        )
        .expect("project");
        let graph = plan_web_render(&project, 0, BackendTier::WebGpu, 640, 360).expect("plan");
        assert!(graph.contains("opaque"));
        // WebGL2 tier rejects the HDR look with a typed error.
        let error = plan_web_render(&project, 0, BackendTier::WebGl2, 640, 360)
            .expect_err("webgl2 must reject HDR");
        assert!(
            error.contains("renderer_unsupported_combination"),
            "{error}"
        );
    }
}
