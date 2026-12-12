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

use std::path::Path;
use std::sync::mpsc;

use rm_core::{Project, Vec3};
use serde::Serialize;

use geometry::primitive;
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
};

@group(0) @binding(0) var<uniform> u: Uniforms;

struct VertexInput {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
};

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) world_normal: vec3<f32>,
};

@vertex
fn vs_main(input: VertexInput) -> VertexOutput {
    var out: VertexOutput;
    out.clip_position = u.mvp * vec4<f32>(input.position, 1.0);
    out.world_normal = (u.model * vec4<f32>(input.normal, 0.0)).xyz;
    return out;
}

@fragment
fn fs_main(input: VertexOutput) -> @location(0) vec4<f32> {
    let normal = normalize(input.world_normal);
    let light_dir = normalize(u.light_dir.xyz);
    let diffuse = max(dot(normal, light_dir), 0.0) * u.light_dir.w;
    let lighting = u.ambient.rgb * u.ambient.w + u.light_color.rgb * diffuse;
    return vec4<f32>(u.base_color.rgb * lighting, u.base_color.a);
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
            .expect("pixel buffer size matches dimensions by construction");
        img.save(path).map_err(|source| RenderError::Png {
            path: path.display().to_string(),
            source,
        })
    }
}

pub struct Renderer {
    device: wgpu::Device,
    queue: wgpu::Queue,
    pipeline: wgpu::RenderPipeline,
    bind_group_layout: wgpu::BindGroupLayout,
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
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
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
        ];

        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            cache: None,
            label: Some("rustmotion pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: 24,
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
                cull_mode: Some(wgpu::Face::Back),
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
        });

        Ok(Renderer {
            device,
            queue,
            pipeline,
            bind_group_layout,
            adapter: adapter_info,
        })
    }

    pub fn adapter_info(&self) -> &AdapterInfo {
        &self.adapter
    }

    /// Render one exact frame at the given resolution.
    pub fn render_frame(
        &self,
        project: &Project,
        frame: u64,
        width: u32,
        height: u32,
    ) -> Result<RenderedFrame, RenderError> {
        let device = &self.device;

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

        let aspect = width as f32 / height as f32;
        let view = Mat4::look_at(
            project.camera.position,
            project.camera.look_at,
            Vec3::new(0.0, 1.0, 0.0),
        );
        let projection = Mat4::perspective(
            project.camera.fov_degrees,
            aspect,
            project.camera.near,
            project.camera.far,
        );
        let view_projection = projection.mul(view);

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
            pass.set_pipeline(&self.pipeline);

            for object in &project.objects {
                let transform = project.evaluated_transform(object, frame);
                let model = Mat4::from_transform(
                    transform.position,
                    transform.rotation_euler_deg,
                    transform.scale,
                );
                let mvp = view_projection.mul(model);

                let mut uniforms = Vec::with_capacity(192);
                for v in mvp.0.iter().chain(model.0.iter()) {
                    uniforms.extend_from_slice(&v.to_le_bytes());
                }
                let base = object.material.base_color;
                for v in [
                    base.r,
                    base.g,
                    base.b,
                    base.a,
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
                let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some("rustmotion bind group"),
                    layout: &self.bind_group_layout,
                    entries: &[wgpu::BindGroupEntry {
                        binding: 0,
                        resource: uniform_buffer.as_entire_binding(),
                    }],
                });

                let mesh = primitive(object.kind);
                let vertex_bytes = mesh.vertex_bytes();
                let vertex_buffer = device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("rustmotion vertices"),
                    size: vertex_bytes.len() as u64,
                    usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                });
                self.queue.write_buffer(&vertex_buffer, 0, &vertex_bytes);

                let index_bytes = mesh.index_bytes();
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
                pass.draw_indexed(0..mesh.indices.len() as u32, 0, 0..1);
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
