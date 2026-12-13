//! Wave 3 advanced render path: HDR scene pass with PBR
//! metallic-roughness shading, directional shadow mapping
//! (PCF), point/spot/hemisphere lights, fog, alpha-blend
//! transparency sorted back-to-front, then a post chain
//! (bloom bright+blur, tone mapping, lift/gamma/gain grading,
//! saturation/contrast, vignette) into the sRGB output.
//!
//! The legacy path in `lib.rs` is untouched and still serves
//! projects whose look requests no Wave 3 feature, so golden
//! frames for pre-Wave-3 projects stay byte-identical.
//! Deterministic and frame-exact: every input is a pure
//! function of the frame; no temporal accumulation.

use std::sync::mpsc;

use std::time::Instant;

use rm_core::render_graph::{
    cull_candidates, stable_sort, transparency_diagnostics, CullCandidate, Frustum,
    GraphDiagnostics, PassKind, PassTiming, SortItem,
};
use rm_core::{FogMode, Lights, Project, ToneMapping, Vec3};

use crate::geometry::Vertex;
use crate::math::{normalize, Mat4};
use crate::{
    camera_projection, dist2, padded_row_bytes, resolve_limits, strip_padding, BackendTier,
    DrawItem, LoadedAssets, RenderError, RenderedFrame, Renderer,
};

const HDR_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
const OUT_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;
const DEPTH_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;
const MAX_POINT: usize = 8;
const MAX_SPOT: usize = 8;

const SCENE_SHADER: &str = r#"
struct Uniforms {
    mvp: mat4x4<f32>,
    model: mat4x4<f32>,
    light_vp: array<mat4x4<f32>, 4>,
    cascade_splits: vec4<f32>,
    base_color: vec4<f32>,
    emissive: vec4<f32>,      // rgb emissive, w metallic
    params: vec4<f32>,        // roughness, alpha_cutoff, receive_shadow, pbr_enabled
    camera_pos: vec4<f32>,
    dir_dir: vec4<f32>,       // xyz toward light, w intensity
    dir_color: vec4<f32>,
    ambient: vec4<f32>,       // rgb color, w intensity
    hemi_sky: vec4<f32>,      // rgb, w intensity (-1 disabled)
    hemi_ground: vec4<f32>,
    fog_color: vec4<f32>,
    fog_params: vec4<f32>,    // mode (-1 off,0 linear,1 exp), near, far, density
    shadow_params: vec4<f32>, // enabled, bias, texel, unused
    counts: vec4<f32>,        // point count, spot count, 0, 0
    point_pos: array<vec4<f32>, 8>,
    point_color: array<vec4<f32>, 8>,
    point_params: array<vec4<f32>, 8>,
    spot_pos: array<vec4<f32>, 8>,
    spot_dir: array<vec4<f32>, 8>,
    spot_color: array<vec4<f32>, 8>,
    spot_params: array<vec4<f32>, 8>,
};

@group(0) @binding(0) var<uniform> u: Uniforms;
@group(0) @binding(1) var base_texture: texture_2d<f32>;
@group(0) @binding(2) var base_sampler: sampler;
@group(0) @binding(3) var shadow_map: texture_depth_2d;
@group(0) @binding(4) var shadow_sampler: sampler_comparison;

struct VertexInput {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) color: vec4<f32>,
    // Per-instance model matrix columns + color (RM-1220).
    // Non-instanced draws bind one identity/white instance.
    @location(4) inst_col0: vec4<f32>,
    @location(5) inst_col1: vec4<f32>,
    @location(6) inst_col2: vec4<f32>,
    @location(7) inst_col3: vec4<f32>,
    @location(8) inst_color: vec4<f32>,
};

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) world_normal: vec3<f32>,
    @location(1) uv: vec2<f32>,
    @location(2) color: vec4<f32>,
    @location(3) world_pos: vec3<f32>,
};

@vertex
fn vs_main(input: VertexInput) -> VertexOutput {
    var out: VertexOutput;
    let inst = mat4x4<f32>(input.inst_col0, input.inst_col1, input.inst_col2, input.inst_col3);
    let model = u.model * inst;
    // u.mvp already contains view-projection * u.model; recover
    // clip position via world position and the mvp/model pair is
    // not invertible in general, so mvp is VP * model and we
    // apply inst in model space before it:
    out.clip_position = u.mvp * (inst * vec4<f32>(input.position, 1.0));
    let world = model * vec4<f32>(input.position, 1.0);
    out.world_pos = world.xyz;
    out.world_normal = (model * vec4<f32>(input.normal, 0.0)).xyz;
    out.uv = input.uv;
    out.color = input.color * input.inst_color;
    return out;
}

fn shadow_factor(world_pos: vec3<f32>) -> f32 {
    if (u.shadow_params.x < 0.5 || u.params.z < 0.5) {
        return 1.0;
    }
    // Cascade selection by camera distance (RM-1223). With one
    // cascade this is exactly the legacy single-map sampling.
    let cascade_count = i32(u.shadow_params.w);
    let dist = length(u.camera_pos.xyz - world_pos);
    var cascade = 0;
    if (cascade_count > 1 && dist > u.cascade_splits.x) { cascade = 1; }
    if (cascade_count > 2 && dist > u.cascade_splits.y) { cascade = 2; }
    if (cascade_count > 3 && dist > u.cascade_splits.z) { cascade = 3; }
    let shadow_pos = u.light_vp[cascade] * vec4<f32>(world_pos, 1.0);
    let proj = shadow_pos.xyz / shadow_pos.w;
    var uv = vec2<f32>(proj.x * 0.5 + 0.5, 0.5 - proj.y * 0.5);
    if (uv.x < 0.0 || uv.x > 1.0 || uv.y < 0.0 || uv.y > 1.0 || proj.z > 1.0) {
        return 1.0;
    }
    // Atlas: cascades side by side; texel size is in atlas UV.
    uv.x = (uv.x + f32(cascade)) / f32(cascade_count);
    let depth = proj.z - u.shadow_params.y;
    var sum = 0.0;
    for (var dy = -1; dy <= 1; dy++) {
        for (var dx = -1; dx <= 1; dx++) {
            let offset = vec2<f32>(f32(dx), f32(dy)) * u.shadow_params.z;
            sum += textureSampleCompare(shadow_map, shadow_sampler, uv + offset, depth);
        }
    }
    return sum / 9.0;
}

fn distribution_ggx(n_dot_h: f32, roughness: f32) -> f32 {
    let a = roughness * roughness;
    let a2 = a * a;
    let d = n_dot_h * n_dot_h * (a2 - 1.0) + 1.0;
    return a2 / max(3.14159265 * d * d, 1e-6);
}

