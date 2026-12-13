//! Wave 10 — explicit renderer architecture (RM-1201..1250).
//!
//! Pure, GPU-free types shared by the native wgpu renderer
//! (`rm-render`), the wasm/WebGPU tier (`rm-web`), the CLI,
//! session/MCP tools, and tests: the render graph (passes,
//! transient resources, lifetimes, aliasing), the renderer
//! contract (typed rejection of unsupported combinations),
//! adapter scoring, limit-aware fallbacks, culling, stable
//! sorting, LOD selection, color-space conversion, uniform
//! packing/alignment, bind-group and texture validation,
//! pipeline-cache keys, shader-error context, transparency
//! diagnostics, frame pacing, and the native/WebGPU/WebGL2
//! feature matrix.
//!
//! Everything here is deterministic: same inputs, same graph,
//! same order, same diagnostics. GPU execution lives in
//! `rm-render`; this module is the contract it executes.

use std::collections::{BTreeMap, HashMap, HashSet};

use serde::{Deserialize, Serialize};

use crate::{Camera, CameraProjection, Color, Lights, LookSettings, Project, ToneMapping, Vec3};

// ---------------------------------------------------------------------
// Backend tiers and the feature matrix (RM-1203, RM-1204, RM-1248)
// ---------------------------------------------------------------------

/// Where frames are produced. `Native` is the wgpu Vulkan/Metal/
/// DX12 path, `WebGpu` is wgpu's browser WebGPU backend (wasm32),
/// `WebGl2` is the reduced fallback tier for browsers without
/// WebGPU. The matrix below is honest: a feature is only `true`
/// when that tier actually implements it today.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum BackendTier {
    #[default]
    Native,
    WebGpu,
    WebGl2,
}

impl BackendTier {
    pub fn parse(text: &str) -> Result<BackendTier, String> {
        match text.to_ascii_lowercase().replace(['-', '_'], "").as_str() {
            "native" => Ok(BackendTier::Native),
            "webgpu" => Ok(BackendTier::WebGpu),
            "webgl2" | "webgl" => Ok(BackendTier::WebGl2),
            other => Err(format!(
                "unknown backend '{other}' (expected native|webgpu|webgl2)"
            )),
        }
    }
    pub fn as_str(&self) -> &'static str {
        match self {
            BackendTier::Native => "native",
            BackendTier::WebGpu => "webgpu",
            BackendTier::WebGl2 => "webgl2",
        }
    }
}

/// One row of the compatibility matrix.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct FeatureSet {
    pub hdr_targets: bool,
    pub msaa_max_samples: u32,
    pub shadow_cascades_max: u32,
    pub storage_buffers: bool,
    pub compute_shaders: bool,
    pub instancing: bool,
    pub post_graph: bool,
    pub premultiplied_alpha: bool,
    pub orthographic_camera: bool,
    pub frame_readback_png: bool,
    pub canvas_presentation: bool,
    pub worker_rendering: bool,
    pub headless: bool,
}

/// The documented feature matrix (docs/RENDERING.md mirrors this;
/// a test keeps the two in sync by construction — docs are
/// generated from these values in prose, reviewed per wave).
pub fn feature_matrix() -> BTreeMap<&'static str, FeatureSet> {
    let mut out = BTreeMap::new();
    out.insert(
        "native",
        FeatureSet {
            hdr_targets: true,
            msaa_max_samples: 4,
            shadow_cascades_max: 4,
            storage_buffers: true,
            compute_shaders: true,
            instancing: true,
            post_graph: true,
            premultiplied_alpha: true,
            orthographic_camera: true,
            frame_readback_png: true,
            canvas_presentation: false,
            worker_rendering: false,
            headless: true,
        },
    );
    out.insert(
        "webgpu",
        FeatureSet {
            // wgpu's WebGPU backend compiles in CI (rm-web,
            // wasm32). Browser runtime presentation is not yet
            // proven in CI, so canvas/worker stay false here
            // until a headless-Chrome proof lands.
            hdr_targets: true,
            msaa_max_samples: 4,
            shadow_cascades_max: 4,
            storage_buffers: true,
            compute_shaders: true,
            instancing: true,
            post_graph: true,
            premultiplied_alpha: true,
            orthographic_camera: true,
            frame_readback_png: false,
            canvas_presentation: false,
            worker_rendering: false,
            headless: false,
        },
    );
    out.insert(
        "webgl2",
        FeatureSet {
            // Fallback tier definition: no HDR float targets, no
            // storage buffers/compute, single shadow cascade.
            // The tier is specified + contract-enforced; the GL
            // renderer itself is not implemented yet (partial).
            hdr_targets: false,
            msaa_max_samples: 4,
            shadow_cascades_max: 1,
            storage_buffers: false,
            compute_shaders: false,
            instancing: true,
            post_graph: false,
            premultiplied_alpha: true,
            orthographic_camera: true,
            frame_readback_png: false,
            canvas_presentation: false,
            worker_rendering: false,
            headless: false,
        },
    );
    out
}

pub fn feature_set(tier: BackendTier) -> FeatureSet {
    feature_matrix()[tier.as_str()]
}

/// Pick the best tier a browser/runtime can run: WebGPU when
/// available, else WebGL2, else a typed refusal. Native hosts
/// always run `Native`.
pub fn select_web_tier(webgpu_available: bool, webgl2_available: bool) -> Option<BackendTier> {
    if webgpu_available {
        Some(BackendTier::WebGpu)
    } else if webgl2_available {
        Some(BackendTier::WebGl2)
    } else {
        None
    }
}

// ---------------------------------------------------------------------
// Renderer contract (RM-1250)
// ---------------------------------------------------------------------

/// Post effects as ordered graph nodes (RM-1225).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PostEffect {
    Bloom,
    DepthOfField,
    MotionBlur,
    Grading,
    Vignette,
}

impl PostEffect {
    pub fn as_str(&self) -> &'static str {
        match self {
            PostEffect::Bloom => "bloom",
            PostEffect::DepthOfField => "depth_of_field",
            PostEffect::MotionBlur => "motion_blur",
            PostEffect::Grading => "grading",
            PostEffect::Vignette => "vignette",
        }
    }
}

/// A requested renderer configuration. `validate` rejects
/// unsupported combinations with typed, actionable errors instead
/// of silently producing wrong pixels.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RendererContract {
    pub backend: BackendTier,
    pub width: u32,
    pub height: u32,
    pub msaa_samples: u32,
    pub hdr: bool,
    pub shadow_cascades: u32,
    pub post: Vec<PostEffect>,
    pub premultiplied_alpha: bool,
    pub storage_buffers: bool,
    pub tone_mapping: ToneMapping,
}

impl Default for RendererContract {
    fn default() -> Self {
        RendererContract {
            backend: BackendTier::Native,
            width: 640,
            height: 360,
            msaa_samples: 1,
            hdr: false,
            shadow_cascades: 1,
            post: Vec::new(),
            premultiplied_alpha: false,
            storage_buffers: false,
            tone_mapping: ToneMapping::None,
        }
    }
}

/// Typed contract rejection with a stable code.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ContractError {
    pub code: &'static str,
    pub message: String,
}

impl std::fmt::Display for ContractError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[{}] {}", self.code, self.message)
    }
}
impl std::error::Error for ContractError {}

fn contract_err(code: &'static str, message: String) -> ContractError {
    ContractError { code, message }
}

impl RendererContract {
    /// Contract implied by a project's look at a resolution.
    pub fn from_look(look: &LookSettings, lights: &Lights, width: u32, height: u32) -> Self {
        let mut post = Vec::new();
        if look.bloom.enabled {
            post.push(PostEffect::Bloom);
        }
        if look.depth_of_field > 0.0 {
            post.push(PostEffect::DepthOfField);
        }
        if look.motion_blur > 0.0 {
            post.push(PostEffect::MotionBlur);
        }
        if look.exposure != 1.0 || look.saturation != 1.0 || look.contrast != 1.0 {
            post.push(PostEffect::Grading);
        }
        if look.vignette > 0.0 {
            post.push(PostEffect::Vignette);
        }
        RendererContract {
            backend: BackendTier::Native,
            width,
            height,
            msaa_samples: look.effective_msaa_samples(),
            hdr: look.advanced(lights),
            shadow_cascades: look.shadow_cascades.max(1),
            post,
            premultiplied_alpha: false,
            storage_buffers: false,
            tone_mapping: look.tone_mapping,
        }
    }

