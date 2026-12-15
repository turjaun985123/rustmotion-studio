//! Headless wgpu offscreen renderer.
//!
//! Renders one exact frame of a project into an RGBA8 image with no
//! window or display server. On Linux CI the adapter is Mesa
//! lavapipe (software Vulkan); on the production PC it is the real
//! GPU. The adapter actually used is always reported — if no adapter
//! exists the renderer errors loudly instead of silently substituting
//! a different rendering path.
//!
//! Color: the target is `Rgba8UnormSrgb`, so material/background
//! colors in the project are linear-space values and the hardware
//! performs the sRGB encode on store. PNG bytes are sRGB.
#![forbid(unsafe_code)]

mod advanced;
mod geometry;
mod math;
pub mod parity;

// Phase B wiring: mega write-all modules (docs/mega/*-cells.md).
pub mod pack_geometry;
pub mod pack_graph;
pub mod pack_instancing;
pub mod pack_post;
pub mod pack_ray_bvh;
pub mod perf_batching;
pub mod perf_bench;
pub mod perf_culling;

// Phase C wiring: execution models (docs/mega/c-exec-cells.md).
pub mod exec_gpu_plan;

// Phase D wiring: GPU-plan consumer, timestamp plan, render
// hooks (docs/mega/d-perf-cells.md).
pub mod evidence_cd_perf_golden;
pub mod evidence_cd_render;

// Phase F wiring: C+D golden producers (docs/mega/f-cd-cells.md).
pub mod evidence2_cd_render;
pub mod evidence2_cd_sim;

// Phase G wiring: C+D golden recording + measured bench
// (docs/mega/g-cd-cells.md).
pub mod evidence3_cd_bench;
pub mod evidence3_cd_golden;
pub mod host_gpu_consumer;
pub mod host_render_hooks;
pub mod host_timestamp;

// Fix phase Domain C wiring: write-all runtime/domain pack,
// Phase H C+D proof slice (D slice wired uncounted pending
// its domain audit), and the domain registry
// (docs/mega/fix-c-audit.md).
pub mod domain_c_registry;
pub mod proof_cdef_cd;
pub mod write_c_domain;
pub mod write_c_runtime;

// Final product wave: real execution wiring for the
// zeroed-shared renderer items (RM-0177/RM-0732 timing,
// RM-0196 shader hot-reload, RM-0375 shot comparison,
// RM-0537 GPU compositor, RM-0733 device selection,
// RM-0789 CPU reference comparison).
pub mod cpu_reference;
pub mod device_select;
pub mod frame_timing;
pub mod gpu_compositor;
pub mod shader_reload;
pub mod shot_compare;

pub use rm_core::render_graph::{
    feature_matrix, feature_set, graph_for_project, select_web_tier, AdapterCandidate,
    AdapterLimits, AdapterPreference, BackendTier, ContractError, DrawClass, EffectiveLimits,
    FeatureSet, GraphDiagnostics, PassKind, PassTiming, PostEffect, RenderGraph, RenderPass,
    RendererContract,
};

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant};

use rm_character::{AlphaMode, Model};
use rm_core::materials::{
    prefilter_environment, procedural_environment, spherical_harmonics, CubeLut,
    EnvironmentSettings, SamplerSettings, TextureSlotKind, UvTransform,
};
pub(crate) use rm_core::render_graph::resolve_limits;
use rm_core::render_graph::{generate_mip_chain, score_adapter, select_adapter, select_lod};
use rm_core::{
    Camera, CameraProjection, Color, Material, MaterialAlphaMode, NodeComponent, NodeKind,
    PrimitiveKind, Project, SceneNode, TextureColorSpace, Vec3,
};
use serde::Serialize;

use geometry::{custom_mesh, primitive, Vertex};
use math::{normalize, Mat4};

const TARGET_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;
const DEPTH_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;

const SHADER: &str = r#"
struct Uniforms {
    mvp: mat4x4<f32>,
    model: mat4x4<f32>,
    base_color: vec4<f32>,
    light_dir: vec4<f32>,    // xyz: direction toward light, w: intensity
    light_color: vec4<f32>,
    ambient: vec4<f32>,      // rgb: color, w: intensity
    params: vec4<f32>,       // x: alpha cutoff (<0 disables), yzw unused
};

@group(0) @binding(0) var<uniform> u: Uniforms;
@group(0) @binding(1) var base_texture: texture_2d<f32>;
@group(0) @binding(2) var base_sampler: sampler;

struct VertexInput {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) color: vec4<f32>,
};

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) world_normal: vec3<f32>,
    @location(1) uv: vec2<f32>,
    @location(2) color: vec4<f32>,
};

@vertex
fn vs_main(input: VertexInput) -> VertexOutput {
    var out: VertexOutput;
    out.clip_position = u.mvp * vec4<f32>(input.position, 1.0);
    out.world_normal = (u.model * vec4<f32>(input.normal, 0.0)).xyz;
    out.uv = input.uv;
    out.color = input.color;
    return out;
}

@fragment
fn fs_main(input: VertexOutput) -> @location(0) vec4<f32> {
    // Untextured draws bind a 1x1 white texture, so this multiply
    // is uniform for primitives and characters. Texture is sRGB;
    // hardware decodes to linear on sample.
    let texel = textureSample(base_texture, base_sampler, input.uv);
    let albedo = u.base_color * texel * input.color;
    if (u.params.x >= 0.0 && albedo.a < u.params.x) {
        discard;
    }
    let normal = normalize(input.world_normal);
    let light_dir = normalize(u.light_dir.xyz);
    let diffuse = max(dot(normal, light_dir), 0.0) * u.light_dir.w;
    let lighting = u.ambient.rgb * u.ambient.w + u.light_color.rgb * diffuse;
    return vec4<f32>(albedo.rgb * lighting, albedo.a);
}
"#;