fn geometry_smith(n_dot_v: f32, n_dot_l: f32, roughness: f32) -> f32 {
    let k = (roughness + 1.0) * (roughness + 1.0) / 8.0;
    let gv = n_dot_v / max(n_dot_v * (1.0 - k) + k, 1e-6);
    let gl = n_dot_l / max(n_dot_l * (1.0 - k) + k, 1e-6);
    return gv * gl;
}

fn fresnel_schlick(cos_theta: f32, f0: vec3<f32>) -> vec3<f32> {
    return f0 + (vec3<f32>(1.0) - f0) * pow(clamp(1.0 - cos_theta, 0.0, 1.0), 5.0);
}

// One light contribution. `radiance` already includes color,
// intensity, attenuation and shadow.
fn shade(albedo: vec3<f32>, normal: vec3<f32>, view_dir: vec3<f32>,
         light_dir: vec3<f32>, radiance: vec3<f32>) -> vec3<f32> {
    let n_dot_l = max(dot(normal, light_dir), 0.0);
    if (n_dot_l <= 0.0) {
        return vec3<f32>(0.0);
    }
    if (u.params.w < 0.5) {
        // Legacy diffuse inside the advanced pass.
        return albedo * radiance * n_dot_l;
    }
    let metallic = u.emissive.w;
    let roughness = clamp(u.params.x, 0.04, 1.0);
    let half_dir = normalize(light_dir + view_dir);
    let n_dot_v = max(dot(normal, view_dir), 0.0);
    let n_dot_h = max(dot(normal, half_dir), 0.0);
    let v_dot_h = max(dot(view_dir, half_dir), 0.0);
    let f0 = mix(vec3<f32>(0.04), albedo, metallic);
    let fresnel = fresnel_schlick(v_dot_h, f0);
    let specular = distribution_ggx(n_dot_h, roughness)
        * geometry_smith(n_dot_v, n_dot_l, roughness)
        * fresnel
        / max(4.0 * n_dot_v * n_dot_l, 1e-4);
    let kd = (vec3<f32>(1.0) - fresnel) * (1.0 - metallic);
    return (kd * albedo / 3.14159265 + specular) * radiance * n_dot_l;
}

@fragment
fn fs_main(input: VertexOutput, @builtin(front_facing) front: bool) -> @location(0) vec4<f32> {
    let texel = textureSample(base_texture, base_sampler, input.uv);
    let albedo4 = u.base_color * texel * input.color;
    if (u.params.y >= 0.0 && albedo4.a < u.params.y) {
        discard;
    }
    let albedo = albedo4.rgb;
    var normal = normalize(input.world_normal);
    if (!front) {
        normal = -normal;
    }
    let view_dir = normalize(u.camera_pos.xyz - input.world_pos);

    // Ambient + hemisphere (diffuse ambient; PBR uses the same
    // term as a cheap indirect approximation, documented).
    var color = albedo * u.ambient.rgb * u.ambient.w;
    if (u.hemi_sky.w >= 0.0) {
        let t = normal.y * 0.5 + 0.5;
        let hemi = mix(u.hemi_ground.rgb, u.hemi_sky.rgb, t) * u.hemi_sky.w;
        color += albedo * hemi;
    }

    // Directional + shadow.
    let shadow = shadow_factor(input.world_pos);
    color += shade(albedo, normal, view_dir, normalize(u.dir_dir.xyz),
                   u.dir_color.rgb * u.dir_dir.w * shadow);

    // Point lights.
    let point_count = i32(u.counts.x);
    for (var i = 0; i < 8; i++) {
        if (i >= point_count) { break; }
        let to_light = u.point_pos[i].xyz - input.world_pos;
        let dist = length(to_light);
        var attenuation = 1.0 / max(dist * dist, 0.01);
        let range = u.point_params[i].x;
        if (range > 0.0) {
            let f = clamp(1.0 - dist / range, 0.0, 1.0);
            attenuation *= f * f;
        }
        color += shade(albedo, normal, view_dir, to_light / max(dist, 1e-4),
                       u.point_color[i].rgb * u.point_color[i].w * attenuation);
    }

    // Spot lights.
    let spot_count = i32(u.counts.y);
    for (var i = 0; i < 8; i++) {
        if (i >= spot_count) { break; }
        let to_light = u.spot_pos[i].xyz - input.world_pos;
        let dist = length(to_light);
        let light_dir = to_light / max(dist, 1e-4);
        let cos_angle = dot(-light_dir, normalize(u.spot_dir[i].xyz));
        let cone = smoothstep(u.spot_params[i].z, u.spot_params[i].y, cos_angle);
        var attenuation = cone / max(dist * dist, 0.01);
        let range = u.spot_params[i].x;
        if (range > 0.0) {
            let f = clamp(1.0 - dist / range, 0.0, 1.0);
            attenuation *= f * f;
        }
        color += shade(albedo, normal, view_dir, light_dir,
                       u.spot_color[i].rgb * u.spot_color[i].w * attenuation);
    }

    color += u.emissive.rgb;

    // Fog.
    if (u.fog_params.x >= 0.0) {
        let dist = length(u.camera_pos.xyz - input.world_pos);
        var fog_factor = 0.0;
        if (u.fog_params.x < 0.5) {
            fog_factor = clamp((dist - u.fog_params.y) / max(u.fog_params.z - u.fog_params.y, 1e-4), 0.0, 1.0);
        } else {
            fog_factor = 1.0 - exp(-u.fog_params.w * dist);
        }
        color = mix(color, u.fog_color.rgb, clamp(fog_factor, 0.0, 1.0));
    }

    return vec4<f32>(color, albedo4.a);
}

"#;

const SHADOW_SHADER: &str = r#"
struct ShadowUniforms {
    light_mvp: mat4x4<f32>,
};
@group(0) @binding(0) var<uniform> u: ShadowUniforms;
struct VertexInput {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) color: vec4<f32>,
    @location(4) inst_col0: vec4<f32>,
    @location(5) inst_col1: vec4<f32>,
    @location(6) inst_col2: vec4<f32>,
    @location(7) inst_col3: vec4<f32>,
    @location(8) inst_color: vec4<f32>,
};
@vertex
fn vs_main(input: VertexInput) -> @builtin(position) vec4<f32> {
    let inst = mat4x4<f32>(input.inst_col0, input.inst_col1, input.inst_col2, input.inst_col3);
    return u.light_mvp * (inst * vec4<f32>(input.position, 1.0));
}
"#;