    pub fn validate(&self) -> Result<(), ContractError> {
        let features = feature_set(self.backend);
        if self.width == 0 || self.height == 0 || self.width > 7680 || self.height > 4320 {
            return Err(contract_err(
                "renderer_invalid_resolution",
                format!(
                    "resolution {}x{} out of range (1..=7680 x 1..=4320)",
                    self.width, self.height
                ),
            ));
        }
        if !matches!(self.msaa_samples, 1 | 2 | 4 | 8) {
            return Err(contract_err(
                "renderer_invalid_msaa",
                format!(
                    "msaa_samples {} is not one of 1, 2, 4, 8",
                    self.msaa_samples
                ),
            ));
        }
        if self.msaa_samples > features.msaa_max_samples {
            return Err(contract_err(
                "renderer_unsupported_combination",
                format!(
                    "backend {} supports at most {} MSAA samples, {} requested; lower msaa_samples or use the native/webgpu tier",
                    self.backend.as_str(),
                    features.msaa_max_samples,
                    self.msaa_samples
                ),
            ));
        }
        if self.hdr && !features.hdr_targets {
            return Err(contract_err(
                "renderer_unsupported_combination",
                format!(
                    "backend {} has no HDR float render targets; disable HDR/post or use native/webgpu",
                    self.backend.as_str()
                ),
            ));
        }
        if self.shadow_cascades == 0 || self.shadow_cascades > 4 {
            return Err(contract_err(
                "renderer_invalid_cascades",
                format!(
                    "shadow_cascades {} out of range (1..=4)",
                    self.shadow_cascades
                ),
            ));
        }
        if self.shadow_cascades > features.shadow_cascades_max {
            return Err(contract_err(
                "renderer_unsupported_combination",
                format!(
                    "backend {} supports at most {} shadow cascade(s), {} requested",
                    self.backend.as_str(),
                    features.shadow_cascades_max,
                    self.shadow_cascades
                ),
            ));
        }
        if self.storage_buffers && !features.storage_buffers {
            return Err(contract_err(
                "renderer_unsupported_combination",
                format!(
                    "backend {} has no storage buffers; use uniform buffers or the native/webgpu tier",
                    self.backend.as_str()
                ),
            ));
        }
        if !self.post.is_empty() && !features.post_graph {
            return Err(contract_err(
                "renderer_unsupported_combination",
                format!(
                    "backend {} has no post-processing graph ({} requested); disable post effects or use native/webgpu",
                    self.backend.as_str(),
                    self.post
                        .iter()
                        .map(|p| p.as_str())
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
            ));
        }
        if self.tone_mapping != ToneMapping::None && !self.hdr {
            return Err(contract_err(
                "renderer_unsupported_combination",
                "tone mapping requires the HDR pipeline; enable an advanced look feature (pbr/bloom/fog/shadows) or set tone_mapping to none".into(),
            ));
        }
        // Duplicate post effects would double-apply silently.
        let mut seen = HashSet::new();
        for effect in &self.post {
            if !seen.insert(effect.as_str()) {
                return Err(contract_err(
                    "renderer_duplicate_post_effect",
                    format!("post effect '{}' appears twice", effect.as_str()),
                ));
            }
        }
        Ok(())
    }
}

// ---------------------------------------------------------------------
// Render graph (RM-1201, RM-1206, RM-1245)
// ---------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PassKind {
    Shadow,
    Opaque,
    AlphaTested,
    Transparent,
    Overlay,
    Post,
    Composite,
    Readback,
}

impl PassKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            PassKind::Shadow => "shadow",
            PassKind::Opaque => "opaque",
            PassKind::AlphaTested => "alpha_tested",
            PassKind::Transparent => "transparent",
            PassKind::Overlay => "overlay",
            PassKind::Post => "post",
            PassKind::Composite => "composite",
            PassKind::Readback => "readback",
        }
    }
}

/// One declared pass: inputs/outputs are resource names,
/// `depends_on` names earlier passes. Submission order is the
/// declaration order after validation (deterministic).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RenderPass {
    pub name: String,
    pub kind: PassKind,
    pub inputs: Vec<String>,
    pub outputs: Vec<String>,
    pub depends_on: Vec<String>,
    /// Bounded command encoding: a pass may encode at most this
    /// many draw calls; exceeding it is a typed error, never an
    /// unbounded submission (RM-1206).
    pub max_draw_calls: u32,
}

