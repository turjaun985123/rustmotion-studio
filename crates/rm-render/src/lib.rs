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

mod geometry;
mod math;

use std::cell::RefCell;
use std::collections::HashMap;
use std::path::Path;
use std::sync::mpsc;

use rm_character::{AlphaMode, Model};
use rm_core::{Project, Vec3};
use serde::Serialize;

use geometry::{primitive, Vertex};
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
#[derive(Debug, Default)]
pub struct LoadedAssets {
    models: HashMap<String, Model>,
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
                }
                models.insert(character.id.clone(), model);
            }
        }
        Ok(LoadedAssets { models })
    }

    pub fn model(&self, character_id: &str) -> Option<&Model> {
        self.models.get(character_id)
    }

    pub fn len(&self) -> usize {
        self.models.len()
    }

    pub fn is_empty(&self) -> bool {
        self.models.is_empty()
    }
}

/// One draw call prepared on the CPU for a frame.
struct DrawItem {
    vertices: Vec<Vertex>,
    indices: Vec<u32>,
    model: Mat4,
    base_color: [f32; 4],
    /// Negative disables alpha-mask discard.
    alpha_cutoff: f32,
    double_sided: bool,
    /// (character id, texture index) into the texture cache.
    texture_key: Option<(String, usize)>,
}

pub struct Renderer {
    device: wgpu::Device,
    queue: wgpu::Queue,
    pipeline: wgpu::RenderPipeline,
    pipeline_double_sided: wgpu::RenderPipeline,
    bind_group_layout: wgpu::BindGroupLayout,
    white_texture_view: wgpu::TextureView,
    sampler: wgpu::Sampler,
    texture_cache: RefCell<HashMap<(String, usize, u64), wgpu::TextureView>>,
    adapter: AdapterInfo,
}

impl Renderer {
    /// Create a renderer. With `force_fallback_adapter`, only the
    /// software (CPU) adapter is accepted — CI uses this so the
    /// proof never depends on a physical GPU being present.
    pub fn new(force_fallback_adapter: bool) -> Result<Renderer, RenderError> {
        pollster::block_on(Self::new_async(force_fallback_adapter))
    }