const POST_SHADER: &str = r#"
struct PostUniforms {
    params: vec4<f32>,   // exposure, saturation, contrast, vignette
    lift: vec4<f32>,
    gamma: vec4<f32>,
    gain: vec4<f32>,
    bloom: vec4<f32>,    // intensity, tone_mapping (0/1/2), bloom_enabled, motion_blur
    texel: vec4<f32>,    // 1/width, 1/height, blur dir x, blur dir y
    bright: vec4<f32>,   // threshold, radius, mode, depth_of_field
};
@group(0) @binding(0) var<uniform> u: PostUniforms;
@group(0) @binding(1) var hdr_texture: texture_2d<f32>;
@group(0) @binding(2) var hdr_sampler: sampler;
@group(0) @binding(3) var bloom_texture: texture_2d<f32>;

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@vertex
fn vs_main(@builtin(vertex_index) index: u32) -> VertexOutput {
    var out: VertexOutput;
    let x = f32(i32(index & 1u) * 4 - 1);
    let y = f32(i32(index >> 1u) * 4 - 1);
    out.clip_position = vec4<f32>(x, y, 0.0, 1.0);
    out.uv = vec2<f32>((x + 1.0) * 0.5, 1.0 - (y + 1.0) * 0.5);
    return out;
}

fn aces(x: vec3<f32>) -> vec3<f32> {
    return clamp((x * (2.51 * x + 0.03)) / (x * (2.43 * x + 0.59) + 0.14),
                 vec3<f32>(0.0), vec3<f32>(1.0));
}

@fragment
fn fs_bright(input: VertexOutput) -> @location(0) vec4<f32> {
    let c = textureSample(hdr_texture, hdr_sampler, input.uv).rgb;
    let lum = dot(c, vec3<f32>(0.2126, 0.7152, 0.0722));
    let soft = smoothstep(u.bright.x, u.bright.x + 0.5, lum);
    return vec4<f32>(c * soft, 1.0);
}

@fragment
fn fs_copy(input: VertexOutput) -> @location(0) vec4<f32> {
    return textureSample(hdr_texture, hdr_sampler, input.uv);
}

@fragment
fn fs_blur(input: VertexOutput) -> @location(0) vec4<f32> {
    let dir = u.texel.zw * u.texel.xy * u.bright.y;
    var sum = textureSample(hdr_texture, hdr_sampler, input.uv).rgb * 0.227;
    sum += textureSample(hdr_texture, hdr_sampler, input.uv + dir).rgb * 0.194;
    sum += textureSample(hdr_texture, hdr_sampler, input.uv - dir).rgb * 0.194;
    sum += textureSample(hdr_texture, hdr_sampler, input.uv + dir * 2.0).rgb * 0.121;
    sum += textureSample(hdr_texture, hdr_sampler, input.uv - dir * 2.0).rgb * 0.121;
    sum += textureSample(hdr_texture, hdr_sampler, input.uv + dir * 3.0).rgb * 0.054;
    sum += textureSample(hdr_texture, hdr_sampler, input.uv - dir * 3.0).rgb * 0.054;
    sum += textureSample(hdr_texture, hdr_sampler, input.uv + dir * 4.0).rgb * 0.016;
    sum += textureSample(hdr_texture, hdr_sampler, input.uv - dir * 4.0).rgb * 0.016;
    return vec4<f32>(sum, 1.0);
}

@fragment
fn fs_post(input: VertexOutput) -> @location(0) vec4<f32> {
    var color = textureSample(hdr_texture, hdr_sampler, input.uv).rgb;
    // Motion blur approximation (RM-1225 partial): directional
    // smear taps; deterministic, no temporal accumulation.
    if (u.bloom.w > 0.001) {
        let dir = vec2<f32>(u.bloom.w * 0.01, 0.0);
        var smear = color;
        smear += textureSample(hdr_texture, hdr_sampler, input.uv - dir).rgb;
        smear += textureSample(hdr_texture, hdr_sampler, input.uv - dir * 2.0).rgb;
        smear += textureSample(hdr_texture, hdr_sampler, input.uv - dir * 3.0).rgb;
        color = mix(color, smear * 0.25, clamp(u.bloom.w, 0.0, 1.0));
    }
    // Depth-of-field approximation (RM-1225 partial): mix
    // toward the blurred buffer by amount (not depth-based).
    if (u.bright.w > 0.001) {
        let blurred = textureSample(bloom_texture, hdr_sampler, input.uv).rgb;
        color = mix(color, blurred, clamp(u.bright.w, 0.0, 1.0) * 0.85);
    }
    if (u.bloom.z > 0.5) {
        color += textureSample(bloom_texture, hdr_sampler, input.uv).rgb * u.bloom.x;
    }
    color *= u.params.x;
    if (u.bloom.y > 1.5) {
        color = color / (vec3<f32>(1.0) + color);
    } else if (u.bloom.y > 0.5) {
        color = aces(color);
    }
    // Lift / gamma / gain.
    color = pow(max(color * u.gain.rgb + u.lift.rgb, vec3<f32>(0.0)),
                vec3<f32>(1.0) / u.gamma.rgb);
    // Contrast around mid-grey, then saturation.
    color = (color - vec3<f32>(0.5)) * u.params.z + vec3<f32>(0.5);
    let lum = dot(color, vec3<f32>(0.2126, 0.7152, 0.0722));
    color = mix(vec3<f32>(lum), color, u.params.y);
    // Vignette.
    let centered = input.uv - vec2<f32>(0.5);
    let vig = 1.0 - u.params.w * dot(centered, centered) * 2.0;
    color *= clamp(vig, 0.0, 1.0);
    return vec4<f32>(clamp(color, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0);
}
"#;

pub struct AdvancedPipelines {
    scene_layout: wgpu::BindGroupLayout,
    shadow_layout: wgpu::BindGroupLayout,
    post_layout: wgpu::BindGroupLayout,
    shadow_pipeline: wgpu::RenderPipeline,
    post_sampler: wgpu::Sampler,
    shadow_sampler: wgpu::Sampler,
    /// Scene pipelines keyed by (samples, transparent,
    /// double_sided, premultiplied).
    scene_pipelines: std::collections::HashMap<(u32, bool, bool, bool), wgpu::RenderPipeline>,
    bright_pipeline: wgpu::RenderPipeline,
    copy_pipeline: wgpu::RenderPipeline,
    blur_pipeline: wgpu::RenderPipeline,
    post_pipeline: wgpu::RenderPipeline,
}

fn vertex_layout() -> wgpu::VertexBufferLayout<'static> {
    wgpu::VertexBufferLayout {
        array_stride: 48,
        step_mode: wgpu::VertexStepMode::Vertex,
        attributes: &[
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
        ],
    }
}