#[derive(Debug, thiserror::Error)]
pub enum RenderError {
    #[error("no wgpu adapter found — a Vulkan driver (hardware GPU or Mesa lavapipe) is required")]
    NoAdapter,
    #[error("failed to create wgpu device: {0}")]
    Device(String),
    #[error("GPU buffer readback failed: {0}")]
    Readback(String),
    #[error("cannot write PNG {path}: {source}")]
    Png {
        path: String,
        #[source]
        source: image::ImageError,
    },
    #[error("character asset error: {0}")]
    Asset(String),
    #[error("renderer contract rejected: {0}")]
    Contract(#[from] ContractError),
    #[error("GPU device lost: {0}; call Renderer::restart to recreate resources (project state is unaffected)")]
    DeviceLost(String),
    #[error("no adapter matches the requested preference ({0}); enumerated adapters are listed in the capability report")]
    NoMatchingAdapter(String),
}

/// Identity of the adapter that rendered, for logs and manifests.
#[derive(Debug, Clone, Serialize)]
pub struct AdapterInfo {
    pub name: String,
    pub backend: String,
    pub device_type: String,
    pub driver: String,
    pub driver_info: String,
}

/// Full capability report (RM-1229): selected adapter, backend,
/// driver, limits, selected features, and every enumerated
/// candidate with its score.
#[derive(Debug, Clone, Serialize)]
pub struct CapabilityReport {
    pub selected: AdapterInfo,
    pub limits: AdapterLimits,
    pub features: Vec<String>,
    pub tier: String,
    pub candidates: Vec<ScoredAdapter>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ScoredAdapter {
    pub candidate: AdapterCandidate,
    pub score: Option<i64>,
}

/// Deterministic frame hash (RM-1242): SHA-256 over dimensions
/// plus tight RGBA bytes. Same scene/settings/adapter class =>
/// same hash across runs and parallel/sequential modes.
pub fn frame_hash(frame: &RenderedFrame) -> String {
    use sha2::{Digest, Sha256};
    let mut hasher = Sha256::new();
    hasher.update(frame.width.to_le_bytes());
    hasher.update(frame.height.to_le_bytes());
    hasher.update(&frame.rgba);
    hasher
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// One rendered frame: tight RGBA8 rows, sRGB-encoded.
#[derive(Debug, Clone)]
pub struct RenderedFrame {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

impl RenderedFrame {
    pub fn save_png(&self, path: &Path) -> Result<(), RenderError> {
        let img = image::RgbaImage::from_raw(self.width, self.height, self.rgba.clone())
            .ok_or_else(|| {
                RenderError::Asset(format!(
                    "pixel buffer {} bytes does not match dimensions {}x{}",
                    self.rgba.len(),
                    self.width,
                    self.height
                ))
            })?;
        img.save(path).map_err(|source| RenderError::Png {
            path: path.display().to_string(),
            source,
        })
    }
}

/// Character models loaded for a project, keyed by character id.
/// Loaded once per render job; pose evaluation per frame is pure.
/// One decoded project texture (Wave 11, RM-1254).
#[derive(Debug, Clone)]
pub struct DecodedTexture {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

/// One decoded equirect environment map in linear float
/// (Wave 11, RM-1274).
#[derive(Debug, Clone)]
pub struct DecodedEnvironment {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<[f32; 3]>,
}

#[derive(Debug, Default)]
pub struct LoadedAssets {
    models: HashMap<String, Model>,
    /// Wave 9 character-node models, keyed by asset path
    /// (texture cache keys use `node:<asset>`).
    node_models: HashMap<String, Model>,
    /// Wave 11 project texture registry, decoded by texture id.
    textures: HashMap<String, DecodedTexture>,
    /// Wave 11 equirect environment maps by project path.
    environments: HashMap<String, DecodedEnvironment>,
    /// Wave 11 parsed .cube LUTs by project path.
    luts: HashMap<String, CubeLut>,
}

pub(crate) fn srgb_to_linear(c: f32) -> f32 {
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

impl LoadedAssets {
    pub fn empty() -> LoadedAssets {
        LoadedAssets::default()
    }

    /// Load every character asset referenced by the project,
    /// resolving paths against the project directory, and verify
    /// that every action clip exists in its model. Missing files
    /// and unknown clips are errors here, not at frame 500.
    pub fn load(project: &Project, project_dir: &Path) -> Result<LoadedAssets, RenderError> {
        let mut models = HashMap::new();
        // Multi-scene: load every scene's characters. Models are
        // keyed by character id; the same id must reference the
        // same asset in every scene (validated here, not silently
        // overwritten).
        let mut seen_assets: HashMap<String, String> = HashMap::new();
        let scene_projects: Vec<Project> = if project.is_multi_scene() {
            (0..project.scenes.len())
                .map(|i| project.materialize_scene(i))
                .collect()
        } else {
            vec![project.clone()]
        };
        for scene_project in &scene_projects {
            for character in &scene_project.characters {
                if let Some(previous) = seen_assets.get(&character.id) {
                    if previous != &character.asset {
                        return Err(RenderError::Asset(format!(
                        "character '{}' references different assets across scenes ('{}' vs '{}');                          use distinct character ids per asset",
                        character.id, previous, character.asset
                    )));
                    }
                    continue;
                }
                seen_assets.insert(character.id.clone(), character.asset.clone());
                let path = rm_core::resolve_asset_path(project_dir, &character.asset)
                    .map_err(|e| RenderError::Asset(e.to_string()))?;
                let model = Model::load(&path).map_err(|e| {
                    RenderError::Asset(format!(
                        "character '{}' asset {}: {e}",
                        character.id,
                        path.display()
                    ))
                })?;
                // Validate clips from every scene using this character.
                for other in &scene_projects {
                    let actions: Vec<_> = other
                        .actions
                        .iter()
                        .filter(|a| a.character == character.id)
                        .cloned()
                        .collect();
                    rm_character::validate_actions(&model, &actions)
                        .map_err(|e| RenderError::Asset(e.to_string()))?;
                    // Wave 12: state-machine clips must exist too.
                    if let Some(machine) = other.state_machine_for(&character.id) {
                        for state in &machine.states {
                            let mut clip_names: Vec<&str> = Vec::new();
                            if let Some(clip) = &state.clip {
                                clip_names.push(clip.as_str());
                            }
                            if let Some(tree) = &state.blend_tree {
                                clip_names.extend(tree.children.iter().map(|c| c.clip.as_str()));
                            }
                            for clip_name in clip_names {
                                if model.clip(clip_name).is_none() {
                                    return Err(RenderError::Asset(format!(
                                        "state machine '{}' state '{}' references unknown clip '{clip_name}'",
                                        machine.id, state.id
                                    )));
                                }
                            }
                        }
                    }
                    // Wave 14: acting locomotion/blend/gesture/
                    // crowd clips must exist too.
                    if let Some(profile) = other.acting_profile(&character.id) {
                        let mut clip_names: Vec<&str> = Vec::new();
                        if let Some(loco) = &profile.locomotion {
                            for clip in [
                                &loco.idle_clip,
                                &loco.walk_clip,
                                &loco.run_clip,
                                &loco.turn_clip,
                                &loco.stop_clip,
                            ] {
                                if !clip.is_empty() {
                                    clip_names.push(clip.as_str());
                                }
                            }
                        }
                        if let Some(space) = &profile.blend_space {
                            clip_names
                                .extend(space.samples.iter().map(|sample| sample.clip.as_str()));
                        }
                        for gesture in &profile.gestures {
                            if let Some(clip) = &gesture.clip {
                                clip_names.push(clip.as_str());
                            }
                        }
                        for group in &other.acting.crowd_groups {
                            if group.character == character.id && !group.clip.is_empty() {
                                clip_names.push(group.clip.as_str());
                            }
                        }
                        for clip_name in clip_names {
                            if model.clip(clip_name).is_none() {
                                return Err(RenderError::Asset(format!(
                                    "acting profile '{}' references unknown clip '{clip_name}'",
                                    profile.id
                                )));
                            }
                        }
                    }
                }
                models.insert(character.id.clone(), model);
            }
        }
        // Wave 9: character nodes (authored + prefab templates)
        // load by asset path; clip names validate up front.
        let mut node_models: HashMap<String, Model> = HashMap::new();
        let mut node_clips: Vec<(String, String, String)> = Vec::new();
        fn collect_node_assets(nodes: &[SceneNode], out: &mut Vec<(String, String, String)>) {
            for node in nodes {
                if let NodeKind::Character { asset, clip } = &node.kind {
                    out.push((
                        node.name.clone(),
                        asset.clone(),
                        clip.clone().unwrap_or_default(),
                    ));
                }
            }
        }
        for scene_project in &scene_projects {
            collect_node_assets(&scene_project.nodes, &mut node_clips);
        }
        for prefab in &project.prefabs {
            collect_node_assets(&prefab.nodes, &mut node_clips);
        }
        for (name, asset, clip) in node_clips {
            if !node_models.contains_key(&asset) {
                let path = rm_core::resolve_asset_path(project_dir, &asset)
                    .map_err(|e| RenderError::Asset(e.to_string()))?;
                let model = Model::load(&path).map_err(|e| {
                    RenderError::Asset(format!(
                        "character node '{name}' asset {}: {e}",
                        path.display()
                    ))
                })?;
                node_models.insert(asset.clone(), model);
            }
            if !clip.is_empty() {
                let model = &node_models[&asset];
                if model.clip(&clip).is_none() {
                    return Err(RenderError::Asset(format!(
                        "character node '{name}' references unknown clip '{clip}' in {asset}"
                    )));
                }
            }
        }
        // Wave 11: project textures, environment maps and LUTs
        // decode up front; a missing/corrupt file is a load
        // error here, not a silent white texture at frame 500.
        let mut textures = HashMap::new();
        for texture in &project.textures {
            let path = rm_core::resolve_asset_path(project_dir, &texture.path)
                .map_err(|e| RenderError::Asset(e.to_string()))?;
            let decoded = image::open(&path).map_err(|e| {
                RenderError::Asset(format!("texture '{}' {}: {e}", texture.id, path.display()))
            })?;
            let rgba = decoded.to_rgba8();
            let (width, height) = (rgba.width(), rgba.height());
            if width > 8192 || height > 8192 {
                return Err(RenderError::Asset(format!(
                    "texture '{}' is {width}x{height}, limit is 8192x8192",
                    texture.id
                )));
            }
            textures.insert(
                texture.id.clone(),
                DecodedTexture {
                    width,
                    height,
                    rgba: rgba.into_raw(),
                },
            );
        }
        let mut environments = HashMap::new();
        let mut luts = HashMap::new();
        let mut looks: Vec<&rm_core::LookSettings> = vec![&project.look];
        for scene in &project.scenes {
            looks.push(&scene.look);
        }
        for look in looks {
            if let Some(env) = &look.environment {
                if let Some(map_path) = &env.map_path {
                    if !environments.contains_key(map_path) {
                        let path = rm_core::resolve_asset_path(project_dir, map_path)
                            .map_err(|e| RenderError::Asset(e.to_string()))?;
                        let decoded = image::open(&path).map_err(|e| {
                            RenderError::Asset(format!("environment map {}: {e}", path.display()))
                        })?;
                        let rgba = decoded.to_rgba8();
                        let (width, height) = (rgba.width(), rgba.height());
                        let pixels = rgba
                            .pixels()
                            .map(|px| {
                                [
                                    srgb_to_linear(px[0] as f32 / 255.0),
                                    srgb_to_linear(px[1] as f32 / 255.0),
                                    srgb_to_linear(px[2] as f32 / 255.0),
                                ]
                            })
                            .collect();
                        environments.insert(
                            map_path.clone(),
                            DecodedEnvironment {
                                width,
                                height,
                                pixels,
                            },
                        );
                    }
                }
            }
            if let Some(lut) = &look.lut {
                if !luts.contains_key(&lut.path) {
                    let path = rm_core::resolve_asset_path(project_dir, &lut.path)
                        .map_err(|e| RenderError::Asset(e.to_string()))?;
                    let text = std::fs::read_to_string(&path)
                        .map_err(|e| RenderError::Asset(format!("LUT {}: {e}", path.display())))?;
                    let parsed = rm_core::materials::parse_cube_lut(&text)
                        .map_err(|e| RenderError::Asset(e.to_string()))?;
                    luts.insert(lut.path.clone(), parsed);
                }
            }
        }
        Ok(LoadedAssets {
            models,
            node_models,
            textures,
            environments,
            luts,
        })
    }

    pub fn texture(&self, id: &str) -> Option<&DecodedTexture> {
        self.textures.get(id)
    }
    pub fn environment(&self, path: &str) -> Option<&DecodedEnvironment> {
        self.environments.get(path)
    }
    pub fn lut(&self, path: &str) -> Option<&CubeLut> {
        self.luts.get(path)
    }

    pub fn model(&self, character_id: &str) -> Option<&Model> {
        self.models.get(character_id)
    }

    pub fn node_model(&self, asset: &str) -> Option<&Model> {
        self.node_models.get(asset)
    }

    pub fn len(&self) -> usize {
        self.models.len()
    }

    pub fn is_empty(&self) -> bool {
        self.models.is_empty()
    }
}

/// Where a material texture slot's pixels come from.
#[derive(Debug, Clone)]
pub(crate) enum SlotTexture {
    /// Project texture registry id.
    Project(String),
    /// Character model texture: (character id or node:<asset>, index).
    Character(String, usize),
}

/// One bound material texture slot (Wave 11).
#[derive(Debug, Clone)]
pub(crate) struct SlotBinding {
    pub(crate) texture: SlotTexture,
    pub(crate) uv: UvTransform,
    pub(crate) sampler: SamplerSettings,
    pub(crate) srgb: bool,
}

pub(crate) fn empty_slots() -> [Option<SlotBinding>; 5] {
    [None, None, None, None, None]
}

/// Slot bindings for a project material from the texture
/// registry metadata (UV transform, sampler, color space).
pub(crate) fn project_slots(project: &Project, material: &Material) -> [Option<SlotBinding>; 5] {
    let mut slots = empty_slots();
    for (index, slot) in TextureSlotKind::all().into_iter().enumerate() {
        if let Some(id) = material.textures.get(slot) {
            let asset = project.textures.iter().find(|t| t.id == id);
            slots[index] = Some(SlotBinding {
                texture: SlotTexture::Project(id.to_string()),
                uv: asset.map(|a| a.uv).unwrap_or_default(),
                sampler: asset.map(|a| a.sampler).unwrap_or_default(),
                srgb: asset
                    .map(|a| a.color_space == TextureColorSpace::Srgb)
                    .unwrap_or_else(|| slot.requires_srgb()),
            });
        }
    }
    slots
}

/// Resolve an authored material: instance reference, then
/// constant material-graph evaluation (Wave 11).
pub(crate) fn resolved_material(
    project: &Project,
    inline: &Material,
    instance_id: Option<&str>,
    owner: &str,
) -> Result<Material, RenderError> {
    let material = rm_core::materials::resolve_material(
        inline,
        instance_id,
        &project.materials,
        &project.material_instances,
        owner,
    )
    .map_err(|e| RenderError::Asset(e.to_string()))?;
    if let Some(graph) = &material.graph {
        if let Ok(evaluated) = graph.evaluate_cpu(&material) {
            return Ok(evaluated);
        }
    }
    Ok(material)
}

/// Convert a glTF character material to the shared schema +
/// slot bindings (Wave 11): base/emissive sRGB, data slots
/// linear, clearcoat/sheen/transmission factors carried.
pub(crate) fn character_material(
    owner: &str,
    material: Option<&rm_character::Material>,
) -> (Material, [Option<SlotBinding>; 5]) {
    let mut slots = empty_slots();
    let Some(material) = material else {
        return (Material::default(), slots);
    };
    let bind =
        |slots: &mut [Option<SlotBinding>; 5], index: usize, texture: Option<usize>, srgb: bool| {
            if let Some(texture) = texture {
                slots[index] = Some(SlotBinding {
                    texture: SlotTexture::Character(owner.to_string(), texture),
                    uv: UvTransform::default(),
                    sampler: SamplerSettings::default(),
                    srgb,
                });
            }
        };
    bind(&mut slots, 0, material.base_color_texture, true);
    bind(&mut slots, 1, material.metallic_roughness_texture, false);
    bind(&mut slots, 2, material.normal_texture, false);
    bind(&mut slots, 3, material.occlusion_texture, false);
    bind(&mut slots, 4, material.emissive_texture, true);
    let converted = Material {
        schema_version: rm_core::MATERIAL_SCHEMA_VERSION,
        base_color: Color::new(
            material.base_color[0],
            material.base_color[1],
            material.base_color[2],
            material.base_color[3],
        ),
        metallic: material.metallic,
        roughness: material.roughness,
        emissive: Color::new(
            material.emissive[0],
            material.emissive[1],
            material.emissive[2],
            1.0,
        ),
        alpha_mode: match material.alpha_mode {
            AlphaMode::Opaque => MaterialAlphaMode::Opaque,
            AlphaMode::Mask { .. } => MaterialAlphaMode::Mask,
            AlphaMode::Blend => MaterialAlphaMode::Blend,
        },
        alpha_cutoff: match material.alpha_mode {
            AlphaMode::Mask { cutoff } => cutoff,
            _ => 0.5,
        },
        double_sided: material.double_sided,
        clearcoat: material.clearcoat,
        clearcoat_roughness: material.clearcoat_roughness,
        sheen: material.sheen,
        transmission: material.transmission,
        ior: material.ior,
        normal_scale: material.normal_scale,
        ao_strength: material.occlusion_strength,
        ..Material::default()
    };
    (converted, slots)
}

/// One draw call prepared on the CPU for a frame.
pub(crate) struct DrawItem {
    pub(crate) vertices: Vec<Vertex>,
    pub(crate) indices: Vec<u32>,
    pub(crate) model: Mat4,
    pub(crate) base_color: [f32; 4],
    /// Negative disables alpha-mask discard.
    pub(crate) alpha_cutoff: f32,
    pub(crate) double_sided: bool,
    /// (character id, texture index) into the texture cache.
    pub(crate) texture_key: Option<(String, usize)>,
    // Wave 3 material/render state.
    pub(crate) metallic: f32,
    pub(crate) roughness: f32,
    pub(crate) emissive: [f32; 3],
    pub(crate) transparent: bool,
    pub(crate) cast_shadow: bool,
    pub(crate) receive_shadow: bool,
    /// World-space centroid (model translation) for sorting.
    pub(crate) centroid: Vec3,
    // Wave 10 draw planning.
    pub(crate) name: String,
    pub(crate) class: DrawClass,
    pub(crate) radius: f32,
    pub(crate) premultiplied: bool,
    /// Instanced draws (advanced path): per-instance model
    /// matrix + color. Empty = single regular draw.
    pub(crate) instances: Vec<ResolvedInstance>,
    /// Wave 11 resolved material (full schema) + texture slots.
    pub(crate) material: Material,
    pub(crate) slots: [Option<SlotBinding>; 5],
    /// Stable per-frame object id for debug/pass outputs.
    pub(crate) object_id: u32,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct ResolvedInstance {
    pub(crate) model: Mat4,
    pub(crate) color: [f32; 4],
}

impl DrawItem {
    pub(crate) fn instance_count(&self) -> u32 {
        if self.instances.is_empty() {
            1
        } else {
            self.instances.len() as u32
        }
    }
}

pub(crate) fn draw_class(transparent: bool, alpha_cutoff: f32) -> DrawClass {
    if transparent {
        DrawClass::Transparent
    } else if alpha_cutoff >= 0.0 {
        DrawClass::AlphaTested
    } else {
        DrawClass::Opaque
    }
}

/// Projection matrix for a camera (perspective or
/// orthographic, Wave 10) in renderer Mat4 form.
pub(crate) fn camera_projection(camera: &Camera, aspect: f32) -> Mat4 {
    match camera.projection {
        CameraProjection::Perspective => {
            Mat4::perspective(camera.fov_degrees, aspect, camera.near, camera.far)
        }
        CameraProjection::Orthographic => {
            let half_h = camera.ortho_half_height.max(0.001);
            let half_w = half_h * aspect;
            Mat4::orthographic(-half_w, half_w, -half_h, half_h, camera.near, camera.far)
        }
    }
}

/// Names of scene-graph nodes that would draw at a frame
/// (mesh/character/terrain/renderable-component, visible,
/// render-enabled, layer-active), in evaluation order.
/// GPU-free proof of node draw selection for tests and agents.
pub fn planned_node_draws(project: &Project, frame: u64) -> Vec<String> {
    if project.nodes.is_empty() {
        return Vec::new();
    }
    project
        .node_evaluation(frame)
        .nodes
        .iter()
        .filter(|entry| {
            entry.visible
                && entry.render_enabled
                && project.layers_active(&entry.layers)
                && entry.is_renderable()
        })
        .map(|entry| entry.name.clone())
        .collect()
}

/// Cached environment: equirect view, SH irradiance
/// coefficients, and prefiltered mip level count.
type EnvironmentCacheEntry = (wgpu::TextureView, [[f32; 3]; 9], u32);

pub struct Renderer {
    pub(crate) device: wgpu::Device,
    pub(crate) queue: wgpu::Queue,
    pub(crate) pipeline: RefCell<wgpu::RenderPipeline>,
    pub(crate) pipeline_double_sided: RefCell<wgpu::RenderPipeline>,
    pub(crate) pipeline_blend: RefCell<wgpu::RenderPipeline>,
    pub(crate) pipeline_blend_double_sided: RefCell<wgpu::RenderPipeline>,
    pub(crate) pipeline_premul: RefCell<wgpu::RenderPipeline>,
    pub(crate) pipeline_premul_double_sided: RefCell<wgpu::RenderPipeline>,
    /// Retained for shader hot-reload pipeline rebuilds
    /// (RM-0196).
    pub(crate) pipeline_layout: wgpu::PipelineLayout,
    pub(crate) shader_source: RefCell<String>,
    pub(crate) hot_reload_enabled: Cell<bool>,
    /// Device created with TIMESTAMP_QUERY enabled
    /// (RM-0177); false = GPU pass times honestly absent.
    pub(crate) timestamp_supported: bool,
    pub(crate) last_timing: RefCell<Option<frame_timing::FrameTimingReport>>,
    /// Accumulated queue.write_buffer time for the current
    /// frame (RM-0177 upload phase).
    pub(crate) upload_accum: Cell<Duration>,
    /// Explicit camera for shot comparison (RM-0375); wins
    /// over the evaluated project camera while set.
    pub(crate) camera_override: RefCell<Option<Camera>>,
    pub(crate) bind_group_layout: wgpu::BindGroupLayout,
    pub(crate) white_texture_view: wgpu::TextureView,
    /// 1x1 flat tangent-space normal (128,128,255), linear.
    pub(crate) flat_normal_view: wgpu::TextureView,
    pub(crate) sampler: wgpu::Sampler,
    texture_cache: RefCell<HashMap<(String, usize, u64), wgpu::TextureView>>,
    /// Wave 11 GPU caches: project textures by (id, srgb, hash),
    /// samplers by settings key, environments by settings key
    /// (view + SH coefficients), LUTs by path.
    project_texture_cache: RefCell<HashMap<(String, bool, u64), wgpu::TextureView>>,
    sampler_cache: RefCell<HashMap<String, wgpu::Sampler>>,
    environment_cache: RefCell<HashMap<String, EnvironmentCacheEntry>>,
    lut_cache: RefCell<HashMap<String, wgpu::TextureView>>,
    /// Wave 3 persistent GPU resources: render targets keyed by
    /// (width, height, format tag, samples) and a buffer pool,
    /// reused across frames instead of recreated per frame.
    pub(crate) target_cache: RefCell<HashMap<(u32, u32, u32, u32), wgpu::Texture>>,
    pub(crate) buffer_pool: RefCell<Vec<wgpu::Buffer>>,
    pub(crate) advanced_pipelines: RefCell<Option<advanced::AdvancedPipelines>>,
    adapter: AdapterInfo,
    capability: CapabilityReport,
    preference: AdapterPreference,
    device_lost: Arc<AtomicBool>,
    pub(crate) diagnostics: RefCell<GraphDiagnostics>,
    pub(crate) lod_state: RefCell<HashMap<String, usize>>,
}

/// Enumerate adapters with scores for a preference (RM-1202).
/// GPU-free callers (CLI/session) use this for the capability
/// report without creating a device.
pub fn enumerate_adapters(
    preference: &AdapterPreference,
) -> Result<Vec<ScoredAdapter>, RenderError> {
    pollster::block_on(async {
        let instance = make_instance();
        let adapters = instance.enumerate_adapters(wgpu::Backends::all()).await;
        Ok(adapters
            .iter()
            .map(|adapter| {
                let candidate = candidate_of(adapter);
                let score = score_adapter(&candidate, preference);
                ScoredAdapter { candidate, score }
            })
            .collect())
    })
}

pub(crate) fn make_instance() -> wgpu::Instance {
    // wgpu 30: InstanceDescriptor has no Default; this is its
    // default constructor for headless use.
    let mut desc = wgpu::InstanceDescriptor::new_without_display_handle();
    #[cfg(target_os = "linux")]
    {
        // Vulkan only on Linux: RADV on the production PC,
        // lavapipe in CI. Avoids silently landing on a GL path
        // with different pixels.
        desc.backends = wgpu::Backends::VULKAN;
    }
    wgpu::Instance::new(desc)
}

pub(crate) fn candidate_of(adapter: &wgpu::Adapter) -> AdapterCandidate {
    let info = adapter.get_info();
    let limits = adapter.limits();
    AdapterCandidate {
        name: info.name.clone(),
        backend: format!("{:?}", info.backend),
        device_type: format!("{:?}", info.device_type),
        driver: info.driver.clone(),
        driver_info: info.driver_info.clone(),
        limits: AdapterLimits {
            max_texture_dimension_2d: limits.max_texture_dimension_2d,
            max_bind_groups: limits.max_bind_groups,
            max_storage_buffers_per_stage: limits.max_storage_buffers_per_shader_stage,
            max_uniform_buffer_binding_size: limits.max_uniform_buffer_binding_size,
            max_buffer_size: limits.max_buffer_size,
        },
        features: format!("{:?}", adapter.features())
            .split(" | ")
            .map(|f| f.trim().to_string())
            .filter(|f| !f.is_empty() && f != "Features(0x0)")
            .collect(),
    }
}

/// Build the six legacy scene pipelines (opaque/blend/
/// premultiplied x culled/double-sided) for a shader module.
/// Shared by device creation and shader hot-reload (RM-0196)
/// so a reload rebuilds exactly the production pipeline set.
pub(crate) fn build_legacy_pipelines(
    device: &wgpu::Device,
    pipeline_layout: &wgpu::PipelineLayout,
    shader: &wgpu::ShaderModule,
) -> [wgpu::RenderPipeline; 6] {
    let vertex_attributes = [
        wgpu::VertexAttribute {
            format: wgpu::VertexFormat::Float32x3,
            offset: 0,
            shader_location: 0,
        },
        wgpu::VertexAttribute {
            format: wgpu::VertexFormat::Float32x3,
            offset: 12,
            shader_location: 1,
        },
        wgpu::VertexAttribute {
            format: wgpu::VertexFormat::Float32x2,
            offset: 24,
            shader_location: 2,
        },
        wgpu::VertexAttribute {
            format: wgpu::VertexFormat::Float32x4,
            offset: 32,
            shader_location: 3,
        },
    ];

    // blend: 0 opaque, 1 alpha blending, 2 premultiplied (RM-1224).
    let make_pipeline = |label: &str, cull_mode: Option<wgpu::Face>, blend: u8| {
        device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            cache: None,
            label: Some(label),
            layout: Some(pipeline_layout),
            vertex: wgpu::VertexState {
                module: shader,
                entry_point: Some("vs_main"),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: 48,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &vertex_attributes,
                })],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: shader,
                entry_point: Some("fs_main"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: TARGET_FORMAT,
                    blend: match blend {
                        1 => Some(wgpu::BlendState::ALPHA_BLENDING),
                        2 => Some(wgpu::BlendState {
                            color: wgpu::BlendComponent {
                                src_factor: wgpu::BlendFactor::One,
                                dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
                                operation: wgpu::BlendOperation::Add,
                            },
                            alpha: wgpu::BlendComponent {
                                src_factor: wgpu::BlendFactor::One,
                                dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
                                operation: wgpu::BlendOperation::Add,
                            },
                        }),
                        _ => None,
                    },
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                front_face: wgpu::FrontFace::Ccw,
                cull_mode,
                ..Default::default()
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: DEPTH_FORMAT,
                depth_write_enabled: Some(blend == 0),
                depth_compare: Some(wgpu::CompareFunction::Less),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
        })
    };
    [
        make_pipeline("rustmotion pipeline", Some(wgpu::Face::Back), 0),
        make_pipeline("rustmotion pipeline double-sided", None, 0),
        make_pipeline("rustmotion pipeline blend", Some(wgpu::Face::Back), 1),
        make_pipeline("rustmotion pipeline blend double-sided", None, 1),
        make_pipeline(
            "rustmotion pipeline premultiplied",
            Some(wgpu::Face::Back),
            2,
        ),
        make_pipeline("rustmotion pipeline premultiplied double-sided", None, 2),
    ]
}

impl Renderer {
    /// Create a renderer. With `force_fallback_adapter`, only the
    /// software (CPU) adapter is accepted — CI uses this so the
    /// proof never depends on a physical GPU being present.
    /// Environment preference (RUSTMOTION_ADAPTER/BACKEND/POWER)
    /// applies when not forcing the fallback.
    pub fn new(force_fallback_adapter: bool) -> Result<Renderer, RenderError> {
        if !force_fallback_adapter {
            // RM-0733: index / force-fallback environment
            // overrides complete the name/backend/power set
            // AdapterPreference::from_env already covered.
            let env_override = device_select::AdapterOverride::from_env();
            if env_override.index.is_some() || env_override.force_fallback {
                return Self::new_with_override(env_override);
            }
        }
        let mut preference = AdapterPreference::from_env();
        preference.force_fallback = force_fallback_adapter;
        Self::new_with_preference(preference)
    }

    /// Create a renderer with explicit adapter selection
    /// (RM-1202): enumerate, score, pick the best match; a
    /// preference no adapter satisfies is a typed error.
    pub fn new_with_preference(preference: AdapterPreference) -> Result<Renderer, RenderError> {
        pollster::block_on(Self::new_async(preference))
    }

    async fn new_async(preference: AdapterPreference) -> Result<Renderer, RenderError> {
        let instance = make_instance();
        let adapters = instance.enumerate_adapters(wgpu::Backends::all()).await;
        let candidates: Vec<AdapterCandidate> = adapters.iter().map(candidate_of).collect();
        let scored: Vec<ScoredAdapter> = candidates
            .iter()
            .map(|candidate| ScoredAdapter {
                candidate: candidate.clone(),
                score: score_adapter(candidate, &preference),
            })
            .collect();
        let selected_index = match select_adapter(&candidates, &preference) {
            Some(index) => index,
            None => {
                if preference.force_fallback
                    || preference.name_contains.is_some()
                    || preference.backend.is_some()
                {
                    return Err(RenderError::NoMatchingAdapter(format!(
                        "force_fallback={} name={:?} backend={:?}; enumerated: {}",
                        preference.force_fallback,
                        preference.name_contains,
                        preference.backend,
                        candidates
                            .iter()
                            .map(|c| format!("{} ({}/{})", c.name, c.backend, c.device_type))
                            .collect::<Vec<_>>()
                            .join(", ")
                    )));
                }
                // No preference and enumeration found nothing:
                // fall back to request_adapter (some platforms
                // only expose adapters through it).
                let adapter = instance
                    .request_adapter(&wgpu::RequestAdapterOptions {
                        power_preference: wgpu::PowerPreference::HighPerformance,
                        compatible_surface: None,
                        force_fallback_adapter: false,
                        apply_limit_buckets: false,
                    })
                    .await
                    .map_err(|_| RenderError::NoAdapter)?;
                return Self::from_adapter(adapter, preference, scored).await;
            }
        };
        let adapter = adapters
            .into_iter()
            .nth(selected_index)
            .ok_or(RenderError::NoAdapter)?;
        Self::from_adapter(adapter, preference, scored).await
    }

    pub(crate) async fn from_adapter(
        adapter: wgpu::Adapter,
        preference: AdapterPreference,
        scored: Vec<ScoredAdapter>,
    ) -> Result<Renderer, RenderError> {
        let candidate = candidate_of(&adapter);
        let info = adapter.get_info();
        let adapter_info = AdapterInfo {
            name: info.name.clone(),
            backend: format!("{:?}", info.backend),
            device_type: format!("{:?}", info.device_type),
            driver: info.driver.clone(),
            driver_info: info.driver_info.clone(),
        };
        let capability = CapabilityReport {
            selected: adapter_info.clone(),
            limits: candidate.limits.clone(),
            features: candidate.features.clone(),
            tier: BackendTier::Native.as_str().to_string(),
            candidates: scored,
        };

        // Request the adapter's own limits (capped at what the
        // renderer needs) so limit-aware fallbacks see real
        // headroom instead of the WebGPU baseline.
        let adapter_limits = adapter.limits();
        let required_limits = wgpu::Limits {
            max_texture_dimension_2d: adapter_limits.max_texture_dimension_2d.min(8192),
            max_bind_groups: adapter_limits.max_bind_groups.min(8),
            ..wgpu::Limits::default()
        };
        // RM-0177: enable timestamp queries when the adapter
        // advertises them; absence degrades GPU pass timings
        // to honest None, never a creation failure.
        let timestamp_supported = adapter.features().contains(wgpu::Features::TIMESTAMP_QUERY);
        let required_features = if timestamp_supported {
            wgpu::Features::TIMESTAMP_QUERY
        } else {
            wgpu::Features::empty()
        };
        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor {
                label: Some("rustmotion device"),
                required_features,
                required_limits,
                ..Default::default()
            })
            .await
            .map_err(|e| RenderError::Device(e.to_string()))?;

        let device_lost = Arc::new(AtomicBool::new(false));
        {
            let flag = device_lost.clone();
            device.set_device_lost_callback(move |_reason, _message| {
                flag.store(true, Ordering::SeqCst);
            });
        }

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("rustmotion shader"),
            source: wgpu::ShaderSource::Wgsl(SHADER.into()),
        });

        let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("rustmotion uniforms layout"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });

        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("rustmotion pipeline layout"),
            bind_group_layouts: &[Some(&bind_group_layout)],
            immediate_size: 0,
        });

        let [pipeline, pipeline_double_sided, pipeline_blend, pipeline_blend_double_sided, pipeline_premul, pipeline_premul_double_sided] =
            build_legacy_pipelines(&device, &pipeline_layout, &shader);

        // 1x1 white texture bound for untextured draws.
        let white_texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("rustmotion white texture"),
            size: wgpu::Extent3d {
                width: 1,
                height: 1,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: TARGET_FORMAT,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &white_texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            &[255, 255, 255, 255],
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(4),
                rows_per_image: Some(1),
            },
            wgpu::Extent3d {
                width: 1,
                height: 1,
                depth_or_array_layers: 1,
            },
        );
        let white_texture_view = white_texture.create_view(&wgpu::TextureViewDescriptor::default());
        let flat_normal_texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("rustmotion flat normal texture"),
            size: wgpu::Extent3d {
                width: 1,
                height: 1,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &flat_normal_texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            &[128, 128, 255, 255],
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(4),
                rows_per_image: Some(1),
            },
            wgpu::Extent3d {
                width: 1,
                height: 1,
                depth_or_array_layers: 1,
            },
        );
        let flat_normal_view =
            flat_normal_texture.create_view(&wgpu::TextureViewDescriptor::default());
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("rustmotion sampler"),
            address_mode_u: wgpu::AddressMode::Repeat,
            address_mode_v: wgpu::AddressMode::Repeat,
            address_mode_w: wgpu::AddressMode::Repeat,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Linear,
            ..Default::default()
        });

        Ok(Renderer {
            device,
            queue,
            pipeline: RefCell::new(pipeline),
            pipeline_double_sided: RefCell::new(pipeline_double_sided),
            pipeline_blend: RefCell::new(pipeline_blend),
            pipeline_blend_double_sided: RefCell::new(pipeline_blend_double_sided),
            pipeline_premul: RefCell::new(pipeline_premul),
            pipeline_premul_double_sided: RefCell::new(pipeline_premul_double_sided),
            pipeline_layout,
            shader_source: RefCell::new(SHADER.to_string()),
            hot_reload_enabled: Cell::new(shader_reload::hot_reload_default()),
            timestamp_supported,
            last_timing: RefCell::new(None),
            upload_accum: Cell::new(Duration::ZERO),
            camera_override: RefCell::new(None),
            bind_group_layout,
            white_texture_view,
            flat_normal_view,
            sampler,
            texture_cache: RefCell::new(HashMap::new()),
            project_texture_cache: RefCell::new(HashMap::new()),
            sampler_cache: RefCell::new(HashMap::new()),
            environment_cache: RefCell::new(HashMap::new()),
            lut_cache: RefCell::new(HashMap::new()),
            target_cache: RefCell::new(HashMap::new()),
            buffer_pool: RefCell::new(Vec::new()),
            advanced_pipelines: RefCell::new(None),
            adapter: adapter_info,
            capability,
            preference,
            device_lost,
            diagnostics: RefCell::new(GraphDiagnostics::default()),
            lod_state: RefCell::new(HashMap::new()),
        })
    }

    pub fn adapter_info(&self) -> &AdapterInfo {
        &self.adapter
    }

    /// Capability report for the selected adapter (RM-1229).
    pub fn capability_report(&self) -> &CapabilityReport {
        &self.capability
    }

    /// Diagnostics from the most recently rendered frame:
    /// pass encode timings, draw calls, culling counts,
    /// instances, and limit-fallback notes (RM-1245).
    pub fn last_diagnostics(&self) -> GraphDiagnostics {
        self.diagnostics.borrow().clone()
    }

    pub fn device_lost(&self) -> bool {
        self.device_lost.load(Ordering::SeqCst)
    }

    /// Simulate device loss (tests + recovery drills, RM-1205):
    /// subsequent renders fail with a typed `DeviceLost` error
    /// until `restart` recreates the device and all resources.
    pub fn simulate_device_loss(&self) {
        self.device_lost.store(true, Ordering::SeqCst);
    }

    /// Recreate device + resources after loss (RM-1205). The
    /// project model lives outside the renderer, so recovery
    /// cannot corrupt project state.
    pub fn restart(&mut self) -> Result<(), RenderError> {
        let fresh = Self::new_with_preference(self.preference.clone())?;
        *self = fresh;
        Ok(())
    }

    /// Camera for this frame: the shot-comparison override
    /// (RM-0375) when set, else the project's evaluated
    /// camera (camera nodes / animation included).
    pub(crate) fn effective_camera(&self, project: &Project, frame: u64) -> Camera {
        match &*self.camera_override.borrow() {
            Some(camera) => camera.clone(),
            None => project.evaluated_camera(frame),
        }
    }

    pub(crate) fn check_device(&self) -> Result<(), RenderError> {
        if self.device_lost() {
            Err(RenderError::DeviceLost(
                "adapter was removed or the driver reset".into(),
            ))
        } else {
            Ok(())
        }
    }

    /// Upload (once, cached) a character texture and return its view.
    fn texture_view(&self, assets: &LoadedAssets, key: &(String, usize)) -> wgpu::TextureView {
        let model = match key.0.strip_prefix("node:") {
            Some(asset) => assets.node_model(asset),
            None => assets.model(&key.0),
        };
        let Some(model) = model else {
            return self.white_texture_view.clone();
        };
        let Some(texture) = model.textures.get(key.1) else {
            return self.white_texture_view.clone();
        };
        // Content hash in the key: same character id with a
        // different asset must not reuse a stale GPU texture.
        let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
        for byte in texture.rgba.iter().step_by(997) {
            hash ^= *byte as u64;
            hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
        }
        let cache_key = (key.0.clone(), key.1, hash ^ texture.rgba.len() as u64);
        if let Some(view) = self.texture_cache.borrow().get(&cache_key) {
            return view.clone();
        }
        let gpu_texture = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("rustmotion character texture"),
            size: wgpu::Extent3d {
                width: texture.width,
                height: texture.height,
                depth_or_array_layers: 1,
            },
            mip_level_count: rm_core::render_graph::mip_level_count(texture.width, texture.height),
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            // glTF base color textures are sRGB; hardware decodes.
            format: TARGET_FORMAT,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        // Upload the full CPU-generated mip chain (RM-1208).
        for (level, (level_w, level_h, bytes)) in
            generate_mip_chain(texture.width, texture.height, &texture.rgba)
                .into_iter()
                .enumerate()
        {
            self.queue.write_texture(
                wgpu::TexelCopyTextureInfo {
                    texture: &gpu_texture,
                    mip_level: level as u32,
                    origin: wgpu::Origin3d::ZERO,
                    aspect: wgpu::TextureAspect::All,
                },
                &bytes,
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(level_w * 4),
                    rows_per_image: Some(level_h),
                },
                wgpu::Extent3d {
                    width: level_w,
                    height: level_h,
                    depth_or_array_layers: 1,
                },
            );
        }
        let view = gpu_texture.create_view(&wgpu::TextureViewDescriptor::default());
        self.texture_cache
            .borrow_mut()
            .insert(cache_key, view.clone());
        view
    }

    /// GPU view for a material slot binding (Wave 11): project
    /// textures upload once with mip chains in their declared
    /// color space; character textures reuse the character
    /// cache (base/emissive sRGB, data slots linear — the same
    /// image may upload twice in two formats, keyed by srgb).
    pub(crate) fn slot_texture_view(
        &self,
        assets: &LoadedAssets,
        binding: &SlotBinding,
    ) -> wgpu::TextureView {
        match &binding.texture {
            SlotTexture::Character(owner, index) => {
                self.character_texture_view(assets, owner, *index, binding.srgb)
            }
            SlotTexture::Project(id) => {
                let Some(texture) = assets.texture(id) else {
                    return self.white_texture_view.clone();
                };
                let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
                for byte in texture.rgba.iter().step_by(997) {
                    hash ^= *byte as u64;
                    hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
                }
                let cache_key = (id.clone(), binding.srgb, hash ^ texture.rgba.len() as u64);
                if let Some(view) = self.project_texture_cache.borrow().get(&cache_key) {
                    return view.clone();
                }
                let view = self.upload_rgba8(
                    texture.width,
                    texture.height,
                    &texture.rgba,
                    binding.srgb,
                    "rustmotion project texture",
                );
                self.project_texture_cache
                    .borrow_mut()
                    .insert(cache_key, view.clone());
                view
            }
        }
    }

    fn character_texture_view(
        &self,
        assets: &LoadedAssets,
        owner: &str,
        index: usize,
        srgb: bool,
    ) -> wgpu::TextureView {
        if srgb {
            return self.texture_view(assets, &(owner.to_string(), index));
        }
        let model = match owner.strip_prefix("node:") {
            Some(asset) => assets.node_model(asset),
            None => assets.model(owner),
        };
        let Some(texture) = model.and_then(|m| m.textures.get(index)) else {
            return self.white_texture_view.clone();
        };
        let cache_key = (
            format!("char:{owner}"),
            false,
            (index as u64) ^ (texture.rgba.len() as u64),
        );
        if let Some(view) = self.project_texture_cache.borrow().get(&cache_key) {
            return view.clone();
        }
        let view = self.upload_rgba8(
            texture.width,
            texture.height,
            &texture.rgba,
            false,
            "rustmotion character data texture",
        );
        self.project_texture_cache
            .borrow_mut()
            .insert(cache_key, view.clone());
        view
    }

    fn upload_rgba8(
        &self,
        width: u32,
        height: u32,
        rgba: &[u8],
        srgb: bool,
        label: &str,
    ) -> wgpu::TextureView {
        let gpu_texture = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some(label),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: rm_core::render_graph::mip_level_count(width, height),
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: if srgb {
                wgpu::TextureFormat::Rgba8UnormSrgb
            } else {
                wgpu::TextureFormat::Rgba8Unorm
            },
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        for (level, (level_w, level_h, bytes)) in generate_mip_chain(width, height, rgba)
            .into_iter()
            .enumerate()
        {
            self.queue.write_texture(
                wgpu::TexelCopyTextureInfo {
                    texture: &gpu_texture,
                    mip_level: level as u32,
                    origin: wgpu::Origin3d::ZERO,
                    aspect: wgpu::TextureAspect::All,
                },
                &bytes,
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(level_w * 4),
                    rows_per_image: Some(level_h),
                },
                wgpu::Extent3d {
                    width: level_w,
                    height: level_h,
                    depth_or_array_layers: 1,
                },
            );
        }
        gpu_texture.create_view(&wgpu::TextureViewDescriptor::default())
    }

    /// Sampler for authored settings (Wave 11, RM-1255), cached.
    pub(crate) fn sampler_for(&self, settings: &SamplerSettings) -> wgpu::Sampler {
        let key = format!(
            "{:?}/{:?}/{:?}/{:?}/{:?}/{}",
            settings.wrap_u,
            settings.wrap_v,
            settings.mag_filter,
            settings.min_filter,
            settings.mip_filter,
            settings.anisotropy
        );
        if let Some(sampler) = self.sampler_cache.borrow().get(&key) {
            return sampler.clone();
        }
        let wrap = |mode: rm_core::WrapMode| match mode {
            rm_core::WrapMode::Repeat => wgpu::AddressMode::Repeat,
            rm_core::WrapMode::ClampToEdge => wgpu::AddressMode::ClampToEdge,
            rm_core::WrapMode::MirrorRepeat => wgpu::AddressMode::MirrorRepeat,
        };
        let filter = |mode: rm_core::FilterMode| match mode {
            rm_core::FilterMode::Nearest => wgpu::FilterMode::Nearest,
            rm_core::FilterMode::Linear => wgpu::FilterMode::Linear,
        };
        let sampler = self.device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("rustmotion material sampler"),
            address_mode_u: wrap(settings.wrap_u),
            address_mode_v: wrap(settings.wrap_v),
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: filter(settings.mag_filter),
            min_filter: filter(settings.min_filter),
            mipmap_filter: match settings.mip_filter {
                rm_core::FilterMode::Nearest => wgpu::MipmapFilterMode::Nearest,
                rm_core::FilterMode::Linear => wgpu::MipmapFilterMode::Linear,
            },
            anisotropy_clamp: settings.anisotropy.clamp(1, 16) as u16,
            ..Default::default()
        });
        self.sampler_cache.borrow_mut().insert(key, sampler.clone());
        sampler
    }

    /// Environment IBL resources (Wave 11, RM-1274): prefiltered
    /// equirect texture (CPU box prefilter mips), SH irradiance
    /// coefficients, mip level count. Procedural preset or map
    /// file; cached by settings key. A baked light probe can
    /// substitute SH when no environment is set (handled by the
    /// caller passing probe coefficients).
    pub(crate) fn environment_resources(
        &self,
        assets: &LoadedAssets,
        settings: &EnvironmentSettings,
    ) -> (wgpu::TextureView, [[f32; 3]; 9], u32) {
        let key = format!(
            "{}|{}",
            settings.preset.as_str(),
            settings.map_path.as_deref().unwrap_or("")
        );
        if let Some(cached) = self.environment_cache.borrow().get(&key) {
            return cached.clone();
        }
        let (width, height, pixels) = match &settings.map_path {
            Some(path) => match assets.environment(path) {
                Some(env) => (env.width, env.height, env.pixels.clone()),
                None => (128, 64, procedural_environment(settings.preset, 128, 64)),
            },
            None => (128, 64, procedural_environment(settings.preset, 128, 64)),
        };
        let levels = 6u32;
        let mips = prefilter_environment(&pixels, width, height, levels);
        let sh = spherical_harmonics(&pixels, width, height);
        let gpu_texture = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("rustmotion environment"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: levels,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba16Float,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        for (level, mip) in mips.iter().enumerate() {
            let mut bytes = Vec::with_capacity((mip.width * mip.height * 8) as usize);
            for pixel in &mip.pixels {
                for channel in [pixel[0], pixel[1], pixel[2], 1.0] {
                    bytes.extend_from_slice(&f32_to_f16(channel).to_le_bytes());
                }
            }
            self.queue.write_texture(
                wgpu::TexelCopyTextureInfo {
                    texture: &gpu_texture,
                    mip_level: level as u32,
                    origin: wgpu::Origin3d::ZERO,
                    aspect: wgpu::TextureAspect::All,
                },
                &bytes,
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(mip.width * 8),
                    rows_per_image: Some(mip.height),
                },
                wgpu::Extent3d {
                    width: mip.width,
                    height: mip.height,
                    depth_or_array_layers: 1,
                },
            );
        }
        let view = gpu_texture.create_view(&wgpu::TextureViewDescriptor::default());
        let result = (view, sh, levels);
        self.environment_cache
            .borrow_mut()
            .insert(key, result.clone());
        result
    }

    /// 3D LUT texture (Wave 11, RM-1283), cached by path.
    pub(crate) fn lut_texture_view(
        &self,
        assets: &LoadedAssets,
        path: &str,
    ) -> Option<wgpu::TextureView> {
        if let Some(view) = self.lut_cache.borrow().get(path) {
            return Some(view.clone());
        }
        let lut = assets.lut(path)?;
        let size = lut.size;
        let gpu_texture = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("rustmotion lut"),
            size: wgpu::Extent3d {
                width: size,
                height: size,
                depth_or_array_layers: size,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D3,
            format: wgpu::TextureFormat::Rgba16Float,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let mut bytes = Vec::with_capacity(lut.data.len() * 8);
        for pixel in &lut.data {
            for channel in [pixel[0], pixel[1], pixel[2], 1.0] {
                bytes.extend_from_slice(&f32_to_f16(channel).to_le_bytes());
            }
        }
        self.queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &gpu_texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            &bytes,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(size * 8),
                rows_per_image: Some(size),
            },
            wgpu::Extent3d {
                width: size,
                height: size,
                depth_or_array_layers: size,
            },
        );
        let view = gpu_texture.create_view(&wgpu::TextureViewDescriptor {
            dimension: Some(wgpu::TextureViewDimension::D3),
            ..Default::default()
        });
        self.lut_cache
            .borrow_mut()
            .insert(path.to_string(), view.clone());
        Some(view)
    }

    /// CPU preparation for one frame: primitives with tracks
    /// applied, characters posed by their action timeline and
    /// CPU-skinned. Pure in `frame` — order cannot matter.
    fn prepare_draw_items(
        &self,
        project: &Project,
        assets: &LoadedAssets,
        frame: u64,
    ) -> Result<Vec<DrawItem>, RenderError> {
        self.prepare_draw_items_mode(project, assets, frame, true)
    }

    /// `expand_instances`: legacy path expands instanced nodes
    /// into per-instance draws (identical pixels, no instance
    /// buffer); advanced path keeps one instanced draw (RM-1220).
    fn prepare_draw_items_mode(
        &self,
        project: &Project,
        assets: &LoadedAssets,
        frame: u64,
        expand_instances: bool,
    ) -> Result<Vec<DrawItem>, RenderError> {
        let mut items = Vec::new();
        // Wave 15 deterministic simulation (RM-1451..1500):
        // evaluated once per frame; body targets override object
        // transforms, dynamic primitives append after nodes.
        // Projects without simulation skip this entirely.
        let sim_evaluation = project
            .simulation_evaluation(frame)
            .map_err(|e| RenderError::Asset(format!("simulation: {e}")))?;
        // Wave 13 attachment sockets (RM-1373): scene objects
        // named as socket targets follow the socket world
        // position (rotation/scale stay authored).
        let mut socket_targets: std::collections::HashMap<String, Vec3> =
            std::collections::HashMap::new();
        // Wave 14 prop attachments: object -> (socket world pos,
        // blend weight, grip offset, grip rotation).
        let mut prop_targets: std::collections::HashMap<String, (Vec3, f32, [f32; 3], [f32; 3])> =
            std::collections::HashMap::new();
        for character in &project.characters {
            let acting_rig = project.rig_with_acting(&character.id, frame);
            let rig_owned;
            let rig_def = match &acting_rig {
                Some(rig) => rig,
                None => match project.rig_for_character(&character.id) {
                    Some(rig) => {
                        rig_owned = rig.clone();
                        &rig_owned
                    }
                    None => continue,
                },
            };
            if rig_def.sockets.iter().all(|socket| socket.target.is_none()) {
                continue;
            }
            let Some(model) = assets.model(&character.id) else {
                continue;
            };
            let plan = project.pose_plan(&character.id, frame);
            let use_plan = plan.state.is_some() || !plan.additive_joints.is_empty();
            let base_pose_at = |at_frame: u64| {
                if use_plan {
                    let at_plan = project.pose_plan(&character.id, at_frame);
                    model.evaluate_pose_plan(&at_plan, character.root_motion)
                } else {
                    let actions: Vec<_> = project
                        .actions
                        .iter()
                        .filter(|a| a.character == character.id)
                        .cloned()
                        .collect();
                    model.evaluate_actions(&actions, at_frame, project.fps, character.root_motion)
                }
            };
            let (_, evaluation) = model.apply_rig(rig_def, frame, project.fps, base_pose_at);
            let local =
                project.apply_animation_transform(&character.id, character.transform, frame);
            let local = project.acting_transform(&character.id, local, frame);
            let world = project.world_transform(local, character.parent.as_deref());
            let placement =
                Mat4::from_transform(world.position, world.rotation_euler_deg, world.scale);
            for socket in &rig_def.sockets {
                if let Some(target) = &socket.target {
                    if let Some((_, position)) = evaluation
                        .socket_positions
                        .iter()
                        .find(|(id, _)| id == &socket.id)
                    {
                        let transformed = rm_core::rig::mat_transform_point(placement.0, *position);
                        let world_position =
                            Vec3::new(transformed[0], transformed[1], transformed[2]);
                        socket_targets.insert(target.clone(), world_position);
                        if let Some(profile) = project.acting_profile(&character.id) {
                            if let Some(prop) = profile
                                .props
                                .iter()
                                .find(|prop| &prop.object == target && prop.socket == socket.id)
                            {
                                prop_targets.insert(
                                    target.clone(),
                                    (
                                        world_position,
                                        prop.weight_at(frame),
                                        prop.grip_offset,
                                        prop.grip_rotation_euler_deg,
                                    ),
                                );
                            }
                        }
                    }
                }
            }
        }
        for object in &project.objects {
            if !project.entity_visible(object.visible, object.parent.as_deref()) {
                continue;
            }
            if project.animation_visible(&object.id, frame) == Some(false) {
                continue;
            }
            let mut transform = project.evaluated_transform(object, frame);
            if let Some(sim) = &sim_evaluation {
                if let Some((position, rotation)) = sim.target_transform(&object.id) {
                    transform.position = position;
                    transform.rotation_euler_deg = rotation;
                }
            }
            if let Some((socket_position, weight, grip_offset, grip_rotation)) =
                prop_targets.get(&object.id)
            {
                let target = Vec3::new(
                    socket_position.x + grip_offset[0],
                    socket_position.y + grip_offset[1],
                    socket_position.z + grip_offset[2],
                );
                transform.position = Vec3::new(
                    transform.position.x + (target.x - transform.position.x) * weight,
                    transform.position.y + (target.y - transform.position.y) * weight,
                    transform.position.z + (target.z - transform.position.z) * weight,
                );
                transform.rotation_euler_deg.x += grip_rotation[0] * weight;
                transform.rotation_euler_deg.y += grip_rotation[1] * weight;
                transform.rotation_euler_deg.z += grip_rotation[2] * weight;
            } else if let Some(socket_position) = socket_targets.get(&object.id) {
                transform.position = *socket_position;
            }
            // Wave 14 procedural face objects + secondary motion.
            for profile in &project.acting.profiles {
                let Some(evaluation) = project.acting_evaluation(&profile.character, frame) else {
                    continue;
                };
                for binding in &profile.facial.face_objects {
                    if binding.object != object.id {
                        continue;
                    }
                    let value = evaluation
                        .facial
                        .get(&binding.channel)
                        .copied()
                        .unwrap_or(0.0);
                    if binding.follow_root {
                        transform.position.x += evaluation.root_offset[0];
                        transform.position.y += evaluation.root_offset[1];
                        transform.position.z += evaluation.root_offset[2];
                    }
                    let driven = binding.offset + value * binding.scale;
                    match binding.axis.as_str() {
                        "scale_x" => transform.scale.x = driven.abs().max(0.001),
                        "scale_y" => transform.scale.y = driven.abs().max(0.001),
                        "scale_z" => transform.scale.z = driven.abs().max(0.001),
                        "offset_x" => transform.position.x += driven,
                        "offset_y" => transform.position.y += driven,
                        "offset_z" => transform.position.z += driven,
                        _ => {}
                    }
                }
                for hook in &profile.secondary_motion {
                    if hook.object.as_deref() == Some(object.id.as_str()) {
                        let sway = evaluation
                            .facial
                            .get(&format!("secondary:{}", hook.id))
                            .copied()
                            .unwrap_or(0.0);
                        transform.rotation_euler_deg.z += sway * 30.0;
                        transform.position.x += evaluation.root_offset[0];
                        transform.position.z += evaluation.root_offset[2];
                    }
                }
            }
            let mesh = primitive(object.kind);
            let resolved = project.apply_animation_material(
                &object.id,
                resolved_material(
                    project,
                    &object.material,
                    object.material_instance.as_deref(),
                    &format!("object '{}'", object.id),
                )?,
                frame,
            );
            let base = resolved.base_color;
            let m = &resolved;
            items.push(DrawItem {
                vertices: mesh.vertices,
                indices: mesh.indices,
                model: Mat4::from_transform(
                    transform.position,
                    transform.rotation_euler_deg,
                    transform.scale,
                ),
                base_color: [base.r, base.g, base.b, base.a],
                alpha_cutoff: match m.alpha_mode {
                    MaterialAlphaMode::Mask => m.alpha_cutoff,
                    _ => -1.0,
                },
                double_sided: m.double_sided,
                texture_key: None,
                metallic: m.metallic,
                roughness: m.roughness,
                emissive: [m.emissive.r, m.emissive.g, m.emissive.b],
                transparent: m.alpha_mode == MaterialAlphaMode::Blend,
                cast_shadow: m.cast_shadow,
                receive_shadow: m.receive_shadow,
                centroid: transform.position,
                name: object.id.clone(),
                class: draw_class(
                    m.alpha_mode == MaterialAlphaMode::Blend,
                    match m.alpha_mode {
                        MaterialAlphaMode::Mask => m.alpha_cutoff,
                        _ => -1.0,
                    },
                ),
                radius: transform.scale.length() * 0.87,
                premultiplied: m.premultiplied,
                instances: Vec::new(),
                slots: project_slots(project, &resolved),
                material: resolved,
                object_id: 0,
            });
        }
        for character in &project.characters {
            if !project.entity_visible(character.visible, character.parent.as_deref()) {
                continue;
            }
            let model = assets.model(&character.id).ok_or_else(|| {
                RenderError::Asset(format!(
                    "character '{}' asset not loaded; use LoadedAssets::load",
                    character.id
                ))
            })?;
            let plan = project.pose_plan(&character.id, frame);
            let use_plan = plan.state.is_some() || !plan.additive_joints.is_empty();
            // Wave 13: base pose as a function of frame so rig
            // spring bones can re-simulate history exactly.
            let base_pose_at = |at_frame: u64| {
                if use_plan {
                    let at_plan = project.pose_plan(&character.id, at_frame);
                    model.evaluate_pose_plan(&at_plan, character.root_motion)
                } else {
                    let actions: Vec<_> = project
                        .actions
                        .iter()
                        .filter(|a| a.character == character.id)
                        .cloned()
                        .collect();
                    model.evaluate_actions(&actions, at_frame, project.fps, character.root_motion)
                }
            };
            let acting_rig = project.rig_with_acting(&character.id, frame);
            let rig_owned;
            let rig_ref = match &acting_rig {
                Some(rig) => Some(rig),
                None => match project.rig_for_character(&character.id) {
                    Some(rig) => {
                        rig_owned = rig.clone();
                        Some(&rig_owned)
                    }
                    None => None,
                },
            };
            let (pose, mut skin_options) = match rig_ref {
                Some(rig_def) => {
                    let (pose, evaluation) =
                        model.apply_rig(rig_def, frame, project.fps, base_pose_at);
                    let options = Model::skin_options(rig_def, &evaluation);
                    (pose, options)
                }
                None => (base_pose_at(frame), Default::default()),
            };
            // Wave 18: animated morph weights from the action
            // timeline drive skinning (glTF weights channels).
            if !use_plan {
                let actions: Vec<_> = project
                    .actions
                    .iter()
                    .filter(|a| a.character == character.id)
                    .cloned()
                    .collect();
                skin_options.animated_morph_weights =
                    model.actions_morph_weights(&actions, frame, project.fps);
            }
            let weight_view = skin_options.weight_view_bone.is_some();
            let local =
                project.apply_animation_transform(&character.id, character.transform, frame);
            let local = project.acting_transform(&character.id, local, frame);
            let mut world = project.world_transform(local, character.parent.as_deref());
            // Root-motion extraction (RM-1316): apply the
            // extracted offset to placement when enabled.
            let root_settings = project.animation.root_motion;
            if root_settings.extract && use_plan {
                let offset = model.root_motion_offset(&plan);
                if root_settings.apply_xz {
                    world.position.x += offset[0] * world.scale.x;
                    world.position.z += offset[2] * world.scale.z;
                }
                if root_settings.apply_y {
                    world.position.y += offset[1] * world.scale.y;
                }
            }
            let placement =
                Mat4::from_transform(world.position, world.rotation_euler_deg, world.scale);
            for primitive in model.skin_with(&pose, &skin_options) {
                let material = primitive
                    .material
                    .and_then(|index| model.materials.get(index));
                let (
                    base_color,
                    alpha_cutoff,
                    double_sided,
                    texture_key,
                    metallic,
                    roughness,
                    emissive,
                    transparent,
                ) = match material {
                    Some(material) => (
                        material.base_color,
                        match material.alpha_mode {
                            AlphaMode::Opaque | AlphaMode::Blend => -1.0,
                            AlphaMode::Mask { cutoff } => cutoff,
                        },
                        material.double_sided,
                        material
                            .base_color_texture
                            .map(|index| (character.id.clone(), index)),
                        material.metallic,
                        material.roughness,
                        material.emissive,
                        material.alpha_mode == AlphaMode::Blend,
                    ),
                    None => (
                        [1.0, 1.0, 1.0, 1.0],
                        -1.0,
                        false,
                        None,
                        0.0,
                        0.85,
                        [0.0; 3],
                        false,
                    ),
                };
                // Wave 13 weight visualization: white base so
                // vertex heat colors read directly.
                let (base_color, texture_key) = if weight_view {
                    ([1.0, 1.0, 1.0, 1.0], None)
                } else {
                    (base_color, texture_key)
                };
                let base_color = match project
                    .acting_profile(&character.id)
                    .and_then(|profile| profile.variant.as_ref())
                {
                    Some(variant) => [
                        base_color[0] * variant.material_tint.r,
                        base_color[1] * variant.material_tint.g,
                        base_color[2] * variant.material_tint.b,
                        base_color[3] * variant.material_tint.a,
                    ],
                    None => base_color,
                };
                items.push(DrawItem {
                    vertices: primitive
                        .vertices
                        .iter()
                        .map(|v| Vertex {
                            position: v.position,
                            normal: v.normal,
                            uv: v.uv,
                            color: v.color,
                        })
                        .collect(),
                    indices: primitive.indices,
                    model: placement,
                    base_color,
                    alpha_cutoff,
                    double_sided,
                    texture_key,
                    metallic,
                    roughness,
                    emissive,
                    transparent,
                    cast_shadow: true,
                    receive_shadow: true,
                    centroid: world.position,
                    name: character.id.clone(),
                    class: draw_class(transparent, alpha_cutoff),
                    radius: world.scale.length() * 1.5,
                    premultiplied: false,
                    instances: Vec::new(),
                    material: {
                        let mut resolved = character_material(&character.id, material).0;
                        if weight_view {
                            resolved.base_color = Color::new(1.0, 1.0, 1.0, 1.0);
                            resolved.metallic = 0.0;
                            resolved.roughness = 0.9;
                        }
                        resolved
                    },
                    slots: {
                        let mut slots = character_material(&character.id, material).1;
                        if weight_view {
                            slots[0] = None;
                        }
                        slots
                    },
                    object_id: 0,
                });
            }
        }
        // Wave 14 crowd instances + contact shadows. Crowd
        // poses are phase-shifted per instance (no rig/facial
        // at crowd LOD); deterministic in frame + seed.
        for character in &project.characters {
            let instances = project.acting_crowd_instances(&character.id, frame);
            if !instances.is_empty() {
                if let Some(model) = assets.model(&character.id) {
                    for instance in &instances {
                        if instance.lod == "culled" {
                            continue;
                        }
                        let mut plan = project.pose_plan(&character.id, instance.phase_frame);
                        if !instance.clip.is_empty() {
                            plan.clips = vec![rm_core::animation::PoseClipWeight {
                                clip: instance.clip.clone(),
                                local_seconds: instance.phase_frame as f32
                                    / project.fps.max(1) as f32
                                    * instance.speed,
                                weight: 1.0,
                                loop_mode: rm_core::LoopMode::Loop,
                                speed: instance.speed,
                            }];
                            plan.additive_joints.clear();
                        }
                        let pose = model.evaluate_pose_plan(&plan, false);
                        let mut transform = character.transform;
                        transform.position = Vec3::new(
                            instance.position[0],
                            instance.position[1],
                            instance.position[2],
                        );
                        transform.rotation_euler_deg.y += instance.heading_deg;
                        if instance.lod == "low" {
                            transform.scale = transform.scale.scale(0.8);
                        }
                        let placement = Mat4::from_transform(
                            transform.position,
                            transform.rotation_euler_deg,
                            transform.scale,
                        );
                        for primitive in model.skin(&pose) {
                            let material = primitive
                                .material
                                .and_then(|index| model.materials.get(index));
                            let (resolved, slots) = character_material(&character.id, material);
                            let base = material
                                .map(|m| m.base_color)
                                .unwrap_or([1.0, 1.0, 1.0, 1.0]);
                            items.push(DrawItem {
                                vertices: primitive
                                    .vertices
                                    .iter()
                                    .map(|v| Vertex {
                                        position: v.position,
                                        normal: v.normal,
                                        uv: v.uv,
                                        color: v.color,
                                    })
                                    .collect(),
                                indices: primitive.indices,
                                model: placement,
                                base_color: [
                                    base[0] * instance.color[0],
                                    base[1] * instance.color[1],
                                    base[2] * instance.color[2],
                                    base[3],
                                ],
                                alpha_cutoff: -1.0,
                                double_sided: material.map(|m| m.double_sided).unwrap_or(false),
                                texture_key: material
                                    .and_then(|m| m.base_color_texture)
                                    .map(|index| (character.id.clone(), index)),
                                metallic: material.map(|m| m.metallic).unwrap_or(0.0),
                                roughness: material.map(|m| m.roughness).unwrap_or(0.85),
                                emissive: material.map(|m| m.emissive).unwrap_or([0.0; 3]),
                                transparent: false,
                                cast_shadow: instance.lod == "full",
                                receive_shadow: true,
                                centroid: transform.position,
                                name: format!("crowd:{}:{}", instance.group, instance.index),
                                class: draw_class(false, -1.0),
                                radius: transform.scale.length() * 1.5,
                                premultiplied: false,
                                instances: Vec::new(),
                                material: resolved,
                                slots,
                                object_id: 0,
                            });
                        }
                    }
                }
            }
            if let Some(profile) = project.acting_profile(&character.id) {
                if profile.contact_shadow.enabled {
                    if let Some(evaluation) = project.acting_evaluation(&character.id, frame) {
                        let mesh = primitive(rm_core::PrimitiveKind::Sphere);
                        let radius = profile.contact_shadow.radius.max(0.01);
                        let position = Vec3::new(
                            character.transform.position.x + evaluation.root_offset[0],
                            profile.contact_shadow.ground_height,
                            character.transform.position.z + evaluation.root_offset[2],
                        );
                        let material = Material {
                            base_color: Color::new(
                                0.0,
                                0.0,
                                0.0,
                                profile.contact_shadow.opacity.clamp(0.0, 1.0),
                            ),
                            alpha_mode: MaterialAlphaMode::Blend,
                            ..Material::default()
                        };
                        items.push(DrawItem {
                            vertices: mesh.vertices,
                            indices: mesh.indices,
                            model: Mat4::from_transform(
                                position,
                                Vec3::new(0.0, 0.0, 0.0),
                                Vec3::new(radius, 0.015, radius * 0.7),
                            ),
                            base_color: [0.0, 0.0, 0.0, material.base_color.a],
                            alpha_cutoff: -1.0,
                            double_sided: false,
                            texture_key: None,
                            metallic: 0.0,
                            roughness: 1.0,
                            emissive: [0.0; 3],
                            transparent: true,
                            cast_shadow: false,
                            receive_shadow: false,
                            centroid: position,
                            name: format!("contact-shadow:{}", character.id),
                            class: draw_class(true, -1.0),
                            radius,
                            premultiplied: false,
                            instances: Vec::new(),
                            material,
                            slots: empty_slots(),
                            object_id: 0,
                        });
                    }
                }
            }
        }
        // Wave 9 scene-graph nodes, appended after legacy objects
        // and characters so node-less projects keep the exact
        // legacy draw order (golden-identical).
        if !project.nodes.is_empty() {
            let evaluation = project.node_evaluation(frame);
            for entry in &evaluation.nodes {
                if !entry.visible || !entry.render_enabled || !project.layers_active(&entry.layers)
                {
                    continue;
                }
                let model_matrix = Mat4(entry.world_matrix.0);
                // Renderable component on a non-mesh node draws
                // its geometry at the node transform.
                let renderable = entry.components.iter().find_map(|c| match c {
                    NodeComponent::Renderable { geometry, material } => {
                        Some((*geometry, (**material).clone()))
                    }
                    _ => None,
                });
                // Instanced mesh node (RM-1220).
                if let NodeKind::InstancedMesh {
                    geometry,
                    material,
                    instances,
                } = &entry.kind
                {
                    let mesh = primitive(*geometry);
                    let base = material.base_color;
                    let alpha_cutoff = match material.alpha_mode {
                        MaterialAlphaMode::Mask => material.alpha_cutoff,
                        _ => -1.0,
                    };
                    let transparent = material.alpha_mode == MaterialAlphaMode::Blend;
                    let resolved: Vec<ResolvedInstance> = instances
                        .iter()
                        .map(|instance| ResolvedInstance {
                            model: Mat4::from_transform(
                                instance.position,
                                instance.rotation_euler_deg,
                                instance.scale,
                            ),
                            color: [
                                instance.color.r,
                                instance.color.g,
                                instance.color.b,
                                instance.color.a,
                            ],
                        })
                        .collect();
                    if expand_instances {
                        for instance in &resolved {
                            items.push(DrawItem {
                                vertices: mesh.vertices.clone(),
                                indices: mesh.indices.clone(),
                                model: model_matrix * instance.model,
                                base_color: [
                                    base.r * instance.color[0],
                                    base.g * instance.color[1],
                                    base.b * instance.color[2],
                                    base.a * instance.color[3],
                                ],
                                alpha_cutoff,
                                double_sided: material.double_sided,
                                texture_key: None,
                                metallic: material.metallic,
                                roughness: material.roughness,
                                emissive: [
                                    material.emissive.r,
                                    material.emissive.g,
                                    material.emissive.b,
                                ],
                                transparent,
                                cast_shadow: material.cast_shadow,
                                receive_shadow: material.receive_shadow,
                                centroid: entry.world_sphere.center,
                                name: entry.name.clone(),
                                class: draw_class(transparent, alpha_cutoff),
                                radius: entry.world_sphere.radius,
                                premultiplied: material.premultiplied,
                                instances: Vec::new(),
                                slots: project_slots(project, material),
                                material: material.clone(),
                                object_id: 0,
                            });
                        }
                    } else if !resolved.is_empty() {
                        items.push(DrawItem {
                            vertices: mesh.vertices,
                            indices: mesh.indices,
                            model: model_matrix,
                            base_color: [base.r, base.g, base.b, base.a],
                            alpha_cutoff,
                            double_sided: material.double_sided,
                            texture_key: None,
                            metallic: material.metallic,
                            roughness: material.roughness,
                            emissive: [
                                material.emissive.r,
                                material.emissive.g,
                                material.emissive.b,
                            ],
                            transparent,
                            cast_shadow: material.cast_shadow,
                            receive_shadow: material.receive_shadow,
                            centroid: entry.world_sphere.center,
                            name: entry.name.clone(),
                            class: draw_class(transparent, alpha_cutoff),
                            radius: entry.world_sphere.radius,
                            premultiplied: material.premultiplied,
                            instances: resolved,
                            slots: project_slots(project, material),
                            material: material.clone(),
                            object_id: 0,
                        });
                    }
                    continue;
                }
                let primitive_draw = match &entry.kind {
                    NodeKind::Mesh {
                        geometry,
                        material,
                        lod,
                        ..
                    } => {
                        // LOD selection (RM-1221) with hysteresis
                        // state kept per node name.
                        let chosen = if lod.is_empty() {
                            *geometry
                        } else {
                            let camera_pos = self.effective_camera(project, frame).position;
                            let distance = (entry.world_sphere.center - camera_pos).length();
                            let thresholds: Vec<f32> =
                                lod.iter().map(|level| level.max_distance).collect();
                            let previous = self.lod_state.borrow().get(&entry.name).copied();
                            let index = select_lod(distance, &thresholds, previous, 0.1);
                            self.lod_state
                                .borrow_mut()
                                .insert(entry.name.clone(), index);
                            lod[index].geometry
                        };
                        Some((primitive(chosen), material.clone(), Vec3::ONE))
                    }
                    NodeKind::CustomMesh {
                        positions,
                        normals,
                        uvs,
                        colors,
                        indices,
                        material,
                        ..
                    } => Some((
                        custom_mesh(positions, normals, uvs, colors, indices),
                        material.clone(),
                        Vec3::ONE,
                    )),
                    NodeKind::Terrain { size, material } => Some((
                        primitive(PrimitiveKind::Plane),
                        material.clone(),
                        Vec3::new(size.x, 1.0, size.z),
                    )),
                    _ => renderable.map(|(g, m)| (primitive(g), m, Vec3::ONE)),
                };
                if let Some((mesh, material, extra_scale)) = primitive_draw {
                    let material = project.apply_animation_material(
                        &entry.name,
                        resolved_material(
                            project,
                            &material,
                            None,
                            &format!("node '{}'", entry.name),
                        )?,
                        frame,
                    );
                    let base = material.base_color;
                    let model = if extra_scale == Vec3::ONE {
                        model_matrix
                    } else {
                        model_matrix * Mat4::scale(extra_scale)
                    };
                    items.push(DrawItem {
                        vertices: mesh.vertices,
                        indices: mesh.indices,
                        model,
                        base_color: [base.r, base.g, base.b, base.a],
                        alpha_cutoff: match material.alpha_mode {
                            MaterialAlphaMode::Mask => material.alpha_cutoff,
                            _ => -1.0,
                        },
                        double_sided: material.double_sided,
                        texture_key: None,
                        metallic: material.metallic,
                        roughness: material.roughness,
                        emissive: [
                            material.emissive.r,
                            material.emissive.g,
                            material.emissive.b,
                        ],
                        transparent: material.alpha_mode == MaterialAlphaMode::Blend,
                        cast_shadow: material.cast_shadow,
                        receive_shadow: material.receive_shadow,
                        centroid: entry.world_sphere.center,
                        name: entry.name.clone(),
                        class: draw_class(
                            material.alpha_mode == MaterialAlphaMode::Blend,
                            match material.alpha_mode {
                                MaterialAlphaMode::Mask => material.alpha_cutoff,
                                _ => -1.0,
                            },
                        ),
                        radius: entry.world_sphere.radius,
                        premultiplied: material.premultiplied,
                        instances: Vec::new(),
                        slots: project_slots(project, &material),
                        material,
                        object_id: 0,
                    });
                    continue;
                }
                if let NodeKind::Character { asset, clip } = &entry.kind {
                    let model = assets.node_model(asset).ok_or_else(|| {
                        RenderError::Asset(format!(
                            "character node '{}' asset {asset} not loaded; use LoadedAssets::load",
                            entry.name
                        ))
                    })?;
                    let pose = match clip {
                        Some(clip_name) => {
                            let clip = model.clip(clip_name).ok_or_else(|| {
                                RenderError::Asset(format!(
                                    "character node '{}' references unknown clip '{clip_name}'",
                                    entry.name
                                ))
                            })?;
                            let time = frame as f32 / project.fps.max(1) as f32;
                            let wrapped = if clip.duration > 0.0 {
                                time % clip.duration
                            } else {
                                0.0
                            };
                            model.sample_clip(clip, wrapped)
                        }
                        None => model.rest_pose(),
                    };
                    for prim in model.skin(&pose) {
                        let material = prim.material.and_then(|index| model.materials.get(index));
                        let (
                            base_color,
                            alpha_cutoff,
                            double_sided,
                            texture_key,
                            metallic,
                            roughness,
                            emissive,
                            transparent,
                        ) = match material {
                            Some(material) => (
                                material.base_color,
                                match material.alpha_mode {
                                    AlphaMode::Opaque | AlphaMode::Blend => -1.0,
                                    AlphaMode::Mask { cutoff } => cutoff,
                                },
                                material.double_sided,
                                material
                                    .base_color_texture
                                    .map(|index| (format!("node:{asset}"), index)),
                                material.metallic,
                                material.roughness,
                                material.emissive,
                                material.alpha_mode == AlphaMode::Blend,
                            ),
                            None => (
                                [1.0, 1.0, 1.0, 1.0],
                                -1.0,
                                false,
                                None,
                                0.0,
                                0.85,
                                [0.0; 3],
                                false,
                            ),
                        };
                        items.push(DrawItem {
                            vertices: prim
                                .vertices
                                .iter()
                                .map(|v| Vertex {
                                    position: v.position,
                                    normal: v.normal,
                                    uv: v.uv,
                                    color: v.color,
                                })
                                .collect(),
                            indices: prim.indices,
                            model: model_matrix,
                            base_color,
                            alpha_cutoff,
                            double_sided,
                            texture_key,
                            metallic,
                            roughness,
                            emissive,
                            transparent,
                            cast_shadow: true,
                            receive_shadow: true,
                            centroid: entry.world_sphere.center,
                            name: entry.name.clone(),
                            class: draw_class(transparent, alpha_cutoff),
                            radius: entry.world_sphere.radius,
                            premultiplied: false,
                            instances: Vec::new(),
                            material: character_material(&format!("node:{asset}"), material).0,
                            slots: character_material(&format!("node:{asset}"), material).1,
                            object_id: 0,
                        });
                    }
                }
            }
        }
        if let Some(sim) = &sim_evaluation {
            for prim in &sim.primitives {
                let kind = match prim.kind {
                    rm_core::sim::SimPrimitiveKind::Cube => PrimitiveKind::Cube,
                    rm_core::sim::SimPrimitiveKind::Sphere => PrimitiveKind::Sphere,
                };
                let mesh = primitive(kind);
                let transparent = prim.color.a < 0.999;
                let material = Material {
                    base_color: prim.color,
                    emissive: Color {
                        r: prim.color.r,
                        g: prim.color.g,
                        b: prim.color.b,
                        a: 1.0,
                    },
                    emissive_intensity: prim.emissive,
                    roughness: 0.55,
                    alpha_mode: if transparent {
                        MaterialAlphaMode::Blend
                    } else {
                        MaterialAlphaMode::Opaque
                    },
                    ..Material::default()
                };
                items.push(DrawItem {
                    vertices: mesh.vertices,
                    indices: mesh.indices,
                    model: Mat4::from_transform(prim.position, prim.rotation_euler_deg, prim.scale),
                    base_color: [prim.color.r, prim.color.g, prim.color.b, prim.color.a],
                    alpha_cutoff: -1.0,
                    double_sided: true,
                    texture_key: None,
                    metallic: 0.0,
                    roughness: 0.55,
                    emissive: [
                        prim.color.r * prim.emissive,
                        prim.color.g * prim.emissive,
                        prim.color.b * prim.emissive,
                    ],
                    transparent,
                    cast_shadow: !transparent,
                    receive_shadow: true,
                    centroid: prim.position,
                    name: prim.name.clone(),
                    class: draw_class(transparent, -1.0),
                    radius: prim.scale.length() * 0.87,
                    premultiplied: false,
                    instances: Vec::new(),
                    material,
                    slots: empty_slots(),
                    object_id: 0,
                });
            }
        }
        for (index, item) in items.iter_mut().enumerate() {
            item.object_id = index as u32 + 1;
        }
        Ok(items)
    }

    /// Persistent render target from the cache (Wave 3): same
    /// size/format/samples reuses the GPU texture across frames.
    pub(crate) fn cached_target(
        &self,
        width: u32,
        height: u32,
        format: wgpu::TextureFormat,
        format_tag: u32,
        samples: u32,
        usage: wgpu::TextureUsages,
    ) -> wgpu::Texture {
        let key = (width, height, format_tag, samples);
        if let Some(texture) = self.target_cache.borrow().get(&key) {
            return texture.clone();
        }
        let texture = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("rustmotion cached target"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: samples,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage,
            view_formats: &[],
        });
        self.target_cache.borrow_mut().insert(key, texture.clone());
        texture
    }

    /// Buffer from the pool (Wave 3), filled with `data`. Return
    /// it with `return_buffer` after submit.
    pub(crate) fn pooled_buffer(&self, usage: wgpu::BufferUsages, data: &[u8]) -> wgpu::Buffer {
        let needed = (data.len() as u64).max(4);
        let mut pool = self.buffer_pool.borrow_mut();
        let index = pool
            .iter()
            .position(|b| b.size() >= needed && b.usage() == usage);
        let buffer = match index {
            Some(i) => pool.swap_remove(i),
            None => self.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("rustmotion pooled buffer"),
                size: needed,
                usage,
                mapped_at_creation: false,
            }),
        };
        drop(pool);
        // RM-0177 upload phase: staging-copy CPU time.
        let upload_start = Instant::now();
        self.queue.write_buffer(&buffer, 0, data);
        self.upload_accum
            .set(self.upload_accum.get() + upload_start.elapsed());
        buffer
    }

    pub(crate) fn return_buffer(&self, buffer: wgpu::Buffer) {
        let mut pool = self.buffer_pool.borrow_mut();
        if pool.len() < 64 {
            pool.push(buffer);
        }
    }

    pub(crate) fn texture_view_pub(
        &self,
        assets: &LoadedAssets,
        key: &Option<(String, usize)>,
    ) -> wgpu::TextureView {
        match key {
            Some(key) => self.texture_view(assets, key),
            None => self.white_texture_view.clone(),
        }
    }

    pub(crate) fn prepare_items_pub(
        &self,
        project: &Project,
        assets: &LoadedAssets,
        frame: u64,
    ) -> Result<Vec<DrawItem>, RenderError> {
        // Advanced path: instanced nodes stay one draw call.
        self.prepare_draw_items_mode(project, assets, frame, false)
    }

    /// Render one exact frame at the given resolution. Projects
    /// with characters need `render_frame_with_assets`.
    pub fn render_frame(
        &self,
        project: &Project,
        frame: u64,
        width: u32,
        height: u32,
    ) -> Result<RenderedFrame, RenderError> {
        self.render_frame_with_assets(project, &LoadedAssets::empty(), frame, width, height)
    }

    /// Render one exact frame with character assets loaded.
    pub fn render_frame_with_assets(
        &self,
        project: &Project,
        assets: &LoadedAssets,
        frame: u64,
        width: u32,
        height: u32,
    ) -> Result<RenderedFrame, RenderError> {
        self.check_device()?;
        // RM-0177: CPU phase timings + upload accumulator for
        // this frame (advanced path shares the accumulator).
        let frame_start = Instant::now();
        self.reset_upload_timer();
        // Wave 12: animated look/background evaluate into a
        // frame-local project clone (only when they differ).
        let animated_project;
        let project = if !project.animation.is_empty() {
            let look = project.evaluated_look(frame);
            let background = project.evaluated_background(frame);
            if look != project.look || background != project.background {
                animated_project = {
                    let mut clone = project.clone();
                    clone.look = look;
                    clone.background = background;
                    clone
                };
                &animated_project
            } else {
                project
            }
        } else {
            project
        };
        // Renderer contract (RM-1250): unsupported combinations
        // are typed errors before any GPU work.
        let lights = project.effective_lights(frame);
        RendererContract::from_look(&project.look, &lights, width, height).validate()?;
        // Wave 9: light nodes merge into the effective lights;
        // without them this is exactly the legacy lights.
        let material_advanced = project
            .objects
            .iter()
            .any(|o| o.material.advanced_features() || o.material_instance.is_some())
            || project
                .materials
                .iter()
                .any(|m| m.material.advanced_features())
            || project.nodes.iter().any(|n| match &n.kind {
                NodeKind::Mesh { material, .. }
                | NodeKind::InstancedMesh { material, .. }
                | NodeKind::CustomMesh { material, .. }
                | NodeKind::Terrain { material, .. } => material.advanced_features(),
                _ => false,
            });
        if project.look.advanced(&lights) || material_advanced {
            return advanced::render_advanced(self, project, assets, &lights, frame, width, height);
        }
        let device = &self.device;
        let prepare_start = Instant::now();
        let mut items = self.prepare_draw_items(project, assets, frame)?;
        let prepare_ms = frame_timing::elapsed_ms(prepare_start);
        // Transparent items draw after opaque, back-to-front.
        // The legacy path has no frustum culling; this
        // ordering stage is its culling-phase equivalent and
        // is reported as such (see timing notes).
        let culling_start = Instant::now();
        let camera_pos = self.effective_camera(project, frame).position;
        items.sort_by(|a, b| {
            let da = dist2(a.centroid, camera_pos);
            let db = dist2(b.centroid, camera_pos);
            a.transparent
                .cmp(&b.transparent)
                .then_with(|| db.partial_cmp(&da).unwrap_or(std::cmp::Ordering::Equal))
        });
        let culling_ms = frame_timing::elapsed_ms(culling_start);

        let target = self.cached_target(
            width,
            height,
            TARGET_FORMAT,
            1,
            1,
            wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        );
        let target_view = target.create_view(&wgpu::TextureViewDescriptor::default());

        let depth = self.cached_target(
            width,
            height,
            DEPTH_FORMAT,
            2,
            1,
            wgpu::TextureUsages::RENDER_ATTACHMENT,
        );
        let depth_view = depth.create_view(&wgpu::TextureViewDescriptor::default());

        let camera = self.effective_camera(project, frame);
        let aspect = width as f32 / height as f32;
        let view = Mat4::look_at(camera.position, camera.look_at, Vec3::new(0.0, 1.0, 0.0));
        let projection = camera_projection(&camera, aspect);
        let view_projection = projection * view;

        let (light_dir, light_color, light_intensity) = match &lights.directional {
            Some(light) => (normalize(light.direction), light.color, light.intensity),
            None => (Vec3::new(0.0, 1.0, 0.0), rm_core::Color::default(), 0.0),
        };
        let ambient = &lights.ambient;

        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("rustmotion frame encoder"),
        });

        let mut used_buffers: Vec<wgpu::Buffer> = Vec::new();
        // RM-0177/RM-0732: real timestamp query set for the
        // scene pass when the device supports it.
        let mut gpu_timer = frame_timing::GpuPassTimer::new(self, 1);
        let scene_encode_start = Instant::now();
        {
            let bg = project.background;
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("rustmotion frame pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    depth_slice: None,
                    view: &target_view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: bg.r as f64,
                            g: bg.g as f64,
                            b: bg.b as f64,
                            a: bg.a as f64,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &depth_view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: gpu_timer.register("scene"),
                occlusion_query_set: None,
                multiview_mask: None,
            });

            for item in &items {
                if item.indices.is_empty() || item.vertices.is_empty() {
                    continue;
                }
                let pipeline = match (item.transparent, item.premultiplied, item.double_sided) {
                    (true, true, true) => self.pipeline_premul_double_sided.borrow(),
                    (true, true, false) => self.pipeline_premul.borrow(),
                    (true, false, true) => self.pipeline_blend_double_sided.borrow(),
                    (true, false, false) => self.pipeline_blend.borrow(),
                    (false, _, true) => self.pipeline_double_sided.borrow(),
                    (false, _, false) => self.pipeline.borrow(),
                };
                pass.set_pipeline(&pipeline);
                let mvp = view_projection * item.model;

                let mut uniforms = Vec::with_capacity(208);
                for v in mvp.0.iter().chain(item.model.0.iter()) {
                    uniforms.extend_from_slice(&v.to_le_bytes());
                }
                for v in [
                    item.base_color[0],
                    item.base_color[1],
                    item.base_color[2],
                    item.base_color[3],
                    light_dir.x,
                    light_dir.y,
                    light_dir.z,
                    light_intensity,
                    light_color.r,
                    light_color.g,
                    light_color.b,
                    light_color.a,
                    ambient.color.r,
                    ambient.color.g,
                    ambient.color.b,
                    ambient.intensity,
                    item.alpha_cutoff,
                    0.0,
                    0.0,
                    0.0,
                ] {
                    uniforms.extend_from_slice(&v.to_le_bytes());
                }

                let uniform_buffer = self.pooled_buffer(
                    wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                    &uniforms,
                );
                let texture_view = match &item.texture_key {
                    Some(key) => self.texture_view(assets, key),
                    None => self.white_texture_view.clone(),
                };
                let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some("rustmotion bind group"),
                    layout: &self.bind_group_layout,
                    entries: &[
                        wgpu::BindGroupEntry {
                            binding: 0,
                            resource: uniform_buffer.as_entire_binding(),
                        },
                        wgpu::BindGroupEntry {
                            binding: 1,
                            resource: wgpu::BindingResource::TextureView(&texture_view),
                        },
                        wgpu::BindGroupEntry {
                            binding: 2,
                            resource: wgpu::BindingResource::Sampler(&self.sampler),
                        },
                    ],
                });

                let mut vertex_bytes = Vec::with_capacity(item.vertices.len() * 48);
                for vertex in &item.vertices {
                    vertex.write_bytes(&mut vertex_bytes);
                }
                let vertex_buffer = self.pooled_buffer(
                    wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                    &vertex_bytes,
                );

                let mut index_bytes = Vec::with_capacity(item.indices.len() * 4);
                for index in &item.indices {
                    index_bytes.extend_from_slice(&index.to_le_bytes());
                }
                let index_buffer = self.pooled_buffer(
                    wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
                    &index_bytes,
                );

                pass.set_bind_group(0, &bind_group, &[]);
                pass.set_vertex_buffer(0, vertex_buffer.slice(..));
                pass.set_index_buffer(index_buffer.slice(..), wgpu::IndexFormat::Uint32);
                pass.draw_indexed(0..item.indices.len() as u32, 0, 0..1);
                used_buffers.push(uniform_buffer);
                used_buffers.push(vertex_buffer);
                used_buffers.push(index_buffer);
            }
        }

        let scene_encode_ms = frame_timing::elapsed_ms(scene_encode_start);
        gpu_timer.resolve_into(&mut encoder);

        // Readback with 256-byte row alignment.
        let readback_start = Instant::now();
        let padded_row = padded_row_bytes(width);
        let readback = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("rustmotion readback"),
            size: (padded_row * height) as u64,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        encoder.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo {
                texture: &target,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyBufferInfo {
                buffer: &readback,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(padded_row),
                    rows_per_image: Some(height),
                },
            },
            wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
        );
        self.queue.submit(Some(encoder.finish()));
        for buffer in used_buffers {
            self.return_buffer(buffer);
        }

        let slice = readback.slice(..);
        let (tx, rx) = mpsc::channel();
        slice.map_async(wgpu::MapMode::Read, move |result| {
            let _ = tx.send(result);
        });
        device
            .poll(wgpu::PollType::Wait {
                submission_index: None,
                timeout: None,
            })
            .map_err(|e| RenderError::Readback(format!("device poll: {e}")))?;
        rx.recv()
            .map_err(|_| RenderError::Readback("map channel closed".into()))?
            .map_err(|e| RenderError::Readback(e.to_string()))?;
        // wgpu 30: get_mapped_range is fallible.
        let mapped = slice
            .get_mapped_range()
            .map_err(|e| RenderError::Readback(e.to_string()))?;
        let rgba = strip_padding(&mapped, width, height, padded_row);
        drop(mapped);
        readback.unmap();
        let readback_ms = frame_timing::elapsed_ms(readback_start);

        // RM-0177/RM-0732: decode GPU timestamps (honest None
        // when unsupported/failed) and publish the report.
        let (passes, timing_note) = gpu_timer.read(self, &[scene_encode_ms]);
        let upload_ms = self.upload_ms();
        let mut report = self.timing_report_shell("legacy", width, height);
        report.notes.push(
            "legacy path: culling_ms is transparent ordering (no frustum culling); upload_ms counts pooled-buffer staging copies".into(),
        );
        if let Some(note) = timing_note {
            report.notes.push(note);
        }
        let report = frame_timing::finish_report(
            report,
            frame_timing::CpuPhaseTimings {
                prepare_ms,
                culling_ms,
                upload_ms,
                draw_encode_ms: (scene_encode_ms - upload_ms).max(0.0),
                readback_ms,
                total_ms: frame_timing::elapsed_ms(frame_start),
            },
            passes,
        );
        self.store_timing(report);

        *self.diagnostics.borrow_mut() = GraphDiagnostics {
            timings: vec![PassTiming {
                pass: "scene".into(),
                kind: PassKind::Opaque,
                draw_calls: items.len() as u32,
                encode_ms: scene_encode_ms,
            }],
            total_draw_calls: items.len() as u32,
            culled: Default::default(),
            instances_drawn: items.iter().map(|i| i.instance_count()).sum(),
            notes: vec!["legacy single-pass graph".into()],
            shader_variants: 1,
            overdraw_estimate: 0.0,
            shadow_draw_calls: 0,
            triangles_drawn: items
                .iter()
                .map(|i| (i.indices.len() / 3) as u64 * i.instance_count() as u64)
                .sum(),
        };
        Ok(RenderedFrame {
            width,
            height,
            rgba,
        })
    }
}