/// A transient (or persistent) graph resource with its lifetime
/// in pass indices and its aliasing slot: resources whose
/// lifetimes do not overlap may share a slot (the allocator plan;
/// the native renderer caches targets by size/format/samples,
/// which is this plan realized).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GraphResource {
    pub name: String,
    pub format: String,
    pub width: u32,
    pub height: u32,
    pub samples: u32,
    pub transient: bool,
    pub first_use: Option<usize>,
    pub last_use: Option<usize>,
    pub alias_slot: Option<usize>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RenderGraph {
    pub passes: Vec<RenderPass>,
    pub resources: Vec<GraphResource>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PassTiming {
    pub pass: String,
    pub kind: PassKind,
    pub draw_calls: u32,
    /// CPU encode time in milliseconds (GPU timestamps need
    /// adapter features; labeled honestly as encode time).
    pub encode_ms: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct GraphDiagnostics {
    pub timings: Vec<PassTiming>,
    pub total_draw_calls: u32,
    pub culled: BTreeMap<String, u32>,
    pub instances_drawn: u32,
    pub notes: Vec<String>,
    /// Wave 11 performance metrics (RM-1297): distinct shader
    /// pipeline variants used, estimated overdraw (drawn
    /// triangles per output pixel, labeled an estimate), and
    /// shadow-pass draw calls.
    #[serde(default)]
    pub shader_variants: u32,
    #[serde(default)]
    pub overdraw_estimate: f64,
    #[serde(default)]
    pub shadow_draw_calls: u32,
    #[serde(default)]
    pub triangles_drawn: u64,
}

impl RenderGraph {
    pub fn new() -> RenderGraph {
        RenderGraph {
            passes: Vec::new(),
            resources: Vec::new(),
        }
    }

    pub fn add_resource(
        &mut self,
        name: &str,
        format: &str,
        width: u32,
        height: u32,
        samples: u32,
        transient: bool,
    ) {
        self.resources.push(GraphResource {
            name: name.to_string(),
            format: format.to_string(),
            width,
            height,
            samples,
            transient,
            first_use: None,
            last_use: None,
            alias_slot: None,
        });
    }

    pub fn add_pass(&mut self, pass: RenderPass) {
        self.passes.push(pass);
    }

    /// Validate dependencies/resources, compute transient
    /// lifetimes and the aliasing plan. Errors are typed
    /// `ContractError`s with stable codes.
    pub fn compile(&mut self) -> Result<(), ContractError> {
        let mut pass_index: HashMap<&str, usize> = HashMap::new();
        for (i, pass) in self.passes.iter().enumerate() {
            if pass_index.insert(pass.name.as_str(), i).is_some() {
                return Err(contract_err(
                    "render_graph_duplicate_pass",
                    format!("duplicate pass name '{}'", pass.name),
                ));
            }
            if pass.max_draw_calls == 0 {
                return Err(contract_err(
                    "render_graph_unbounded_pass",
                    format!("pass '{}' declares no draw-call bound", pass.name),
                ));
            }
        }
        let resource_names: HashSet<&str> =
            self.resources.iter().map(|r| r.name.as_str()).collect();
        if resource_names.len() != self.resources.len() {
            return Err(contract_err(
                "render_graph_duplicate_resource",
                "duplicate resource name in render graph".into(),
            ));
        }
        // Dependencies must point backwards (submission order is
        // declaration order); a forward/cyclic dependency is a
        // authoring error, reported by name.
        for (i, pass) in self.passes.iter().enumerate() {
            for dep in &pass.depends_on {
                match pass_index.get(dep.as_str()) {
                    None => {
                        return Err(contract_err(
                            "render_graph_unknown_dependency",
                            format!("pass '{}' depends on unknown pass '{dep}'", pass.name),
                        ))
                    }
                    Some(&j) if j >= i => {
                        return Err(contract_err(
                            "render_graph_cycle",
                            format!(
                                "pass '{}' depends on '{}' which does not precede it (cycle or forward dependency)",
                                pass.name, dep
                            ),
                        ))
                    }
                    _ => {}
                }
            }
            for name in pass.inputs.iter().chain(pass.outputs.iter()) {
                if !resource_names.contains(name.as_str()) {
                    return Err(contract_err(
                        "render_graph_unknown_resource",
                        format!("pass '{}' references unknown resource '{name}'", pass.name),
                    ));
                }
            }
            // A pass may not read and write the same resource
            // (feedback loop) except the declared ping-pong post
            // passes, which use distinct resources by construction.
            for input in &pass.inputs {
                if pass.outputs.contains(input) {
                    return Err(contract_err(
                        "render_graph_feedback",
                        format!(
                            "pass '{}' both reads and writes '{input}' (feedback loop)",
                            pass.name
                        ),
                    ));
                }
            }
        }
        // Lifetimes.
        for resource in &mut self.resources {
            resource.first_use = None;
            resource.last_use = None;
            resource.alias_slot = None;
        }
        for (i, pass) in self.passes.iter().enumerate() {
            for name in pass.inputs.iter().chain(pass.outputs.iter()) {
                if let Some(resource) = self.resources.iter_mut().find(|r| &r.name == name) {
                    resource.first_use = Some(resource.first_use.map_or(i, |f| f.min(i)));
                    resource.last_use = Some(resource.last_use.map_or(i, |l| l.max(i)));
                }
            }
        }
        // Aliasing plan: greedy slot assignment for transient
        // resources with identical shape whose lifetimes are
        // disjoint. Deterministic (declaration order).
        let mut slots: Vec<(String, u32, u32, u32, usize)> = Vec::new(); // format,w,h,samples,last_use
        for resource in &mut self.resources {
            if !resource.transient {
                continue;
            }
            let (Some(first), Some(last)) = (resource.first_use, resource.last_use) else {
                continue;
            };
            let mut assigned = None;
            for (slot, (format, w, h, samples, slot_last)) in slots.iter_mut().enumerate() {
                if *format == resource.format
                    && *w == resource.width
                    && *h == resource.height
                    && *samples == resource.samples
                    && *slot_last < first
                {
                    *slot_last = last;
                    assigned = Some(slot);
                    break;
                }
            }
            resource.alias_slot = Some(match assigned {
                Some(slot) => slot,
                None => {
                    slots.push((
                        resource.format.clone(),
                        resource.width,
                        resource.height,
                        resource.samples,
                        last,
                    ));
                    slots.len() - 1
                }
            });
        }
        Ok(())
    }

    /// Check a pass's encoded draw count against its bound.
    pub fn check_draw_bound(&self, pass: &str, draw_calls: u32) -> Result<(), ContractError> {
        let Some(pass) = self.passes.iter().find(|p| p.name == pass) else {
            return Err(contract_err(
                "render_graph_unknown_pass",
                format!("unknown pass '{pass}'"),
            ));
        };
        if draw_calls > pass.max_draw_calls {
            return Err(contract_err(
                "render_graph_draw_bound_exceeded",
                format!(
                    "pass '{}' encoded {draw_calls} draw calls, bound is {}; split the scene or raise the bound deliberately",
                    pass.name, pass.max_draw_calls
                ),
            ));
        }
        Ok(())
    }

    /// Human-readable graph dump (RM-1245 visualization, text form).
    pub fn to_text(&self) -> String {
        let mut out = String::new();
        out.push_str("render graph\n");
        for (i, pass) in self.passes.iter().enumerate() {
            out.push_str(&format!(
                "  [{i}] {} ({}) in=[{}] out=[{}] deps=[{}] max_draws={}\n",
                pass.name,
                pass.kind.as_str(),
                pass.inputs.join(", "),
                pass.outputs.join(", "),
                pass.depends_on.join(", "),
                pass.max_draw_calls
            ));
        }
        out.push_str("resources\n");
        for resource in &self.resources {
            out.push_str(&format!(
                "  {} {} {}x{} samples={} {} lifetime={:?}..={:?} alias_slot={:?}\n",
                resource.name,
                resource.format,
                resource.width,
                resource.height,
                resource.samples,
                if resource.transient {
                    "transient"
                } else {
                    "persistent"
                },
                resource.first_use,
                resource.last_use,
                resource.alias_slot
            ));
        }
        out
    }
}

impl Default for RenderGraph {
    fn default() -> Self {
        Self::new()
    }
}

/// The graph the native renderer executes for a project frame:
/// shadow cascades -> opaque/alpha-tested -> transparent ->
/// overlay -> post chain (bloom/DOF/motion-blur as ordered
/// nodes) -> composite -> readback. Legacy (non-advanced)
/// projects get the single-pass graph they actually run, so the
/// dump never lies about the executed path.
pub fn graph_for_project(
    project: &Project,
    frame: u64,
    width: u32,
    height: u32,
) -> Result<RenderGraph, ContractError> {
    let lights = project.effective_lights(frame);
    let look = &project.look;
    let mut graph = RenderGraph::new();
    let max_draws = 100_000;
    if !look.advanced(&lights) {
        graph.add_resource("color_srgb", "Rgba8UnormSrgb", width, height, 1, true);
        graph.add_resource("depth", "Depth32Float", width, height, 1, true);
        graph.add_resource("readback", "Rgba8UnormSrgb", width, height, 1, false);
        graph.add_pass(RenderPass {
            name: "scene".into(),
            kind: PassKind::Opaque,
            inputs: vec![],
            outputs: vec!["color_srgb".into(), "depth".into()],
            depends_on: vec![],
            max_draw_calls: max_draws,
        });
        graph.add_pass(RenderPass {
            name: "readback".into(),
            kind: PassKind::Readback,
            inputs: vec!["color_srgb".into()],
            outputs: vec!["readback".into()],
            depends_on: vec!["scene".into()],
            max_draw_calls: 1,
        });
        graph.compile()?;
        return Ok(graph);
    }

    let profile = look.render_profile;
    let scale = profile.resolution_scale();
    let inner_w = ((width as f32 * scale).round() as u32).max(1);
    let inner_h = ((height as f32 * scale).round() as u32).max(1);
    let samples = look.effective_msaa_samples().min(4);
    let shadow_on = lights.directional.as_ref().is_some_and(|d| d.cast_shadow);
    let cascades = look.shadow_cascades.clamp(1, 4);
    let shadow_size = profile.shadow_map_size();

    if shadow_on {
        graph.add_resource(
            "shadow_atlas",
            "Depth32Float",
            shadow_size * cascades,
            shadow_size,
            1,
            true,
        );
    }
    graph.add_resource("hdr_scene", "Rgba16Float", inner_w, inner_h, 1, true);
    if samples > 1 {
        graph.add_resource("hdr_msaa", "Rgba16Float", inner_w, inner_h, samples, true);
    }
    graph.add_resource("depth", "Depth32Float", inner_w, inner_h, samples, true);
    let half_w = (inner_w / 2).max(1);
    let half_h = (inner_h / 2).max(1);
    let bloom_on = look.bloom.enabled && profile.post_enabled();
    let blur_on = bloom_on || (look.depth_of_field > 0.0 && profile.post_enabled());
    if blur_on {
        graph.add_resource("blur_a", "Rgba16Float", half_w, half_h, 1, true);
        graph.add_resource("blur_b", "Rgba16Float", half_w, half_h, 1, true);
    }
    graph.add_resource("color_srgb", "Rgba8UnormSrgb", width, height, 1, true);
    graph.add_resource("readback", "Rgba8UnormSrgb", width, height, 1, false);

    let mut last_scene_dep: Vec<String> = Vec::new();
    if shadow_on {
        for cascade in 0..cascades {
            graph.add_pass(RenderPass {
                name: format!("shadow_cascade_{cascade}"),
                kind: PassKind::Shadow,
                inputs: vec![],
                outputs: vec!["shadow_atlas".into()],
                depends_on: vec![],
                max_draw_calls: max_draws,
            });
            last_scene_dep.push(format!("shadow_cascade_{cascade}"));
        }
    }
    let scene_inputs = if shadow_on {
        vec!["shadow_atlas".to_string()]
    } else {
        vec![]
    };
    let scene_outputs = if samples > 1 {
        vec![
            "hdr_msaa".to_string(),
            "hdr_scene".to_string(),
            "depth".into(),
        ]
    } else {
        vec!["hdr_scene".to_string(), "depth".into()]
    };
    graph.add_pass(RenderPass {
        name: "opaque".into(),
        kind: PassKind::Opaque,
        inputs: scene_inputs.clone(),
        outputs: scene_outputs.clone(),
        depends_on: last_scene_dep.clone(),
        max_draw_calls: max_draws,
    });
    graph.add_pass(RenderPass {
        name: "alpha_tested".into(),
        kind: PassKind::AlphaTested,
        inputs: scene_inputs.clone(),
        outputs: scene_outputs.clone(),
        depends_on: vec!["opaque".into()],
        max_draw_calls: max_draws,
    });
    graph.add_pass(RenderPass {
        name: "transparent".into(),
        kind: PassKind::Transparent,
        inputs: scene_inputs,
        outputs: scene_outputs,
        depends_on: vec!["alpha_tested".into()],
        max_draw_calls: max_draws,
    });
    let mut composite_deps = vec!["transparent".to_string()];
    if blur_on {
        // Bloom bright-pass / DOF blur source, then separable
        // blur ping-pong (two iterations), ending in blur_a.
        graph.add_pass(RenderPass {
            name: if bloom_on {
                "post_bloom_bright".into()
            } else {
                "post_dof_source".into()
            },
            kind: PassKind::Post,
            inputs: vec!["hdr_scene".into()],
            outputs: vec!["blur_a".into()],
            depends_on: vec!["transparent".into()],
            max_draw_calls: 1,
        });
        let mut prev = if bloom_on {
            "post_bloom_bright".to_string()
        } else {
            "post_dof_source".to_string()
        };
        for iteration in 0..2 {
            for (axis, input, output) in [("h", "blur_a", "blur_b"), ("v", "blur_b", "blur_a")] {
                let name = format!("post_blur_{iteration}_{axis}");
                graph.add_pass(RenderPass {
                    name: name.clone(),
                    kind: PassKind::Post,
                    inputs: vec![input.into()],
                    outputs: vec![output.into()],
                    depends_on: vec![prev.clone()],
                    max_draw_calls: 1,
                });
                prev = name;
            }
        }
        composite_deps.push(prev);
    }
    let mut composite_inputs = vec!["hdr_scene".to_string()];
    if blur_on {
        composite_inputs.push("blur_a".into());
    }
    graph.add_pass(RenderPass {
        name: "composite".into(),
        kind: PassKind::Composite,
        inputs: composite_inputs,
        outputs: vec!["color_srgb".into()],
        depends_on: composite_deps,
        max_draw_calls: 1,
    });
    graph.add_pass(RenderPass {
        name: "readback".into(),
        kind: PassKind::Readback,
        inputs: vec!["color_srgb".into()],
        outputs: vec!["readback".into()],
        depends_on: vec!["composite".into()],
        max_draw_calls: 1,
    });
    graph.compile()?;
    Ok(graph)
}

// ---------------------------------------------------------------------
// Adapter scoring + limit-aware fallbacks (RM-1202, RM-1228, RM-1229)
// ---------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AdapterLimits {
    pub max_texture_dimension_2d: u32,
    pub max_bind_groups: u32,
    pub max_storage_buffers_per_stage: u32,
    pub max_uniform_buffer_binding_size: u64,
    pub max_buffer_size: u64,
}

impl Default for AdapterLimits {
    fn default() -> Self {
        // WebGPU baseline limits.
        AdapterLimits {
            max_texture_dimension_2d: 8192,
            max_bind_groups: 4,
            max_storage_buffers_per_stage: 8,
            max_uniform_buffer_binding_size: 64 * 1024,
            max_buffer_size: 256 * 1024 * 1024,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AdapterCandidate {
    pub name: String,
    pub backend: String,
    pub device_type: String,
    pub driver: String,
    pub driver_info: String,
    pub limits: AdapterLimits,
    pub features: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct AdapterPreference {
    /// Require the software/fallback adapter (CI proof mode).
    pub force_fallback: bool,
    /// Case-insensitive substring the adapter name must contain.
    pub name_contains: Option<String>,
    /// Backend name filter (e.g. "Vulkan", "Metal", "Gl").
    pub backend: Option<String>,
    /// "high" (default), "low", or "fallback".
    pub power: Option<String>,
}

impl AdapterPreference {
    /// Preference from environment: RUSTMOTION_ADAPTER (name
    /// substring), RUSTMOTION_BACKEND, RUSTMOTION_POWER.
    /// Flags passed by callers override these.
    pub fn from_env() -> AdapterPreference {
        AdapterPreference {
            force_fallback: false,
            name_contains: std::env::var("RUSTMOTION_ADAPTER").ok(),
            backend: std::env::var("RUSTMOTION_BACKEND").ok(),
            power: std::env::var("RUSTMOTION_POWER").ok(),
        }
    }
}

/// Deterministic adapter score. Higher is better; `None` means
/// the candidate is excluded by the preference.
pub fn score_adapter(candidate: &AdapterCandidate, pref: &AdapterPreference) -> Option<i64> {
    let device = candidate.device_type.to_ascii_lowercase();
    let is_cpu = device.contains("cpu");
    if pref.force_fallback && !is_cpu {
        return None;
    }
    if let Some(name) = &pref.name_contains {
        if !candidate
            .name
            .to_ascii_lowercase()
            .contains(&name.to_ascii_lowercase())
        {
            return None;
        }
    }
    if let Some(backend) = &pref.backend {
        if !candidate.backend.eq_ignore_ascii_case(backend) {
            return None;
        }
    }
    let mut score: i64 = match device.as_str() {
        "discretegpu" => 400,
        "integratedgpu" => 300,
        "virtualgpu" => 200,
        "cpu" => 100,
        _ => 150,
    };
    match pref.power.as_deref() {
        Some("low") => {
            // Prefer integrated over discrete for low power.
            if device == "integratedgpu" {
                score += 200;
            }
            if device == "discretegpu" {
                score -= 100;
            }
        }
        Some("fallback") if is_cpu => {
            score += 1000;
        }
        _ => {}
    }
    // Capability headroom, bounded so it never outweighs class.
    score += (candidate.limits.max_texture_dimension_2d / 1024).min(16) as i64;
    score += candidate.limits.max_bind_groups.min(8) as i64;
    Some(score)
}

/// Pick the best adapter index for a preference, or `None` when
/// no candidate satisfies it (typed error at the call site).
pub fn select_adapter(candidates: &[AdapterCandidate], pref: &AdapterPreference) -> Option<usize> {
    candidates
        .iter()
        .enumerate()
        .filter_map(|(i, c)| score_adapter(c, pref).map(|s| (i, s)))
        .max_by(|a, b| a.1.cmp(&b.1).then(b.0.cmp(&a.0)))
        .map(|(i, _)| i)
}

/// Effective settings after limit-aware fallback (RM-1228):
/// every reduction is named in `notes`, never silent.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EffectiveLimits {
    pub width: u32,
    pub height: u32,
    pub msaa_samples: u32,
    pub shadow_map_size: u32,
    pub notes: Vec<String>,
}

pub fn resolve_limits(
    width: u32,
    height: u32,
    msaa_samples: u32,
    shadow_map_size: u32,
    tier: BackendTier,
    limits: &AdapterLimits,
) -> EffectiveLimits {
    let mut notes = Vec::new();
    let max_dim = limits.max_texture_dimension_2d.max(1);
    let (mut w, mut h) = (width.max(1), height.max(1));
    if w > max_dim || h > max_dim {
        let scale = (max_dim as f64 / w.max(h) as f64).min(1.0);
        w = ((w as f64 * scale) as u32).max(1);
        h = ((h as f64 * scale) as u32).max(1);
        notes.push(format!(
            "resolution {width}x{height} exceeds adapter max texture dimension {max_dim}; scaled to {w}x{h}"
        ));
    }
    let tier_max = feature_set(tier).msaa_max_samples;
    let mut msaa = msaa_samples;
    if msaa > tier_max {
        notes.push(format!(
            "msaa {msaa} exceeds {} tier maximum {tier_max}; using {tier_max}",
            tier.as_str()
        ));
        msaa = tier_max;
    }
    // HDR Rgba16Float guarantees only 1/4 samples in WebGPU;
    // a 2x request resolves up to 4 (or down to 1 when the
    // tier caps below 4) with a named note, never a crash.
    if msaa == 2 {
        let resolved = if tier_max >= 4 { 4 } else { 1 };
        notes.push(format!(
            "msaa 2 is not supported for HDR targets; using {resolved}"
        ));
        msaa = resolved;
    }
    if !matches!(msaa, 1 | 2 | 4 | 8) {
        let lowered = [8, 4, 2, 1].into_iter().find(|&s| s <= msaa).unwrap_or(1);
        notes.push(format!(
            "msaa {msaa} is not a power-of-two sample count; using {lowered}"
        ));
        msaa = lowered;
    }
    let mut shadow = shadow_map_size;
    if shadow > max_dim {
        notes.push(format!(
            "shadow map {shadow} exceeds adapter max texture dimension {max_dim}; using {max_dim}"
        ));
        shadow = max_dim;
    }
    if limits.max_bind_groups < 1 {
        notes.push("adapter reports zero bind groups; renderer cannot run".into());
    }
    if limits.max_storage_buffers_per_stage == 0 {
        notes.push(
            "adapter has no storage buffers; instancing uses vertex-buffer instance data".into(),
        );
    }
    EffectiveLimits {
        width: w,
        height: h,
        msaa_samples: msaa,
        shadow_map_size: shadow,
        notes,
    }
}

// ---------------------------------------------------------------------
// Culling, sorting, LOD, occlusion (RM-1218..1222)
// ---------------------------------------------------------------------

/// Frustum planes extracted from a view-projection matrix
/// (column-major, wgpu clip z in [0,1]). Each plane is
/// (a,b,c,d) with inside = a*x+b*y+c*z+d >= 0.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Frustum {
    pub planes: [[f32; 4]; 6],
}

impl Frustum {
    pub fn from_view_projection(m: [f32; 16]) -> Frustum {
        // Rows of the column-major matrix.
        let row = |r: usize| [m[r], m[4 + r], m[8 + r], m[12 + r]];
        let (r0, r1, r2, r3) = (row(0), row(1), row(2), row(3));
        let add = |a: [f32; 4], b: [f32; 4]| [a[0] + b[0], a[1] + b[1], a[2] + b[2], a[3] + b[3]];
        let sub = |a: [f32; 4], b: [f32; 4]| [a[0] - b[0], a[1] - b[1], a[2] - b[2], a[3] - b[3]];
        let normalize = |p: [f32; 4]| {
            let len = (p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt();
            if len == 0.0 {
                p
            } else {
                [p[0] / len, p[1] / len, p[2] / len, p[3] / len]
            }
        };
        Frustum {
            planes: [
                normalize(add(r3, r0)), // left
                normalize(sub(r3, r0)), // right
                normalize(add(r3, r1)), // bottom
                normalize(sub(r3, r1)), // top
                normalize(r2),          // near (z >= 0 in wgpu clip)
                normalize(sub(r3, r2)), // far
            ],
        }
    }

    pub fn sphere_visible(&self, center: Vec3, radius: f32) -> bool {
        self.planes
            .iter()
            .all(|p| p[0] * center.x + p[1] * center.y + p[2] * center.z + p[3] >= -radius)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct CullCandidate {
    pub name: String,
    pub center: Vec3,
    pub radius: f32,
    pub visible: bool,
    pub render_enabled: bool,
    pub layer_active: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct CullReport {
    pub kept: Vec<String>,
    /// name -> reason ("visibility" | "layer" | "distance" | "frustum")
    pub culled: BTreeMap<String, String>,
}

/// Frustum + distance + layer + visibility culling with named
/// reasons. `max_distance <= 0` disables distance culling.
pub fn cull_candidates(
    candidates: &[CullCandidate],
    frustum: &Frustum,
    camera_pos: Vec3,
    max_distance: f32,
) -> CullReport {
    let mut report = CullReport::default();
    for candidate in candidates {
        let reason = if !candidate.visible || !candidate.render_enabled {
            Some("visibility")
        } else if !candidate.layer_active {
            Some("layer")
        } else if max_distance > 0.0
            && (candidate.center - camera_pos).length() - candidate.radius > max_distance
        {
            Some("distance")
        } else if !frustum.sphere_visible(candidate.center, candidate.radius) {
            Some("frustum")
        } else {
            None
        };
        match reason {
            Some(reason) => {
                report
                    .culled
                    .insert(candidate.name.clone(), reason.to_string());
            }
            None => report.kept.push(candidate.name.clone()),
        }
    }
    report
}

/// Coarse occlusion (RM-1222): a candidate is occluded when a
/// nearer opaque sphere fully covers its angular extent from
/// the camera. Conservative: only reports candidates that are
/// certainly hidden behind a single occluder; used for
/// diagnostics/coarse visibility, not as the sole culling gate
/// for final frames (documented partial).
pub fn coarse_occluded(
    camera_pos: Vec3,
    candidate: &CullCandidate,
    occluders: &[CullCandidate],
) -> bool {
    let to_candidate = candidate.center - camera_pos;
    let dist = to_candidate.length();
    if dist <= candidate.radius {
        return false;
    }
    let candidate_angle = (candidate.radius / dist).asin();
    occluders.iter().any(|occluder| {
        if occluder.name == candidate.name {
            return false;
        }
        let to_occluder = occluder.center - camera_pos;
        let occ_dist = to_occluder.length();
        if occ_dist <= occluder.radius || occ_dist + occluder.radius >= dist {
            return false;
        }
        let cos_between = (to_candidate.x * to_occluder.x
            + to_candidate.y * to_occluder.y
            + to_candidate.z * to_occluder.z)
            / (dist * occ_dist);
        let between = cos_between.clamp(-1.0, 1.0).acos();
        let occluder_angle = (occluder.radius / occ_dist).asin();
        between + candidate_angle <= occluder_angle
    })
}

/// Draw classes in submission order (RM-1219).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum DrawClass {
    Opaque = 0,
    AlphaTested = 1,
    Transparent = 2,
    Overlay = 3,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SortItem {
    pub index: usize,
    pub class: DrawClass,
    /// Squared distance to camera (transparent sorts far-first).
    pub distance2: f32,
}

/// Stable sorting: opaque/alpha-tested/overlay keep authoring
/// order within class (front-to-back would need a depth key
/// that changes with camera; authoring order is deterministic),
/// transparent sorts back-to-front with authoring order as the
/// tie-break. Returns item indices in draw order.
pub fn stable_sort(items: &[SortItem]) -> Vec<usize> {
    let mut sorted: Vec<SortItem> = items.to_vec();
    sorted.sort_by(|a, b| {
        a.class.cmp(&b.class).then_with(|| {
            if a.class == DrawClass::Transparent {
                b.distance2
                    .partial_cmp(&a.distance2)
                    .unwrap_or(std::cmp::Ordering::Equal)
                    .then(a.index.cmp(&b.index))
            } else {
                a.index.cmp(&b.index)
            }
        })
    });
    sorted.into_iter().map(|item| item.index).collect()
}

/// LOD selection with deterministic thresholds + hysteresis
/// (RM-1221). `thresholds[i]` is the max distance for LOD i;
/// beyond the last threshold the last LOD is used. Hysteresis
/// prevents oscillation: switching to a coarser LOD needs
/// distance > threshold*(1+h), switching finer needs
/// distance < threshold*(1-h).
pub fn select_lod(
    distance: f32,
    thresholds: &[f32],
    previous: Option<usize>,
    hysteresis: f32,
) -> usize {
    if thresholds.is_empty() {
        return 0;
    }
    let plain = thresholds
        .iter()
        .position(|&t| distance <= t)
        .unwrap_or(thresholds.len() - 1);
    let Some(prev) = previous else {
        return plain;
    };
    let prev = prev.min(thresholds.len() - 1);
    if plain == prev {
        return prev;
    }
    if plain > prev {
        // Moving coarser: must clear the previous threshold by h.
        if distance > thresholds[prev] * (1.0 + hysteresis) {
            plain
        } else {
            prev
        }
    } else {
        // Moving finer: must come inside the target threshold by h.
        if distance < thresholds[plain] * (1.0 - hysteresis) {
            plain
        } else {
            prev
        }
    }
}

// ---------------------------------------------------------------------
// Color space + transparency (RM-1215, RM-1224)
// ---------------------------------------------------------------------

pub fn srgb_to_linear(c: f32) -> f32 {
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

pub fn linear_to_srgb(c: f32) -> f32 {
    if c <= 0.003_130_8 {
        c * 12.92
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    }
}

/// Hex sRGB (Three.js/CSS style, 0xRRGGBB) to linear Color.
pub fn hex_srgb_to_linear(hex: u32) -> Color {
    let r = ((hex >> 16) & 0xff) as f32 / 255.0;
    let g = ((hex >> 8) & 0xff) as f32 / 255.0;
    let b = (hex & 0xff) as f32 / 255.0;
    Color::new(srgb_to_linear(r), srgb_to_linear(g), srgb_to_linear(b), 1.0)
}

pub fn premultiply(color: [f32; 4]) -> [f32; 4] {
    [
        color[0] * color[3],
        color[1] * color[3],
        color[2] * color[3],
        color[3],
    ]
}

pub fn unpremultiply(color: [f32; 4]) -> [f32; 4] {
    if color[3] <= 0.0 {
        return [0.0, 0.0, 0.0, 0.0];
    }
    [
        color[0] / color[3],
        color[1] / color[3],
        color[2] / color[3],
        color[3],
    ]
}

/// CPU mirrors of the post shader's tone mapping, for parity
/// tests and diagnostics.
pub fn tone_map_aces(x: f32) -> f32 {
    ((x * (2.51 * x + 0.03)) / (x * (2.43 * x + 0.59) + 0.14)).clamp(0.0, 1.0)
}

pub fn tone_map_reinhard(x: f32) -> f32 {
    x / (1.0 + x)
}

/// Transparency sorting diagnostics (RM-1224): warn when two
/// transparent bounds overlap (per-object sorting cannot resolve
/// them correctly) so authors see the limitation instead of
/// guessing at artifacts.
pub fn transparency_diagnostics(items: &[CullCandidate]) -> Vec<String> {
    let mut warnings = Vec::new();
    for i in 0..items.len() {
        for j in (i + 1)..items.len() {
            let (a, b) = (&items[i], &items[j]);
            let dist = (a.center - b.center).length();
            if dist < a.radius + b.radius {
                warnings.push(format!(
                    "transparent bounds '{}' and '{}' overlap; per-object back-to-front sorting may artifact — split the meshes or reduce overlap",
                    a.name, b.name
                ));
            }
        }
    }
    warnings
}

// ---------------------------------------------------------------------
// Uniform packing, bind groups, textures, pipelines (RM-1207..1212,
// RM-1243, RM-1244)
// ---------------------------------------------------------------------

/// WGSL uniform alignment: structs align to 16 bytes; every
/// packed block here is a whole number of vec4s.
pub fn uniform_block_aligned(byte_len: usize) -> bool {
    byte_len.is_multiple_of(16)
}

/// Pack the camera uniform block (view-projection, view,
/// projection, camera position + near/far/fov/aspect) as
/// little-endian f32s. 3 mat4 + 2 vec4 = 224 bytes.
pub fn pack_camera_uniforms(
    view_projection: [f32; 16],
    view: [f32; 16],
    projection: [f32; 16],
    camera: &Camera,
    aspect: f32,
) -> Vec<u8> {
    let mut values = Vec::with_capacity(56);
    values.extend_from_slice(&view_projection);
    values.extend_from_slice(&view);
    values.extend_from_slice(&projection);
    values.extend_from_slice(&[
        camera.position.x,
        camera.position.y,
        camera.position.z,
        1.0,
        camera.near,
        camera.far,
        camera.fov_degrees,
        aspect,
    ]);
    debug_assert!(uniform_block_aligned(values.len() * 4));
    values.iter().flat_map(|v| v.to_le_bytes()).collect()
}

/// Pack the lighting uniform block (directional, ambient,
/// hemisphere, counts) — 5 vec4 = 80 bytes.
pub fn pack_lighting_uniforms(lights: &Lights) -> Vec<u8> {
    let mut values = Vec::with_capacity(20);
    match &lights.directional {
        Some(light) => values.extend_from_slice(&[
            light.direction.x,
            light.direction.y,
            light.direction.z,
            light.intensity,
        ]),
        None => values.extend_from_slice(&[0.0, 1.0, 0.0, 0.0]),
    }
    match &lights.directional {
        Some(light) => {
            values.extend_from_slice(&[light.color.r, light.color.g, light.color.b, light.color.a])
        }
        None => values.extend_from_slice(&[0.0; 4]),
    }
    values.extend_from_slice(&[
        lights.ambient.color.r,
        lights.ambient.color.g,
        lights.ambient.color.b,
        lights.ambient.intensity,
    ]);
    match &lights.hemisphere {
        Some(hemi) => values.extend_from_slice(&[
            hemi.sky_color.r,
            hemi.sky_color.g,
            hemi.sky_color.b,
            hemi.intensity,
        ]),
        None => values.extend_from_slice(&[0.0, 0.0, 0.0, -1.0]),
    }
    values.extend_from_slice(&[
        lights.point.len().min(8) as f32,
        lights.spot.len().min(8) as f32,
        0.0,
        0.0,
    ]);
    debug_assert!(uniform_block_aligned(values.len() * 4));
    values.iter().flat_map(|v| v.to_le_bytes()).collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BindingKind {
    UniformBuffer,
    StorageBuffer,
    SampledTexture,
    DepthTexture,
    Sampler,
    ComparisonSampler,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct BindGroupEntrySpec {
    pub binding: u32,
    pub kind: BindingKind,
    pub min_size: u64,
}

/// Validate provided bindings against a layout with actionable
/// errors (RM-1211): missing, duplicate, wrong-kind, and
/// undersized bindings are each named.
pub fn validate_bind_group(
    layout_name: &str,
    layout: &[BindGroupEntrySpec],
    provided: &[(u32, BindingKind, u64)],
) -> Result<(), ContractError> {
    let mut seen = HashSet::new();
    for (binding, kind, size) in provided {
        if !seen.insert(*binding) {
            return Err(contract_err(
                "bind_group_duplicate_binding",
                format!("layout '{layout_name}': binding {binding} provided twice"),
            ));
        }
        let Some(spec) = layout.iter().find(|e| e.binding == *binding) else {
            return Err(contract_err(
                "bind_group_unknown_binding",
                format!(
                    "layout '{layout_name}' has no binding {binding}; declared bindings: {}",
                    layout
                        .iter()
                        .map(|e| e.binding.to_string())
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
            ));
        };
        if spec.kind != *kind {
            return Err(contract_err(
                "bind_group_kind_mismatch",
                format!(
                    "layout '{layout_name}' binding {binding} expects {:?}, got {:?}",
                    spec.kind, kind
                ),
            ));
        }
        if *size < spec.min_size {
            return Err(contract_err(
                "bind_group_undersized",
                format!(
                    "layout '{layout_name}' binding {binding} needs at least {} bytes, got {size}",
                    spec.min_size
                ),
            ));
        }
    }
    for spec in layout {
        if !seen.contains(&spec.binding) {
            return Err(contract_err(
                "bind_group_missing_binding",
                format!(
                    "layout '{layout_name}' binding {} ({:?}) was not provided",
                    spec.binding, spec.kind
                ),
            ));
        }
    }
    Ok(())
}

/// Mip level count for a 2D texture (RM-1208).
pub fn mip_level_count(width: u32, height: u32) -> u32 {
    let max_dim = width.max(height).max(1);
    32 - max_dim.leading_zeros()
}

/// CPU box-filter mip chain for RGBA8 (sRGB bytes filtered in
/// byte space — the standard cheap approximation, documented;
/// level 0 is the input). Returns each level's (w, h, bytes).
pub fn generate_mip_chain(width: u32, height: u32, rgba: &[u8]) -> Vec<(u32, u32, Vec<u8>)> {
    let mut levels = vec![(width, height, rgba.to_vec())];
    let (mut w, mut h) = (width, height);
    while w > 1 || h > 1 {
        let prev = &levels.last().expect("level").2;
        let nw = (w / 2).max(1);
        let nh = (h / 2).max(1);
        let mut next = vec![0u8; (nw * nh * 4) as usize];
        for y in 0..nh {
            for x in 0..nw {
                let mut sum = [0u32; 4];
                let mut count = 0u32;
                for dy in 0..2 {
                    for dx in 0..2 {
                        let sx = (x * 2 + dx).min(w - 1);
                        let sy = (y * 2 + dy).min(h - 1);
                        let idx = ((sy * w + sx) * 4) as usize;
                        for (c, s) in sum.iter_mut().enumerate() {
                            *s += prev[idx + c] as u32;
                        }
                        count += 1;
                    }
                }
                let out = ((y * nw + x) * 4) as usize;
                for (c, s) in sum.iter().enumerate() {
                    next[out + c] = (s / count) as u8;
                }
            }
        }
        levels.push((nw, nh, next));
        w = nw;
        h = nh;
    }
    levels
}

/// Texture creation validation (RM-1208): format/usage/size
/// combinations rejected with named reasons.
pub fn validate_texture(
    format: &str,
    width: u32,
    height: u32,
    samples: u32,
    limits: &AdapterLimits,
) -> Result<(), ContractError> {
    const KNOWN: &[&str] = &[
        "Rgba8UnormSrgb",
        "Rgba8Unorm",
        "Rgba16Float",
        "Depth32Float",
        "Depth24PlusStencil8",
    ];
    if !KNOWN.contains(&format) {
        return Err(contract_err(
            "texture_unknown_format",
            format!(
                "texture format '{format}' is not in the renderer contract ({})",
                KNOWN.join(", ")
            ),
        ));
    }
    if width == 0 || height == 0 {
        return Err(contract_err(
            "texture_invalid_size",
            format!("texture size {width}x{height} must be non-zero"),
        ));
    }
    if width > limits.max_texture_dimension_2d || height > limits.max_texture_dimension_2d {
        return Err(contract_err(
            "texture_exceeds_limits",
            format!(
                "texture {width}x{height} exceeds adapter max dimension {}",
                limits.max_texture_dimension_2d
            ),
        ));
    }
    if !matches!(samples, 1 | 2 | 4 | 8) {
        return Err(contract_err(
            "texture_invalid_samples",
            format!("texture sample count {samples} is not 1, 2, 4, or 8"),
        ));
    }
    if samples > 1 && format == "Depth24PlusStencil8" {
        // Supported on native; kept explicit so the WebGL2 tier
        // can reject it in its own contract check.
    }
    Ok(())
}

/// Buffer size-class plan for the reusable pool (RM-1207):
/// requests round up to a power-of-two class so pooled buffers
/// are reused instead of reallocated per frame.
pub fn buffer_size_class(bytes: u64) -> u64 {
    bytes.max(16).next_power_of_two()
}

/// Pipeline cache key + shader variant identity (RM-1210).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct PipelineKey {
    pub shader: String,
    pub variant: String,
    pub target_format: String,
    pub samples: u32,
    pub transparent: bool,
    pub double_sided: bool,
    pub premultiplied: bool,
}

impl PipelineKey {
    pub fn describe(&self) -> String {
        format!(
            "{}:{}:{}:x{}:{}{}{}",
            self.shader,
            self.variant,
            self.target_format,
            self.samples,
            if self.transparent { "blend" } else { "opaque" },
            if self.double_sided { "+2sided" } else { "" },
            if self.premultiplied { "+premul" } else { "" }
        )
    }
}

/// Shader compile error with pass context (RM-1243): wraps a
/// backend message, extracting line/column when present.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ShaderDiagnostic {
    pub pass: String,
    pub shader: String,
    pub line: Option<u32>,
    pub column: Option<u32>,
    pub message: String,
}

pub fn shader_diagnostic(pass: &str, shader: &str, backend_message: &str) -> ShaderDiagnostic {
    // wgpu/naga messages commonly embed "line:col" or
    // "at line N". Extract the first such pair if present.
    let mut line = None;
    let mut column = None;
    for token in backend_message.split(|c: char| !(c.is_ascii_digit() || c == ':')) {
        let token = token.trim_matches(':');
        if let Some((a, b)) = token.split_once(':') {
            if let (Ok(l), Ok(c)) = (a.parse::<u32>(), b.parse::<u32>()) {
                if l > 0 && l < 100_000 {
                    line = Some(l);
                    column = Some(c);
                    break;
                }
            }
        }
    }
    ShaderDiagnostic {
        pass: pass.to_string(),
        shader: shader.to_string(),
        line,
        column,
        message: backend_message.to_string(),
    }
}

impl std::fmt::Display for ShaderDiagnostic {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match (self.line, self.column) {
            (Some(line), Some(column)) => write!(
                f,
                "shader '{}' (pass '{}') compile error at {line}:{column}: {}",
                self.shader, self.pass, self.message
            ),
            _ => write!(
                f,
                "shader '{}' (pass '{}') compile error: {}",
                self.shader, self.pass, self.message
            ),
        }
    }
}

/// Shader hot-reload decision (RM-1244): in development builds a
/// changed shader source (by hash) triggers pipeline rebuild;
/// release builds never hot-reload.
pub fn shader_needs_reload(development: bool, cached_hash: &str, current_hash: &str) -> bool {
    development && cached_hash != current_hash
}

// ---------------------------------------------------------------------
// Frame pacing + presentation (RM-1227)
// ---------------------------------------------------------------------

/// Deterministic frame pacing for editor/web presentation:
/// given elapsed time and a target fps, how many frames to
/// present and whether to drop (never spiral).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct FramePacing {
    pub target_fps: u32,
    pub max_catchup_frames: u32,
}

impl Default for FramePacing {
    fn default() -> Self {
        FramePacing {
            target_fps: 60,
            max_catchup_frames: 3,
        }
    }
}

impl FramePacing {
    pub fn frame_interval_ms(&self) -> f64 {
        1000.0 / self.target_fps.max(1) as f64
    }
    /// Frames due after `elapsed_ms`; capped at catch-up bound,
    /// excess reported as dropped.
    pub fn frames_due(&self, elapsed_ms: f64) -> (u32, u32) {
        let due = (elapsed_ms / self.frame_interval_ms() + 1e-9).floor();
        if due <= 0.0 {
            return (0, 0);
        }
        let due = due as u32;
        if due > self.max_catchup_frames {
            (self.max_catchup_frames, due - self.max_catchup_frames)
        } else {
            (due, 0)
        }
    }
}

// ---------------------------------------------------------------------
// Camera projection helpers (RM-1239)
// ---------------------------------------------------------------------

/// Projection matrix (column-major, wgpu clip z in [0,1]) for
/// perspective or orthographic cameras. Three.js uses OpenGL
/// clip z in [-1,1]; the intentional difference is documented
/// in docs/RENDERING.md and pinned by tests.
pub fn projection_matrix(camera: &Camera, aspect: f32) -> [f32; 16] {
    match camera.projection {
        CameraProjection::Perspective => {
            let f = 1.0 / (camera.fov_degrees.to_radians() / 2.0).tan();
            let mut m = [0.0f32; 16];
            m[0] = f / aspect;
            m[5] = f;
            m[10] = camera.far / (camera.near - camera.far);
            m[11] = -1.0;
            m[14] = (camera.far * camera.near) / (camera.near - camera.far);
            m
        }
        CameraProjection::Orthographic => {
            let half_h = camera.ortho_half_height.max(0.001);
            let half_w = half_h * aspect;
            let mut m = [0.0f32; 16];
            m[0] = 1.0 / half_w;
            m[5] = 1.0 / half_h;
            m[10] = -1.0 / (camera.far - camera.near);
            m[14] = -camera.near / (camera.far - camera.near);
            m[15] = 1.0;
            m
        }
    }
}

/// Ray through an NDC point (x right, y up, both -1..1) for
/// picking parity with Three.js `Raycaster.setFromCamera`.
/// Returns (origin, normalized direction) in world space for a
/// camera at `camera.position` looking at `camera.look_at`.
pub fn ray_from_ndc(camera: &Camera, aspect: f32, ndc: [f32; 2]) -> (Vec3, Vec3) {
    let forward = normalize3(camera.look_at - camera.position);
    let right = normalize3(cross3(forward, Vec3::new(0.0, 1.0, 0.0)));
    let up = cross3(right, forward);
    match camera.projection {
        CameraProjection::Perspective => {
            let tan_half = (camera.fov_degrees.to_radians() / 2.0).tan();
            let dir = normalize3(
                forward + right.scale(ndc[0] * tan_half * aspect) + up.scale(ndc[1] * tan_half),
            );
            (camera.position, dir)
        }
        CameraProjection::Orthographic => {
            let half_h = camera.ortho_half_height.max(0.001);
            let origin =
                camera.position + right.scale(ndc[0] * half_h * aspect) + up.scale(ndc[1] * half_h);
            (origin, forward)
        }
    }
}

pub fn cross3(a: Vec3, b: Vec3) -> Vec3 {
    Vec3::new(
        a.y * b.z - a.z * b.y,
        a.z * b.x - a.x * b.z,
        a.x * b.y - a.y * b.x,
    )
}

pub fn normalize3(v: Vec3) -> Vec3 {
    let len = v.length();
    if len == 0.0 {
        Vec3::ZERO
    } else {
        v.scale(1.0 / len)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::RenderProfile;

    fn project_from(text: &str) -> Project {
        Project::from_ron(text).expect("project")
    }

    #[test]
    fn legacy_graph_is_single_scene_pass() {
        let project = project_from(
            "(format_version: 4, name: \"x\", width: 640, height: 360, fps: 30, duration_frames: 60)",
        );
        let graph = graph_for_project(&project, 0, 640, 360).expect("graph");
        let names: Vec<&str> = graph.passes.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(names, ["scene", "readback"]);
    }

    #[test]
    fn advanced_graph_declares_passes_and_aliasing() {
        let project = project_from(
            "(format_version: 4, name: \"x\", width: 640, height: 360, fps: 30, duration_frames: 60, \
             lights: (directional: Some((direction: (x: 0.5, y: 1.0, z: 0.3), cast_shadow: true))), \
             look: (pbr_enabled: true, shadow_cascades: 3, bloom: (enabled: true)))",
        );
        let graph = graph_for_project(&project, 0, 640, 360).expect("graph");
        let names: Vec<&str> = graph.passes.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(
            names,
            [
                "shadow_cascade_0",
                "shadow_cascade_1",
                "shadow_cascade_2",
                "opaque",
                "alpha_tested",
                "transparent",
                "post_bloom_bright",
                "post_blur_0_h",
                "post_blur_0_v",
                "post_blur_1_h",
                "post_blur_1_v",
                "composite",
                "readback"
            ]
        );
        let atlas = graph
            .resources
            .iter()
            .find(|r| r.name == "shadow_atlas")
            .expect("atlas");
        assert_eq!(atlas.width, 1024 * 3);
        assert!(atlas.alias_slot.is_some());
        assert!(graph.to_text().contains("shadow_cascade_0"));
        assert!(graph.check_draw_bound("opaque", 10).is_ok());
        assert_eq!(
            graph
                .check_draw_bound("opaque", 1_000_000)
                .unwrap_err()
                .code,
            "render_graph_draw_bound_exceeded"
        );
    }

    #[test]
    fn graph_rejects_cycles_feedback_and_unknowns() {
        let mut graph = RenderGraph::new();
        graph.add_resource("a", "Rgba16Float", 64, 64, 1, true);
        graph.add_pass(RenderPass {
            name: "p1".into(),
            kind: PassKind::Post,
            inputs: vec!["a".into()],
            outputs: vec!["a".into()],
            depends_on: vec![],
            max_draw_calls: 1,
        });
        assert_eq!(graph.compile().unwrap_err().code, "render_graph_feedback");

        let mut graph = RenderGraph::new();
        graph.add_resource("a", "Rgba16Float", 64, 64, 1, true);
        graph.add_pass(RenderPass {
            name: "p1".into(),
            kind: PassKind::Post,
            inputs: vec![],
            outputs: vec!["a".into()],
            depends_on: vec!["p2".into()],
            max_draw_calls: 1,
        });
        graph.add_pass(RenderPass {
            name: "p2".into(),
            kind: PassKind::Post,
            inputs: vec!["a".into()],
            outputs: vec![],
            depends_on: vec![],
            max_draw_calls: 1,
        });
        assert_eq!(graph.compile().unwrap_err().code, "render_graph_cycle");
    }

    #[test]
    fn contract_rejects_unsupported_combinations() {
        let mut contract = RendererContract {
            backend: BackendTier::WebGl2,
            hdr: true,
            ..Default::default()
        };
        assert_eq!(
            contract.validate().unwrap_err().code,
            "renderer_unsupported_combination"
        );
        contract.hdr = false;
        contract.shadow_cascades = 3;
        assert!(contract.validate().is_err());
        contract.shadow_cascades = 1;
        contract.msaa_samples = 3;
        assert_eq!(
            contract.validate().unwrap_err().code,
            "renderer_invalid_msaa"
        );
        contract.msaa_samples = 4;
        contract.post = vec![PostEffect::Bloom];
        assert!(contract.validate().is_err());
        contract.post = vec![];
        contract.tone_mapping = ToneMapping::Aces;
        assert!(contract.validate().is_err(), "tonemap needs HDR");
        contract.tone_mapping = ToneMapping::None;
        assert!(contract.validate().is_ok());
        // Native accepts the full stack.
        let native = RendererContract {
            backend: BackendTier::Native,
            hdr: true,
            msaa_samples: 4,
            shadow_cascades: 4,
            post: vec![PostEffect::Bloom, PostEffect::DepthOfField],
            tone_mapping: ToneMapping::Aces,
            ..Default::default()
        };
        assert!(native.validate().is_ok());
    }

    #[test]
    fn adapter_scoring_and_selection() {
        let cpu = AdapterCandidate {
            name: "llvmpipe".into(),
            backend: "Vulkan".into(),
            device_type: "Cpu".into(),
            driver: "Mesa".into(),
            driver_info: "".into(),
            limits: AdapterLimits::default(),
            features: vec![],
        };
        let igpu = AdapterCandidate {
            name: "AMD Radeon Vega 7".into(),
            device_type: "IntegratedGpu".into(),
            ..cpu.clone()
        };
        let candidates = vec![cpu, igpu];
        assert_eq!(
            select_adapter(&candidates, &AdapterPreference::default()),
            Some(1)
        );
        let fallback = AdapterPreference {
            force_fallback: true,
            ..Default::default()
        };
        assert_eq!(select_adapter(&candidates, &fallback), Some(0));
        let named = AdapterPreference {
            name_contains: Some("vega".into()),
            ..Default::default()
        };
        assert_eq!(select_adapter(&candidates, &named), Some(1));
        let missing = AdapterPreference {
            name_contains: Some("nvidia".into()),
            ..Default::default()
        };
        assert_eq!(select_adapter(&candidates, &missing), None);
    }

    #[test]
    fn limit_fallbacks_are_named() {
        let limits = AdapterLimits {
            max_texture_dimension_2d: 2048,
            ..Default::default()
        };
        let effective = resolve_limits(4096, 2048, 8, 4096, BackendTier::Native, &limits);
        assert_eq!((effective.width, effective.height), (2048, 1024));
        assert_eq!(effective.msaa_samples, 4);
        assert_eq!(effective.shadow_map_size, 2048);
        assert_eq!(effective.notes.len(), 3);
    }

    #[test]
    fn frustum_culling_reasons() {
        // Camera at origin looking down -Z, 90 degree fov.
        let camera = Camera {
            position: Vec3::ZERO,
            look_at: Vec3::new(0.0, 0.0, -1.0),
            fov_degrees: 90.0,
            near: 0.1,
            far: 100.0,
            ..Default::default()
        };
        let proj = projection_matrix(&camera, 1.0);
        // Identity view: VP = projection.
        let frustum = Frustum::from_view_projection(proj);
        let cand = |name: &str, center: Vec3| CullCandidate {
            name: name.into(),
            center,
            radius: 0.5,
            visible: true,
            render_enabled: true,
            layer_active: true,
        };
        let mut hidden = cand("hidden", Vec3::new(0.0, 0.0, -5.0));
        hidden.visible = false;
        let mut off_layer = cand("off-layer", Vec3::new(0.0, 0.0, -5.0));
        off_layer.layer_active = false;
        let report = cull_candidates(
            &[
                cand("front", Vec3::new(0.0, 0.0, -5.0)),
                cand("behind", Vec3::new(0.0, 0.0, 5.0)),
                cand("far", Vec3::new(0.0, 0.0, -50.0)),
                hidden,
                off_layer,
            ],
            &frustum,
            Vec3::ZERO,
            20.0,
        );
        assert_eq!(report.kept, ["front"]);
        assert_eq!(report.culled["behind"], "frustum");
        assert_eq!(report.culled["far"], "distance");
        assert_eq!(report.culled["hidden"], "visibility");
        assert_eq!(report.culled["off-layer"], "layer");
    }

    #[test]
    fn stable_sorting_classes_and_transparent_order() {
        let items = vec![
            SortItem {
                index: 0,
                class: DrawClass::Transparent,
                distance2: 4.0,
            },
            SortItem {
                index: 1,
                class: DrawClass::Opaque,
                distance2: 9.0,
            },
            SortItem {
                index: 2,
                class: DrawClass::Transparent,
                distance2: 25.0,
            },
            SortItem {
                index: 3,
                class: DrawClass::AlphaTested,
                distance2: 1.0,
            },
            SortItem {
                index: 4,
                class: DrawClass::Opaque,
                distance2: 1.0,
            },
            SortItem {
                index: 5,
                class: DrawClass::Overlay,
                distance2: 0.0,
            },
        ];
        assert_eq!(stable_sort(&items), [1, 4, 3, 2, 0, 5]);
    }

    #[test]
    fn lod_hysteresis_prevents_oscillation() {
        let thresholds = [10.0, 25.0, 60.0];
        assert_eq!(select_lod(5.0, &thresholds, None, 0.1), 0);
        assert_eq!(select_lod(30.0, &thresholds, None, 0.1), 2);
        // Just past 10 with previous 0: stays (needs > 11).
        assert_eq!(select_lod(10.5, &thresholds, Some(0), 0.1), 0);
        assert_eq!(select_lod(11.5, &thresholds, Some(0), 0.1), 1);
        // Coming back: previous 1 at 9.5 stays (needs < 9).
        assert_eq!(select_lod(9.5, &thresholds, Some(1), 0.1), 1);
        assert_eq!(select_lod(8.5, &thresholds, Some(1), 0.1), 0);
    }

    #[test]
    fn coarse_occlusion_is_conservative() {
        let cand = |name: &str, center: Vec3, radius: f32| CullCandidate {
            name: name.into(),
            center,
            radius,
            visible: true,
            render_enabled: true,
            layer_active: true,
        };
        let occluder = cand("wall", Vec3::new(0.0, 0.0, -5.0), 2.0);
        let hidden = cand("crate", Vec3::new(0.0, 0.0, -10.0), 0.5);
        let visible = cand("lamp", Vec3::new(5.0, 0.0, -10.0), 0.5);
        assert!(coarse_occluded(
            Vec3::ZERO,
            &hidden,
            std::slice::from_ref(&occluder)
        ));
        assert!(!coarse_occluded(Vec3::ZERO, &visible, &[occluder]));
    }

    #[test]
    fn color_space_round_trips() {
        for v in [0.0, 0.1, 0.25, 0.5, 0.75, 1.0] {
            let round = linear_to_srgb(srgb_to_linear(v));
            assert!((round - v).abs() < 1e-5, "{v} -> {round}");
        }
        let red = hex_srgb_to_linear(0xff0000);
        assert!((red.r - 1.0).abs() < 1e-6 && red.g == 0.0);
        let premul = premultiply([0.8, 0.4, 0.2, 0.5]);
        assert_eq!(premul, [0.4, 0.2, 0.1, 0.5]);
        assert_eq!(unpremultiply(premul), [0.8, 0.4, 0.2, 0.5]);
        assert!(tone_map_aces(0.0) == 0.0 && tone_map_aces(10.0) <= 1.0);
        assert!((tone_map_reinhard(1.0) - 0.5).abs() < 1e-6);
    }

    #[test]
    fn uniform_packing_alignment_and_bind_validation() {
        let camera = Camera::default();
        let packed = pack_camera_uniforms([0.0; 16], [0.0; 16], [0.0; 16], &camera, 1.5);
        assert_eq!(packed.len(), 224);
        assert!(uniform_block_aligned(packed.len()));
        let lights = Lights::default();
        assert_eq!(pack_lighting_uniforms(&lights).len(), 80);

        let layout = [
            BindGroupEntrySpec {
                binding: 0,
                kind: BindingKind::UniformBuffer,
                min_size: 224,
            },
            BindGroupEntrySpec {
                binding: 1,
                kind: BindingKind::SampledTexture,
                min_size: 0,
            },
        ];
        assert!(validate_bind_group(
            "scene",
            &layout,
            &[
                (0, BindingKind::UniformBuffer, 224),
                (1, BindingKind::SampledTexture, 0)
            ]
        )
        .is_ok());
        assert_eq!(
            validate_bind_group("scene", &layout, &[(0, BindingKind::UniformBuffer, 64)])
                .unwrap_err()
                .code,
            "bind_group_undersized"
        );
        assert_eq!(
            validate_bind_group(
                "scene",
                &layout,
                &[
                    (0, BindingKind::UniformBuffer, 224),
                    (7, BindingKind::Sampler, 0)
                ]
            )
            .unwrap_err()
            .code,
            "bind_group_unknown_binding"
        );
    }

    #[test]
    fn mip_chain_and_texture_validation() {
        assert_eq!(mip_level_count(256, 128), 9);
        assert_eq!(mip_level_count(1, 1), 1);
        let rgba = vec![255u8; 4 * 4 * 4];
        let chain = generate_mip_chain(4, 4, &rgba);
        assert_eq!(chain.len(), 3);
        assert_eq!((chain[2].0, chain[2].1), (1, 1));
        assert!(chain[2].2.iter().all(|&b| b == 255));
        let limits = AdapterLimits::default();
        assert!(validate_texture("Rgba16Float", 640, 360, 4, &limits).is_ok());
        assert_eq!(
            validate_texture("Bc7", 640, 360, 1, &limits)
                .unwrap_err()
                .code,
            "texture_unknown_format"
        );
        assert_eq!(buffer_size_class(100), 128);
        assert_eq!(buffer_size_class(16), 16);
    }

    #[test]
    fn shader_diagnostic_extracts_span() {
        let diag = shader_diagnostic("opaque", "scene", "error at 12:5: unknown identifier");
        assert_eq!(diag.line, Some(12));
        assert_eq!(diag.column, Some(5));
        assert!(diag.to_string().contains("pass 'opaque'"));
        assert!(shader_needs_reload(true, "a", "b"));
        assert!(!shader_needs_reload(false, "a", "b"));
    }

    #[test]
    fn pacing_caps_catchup() {
        let pacing = FramePacing::default();
        assert_eq!(pacing.frames_due(0.0), (0, 0));
        assert_eq!(pacing.frames_due(17.0), (1, 0));
        assert_eq!(pacing.frames_due(1000.0), (3, 57));
    }

    #[test]
    fn projection_and_ray_parity() {
        // Perspective: near -> z 0, far -> z 1 (wgpu clip).
        let camera = Camera {
            near: 0.1,
            far: 100.0,
            ..Default::default()
        };
        let m = projection_matrix(&camera, 16.0 / 9.0);
        let project_z = |z: f32| (m[10] * z + m[14]) / (-z);
        assert!((project_z(-0.1)).abs() < 1e-5);
        assert!((project_z(-100.0) - 1.0).abs() < 1e-4);
        // Orthographic: half-height maps to NDC y = 1.
        let ortho = Camera {
            projection: CameraProjection::Orthographic,
            ortho_half_height: 2.0,
            ..Default::default()
        };
        let m = projection_matrix(&ortho, 2.0);
        assert!((m[5] * 2.0 - 1.0).abs() < 1e-6);
        assert!((m[0] * 4.0 - 1.0).abs() < 1e-6);
        // Center ray points at look_at; corner ray tilts.
        let (origin, dir) = ray_from_ndc(&camera, 1.0, [0.0, 0.0]);
        assert_eq!(origin, camera.position);
        let forward = normalize3(camera.look_at - camera.position);
        assert!((dir.x - forward.x).abs() < 1e-6);
        let (_, corner) = ray_from_ndc(&camera, 1.0, [1.0, 1.0]);
        assert!(corner.x > dir.x && corner.y > dir.y);
        // Ortho rays are parallel, origins offset.
        let (o1, d1) = ray_from_ndc(&ortho, 1.0, [-1.0, 0.0]);
        let (o2, d2) = ray_from_ndc(&ortho, 1.0, [1.0, 0.0]);
        assert_eq!(d1, d2);
        assert!(o2.x > o1.x);
    }

    #[test]
    fn feature_matrix_is_honest() {
        let matrix = feature_matrix();
        assert!(matrix["native"].headless);
        assert!(!matrix["webgl2"].hdr_targets);
        assert!(!matrix["webgpu"].canvas_presentation);
        assert_eq!(select_web_tier(true, true), Some(BackendTier::WebGpu));
        assert_eq!(select_web_tier(false, true), Some(BackendTier::WebGl2));
        assert_eq!(select_web_tier(false, false), None);
        let _ = RenderProfile::Standard;
    }
}