fn instance_layout() -> wgpu::VertexBufferLayout<'static> {
    wgpu::VertexBufferLayout {
        array_stride: 80,
        step_mode: wgpu::VertexStepMode::Instance,
        attributes: &[
            wgpu::VertexAttribute {
                format: wgpu::VertexFormat::Float32x4,
                offset: 0,
                shader_location: 4,
            },
            wgpu::VertexAttribute {
                format: wgpu::VertexFormat::Float32x4,
                offset: 16,
                shader_location: 5,
            },
            wgpu::VertexAttribute {
                format: wgpu::VertexFormat::Float32x4,
                offset: 32,
                shader_location: 6,
            },
            wgpu::VertexAttribute {
                format: wgpu::VertexFormat::Float32x4,
                offset: 48,
                shader_location: 7,
            },
            wgpu::VertexAttribute {
                format: wgpu::VertexFormat::Float32x4,
                offset: 64,
                shader_location: 8,
            },
        ],
    }
}

/// Instance buffer bytes for a draw item (identity/white single
/// instance for regular draws).
fn instance_bytes(item: &DrawItem) -> Vec<u8> {
    let mut out = Vec::new();
    if item.instances.is_empty() {
        for v in Mat4::identity().0.iter().chain([1.0f32; 4].iter()) {
            out.extend_from_slice(&v.to_le_bytes());
        }
    } else {
        for instance in &item.instances {
            for v in instance.model.0.iter().chain(instance.color.iter()) {
                out.extend_from_slice(&v.to_le_bytes());
            }
        }
    }
    out
}

impl AdvancedPipelines {
    fn new(device: &wgpu::Device) -> AdvancedPipelines {
        let scene_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("rustmotion advanced scene shader"),
            source: wgpu::ShaderSource::Wgsl(SCENE_SHADER.into()),
        });
        let shadow_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("rustmotion shadow shader"),
            source: wgpu::ShaderSource::Wgsl(SHADOW_SHADER.into()),
        });
        let post_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("rustmotion post shader"),
            source: wgpu::ShaderSource::Wgsl(POST_SHADER.into()),
        });

        let scene_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("advanced scene layout"),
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
                wgpu::BindGroupLayoutEntry {
                    binding: 3,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Depth,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 4,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Comparison),
                    count: None,
                },
            ],
        });
        let shadow_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("shadow layout"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let post_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("post layout"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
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
                wgpu::BindGroupLayoutEntry {
                    binding: 3,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
            ],
        });

        let shadow_pipeline_layout =
            device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("shadow pipeline layout"),
                bind_group_layouts: &[Some(&shadow_layout)],
                immediate_size: 0,
            });
        let shadow_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            cache: None,
            label: Some("shadow pipeline"),
            layout: Some(&shadow_pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shadow_shader,
                entry_point: Some("vs_main"),
                buffers: &[Some(vertex_layout()), Some(instance_layout())],
                compilation_options: Default::default(),
            },
            fragment: None,
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: Some(wgpu::Face::Front),
                ..Default::default()
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: DEPTH_FORMAT,
                depth_write_enabled: Some(true),
                depth_compare: Some(wgpu::CompareFunction::Less),
                stencil: Default::default(),
                bias: wgpu::DepthBiasState {
                    constant: 2,
                    slope_scale: 1.0,
                    clamp: 0.0,
                },
            }),
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
        });

        let post_pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("post pipeline layout"),
            bind_group_layouts: &[Some(&post_layout)],
            immediate_size: 0,
        });
        let make_post = |label: &str, entry: &str, format: wgpu::TextureFormat| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                cache: None,
                label: Some(label),
                layout: Some(&post_pipeline_layout),
                vertex: wgpu::VertexState {
                    module: &post_shader,
                    entry_point: Some("vs_main"),
                    buffers: &[],
                    compilation_options: Default::default(),
                },
                fragment: Some(wgpu::FragmentState {
                    module: &post_shader,
                    entry_point: Some(entry),
                    targets: &[Some(wgpu::ColorTargetState {
                        format,
                        blend: None,
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                    compilation_options: Default::default(),
                }),
                primitive: wgpu::PrimitiveState::default(),
                depth_stencil: None,
                multisample: wgpu::MultisampleState::default(),
                multiview_mask: None,
            })
        };
        let bright_pipeline = make_post("bloom bright", "fs_bright", HDR_FORMAT);
        let copy_pipeline = make_post("dof source copy", "fs_copy", HDR_FORMAT);
        let blur_pipeline = make_post("bloom blur", "fs_blur", HDR_FORMAT);
        let post_pipeline = make_post("post composite", "fs_post", OUT_FORMAT);

        // Scene pipelines are created lazily per sample count;
        // keep the shader alive via pipeline creation here for
        // the common 1-sample opaque case.
        let mut scene_pipelines = std::collections::HashMap::new();
        for samples in [1u32, 2, 4] {
            for transparent in [false, true] {
                for double_sided in [false, true] {
                    for premultiplied in [false, true] {
                        let layout =
                            device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                                label: Some("advanced scene pipeline layout"),
                                bind_group_layouts: &[Some(&scene_layout)],
                                immediate_size: 0,
                            });
                        let pipeline =
                            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                                cache: None,
                                label: Some("advanced scene pipeline"),
                                layout: Some(&layout),
                                vertex: wgpu::VertexState {
                                    module: &scene_shader,
                                    entry_point: Some("vs_main"),
                                    buffers: &[Some(vertex_layout()), Some(instance_layout())],
                                    compilation_options: Default::default(),
                                },
                                fragment: Some(wgpu::FragmentState {
                                    module: &scene_shader,
                                    entry_point: Some("fs_main"),
                                    targets: &[Some(wgpu::ColorTargetState {
                                        format: HDR_FORMAT,
                                        blend: if transparent && premultiplied {
                                            Some(wgpu::BlendState {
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
                                            })
                                        } else if transparent {
                                            Some(wgpu::BlendState::ALPHA_BLENDING)
                                        } else {
                                            None
                                        },
                                        write_mask: wgpu::ColorWrites::ALL,
                                    })],
                                    compilation_options: Default::default(),
                                }),
                                primitive: wgpu::PrimitiveState {
                                    topology: wgpu::PrimitiveTopology::TriangleList,
                                    front_face: wgpu::FrontFace::Ccw,
                                    cull_mode: if double_sided {
                                        None
                                    } else {
                                        Some(wgpu::Face::Back)
                                    },
                                    ..Default::default()
                                },
                                depth_stencil: Some(wgpu::DepthStencilState {
                                    format: DEPTH_FORMAT,
                                    depth_write_enabled: Some(!transparent),
                                    depth_compare: Some(wgpu::CompareFunction::Less),
                                    stencil: Default::default(),
                                    bias: Default::default(),
                                }),
                                multisample: wgpu::MultisampleState {
                                    count: samples,
                                    mask: !0,
                                    alpha_to_coverage_enabled: false,
                                },
                                multiview_mask: None,
                            });
                        scene_pipelines.insert(
                            (samples, transparent, double_sided, premultiplied),
                            pipeline,
                        );
                    }
                }
            }
        }

        let post_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("post sampler"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let shadow_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("shadow comparison sampler"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            compare: Some(wgpu::CompareFunction::LessEqual),
            ..Default::default()
        });

        AdvancedPipelines {
            scene_layout,
            shadow_layout,
            post_layout,
            shadow_pipeline,
            post_sampler,
            shadow_sampler,
            scene_pipelines,
            bright_pipeline,
            copy_pipeline,
            blur_pipeline,
            post_pipeline,
        }
    }
}