/// IEEE half-float encode (environment/LUT uploads).
pub(crate) fn f32_to_f16(value: f32) -> u16 {
    let bits = value.to_bits();
    let sign = ((bits >> 16) & 0x8000) as u16;
    let exponent = ((bits >> 23) & 0xff) as i32 - 112;
    let mantissa = bits & 0x7f_ffff;
    if exponent >= 31 {
        return sign | 0x7c00;
    }
    if exponent <= 0 {
        if exponent < -10 {
            return sign;
        }
        let m = mantissa | 0x80_0000;
        let shift = (14 - exponent) as u32;
        let mut half = (m >> shift) as u16;
        if (m >> (shift - 1)) & 1 == 1 && ((m & ((1 << (shift - 1)) - 1)) != 0 || half & 1 == 1) {
            half += 1;
        }
        return sign | half;
    }
    let mut half = sign | ((exponent as u16) << 10) | ((mantissa >> 13) as u16);
    if mantissa & 0x1000 != 0 && (mantissa & 0x0fff != 0 || half & 1 == 1) {
        half += 1;
    }
    half
}

/// IEEE half-float decode (HDR metering readback).
pub(crate) fn f16_to_f32(half: u16) -> f32 {
    let sign = if half & 0x8000 != 0 { -1.0 } else { 1.0 };
    let exponent = ((half >> 10) & 0x1f) as i32;
    let mantissa = (half & 0x3ff) as f32;
    if exponent == 0 {
        sign * (mantissa / 1024.0) * 2f32.powi(-14)
    } else if exponent == 31 {
        if mantissa == 0.0 {
            sign * f32::INFINITY
        } else {
            f32::NAN
        }
    } else {
        sign * (1.0 + mantissa / 1024.0) * 2f32.powi(exponent - 15)
    }
}