    async fn new_async(force_fallback_adapter: bool) -> Result<Renderer, RenderError> {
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
        let instance = wgpu::Instance::new(desc);

        let request = |force_fallback: bool| {
            instance.request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: if force_fallback {
                    wgpu::PowerPreference::default()
                } else {
                    wgpu::PowerPreference::HighPerformance
                },
                compatible_surface: None,
                force_fallback_adapter: force_fallback,
                apply_limit_buckets: false,
            })
        };

        let adapter = if force_fallback_adapter {
            request(true).await.map_err(|_| RenderError::NoAdapter)?
        } else {
            match request(false).await {
                Ok(adapter) => adapter,
                Err(_) => request(true).await.map_err(|_| RenderError::NoAdapter)?,
            }
        };

        let info = adapter.get_info();
        let adapter_info = AdapterInfo {
            name: info.name.clone(),
            backend: format!("{:?}", info.backend),
            device_type: format!("{:?}", info.device_type),
            driver: info.driver.clone(),
            driver_info: info.driver_info.clone(),
        };

        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor {
                label: Some("rustmotion device"),
                required_features: wgpu::Features::empty(),
                required_limits: wgpu::Limits::default(),
                ..Default::default()
            })
            .await
            .map_err(|e| RenderError::Device(e.to_string()))?;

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

        let make_pipeline = |label: &str, cull_mode: Option<wgpu::Face>| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                cache: None,
                label: Some(label),
                layout: Some(&pipeline_layout),
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some("vs_main"),
                    buffers: &[Some(wgpu::VertexBufferLayout {
                        array_stride: 48,
                        step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: &vertex_attributes,
                    })],
                    compilation_options: Default::default(),
                },
                fragment: Some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: Some("fs_main"),
                    targets: &[Some(wgpu::ColorTargetState {
                        format: TARGET_FORMAT,
                        blend: None,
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
                    depth_write_enabled: Some(true),
                    depth_compare: Some(wgpu::CompareFunction::Less),
                    stencil: Default::default(),
                    bias: Default::default(),
                }),
                multisample: wgpu::MultisampleState::default(),
                multiview_mask: None,
            })
        };
        let pipeline = make_pipeline("rustmotion pipeline", Some(wgpu::Face::Back));
        let pipeline_double_sided = make_pipeline("rustmotion pipeline double-sided", None);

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
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("rustmotion sampler"),
            address_mode_u: wgpu::AddressMode::Repeat,
            address_mode_v: wgpu::AddressMode::Repeat,
            address_mode_w: wgpu::AddressMode::Repeat,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });

        Ok(Renderer {
            device,
            queue,
            pipeline,
            pipeline_double_sided,
            bind_group_layout,
            white_texture_view,
            sampler,
            texture_cache: RefCell::new(HashMap::new()),
            adapter: adapter_info,
        })
    }

    pub fn adapter_info(&self) -> &AdapterInfo {
        &self.adapter
    }

    /// Upload (once, cached) a character texture and return its view.
    fn texture_view(&self, assets: &LoadedAssets, key: &(String, usize)) -> wgpu::TextureView {
        let Some(model) = assets.model(&key.0) else {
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
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            // glTF base color textures are sRGB; hardware decodes.
            format: TARGET_FORMAT,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        self.queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &gpu_texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            &texture.rgba,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(texture.width * 4),
                rows_per_image: Some(texture.height),
            },
            wgpu::Extent3d {
                width: texture.width,
                height: texture.height,
                depth_or_array_layers: 1,
            },
        );
        let view = gpu_texture.create_view(&wgpu::TextureViewDescriptor::default());
        self.texture_cache
            .borrow_mut()
            .insert(cache_key, view.clone());
        view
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
        let mut items = Vec::new();
        for object in &project.objects {
            if !project.entity_visible(object.visible, object.parent.as_deref()) {
                continue;
            }
            let transform = project.evaluated_transform(object, frame);
            let mesh = primitive(object.kind);
            let base = object.material.base_color;
            items.push(DrawItem {
                vertices: mesh.vertices,
                indices: mesh.indices,
                model: Mat4::from_transform(
                    transform.position,
                    transform.rotation_euler_deg,
                    transform.scale,
                ),
                base_color: [base.r, base.g, base.b, base.a],
                alpha_cutoff: -1.0,
                double_sided: false,
                texture_key: None,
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
            let actions: Vec<_> = project
                .actions
                .iter()
                .filter(|a| a.character == character.id)
                .cloned()
                .collect();
            let pose = model.evaluate_actions(&actions, frame, project.fps, character.root_motion);
            let world = project.world_transform(character.transform, character.parent.as_deref());
            let placement =
                Mat4::from_transform(world.position, world.rotation_euler_deg, world.scale);
            for primitive in model.skin(&pose) {
                let material = primitive
                    .material
                    .and_then(|index| model.materials.get(index));
                let (base_color, alpha_cutoff, double_sided, texture_key) = match material {
                    Some(material) => (
                        material.base_color,
                        match material.alpha_mode {
                            AlphaMode::Opaque => -1.0,
                            AlphaMode::Mask { cutoff } => cutoff,
                        },
                        material.double_sided,
                        material
                            .base_color_texture
                            .map(|index| (character.id.clone(), index)),
                    ),
                    None => ([1.0, 1.0, 1.0, 1.0], -1.0, false, None),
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
                });
            }
        }
        Ok(items)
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
        let device = &self.device;
        let items = self.prepare_draw_items(project, assets, frame)?;

        let target = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("rustmotion color target"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: TARGET_FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let target_view = target.create_view(&wgpu::TextureViewDescriptor::default());

        let depth = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("rustmotion depth target"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: DEPTH_FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        });
        let depth_view = depth.create_view(&wgpu::TextureViewDescriptor::default());

        let camera = project.evaluated_camera(frame);
        let aspect = width as f32 / height as f32;
        let view = Mat4::look_at(camera.position, camera.look_at, Vec3::new(0.0, 1.0, 0.0));
        let projection = Mat4::perspective(camera.fov_degrees, aspect, camera.near, camera.far);
        let view_projection = projection * view;

        let (light_dir, light_color, light_intensity) = match &project.lights.directional {
            Some(light) => (normalize(light.direction), light.color, light.intensity),
            None => (Vec3::new(0.0, 1.0, 0.0), rm_core::Color::default(), 0.0),
        };
        let ambient = &project.lights.ambient;

        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("rustmotion frame encoder"),
        });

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
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });

            for item in &items {
                if item.indices.is_empty() || item.vertices.is_empty() {
                    continue;
                }
                pass.set_pipeline(if item.double_sided {
                    &self.pipeline_double_sided
                } else {
                    &self.pipeline
                });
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

                let uniform_buffer = device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("rustmotion uniforms"),
                    size: uniforms.len() as u64,
                    usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                });
                self.queue.write_buffer(&uniform_buffer, 0, &uniforms);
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
                let vertex_buffer = device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("rustmotion vertices"),
                    size: vertex_bytes.len() as u64,
                    usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                });
                self.queue.write_buffer(&vertex_buffer, 0, &vertex_bytes);

                let mut index_bytes = Vec::with_capacity(item.indices.len() * 4);
                for index in &item.indices {
                    index_bytes.extend_from_slice(&index.to_le_bytes());
                }
                let index_buffer = device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("rustmotion indices"),
                    size: index_bytes.len() as u64,
                    usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                });
                self.queue.write_buffer(&index_buffer, 0, &index_bytes);

                pass.set_bind_group(0, &bind_group, &[]);
                pass.set_vertex_buffer(0, vertex_buffer.slice(..));
                pass.set_index_buffer(index_buffer.slice(..), wgpu::IndexFormat::Uint32);
                pass.draw_indexed(0..item.indices.len() as u32, 0, 0..1);
            }
        }

        // Readback with 256-byte row alignment.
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

        Ok(RenderedFrame {
            width,
            height,
            rgba,
        })
    }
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
}