fn pack_f32s(values: &[f32]) -> Vec<u8> {
    let mut out = Vec::with_capacity(values.len() * 4);
    for v in values {
        out.extend_from_slice(&v.to_le_bytes());
    }
    out
}

fn vertex_bytes(vertices: &[Vertex]) -> Vec<u8> {
    let mut out = Vec::with_capacity(vertices.len() * 48);
    for vertex in vertices {
        vertex.write_bytes(&mut out);
    }
    out
}

fn index_bytes(indices: &[u32]) -> Vec<u8> {
    let mut out = Vec::with_capacity(indices.len() * 4);
    for index in indices {
        out.extend_from_slice(&index.to_le_bytes());
    }
    out
}

pub fn render_advanced(
    renderer: &Renderer,
    project: &Project,
    assets: &LoadedAssets,
    lights: &Lights,
    frame: u64,
    width: u32,
    height: u32,
) -> Result<RenderedFrame, RenderError> {
    let device = &renderer.device;
    let look = project.look;
    let profile = look.render_profile;
    let scale = profile.resolution_scale();
    let inner_w = ((width as f32 * scale).round() as u32).max(1);
    let inner_h = ((height as f32 * scale).round() as u32).max(1);
    // Limit-aware MSAA/shadow fallback (RM-1213, RM-1228):
    // requested samples cap at the tier/adapter maximum with a
    // named diagnostic note, never a validation crash.
    let effective = resolve_limits(
        inner_w,
        inner_h,
        look.effective_msaa_samples(),
        profile.shadow_map_size(),
        BackendTier::Native,
        &renderer.capability_report().limits,
    );
    let samples = effective.msaa_samples;
    // Resolution fallback actually applies: inner targets use
    // the limit-resolved size; composite upscales to output.
    let inner_w = effective.width;
    let inner_h = effective.height;
    let mut diagnostics = GraphDiagnostics {
        notes: effective.notes.clone(),
        ..Default::default()
    };

    {
        let mut slot = renderer.advanced_pipelines.borrow_mut();
        if slot.is_none() {
            *slot = Some(AdvancedPipelines::new(device));
        }
    }
    let pipelines = renderer.advanced_pipelines.borrow();
    let pipelines = pipelines.as_ref().expect("advanced pipelines initialized");

    let mut items = renderer.prepare_items_pub(project, assets, frame)?;
    let camera = project.evaluated_camera(frame);
    let aspect = inner_w as f32 / inner_h as f32;
    let view = Mat4::look_at(camera.position, camera.look_at, Vec3::new(0.0, 1.0, 0.0));
    let projection = camera_projection(&camera, aspect);
    let view_projection = projection * view;

    // Culling (RM-1218): frustum + distance (layer/visibility
    // already applied during preparation). Characters keep a
    // generous radius so skinned bounds never clip.
    {
        let frustum = Frustum::from_view_projection(view_projection.0);
        let candidates: Vec<CullCandidate> = items
            .iter()
            .map(|item| CullCandidate {
                name: item.name.clone(),
                center: item.centroid,
                radius: item.radius.max(0.5),
                visible: true,
                render_enabled: true,
                layer_active: true,
            })
            .collect();
        let report = cull_candidates(
            &candidates,
            &frustum,
            camera.position,
            look.culling_distance,
        );
        for reason in report.culled.values() {
            *diagnostics.culled.entry(reason.clone()).or_insert(0) += 1;
        }
        if !report.culled.is_empty() {
            let culled_names: std::collections::HashSet<&str> =
                report.culled.keys().map(|n| n.as_str()).collect();
            // Names may repeat (character primitives); cull by
            // candidate index instead: recompute kept indices.
            let mut kept = Vec::new();
            for (item, candidate) in items.into_iter().zip(candidates.iter()) {
                let reason = if look.culling_distance > 0.0
                    && (candidate.center - camera.position).length() - candidate.radius
                        > look.culling_distance
                {
                    Some("distance")
                } else if !frustum.sphere_visible(candidate.center, candidate.radius) {
                    Some("frustum")
                } else {
                    None
                };
                let _ = culled_names;
                if reason.is_none() {
                    kept.push(item);
                }
            }
            items = kept;
        }
    }
    // Transparency diagnostics (RM-1224).
    {
        let transparent: Vec<CullCandidate> = items
            .iter()
            .filter(|item| item.transparent)
            .map(|item| CullCandidate {
                name: item.name.clone(),
                center: item.centroid,
                radius: item.radius,
                visible: true,
                render_enabled: true,
                layer_active: true,
            })
            .collect();
        diagnostics
            .notes
            .extend(transparency_diagnostics(&transparent));
    }
    // Stable sorting (RM-1219): opaque, alpha-tested,
    // transparent back-to-front, overlay last.
    {
        let sort_items: Vec<SortItem> = items
            .iter()
            .enumerate()
            .map(|(index, item)| SortItem {
                index,
                class: item.class,
                distance2: dist2(item.centroid, camera.position),
            })
            .collect();
        let order = stable_sort(&sort_items);
        let mut slots: Vec<Option<DrawItem>> = items.into_iter().map(Some).collect();
        items = order
            .into_iter()
            .map(|index| slots[index].take().expect("sort index"))
            .collect();
    }

    // Bounded command encoding (RM-1206): declared graph bound
    // enforced before encoding; exceeding it is a typed error,
    // never an unbounded submission.
    if items.len() > 100_000 {
        return Err(RenderError::Contract(
            rm_core::render_graph::ContractError {
                code: "render_graph_draw_bound_exceeded",
                message: format!(
                    "scene pass would encode {} draw calls, bound is 100000; instance or merge geometry",
                    items.len()
                ),
            },
        ));
    }
    // Directional shadow cascades (RM-1223): atlas of
    // `cascades` maps side by side, extents growing per cascade.
    // One cascade reproduces the legacy single map exactly.
    let directional = lights.directional.as_ref();
    let shadow_enabled = directional.is_some_and(|d| d.cast_shadow);
    let shadow_size = effective.shadow_map_size;
    let cascades = look.shadow_cascades.clamp(1, 4);
    let cascade_extent_factors: [f32; 4] = if cascades == 1 {
        [1.0, 1.0, 1.0, 1.0]
    } else {
        [0.35, 0.7, 1.4, 2.8]
    };
    let light_vps: [Mat4; 4] = match directional {
        Some(light) => {
            let dir = normalize(light.direction);
            let center = camera.look_at;
            let up = if dir.y.abs() > 0.95 {
                Vec3::new(0.0, 0.0, 1.0)
            } else {
                Vec3::new(0.0, 1.0, 0.0)
            };
            let mut vps = [Mat4::identity(); 4];
            for (cascade, vp) in vps.iter_mut().enumerate() {
                let e = light.shadow_extent * cascade_extent_factors[cascade];
                let eye = Vec3::new(
                    center.x + dir.x * e * 2.0,
                    center.y + dir.y * e * 2.0,
                    center.z + dir.z * e * 2.0,
                );
                *vp =
                    Mat4::orthographic(-e, e, -e, e, 0.1, e * 4.0) * Mat4::look_at(eye, center, up);
            }
            vps
        }
        None => [Mat4::identity(); 4],
    };
    // Distance splits matching cascade extents.
    let base_extent = directional.map(|d| d.shadow_extent).unwrap_or(8.0);
    let cascade_splits = [
        base_extent * cascade_extent_factors[0] * 1.5,
        base_extent * cascade_extent_factors[1] * 1.5,
        base_extent * cascade_extent_factors[2] * 1.5,
        f32::MAX,
    ];
    let shadow_texture = renderer.cached_target(
        shadow_size * cascades,
        shadow_size,
        DEPTH_FORMAT,
        10,
        1,
        wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
    );
    let shadow_view = shadow_texture.create_view(&wgpu::TextureViewDescriptor::default());

    // HDR scene target (+ MSAA resolve target for film profile).
    let hdr = renderer.cached_target(
        inner_w,
        inner_h,
        HDR_FORMAT,
        11,
        1,
        wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
    );
    let hdr_view = hdr.create_view(&wgpu::TextureViewDescriptor::default());
    let msaa = if samples > 1 {
        Some(renderer.cached_target(
            inner_w,
            inner_h,
            HDR_FORMAT,
            12,
            samples,
            wgpu::TextureUsages::RENDER_ATTACHMENT,
        ))
    } else {
        None
    };
    let depth = renderer.cached_target(
        inner_w,
        inner_h,
        DEPTH_FORMAT,
        13,
        samples,
        wgpu::TextureUsages::RENDER_ATTACHMENT,
    );
    let depth_view = depth.create_view(&wgpu::TextureViewDescriptor::default());

    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("rustmotion advanced encoder"),
    });
    let mut used_buffers: Vec<wgpu::Buffer> = Vec::new();

    // Shadow passes (one per cascade, atlas viewports).
    let shadow_start = Instant::now();
    let mut shadow_draws = 0u32;
    if shadow_enabled {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("shadow pass"),
            color_attachments: &[],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &shadow_view,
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
        pass.set_pipeline(&pipelines.shadow_pipeline);
        for cascade in 0..cascades {
            pass.set_viewport(
                (cascade * shadow_size) as f32,
                0.0,
                shadow_size as f32,
                shadow_size as f32,
                0.0,
                1.0,
            );
            pass.set_scissor_rect(cascade * shadow_size, 0, shadow_size, shadow_size);
            for item in &items {
                if !item.cast_shadow || item.transparent || item.indices.is_empty() {
                    continue;
                }
                shadow_draws += 1;
                let mvp = light_vps[cascade as usize] * item.model;
                let uniform = renderer.pooled_buffer(
                    wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                    &pack_f32s(&mvp.0),
                );
                let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some("shadow bind group"),
                    layout: &pipelines.shadow_layout,
                    entries: &[wgpu::BindGroupEntry {
                        binding: 0,
                        resource: uniform.as_entire_binding(),
                    }],
                });
                let vb = renderer.pooled_buffer(
                    wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                    &vertex_bytes(&item.vertices),
                );
                let ib = renderer.pooled_buffer(
                    wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
                    &index_bytes(&item.indices),
                );
                let inst = renderer.pooled_buffer(
                    wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                    &instance_bytes(item),
                );
                pass.set_bind_group(0, &bind_group, &[]);
                pass.set_vertex_buffer(0, vb.slice(..));
                pass.set_vertex_buffer(1, inst.slice(..));
                pass.set_index_buffer(ib.slice(..), wgpu::IndexFormat::Uint32);
                pass.draw_indexed(0..item.indices.len() as u32, 0, 0..item.instance_count());
                used_buffers.push(uniform);
                used_buffers.push(vb);
                used_buffers.push(ib);
                used_buffers.push(inst);
            }
        }
    }
    if shadow_enabled {
        diagnostics.timings.push(PassTiming {
            pass: format!("shadow_cascades_x{cascades}"),
            kind: PassKind::Shadow,
            draw_calls: shadow_draws,
            encode_ms: shadow_start.elapsed().as_secs_f64() * 1000.0,
        });
    }

    // Scene pass into HDR.
    let scene_start = Instant::now();
    let mut scene_draws = 0u32;
    {
        let bg = project.background;
        let (color_view, resolve_view) = match &msaa {
            Some(msaa_texture) => (
                msaa_texture.create_view(&wgpu::TextureViewDescriptor::default()),
                Some(hdr_view.clone()),
            ),
            None => (hdr_view.clone(), None),
        };
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("advanced scene pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                depth_slice: None,
                view: &color_view,
                resolve_target: resolve_view.as_ref(),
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
            let pipeline = pipelines
                .scene_pipelines
                .get(&(
                    samples,
                    item.transparent,
                    item.double_sided,
                    item.premultiplied,
                ))
                .expect("scene pipeline variant");
            pass.set_pipeline(pipeline);
            let uniforms = pack_uniforms(&PackUniforms {
                project,
                lights,
                item,
                view_projection,
                light_vps,
                cascade_splits,
                cascades,
                shadow_enabled,
                shadow_size,
                camera_pos: camera.position,
            });
            let uniform = renderer.pooled_buffer(
                wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                &uniforms,
            );
            let texture_view = renderer.texture_view_pub(assets, &item.texture_key);
            let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("advanced scene bind group"),
                layout: &pipelines.scene_layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: uniform.as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::TextureView(&texture_view),
                    },
                    wgpu::BindGroupEntry {
                        binding: 2,
                        resource: wgpu::BindingResource::Sampler(&renderer.sampler),
                    },
                    wgpu::BindGroupEntry {
                        binding: 3,
                        resource: wgpu::BindingResource::TextureView(&shadow_view),
                    },
                    wgpu::BindGroupEntry {
                        binding: 4,
                        resource: wgpu::BindingResource::Sampler(&pipelines.shadow_sampler),
                    },
                ],
            });
            let vb = renderer.pooled_buffer(
                wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                &vertex_bytes(&item.vertices),
            );
            let ib = renderer.pooled_buffer(
                wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
                &index_bytes(&item.indices),
            );
            let inst = renderer.pooled_buffer(
                wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                &instance_bytes(item),
            );
            pass.set_bind_group(0, &bind_group, &[]);
            pass.set_vertex_buffer(0, vb.slice(..));
            pass.set_vertex_buffer(1, inst.slice(..));
            pass.set_index_buffer(ib.slice(..), wgpu::IndexFormat::Uint32);
            pass.draw_indexed(0..item.indices.len() as u32, 0, 0..item.instance_count());
            scene_draws += 1;
            used_buffers.push(uniform);
            used_buffers.push(vb);
            used_buffers.push(ib);
            used_buffers.push(inst);
        }
    }
    diagnostics.timings.push(PassTiming {
        pass: "scene".into(),
        kind: PassKind::Opaque,
        draw_calls: scene_draws,
        encode_ms: scene_start.elapsed().as_secs_f64() * 1000.0,
    });
    diagnostics.total_draw_calls = shadow_draws + scene_draws;
    diagnostics.instances_drawn = items.iter().map(|i| i.instance_count()).sum();

    // Bloom: bright + separable blur ping-pong at half res.
    // DOF reuses the blur chain with a plain copy source.
    let bloom_on = look.bloom.enabled && profile.post_enabled();
    let dof_on = look.depth_of_field > 0.0 && profile.post_enabled();
    let blur_on = bloom_on || dof_on;
    let half_w = (inner_w / 2).max(1);
    let half_h = (inner_h / 2).max(1);
    let bloom_a = renderer.cached_target(
        half_w,
        half_h,
        HDR_FORMAT,
        14,
        1,
        wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
    );
    let bloom_b = renderer.cached_target(
        half_w,
        half_h,
        HDR_FORMAT,
        15,
        1,
        wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
    );
    let bloom_a_view = bloom_a.create_view(&wgpu::TextureViewDescriptor::default());
    let bloom_b_view = bloom_b.create_view(&wgpu::TextureViewDescriptor::default());

    let post_on = profile.post_enabled();
    let post_uniform = |texel: [f32; 4]| -> Vec<u8> {
        // Preview profile bypasses grading/tone mapping/bloom
        // (post pass still converts HDR to sRGB + upscales).
        let (exposure, saturation, contrast, vignette) = if post_on {
            (look.exposure, look.saturation, look.contrast, look.vignette)
        } else {
            (1.0, 1.0, 1.0, 0.0)
        };
        let (lift, gamma, gain) = if post_on {
            (look.lift, look.gamma, look.gain)
        } else {
            (Vec3::ZERO, Vec3::ONE, Vec3::ONE)
        };
        pack_f32s(&[
            exposure,
            saturation,
            contrast,
            vignette,
            lift.x,
            lift.y,
            lift.z,
            0.0,
            gamma.x,
            gamma.y,
            gamma.z,
            0.0,
            gain.x,
            gain.y,
            gain.z,
            0.0,
            look.bloom.intensity,
            match if post_on {
                look.tone_mapping
            } else {
                ToneMapping::None
            } {
                ToneMapping::None => 0.0,
                ToneMapping::Aces => 1.0,
                ToneMapping::Reinhard => 2.0,
            },
            if bloom_on { 1.0 } else { 0.0 },
            if post_on { look.motion_blur } else { 0.0 },
            texel[0],
            texel[1],
            texel[2],
            texel[3],
            look.bloom.threshold,
            look.bloom.radius,
            0.0,
            if post_on { look.depth_of_field } else { 0.0 },
        ])
    };
    let post_bind =
        |uniform: &wgpu::Buffer, input: &wgpu::TextureView, bloom: &wgpu::TextureView| {
            device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("post bind group"),
                layout: &pipelines.post_layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: uniform.as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::TextureView(input),
                    },
                    wgpu::BindGroupEntry {
                        binding: 2,
                        resource: wgpu::BindingResource::Sampler(&pipelines.post_sampler),
                    },
                    wgpu::BindGroupEntry {
                        binding: 3,
                        resource: wgpu::BindingResource::TextureView(bloom),
                    },
                ],
            })
        };
    let fullscreen = |encoder: &mut wgpu::CommandEncoder,
                      pipeline: &wgpu::RenderPipeline,
                      bind_group: &wgpu::BindGroup,
                      target: &wgpu::TextureView| {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("post pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                depth_slice: None,
                view: target,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_pipeline(pipeline);
        pass.set_bind_group(0, bind_group, &[]);
        pass.draw(0..3, 0..1);
    };

    if blur_on {
        let texel = [1.0 / half_w as f32, 1.0 / half_h as f32, 0.0, 0.0];
        let uniform = renderer.pooled_buffer(
            wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            &post_uniform(texel),
        );
        let bind = post_bind(&uniform, &hdr_view, &bloom_b_view);
        fullscreen(
            &mut encoder,
            if bloom_on {
                &pipelines.bright_pipeline
            } else {
                &pipelines.copy_pipeline
            },
            &bind,
            &bloom_a_view,
        );
        used_buffers.push(uniform);
        // Two blur iterations (H+V each), ping-pong A<->B, end in A.
        for _ in 0..2 {
            for (dir, input, output) in [
                ([1.0, 0.0], &bloom_a_view, &bloom_b_view),
                ([0.0, 1.0], &bloom_b_view, &bloom_a_view),
            ] {
                let texel = [1.0 / half_w as f32, 1.0 / half_h as f32, dir[0], dir[1]];
                let uniform = renderer.pooled_buffer(
                    wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                    &post_uniform(texel),
                );
                // Bloom binding is unused by the blur shader; bind HDR
                // so the output texture is never also a resource.
                let bind = post_bind(&uniform, input, &hdr_view);
                fullscreen(&mut encoder, &pipelines.blur_pipeline, &bind, output);
                used_buffers.push(uniform);
            }
        }
    }

    // Post composite to sRGB output at full requested size.
    let out = renderer.cached_target(
        width,
        height,
        OUT_FORMAT,
        16,
        1,
        wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
    );
    let out_view = out.create_view(&wgpu::TextureViewDescriptor::default());
    {
        let uniform = renderer.pooled_buffer(
            wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            &post_uniform([1.0 / width as f32, 1.0 / height as f32, 0.0, 0.0]),
        );
        let bind = post_bind(&uniform, &hdr_view, &bloom_a_view);
        fullscreen(&mut encoder, &pipelines.post_pipeline, &bind, &out_view);
        used_buffers.push(uniform);
    }

    // Readback.
    let padded_row = padded_row_bytes(width);
    let readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("advanced readback"),
        size: (padded_row * height) as u64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            texture: &out,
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
    renderer.queue.submit(Some(encoder.finish()));
    for buffer in used_buffers {
        renderer.return_buffer(buffer);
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
    let mapped = slice
        .get_mapped_range()
        .map_err(|e| RenderError::Readback(e.to_string()))?;
    let rgba = strip_padding(&mapped, width, height, padded_row);
    drop(mapped);
    readback.unmap();

    *renderer.diagnostics.borrow_mut() = diagnostics;
    Ok(RenderedFrame {
        width,
        height,
        rgba,
    })
}

struct PackUniforms<'a> {
    project: &'a Project,
    lights: &'a Lights,
    item: &'a DrawItem,
    view_projection: Mat4,
    light_vps: [Mat4; 4],
    cascade_splits: [f32; 4],
    cascades: u32,
    shadow_enabled: bool,
    shadow_size: u32,
    camera_pos: Vec3,
}