pub(crate) fn dist2(a: Vec3, b: Vec3) -> f32 {
    let d = a - b;
    d.x * d.x + d.y * d.y + d.z * d.z
}

/// Row stride `copy_texture_to_buffer` requires for RGBA8:
/// width * 4 rounded up to wgpu's 256-byte row alignment.
pub fn padded_row_bytes(width: u32) -> u32 {
    (width * 4).div_ceil(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT) * wgpu::COPY_BYTES_PER_ROW_ALIGNMENT
}

/// Strip per-row padding, returning tight RGBA8 rows.
pub fn strip_padding(mapped: &[u8], width: u32, height: u32, padded_row: u32) -> Vec<u8> {
    let row = (width * 4) as usize;
    let stride = padded_row as usize;
    let mut out = Vec::with_capacity(row * height as usize);
    for y in 0..height as usize {
        out.extend_from_slice(&mapped[y * stride..y * stride + row]);
    }
    out
}

/// Material thumbnail through the real engine (RM-1292): a
/// sphere on a ground plane under the studio environment, an
/// area softbox and a shadow-casting directional, rendered by
/// the same advanced path as production frames — never a fake
/// swatch. Deterministic for a given material and size.
pub fn render_material_thumbnail(
    renderer: &Renderer,
    material: &Material,
    size: u32,
) -> Result<RenderedFrame, RenderError> {
    let size = size.clamp(16, 1024);
    let mut project = Project::from_ron(
        "(format_version: 4, name: \"material-thumbnail\", width: 256, height: 256, fps: 30, duration_frames: 1)",
    )
    .map_err(|e| RenderError::Asset(e.to_string()))?;
    project.camera = Camera {
        position: Vec3::new(0.0, 0.6, 4.2),
        look_at: Vec3::new(0.0, 0.0, 0.0),
        ..Camera::default()
    };
    project.background = Color::new(0.02, 0.02, 0.03, 1.0);
    project.look.pbr_enabled = true;
    project.look.tone_mapping = rm_core::ToneMapping::Aces;
    project.look.environment = Some(EnvironmentSettings {
        preset: rm_core::materials::EnvironmentPreset::Studio,
        show_background: true,
        ..EnvironmentSettings::default()
    });
    project.lights = rm_core::materials::LightingPreset::ProductSoftbox.lights();
    project.objects.push(rm_core::SceneObject {
        uid: String::new(),
        id: "thumbnail-sphere".into(),
        parent: None,
        visible: true,
        locked: false,
        kind: PrimitiveKind::Sphere,
        transform: rm_core::Transform {
            position: Vec3::new(0.0, 0.1, 0.0),
            rotation_euler_deg: Vec3::ZERO,
            scale: Vec3::new(1.6, 1.6, 1.6),
        },
        material: material.clone(),
        material_instance: None,
    });
    project.objects.push(rm_core::SceneObject {
        uid: String::new(),
        id: "thumbnail-ground".into(),
        parent: None,
        visible: true,
        locked: false,
        kind: PrimitiveKind::Plane,
        transform: rm_core::Transform {
            position: Vec3::new(0.0, -0.72, 0.0),
            rotation_euler_deg: Vec3::ZERO,
            scale: Vec3::new(8.0, 1.0, 8.0),
        },
        material: Material {
            base_color: Color::new(0.10, 0.10, 0.11, 1.0),
            roughness: 0.9,
            ..Material::default()
        },
        material_instance: None,
    });
    renderer.render_frame(&project, 0, size, size)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn row_padding_math() {
        assert_eq!(padded_row_bytes(64), 256); // 64*4 = 256, already aligned
        assert_eq!(padded_row_bytes(65), 512); // 260 -> next 256 multiple
        assert_eq!(padded_row_bytes(640), 2560); // 640*4, aligned
        assert_eq!(padded_row_bytes(100), 512); // 400 -> 512
    }

    #[test]
    fn strip_padding_removes_stride() {
        // width 2 (8 bytes/row), height 2, padded stride 16.
        let mut mapped = vec![0u8; 32];
        mapped[0..8].copy_from_slice(&[1, 2, 3, 4, 5, 6, 7, 8]);
        mapped[16..24].copy_from_slice(&[9, 10, 11, 12, 13, 14, 15, 16]);
        let tight = strip_padding(&mapped, 2, 2, 16);
        assert_eq!(tight, (1..=16).collect::<Vec<u8>>());
    }

    #[test]
    fn planned_node_draws_skip_hidden_disabled_and_inactive_layers() {
        let text = r#"(
            format_version: 4, name: "n", width: 640, height: 360,
            fps: 30, duration_frames: 60,
            active_layers: ["render:main"],
            nodes: [
                (name: "set", kind: Group, order: 0),
                (name: "tower", kind: Mesh(geometry: Cube), parent: Some("set"),
                 layers: ["render:main"]),
                (name: "hidden", kind: Mesh(geometry: Cube), visible: false),
                (name: "ghost", kind: Mesh(geometry: Sphere), render_enabled: false),
                (name: "off-layer", kind: Mesh(geometry: Cube),
                 layers: ["render:extra"]),
                (name: "lamp-1", kind: PrefabInstance(prefab: "lamp"), order: 1),
            ],
            prefabs: [(id: "lamp", nodes: [
                (name: "bulb", kind: Mesh(geometry: Sphere)),
            ])],
        )"#;
        let project = Project::from_ron(text).expect("load");
        assert_eq!(planned_node_draws(&project, 0), ["tower", "bulb"]);
    }
}