fn pack_uniforms(args: &PackUniforms<'_>) -> Vec<u8> {
    let PackUniforms {
        project,
        lights,
        item,
        view_projection,
        light_vps,
        cascade_splits,
        cascades,
        shadow_enabled,
        shadow_size,
        camera_pos,
    } = *args;
    let look = project.look;
    let mut v: Vec<f32> = Vec::with_capacity(376);
    let mvp = view_projection * item.model;
    v.extend_from_slice(&mvp.0);
    v.extend_from_slice(&item.model.0);
    for vp in &light_vps {
        v.extend_from_slice(&vp.0);
    }
    v.extend_from_slice(&cascade_splits);
    v.extend_from_slice(&item.base_color);
    v.extend_from_slice(&[
        item.emissive[0],
        item.emissive[1],
        item.emissive[2],
        item.metallic,
    ]);
    v.extend_from_slice(&[
        item.roughness,
        item.alpha_cutoff,
        if item.receive_shadow { 1.0 } else { 0.0 },
        if look.pbr_enabled { 1.0 } else { 0.0 },
    ]);
    v.extend_from_slice(&[camera_pos.x, camera_pos.y, camera_pos.z, 1.0]);
    let (dir, dir_color, dir_intensity, shadow_bias) = match &lights.directional {
        Some(light) => (
            normalize(light.direction),
            light.color,
            light.intensity,
            light.shadow_bias,
        ),
        None => (
            Vec3::new(0.0, 1.0, 0.0),
            rm_core::Color::default(),
            0.0,
            0.0005,
        ),
    };
    v.extend_from_slice(&[dir.x, dir.y, dir.z, dir_intensity]);
    v.extend_from_slice(&[dir_color.r, dir_color.g, dir_color.b, dir_color.a]);
    let ambient = &lights.ambient;
    v.extend_from_slice(&[
        ambient.color.r,
        ambient.color.g,
        ambient.color.b,
        ambient.intensity,
    ]);
    match &lights.hemisphere {
        Some(hemi) => {
            v.extend_from_slice(&[
                hemi.sky_color.r,
                hemi.sky_color.g,
                hemi.sky_color.b,
                hemi.intensity,
            ]);
            v.extend_from_slice(&[
                hemi.ground_color.r,
                hemi.ground_color.g,
                hemi.ground_color.b,
                1.0,
            ]);
        }
        None => {
            v.extend_from_slice(&[0.0, 0.0, 0.0, -1.0]);
            v.extend_from_slice(&[0.0, 0.0, 0.0, 1.0]);
        }
    }
    match &look.fog {
        Some(fog) => {
            v.extend_from_slice(&[fog.color.r, fog.color.g, fog.color.b, fog.color.a]);
            v.extend_from_slice(&[
                match fog.mode {
                    FogMode::Linear => 0.0,
                    FogMode::Exponential => 1.0,
                },
                fog.near,
                fog.far,
                fog.density,
            ]);
        }
        None => {
            v.extend_from_slice(&[0.0, 0.0, 0.0, 1.0]);
            v.extend_from_slice(&[-1.0, 0.0, 1.0, 0.0]);
        }
    }
    v.extend_from_slice(&[
        if shadow_enabled { 1.0 } else { 0.0 },
        shadow_bias,
        // Texel in atlas UV space (atlas width = size*cascades).
        1.0 / (shadow_size * cascades) as f32,
        cascades as f32,
    ]);
    let point_count = lights.point.len().min(MAX_POINT);
    let spot_count = lights.spot.len().min(MAX_SPOT);
    v.extend_from_slice(&[point_count as f32, spot_count as f32, 0.0, 0.0]);
    for i in 0..MAX_POINT {
        match lights.point.get(i) {
            Some(light) => {
                v.extend_from_slice(&[light.position.x, light.position.y, light.position.z, 1.0])
            }
            None => v.extend_from_slice(&[0.0; 4]),
        }
    }
    for i in 0..MAX_POINT {
        match lights.point.get(i) {
            Some(light) => {
                v.extend_from_slice(&[light.color.r, light.color.g, light.color.b, light.intensity])
            }
            None => v.extend_from_slice(&[0.0; 4]),
        }
    }
    for i in 0..MAX_POINT {
        match lights.point.get(i) {
            Some(light) => v.extend_from_slice(&[light.range, 0.0, 0.0, 0.0]),
            None => v.extend_from_slice(&[0.0; 4]),
        }
    }
    for i in 0..MAX_SPOT {
        match lights.spot.get(i) {
            Some(light) => {
                v.extend_from_slice(&[light.position.x, light.position.y, light.position.z, 1.0])
            }
            None => v.extend_from_slice(&[0.0; 4]),
        }
    }
    for i in 0..MAX_SPOT {
        match lights.spot.get(i) {
            Some(light) => {
                let d = normalize(light.direction);
                v.extend_from_slice(&[d.x, d.y, d.z, 0.0]);
            }
            None => v.extend_from_slice(&[0.0; 4]),
        }
    }
    for i in 0..MAX_SPOT {
        match lights.spot.get(i) {
            Some(light) => {
                v.extend_from_slice(&[light.color.r, light.color.g, light.color.b, light.intensity])
            }
            None => v.extend_from_slice(&[0.0; 4]),
        }
    }
    for i in 0..MAX_SPOT {
        match lights.spot.get(i) {
            Some(light) => v.extend_from_slice(&[
                light.range,
                light.inner_cone_degrees.to_radians().cos(),
                light.outer_cone_degrees.to_radians().cos(),
                0.0,
            ]),
            None => v.extend_from_slice(&[0.0; 4]),
        }
    }
    debug_assert_eq!(v.len(), 376);
    pack_f32s(&v)
}
