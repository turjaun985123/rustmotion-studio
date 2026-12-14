//! Advanced render path (Wave 3 + Wave 10 + Wave 11): HDR scene
//! pass with PBR metallic-roughness shading, clearcoat, sheen,
//! anisotropy, transmission/refraction, subsurface and
//! iridescence lobes, texture slots (base/metallic-roughness/
//! normal/occlusion/emissive) with UV transforms, image-based
//! lighting (prefiltered equirect environment + SH irradiance),
//! directional shadow cascades with PCF/PCSS soft filtering,
//! point/spot/area/hemisphere lights, fog, alpha-blend
//! transparency sorted back-to-front, MRT G-buffer (normals +
//! roughness) and velocity outputs, then a post chain (SSAO,
//! SSR, velocity motion blur, depth-based DOF, bloom quality
//! tiers, auto-exposure metering, exposure/tone mapping with
//! white point, lift/gamma/gain + temperature/tint grading,
//! .cube LUT, vignette/grain/chromatic aberration/distortion)
//! into the sRGB output. Debug views and pass outputs render
//! through the same engine.
//!
//! The legacy path in `lib.rs` is untouched and still serves
//! projects whose look/materials request no advanced feature,
//! so golden frames for pre-Wave-3 projects stay byte-identical.
//! Deterministic and frame-exact: every input is a pure
//! function of the frame (velocity uses the previous frame's
//! evaluated transforms; auto-exposure meters the same frame's
//! HDR buffer; grain is seeded). No temporal accumulation.

use std::sync::mpsc;

use std::time::Instant;

use rm_core::materials::{kelvin_to_rgb, resolve_post_stack, PostEffectKind};
use rm_core::render_graph::{
    cull_candidates, stable_sort, transparency_diagnostics, CullCandidate, Frustum,
    GraphDiagnostics, PassKind, PassTiming, SortItem,
};
use rm_core::{Color, DebugView, Lights, Project, Vec3};

use crate::frame_timing::{elapsed_ms, finish_report, CpuPhaseTimings, GpuPassTimer};
use crate::geometry::Vertex;
use crate::math::Mat4;
use crate::{
    camera_projection, dist2, empty_slots, f16_to_f32, resolve_limits, BackendTier, DrawItem,
    LoadedAssets, RenderError, RenderedFrame, Renderer,
};

const HDR_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
const OUT_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;
const DEPTH_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;

const SCENE_SHADER: &str = r#"
struct Uniforms {
    mvp: mat4x4<f32>,
    model: mat4x4<f32>,
    prev_mvp: mat4x4<f32>,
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
    shadow_params: vec4<f32>, // enabled, bias, texel, cascade count
    shadow_quality: vec4<f32>,// pcf radius, softness, normal bias, contact strength
    counts: vec4<f32>,        // point, spot, area, env mip levels
    point_pos: array<vec4<f32>, 8>,
    point_color: array<vec4<f32>, 8>,
    point_params: array<vec4<f32>, 8>,
    spot_pos: array<vec4<f32>, 8>,
    spot_dir: array<vec4<f32>, 8>,
    spot_color: array<vec4<f32>, 8>,
    spot_params: array<vec4<f32>, 8>,
    area_pos: array<vec4<f32>, 4>,
    area_dir: array<vec4<f32>, 4>,    // xyz travel, w width
    area_right: array<vec4<f32>, 4>,  // xyz right, w height
    area_up: array<vec4<f32>, 4>,
    area_color: array<vec4<f32>, 4>,
    area_params: array<vec4<f32>, 4>, // range, 0, 0, 0
    mat_a: vec4<f32>,  // clearcoat, clearcoat_roughness, sheen, anisotropy
    mat_b: vec4<f32>,  // transmission, ior, thickness, subsurface
    mat_c: vec4<f32>,  // iridescence, normal_scale, ao_strength, emissive_intensity
    sheen_color: vec4<f32>,
    subsurface_color: vec4<f32>,
    attenuation_color: vec4<f32>,
    uv_a: array<vec4<f32>, 5>, // offset xy, tiling xy per slot
    uv_b: array<vec4<f32>, 5>, // cos, sin, present, anisotropy_rotation(rad, slot0)
    env_params: vec4<f32>,     // intensity, rotation rad, irradiance strength, mode
    sh: array<vec4<f32>, 9>,
    debug_params: vec4<f32>,   // mode, object_id, camera far, frame
    bg_right: vec4<f32>,       // xyz camera right, w tan(fov/2)*aspect
    bg_up: vec4<f32>,          // xyz camera up, w tan(fov/2)
    bg_forward: vec4<f32>,     // xyz camera forward, w show background
};

@group(0) @binding(0) var<uniform> u: Uniforms;
@group(0) @binding(1) var base_texture: texture_2d<f32>;
@group(0) @binding(2) var base_sampler: sampler;
@group(0) @binding(3) var shadow_map: texture_depth_2d;
@group(0) @binding(4) var shadow_sampler: sampler_comparison;
@group(0) @binding(5) var normal_texture: texture_2d<f32>;
@group(0) @binding(6) var normal_sampler: sampler;
@group(0) @binding(7) var mr_texture: texture_2d<f32>;
@group(0) @binding(8) var mr_sampler: sampler;
@group(0) @binding(9) var ao_texture: texture_2d<f32>;
@group(0) @binding(10) var ao_sampler: sampler;
@group(0) @binding(11) var emissive_texture: texture_2d<f32>;
@group(0) @binding(12) var emissive_sampler: sampler;
@group(0) @binding(13) var env_texture: texture_2d<f32>;
@group(0) @binding(14) var env_sampler: sampler;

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

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) world_normal: vec3<f32>,
    @location(1) uv: vec2<f32>,
    @location(2) color: vec4<f32>,
    @location(3) world_pos: vec3<f32>,
    @location(4) prev_clip: vec4<f32>,
};

@vertex
fn vs_main(input: VertexInput) -> VertexOutput {
    var out: VertexOutput;
    let inst = mat4x4<f32>(input.inst_col0, input.inst_col1, input.inst_col2, input.inst_col3);
    let model = u.model * inst;
    out.clip_position = u.mvp * (inst * vec4<f32>(input.position, 1.0));
    out.prev_clip = u.prev_mvp * (inst * vec4<f32>(input.position, 1.0));
    let world = model * vec4<f32>(input.position, 1.0);
    out.world_pos = world.xyz;
    out.world_normal = (model * vec4<f32>(input.normal, 0.0)).xyz;
    out.uv = input.uv;
    out.color = input.color * input.inst_color;
    return out;
}

@vertex
fn vs_background(@builtin(vertex_index) index: u32) -> VertexOutput {
    var out: VertexOutput;
    let x = f32(i32(index & 1u) * 4 - 1);
    let y = f32(i32(index >> 1u) * 4 - 1);
    out.clip_position = vec4<f32>(x, y, 1.0, 1.0);
    out.prev_clip = out.clip_position;
    out.world_normal = vec3<f32>(0.0, 1.0, 0.0);
    out.uv = vec2<f32>((x + 1.0) * 0.5, 1.0 - (y + 1.0) * 0.5);
    out.color = vec4<f32>(1.0);
    // Ray direction stored in world_pos for the background pass.
    let ndc = vec2<f32>(x, y);
    out.world_pos = normalize(
        u.bg_forward.xyz
        + u.bg_right.xyz * ndc.x * u.bg_right.w
        + u.bg_up.xyz * ndc.y * u.bg_up.w
    );
    return out;
}

fn slot_uv(slot: i32, uv: vec2<f32>) -> vec2<f32> {
    let a = u.uv_a[slot];
    let b = u.uv_b[slot];
    let centered = uv - vec2<f32>(0.5);
    let rotated = vec2<f32>(
        centered.x * b.x - centered.y * b.y,
        centered.x * b.y + centered.y * b.x
    );
    return rotated * a.zw + vec2<f32>(0.5) + a.xy;
}

fn env_uv(dir: vec3<f32>) -> vec2<f32> {
    let c = cos(u.env_params.y);
    let s = sin(u.env_params.y);
    let rotated = vec3<f32>(dir.x * c + dir.z * s, dir.y, -dir.x * s + dir.z * c);
    let phi = atan2(rotated.x, rotated.z);
    let theta = acos(clamp(rotated.y, -1.0, 1.0));
    return vec2<f32>(phi / 6.2831853 + 0.5, theta / 3.14159265);
}

fn sample_env(dir: vec3<f32>, roughness: f32) -> vec3<f32> {
    // Mode 1 = map + SH; mode 2 = SH only (probe), no map sample.
    if (u.env_params.w < 0.5 || u.env_params.w > 1.5) {
        return vec3<f32>(0.0);
    }
    let levels = max(u.counts.w, 1.0);
    let mip = clamp(roughness, 0.0, 1.0) * (levels - 1.0);
    return textureSampleLevel(env_texture, env_sampler, env_uv(normalize(dir)), mip).rgb
        * u.env_params.x;
}

fn sh_basis(dir: vec3<f32>) -> array<f32, 9> {
    let x = dir.x;
    let y = dir.y;
    let z = dir.z;
    return array<f32, 9>(
        0.282095,
        0.488603 * y,
        0.488603 * z,
        0.488603 * x,
        1.092548 * x * y,
        1.092548 * y * z,
        0.315392 * (3.0 * z * z - 1.0),
        1.092548 * x * z,
        0.546274 * (x * x - y * y)
    );
}

fn eval_irradiance(normal: vec3<f32>) -> vec3<f32> {
    if (u.env_params.w < 0.5) {
        return vec3<f32>(0.0);
    }
    // Rotate the normal into environment space.
    let c = cos(u.env_params.y);
    let s = sin(u.env_params.y);
    let dir = vec3<f32>(normal.x * c + normal.z * s, normal.y, -normal.x * s + normal.z * c);
    let basis = sh_basis(dir);
    let band = array<f32, 9>(3.14159265, 2.0943951, 2.0943951, 2.0943951,
        0.78539816, 0.78539816, 0.78539816, 0.78539816, 0.78539816);
    var out = vec3<f32>(0.0);
    for (var i = 0; i < 9; i++) {
        out += u.sh[i].rgb * basis[i] * band[i];
    }
    return max(out, vec3<f32>(0.0)) * u.env_params.x * u.env_params.z / 3.14159265;
}

fn shadow_factor(world_pos: vec3<f32>, normal: vec3<f32>) -> f32 {
    if (u.shadow_params.x < 0.5 || u.params.z < 0.5) {
        return 1.0;
    }
    let biased_pos = world_pos + normal * u.shadow_quality.z;
    let cascade_count = i32(u.shadow_params.w);
    let dist = length(u.camera_pos.xyz - world_pos);
    var cascade = 0;
    if (cascade_count > 1 && dist > u.cascade_splits.x) { cascade = 1; }
    if (cascade_count > 2 && dist > u.cascade_splits.y) { cascade = 2; }
    if (cascade_count > 3 && dist > u.cascade_splits.z) { cascade = 3; }
    let shadow_pos = u.light_vp[cascade] * vec4<f32>(biased_pos, 1.0);
    let proj = shadow_pos.xyz / shadow_pos.w;
    var uv = vec2<f32>(proj.x * 0.5 + 0.5, 0.5 - proj.y * 0.5);
    if (uv.x < 0.0 || uv.x > 1.0 || uv.y < 0.0 || uv.y > 1.0 || proj.z > 1.0) {
        return 1.0;
    }
    uv.x = (uv.x + f32(cascade)) / f32(cascade_count);
    let depth = proj.z - u.shadow_params.y;
    // PCSS-lite (RM-1277/RM-1278): blocker depth scales the
    // filter radius so contact shadows stay hard and distant
    // shadows soften. softness 0 = fixed PCF (legacy 3x3).
    var radius_scale = 1.0;
    if (u.shadow_quality.y > 0.001) {
        let dims = vec2<f32>(textureDimensions(shadow_map));
        let center = vec2<i32>(uv * dims);
        let blocker = textureLoad(shadow_map, center, 0);
        let penumbra = clamp((depth - blocker) * u.shadow_quality.y * 120.0, 0.0, 2.0);
        radius_scale = 1.0 + penumbra;
    }
    let radius = i32(u.shadow_quality.x);
    var sum = 0.0;
    var taps = 0.0;
    for (var dy = -3; dy <= 3; dy++) {
        for (var dx = -3; dx <= 3; dx++) {
            if (abs(dx) > radius || abs(dy) > radius) { continue; }
            let offset = vec2<f32>(f32(dx), f32(dy)) * u.shadow_params.z * radius_scale;
            sum += textureSampleCompare(shadow_map, shadow_sampler, uv + offset, depth);
            taps += 1.0;
        }
    }
    return sum / max(taps, 1.0);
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

// Per-fragment material state resolved in fs_main and read by
// shade() through globals (WGSL has no closures).
var<private> g_albedo: vec3<f32>;
var<private> g_metallic: f32;
var<private> g_roughness: f32;
var<private> g_tangent: vec3<f32>;

// One light contribution. `radiance` already includes color,
// intensity, attenuation and shadow.
fn shade(normal: vec3<f32>, view_dir: vec3<f32>,
         light_dir: vec3<f32>, radiance: vec3<f32>) -> vec3<f32> {
    let n_dot_l_raw = dot(normal, light_dir);
    let n_dot_l = max(n_dot_l_raw, 0.0);
    if (u.params.w < 0.5) {
        // Legacy diffuse inside the advanced pass.
        return g_albedo * radiance * n_dot_l;
    }
    let roughness = clamp(g_roughness, 0.04, 1.0);
    let half_dir = normalize(light_dir + view_dir);
    let n_dot_v = max(dot(normal, view_dir), 0.0);
    let n_dot_h = max(dot(normal, half_dir), 0.0);
    let v_dot_h = max(dot(view_dir, half_dir), 0.0);
    var f0 = mix(vec3<f32>(0.04), g_albedo, g_metallic);
    // Iridescence (RM-1265): deterministic thin-film hue shift
    // of the specular tint by view angle.
    if (u.mat_c.x > 0.001) {
        let film = 0.5 + 0.5 * cos(6.2831853 * (
            vec3<f32>(0.0, 0.33, 0.67) + (1.0 - n_dot_v) * 1.5 + roughness * 0.5
        ));
        f0 = mix(f0, film * 0.5 + vec3<f32>(0.25), u.mat_c.x);
    }
    let fresnel = fresnel_schlick(v_dot_h, f0);
    // Anisotropy (RM-1262): stretch the highlight along the
    // tangent by narrowing roughness for half-vectors aligned
    // with it (documented approximation of anisotropic GGX).
    var rough_eff = roughness;
    if (u.mat_a.w > 0.001) {
        let alignment = abs(dot(half_dir, g_tangent));
        rough_eff = clamp(roughness * mix(1.0, 0.35, u.mat_a.w * alignment), 0.04, 1.0);
    }
    let specular = distribution_ggx(n_dot_h, rough_eff)
        * geometry_smith(n_dot_v, max(n_dot_l, 1e-4), rough_eff)
        * fresnel
        / max(4.0 * n_dot_v * max(n_dot_l, 1e-4), 1e-4);
    let kd = (vec3<f32>(1.0) - fresnel) * (1.0 - g_metallic);
    // Subsurface wrap (RM-1264): diffuse wraps around the
    // terminator, plus a back-scatter term when the light is
    // behind the surface.
    var diffuse_factor = n_dot_l;
    var sss = vec3<f32>(0.0);
    if (u.mat_b.w > 0.001) {
        let wrap = u.mat_b.w * 0.5;
        let wrapped = clamp((n_dot_l_raw + wrap) / (1.0 + wrap), 0.0, 1.0);
        diffuse_factor = mix(n_dot_l, wrapped * wrapped, u.mat_b.w);
        let back = pow(clamp(dot(view_dir, -light_dir), 0.0, 1.0), 3.0);
        sss = u.subsurface_color.rgb * back * u.mat_b.w * 0.6;
    }
    var result = (kd * g_albedo / 3.14159265 * diffuse_factor
        + specular * n_dot_l
        + sss * diffuse_factor) * radiance;
    // Clearcoat (RM-1260): second GGX lobe, F0 = 0.04.
    if (u.mat_a.x > 0.001 && n_dot_l > 0.0) {
        let cc_rough = clamp(u.mat_a.y, 0.04, 1.0);
        let cc_fresnel = fresnel_schlick(v_dot_h, vec3<f32>(0.04));
        let cc_spec = distribution_ggx(n_dot_h, cc_rough)
            * geometry_smith(n_dot_v, n_dot_l, cc_rough)
            * cc_fresnel
            / max(4.0 * n_dot_v * n_dot_l, 1e-4);
        result += cc_spec * radiance * n_dot_l * u.mat_a.x;
    }
    // Sheen (RM-1261): retroreflective fabric lobe, strongest
    // at grazing half-angles.
    if (u.mat_a.z > 0.001 && n_dot_l > 0.0) {
        let sheen_term = pow(clamp(1.0 - n_dot_h, 0.0, 1.0), 2.0)
            * (1.0 - roughness * 0.5);
        result += u.sheen_color.rgb * sheen_term * u.mat_a.z
            * radiance * n_dot_l;
    }
    return result;
}

struct FragmentOutput {
    @location(0) color: vec4<f32>,
    @location(1) gbuffer: vec4<f32>,  // normal xyz, roughness
    @location(2) velocity: vec4<f32>, // velocity xy (uv), object id, alpha
};

fn object_id_color(id: f32) -> vec3<f32> {
    var h = u32(id) * 2654435761u;
    h ^= h >> 13u;
    let r = f32(h & 255u) / 255.0;
    let g = f32((h >> 8u) & 255u) / 255.0;
    let b = f32((h >> 16u) & 255u) / 255.0;
    return vec3<f32>(r, g, b);
}

@fragment
fn fs_background(input: VertexOutput) -> FragmentOutput {
    var out: FragmentOutput;
    let dir = normalize(input.world_pos);
    var color = sample_env(dir, 0.0);
    if (u.debug_params.x > 11.5 && u.debug_params.x < 12.5) {
        color = sample_env(dir, 0.35);
    }
    out.color = vec4<f32>(color, 1.0);
    out.gbuffer = vec4<f32>(dir, 1.0);
    out.velocity = vec4<f32>(0.0, 0.0, 0.0, 1.0);
    return out;
}

@fragment
fn fs_main(input: VertexOutput, @builtin(front_facing) front: bool) -> FragmentOutput {
    let texel = textureSample(base_texture, base_sampler, slot_uv(0, input.uv));
    let albedo4 = u.base_color * texel * input.color;
    if (u.params.y >= 0.0 && albedo4.a < u.params.y) {
        discard;
    }
    // Metallic-roughness map (G=roughness, B=metallic).
    var metallic = u.emissive.w;
    var roughness = u.params.x;
    if (u.uv_b[1].z > 0.5) {
        let mr = textureSample(mr_texture, mr_sampler, slot_uv(1, input.uv));
        roughness = roughness * mr.g;
        metallic = metallic * mr.b;
    }
    g_albedo = albedo4.rgb;
    g_metallic = metallic;
    g_roughness = roughness;

    var normal = normalize(input.world_normal);
    if (!front) {
        normal = -normal;
    }
    // Tangent frame from screen-space derivatives (tangent
    // fallback, RM-1258): no authored tangents required.
    let dpos_dx = dpdx(input.world_pos);
    let dpos_dy = dpdy(input.world_pos);
    let duvdx = dpdx(input.uv);
    let duvdy = dpdy(input.uv);
    var tangent = normalize(dpos_dx * duvdy.y - dpos_dy * duvdx.y + vec3<f32>(1e-6));
    if (length(tangent) < 0.5 || any(tangent != tangent)) {
        tangent = normalize(cross(vec3<f32>(0.0, 1.0, 0.0), normal) + vec3<f32>(1e-6));
    }
    tangent = normalize(tangent - normal * dot(normal, tangent));
    // Anisotropy rotation in tangent space.
    let aniso_rot = u.uv_b[0].w;
    if (abs(aniso_rot) > 0.001) {
        let bitangent0 = cross(normal, tangent);
        tangent = normalize(tangent * cos(aniso_rot) + bitangent0 * sin(aniso_rot));
    }
    g_tangent = tangent;
    if (u.uv_b[2].z > 0.5) {
        let sampled = textureSample(normal_texture, normal_sampler, slot_uv(2, input.uv)).rgb;
        var tangent_normal = sampled * 2.0 - vec3<f32>(1.0);
        tangent_normal = vec3<f32>(
            tangent_normal.xy * u.mat_c.y,
            max(tangent_normal.z, 0.01)
        );
        let bitangent = cross(normal, tangent);
        normal = normalize(
            tangent * tangent_normal.x
            + bitangent * tangent_normal.y
            + normal * tangent_normal.z
        );
        if (!front) {
            normal = -normal;
        }
    }
    let view_dir = normalize(u.camera_pos.xyz - input.world_pos);
    let n_dot_v = max(dot(normal, view_dir), 0.0);

    // Ambient occlusion map (RM-1259) scales indirect light.
    var ao = 1.0;
    if (u.uv_b[3].z > 0.5) {
        let ao_texel = textureSample(ao_texture, ao_sampler, slot_uv(3, input.uv)).r;
        ao = mix(1.0, ao_texel, u.mat_c.z);
    }

    // Indirect: ambient + hemisphere + IBL irradiance/SH.
    var color = g_albedo * u.ambient.rgb * u.ambient.w * ao;
    if (u.hemi_sky.w >= 0.0) {
        let t = normal.y * 0.5 + 0.5;
        let hemi = mix(u.hemi_ground.rgb, u.hemi_sky.rgb, t) * u.hemi_sky.w;
        color += g_albedo * hemi * ao;
    }
    if (u.params.w > 0.5) {
        // Diffuse IBL (SH irradiance) + specular IBL
        // (prefiltered environment, roughness mip).
        let irradiance = eval_irradiance(normal);
        color += g_albedo * irradiance * (1.0 - metallic) * ao;
        let reflect_dir = reflect(-view_dir, normal);
        var f0 = mix(vec3<f32>(0.04), g_albedo, metallic);
        if (u.mat_c.x > 0.001) {
            let film = 0.5 + 0.5 * cos(6.2831853 * (
                vec3<f32>(0.0, 0.33, 0.67) + (1.0 - n_dot_v) * 1.5 + roughness * 0.5
            ));
            f0 = mix(f0, film * 0.5 + vec3<f32>(0.25), u.mat_c.x);
        }
        let f_rough = f0 + (max(vec3<f32>(1.0 - roughness), f0) - f0)
            * pow(clamp(1.0 - n_dot_v, 0.0, 1.0), 5.0);
        color += sample_env(reflect_dir, roughness) * f_rough * ao;
        if (u.mat_a.x > 0.001) {
            let cc_f = fresnel_schlick(n_dot_v, vec3<f32>(0.04));
            color += sample_env(reflect_dir, clamp(u.mat_a.y, 0.04, 1.0))
                * cc_f * u.mat_a.x;
        }
        if (u.mat_a.z > 0.001) {
            color += u.sheen_color.rgb * u.mat_a.z * irradiance
                * pow(clamp(1.0 - n_dot_v, 0.0, 1.0), 2.0) * ao;
        }
    }

    var direct = vec3<f32>(0.0);
    // Directional + shadow.
    let shadow = shadow_factor(input.world_pos, normal);
    direct += shade(normal, view_dir, normalize(u.dir_dir.xyz),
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
        direct += shade(normal, view_dir, to_light / max(dist, 1e-4),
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
        direct += shade(normal, view_dir, light_dir,
                        u.spot_color[i].rgb * u.spot_color[i].w * attenuation);
    }

    // Area lights (RM-1272): closest point on the rectangle,
    // facing falloff, inverse-square. Documented approximation
    // (not LTC); soft shadows via PCSS/SSAO.
    let area_count = i32(u.counts.z);
    for (var i = 0; i < 4; i++) {
        if (i >= area_count) { break; }
        let center = u.area_pos[i].xyz;
        let travel = normalize(u.area_dir[i].xyz);
        let right = normalize(u.area_right[i].xyz);
        let up = normalize(u.area_up[i].xyz);
        let rel = input.world_pos - center;
        let local_x = clamp(dot(rel, right), -u.area_dir[i].w * 0.5, u.area_dir[i].w * 0.5);
        let local_y = clamp(dot(rel, up), -u.area_right[i].w * 0.5, u.area_right[i].w * 0.5);
        let closest = center + right * local_x + up * local_y;
        let to_light = closest - input.world_pos;
        let dist = length(to_light);
        let light_dir = to_light / max(dist, 1e-4);
        let facing = clamp(dot(-travel, -light_dir), 0.0, 1.0);
        var attenuation = facing / max(dist * dist, 0.01);
        // Area extent softens falloff: larger rect, slower decay.
        let area_size = u.area_dir[i].w * u.area_right[i].w;
        attenuation *= 1.0 + area_size * 0.15;
        let range = u.area_params[i].x;
        if (range > 0.0) {
            let f = clamp(1.0 - dist / range, 0.0, 1.0);
            attenuation *= f * f;
        }
        direct += shade(normal, view_dir, light_dir,
                        u.area_color[i].rgb * u.area_color[i].w * attenuation);
    }
    color += direct;

    // Transmission/refraction (RM-1263): refract the view ray
    // through the surface and sample the prefiltered
    // environment, attenuated by thickness/tint; Fresnel mixes
    // reflection. Scene-behind refraction is approximated by
    // the environment + alpha blending (documented).
    var out_alpha = albedo4.a;
    if (u.mat_b.x > 0.001 && u.params.w > 0.5) {
        let eta = 1.0 / max(u.mat_b.y, 1.0);
        let refract_dir = refract(-view_dir, normal, eta);
        let transmitted = sample_env(refract_dir, roughness)
            * u.attenuation_color.rgb
            * mix(vec3<f32>(1.0), g_albedo, 0.35)
            * exp(-u.mat_b.z * 0.35);
        let fresnel = fresnel_schlick(n_dot_v, vec3<f32>(0.04)).r;
        let glass = mix(transmitted, color, clamp(fresnel * 1.6, 0.0, 1.0));
        color = mix(color, glass, u.mat_b.x);
        out_alpha = mix(out_alpha, max(out_alpha, 0.35), u.mat_b.x * 0.5);
    }

    // Emissive (+ emissive map).
    var emissive = u.emissive.rgb;
    if (u.uv_b[4].z > 0.5) {
        let emissive_texel = textureSample(
            emissive_texture, emissive_sampler, slot_uv(4, input.uv)).rgb;
        let tint = select(vec3<f32>(1.0), emissive, length(emissive) > 0.001);
        emissive = emissive_texel * tint;
    }
    color += emissive * u.mat_c.w;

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

    // Velocity (uv units) from previous-frame clip position.
    let ndc = input.clip_position.xy / input.clip_position.w;
    let prev_ndc = input.prev_clip.xy / max(input.prev_clip.w, 1e-6);
    let uv_now = vec2<f32>(ndc.x * 0.5 + 0.5, 0.5 - ndc.y * 0.5);
    let uv_prev = vec2<f32>(prev_ndc.x * 0.5 + 0.5, 0.5 - prev_ndc.y * 0.5);
    let velocity = uv_now - uv_prev;

    // Debug views (RM-1295) / pass outputs (RM-1291).
    let mode = u.debug_params.x;
    if (mode > 0.5) {
        var debug = color;
        if (mode < 1.5) {
            debug = normal * 0.5 + vec3<f32>(0.5);
        } else if (mode < 2.5) {
            debug = vec3<f32>(fract(input.uv.x), fract(input.uv.y), 0.0);
        } else if (mode < 3.5) {
            debug = g_albedo;
        } else if (mode < 4.5) {
            debug = vec3<f32>(metallic);
        } else if (mode < 5.5) {
            debug = vec3<f32>(roughness);
        } else if (mode < 6.5) {
            debug = direct;
        } else if (mode < 7.5) {
            debug = vec3<f32>(shadow);
        } else if (mode < 8.5) {
            let dist = length(u.camera_pos.xyz - input.world_pos);
            debug = vec3<f32>(clamp(dist / max(u.debug_params.z, 0.01), 0.0, 1.0));
        } else if (mode < 9.5) {
            debug = vec3<f32>(out_alpha);
        } else if (mode < 10.5) {
            debug = object_id_color(u.debug_params.y);
        } else if (mode < 11.5) {
            debug = vec3<f32>(velocity * 8.0 + vec2<f32>(0.5), 0.5);
        } else {
            debug = sample_env(reflect(-view_dir, normal), roughness);
        }
        color = debug;
        out_alpha = 1.0;
    }

    var out: FragmentOutput;
    out.color = vec4<f32>(color, out_alpha);
    out.gbuffer = vec4<f32>(normal, roughness);
    out.velocity = vec4<f32>(velocity, u.debug_params.y, out_alpha);
    return out;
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
    bloom: vec4<f32>,    // intensity, tone_mapping (0/1/2), bloom_enabled, motion_legacy
    texel: vec4<f32>,    // 1/width, 1/height, blur dir x, blur dir y
    bright: vec4<f32>,   // threshold, radius, dof_enabled, dof_legacy_amount
    grade: vec4<f32>,    // temperature, tint, white_point, highlight_rolloff
    dof_params: vec4<f32>, // focus, aperture, max_blur, near
    cam_params: vec4<f32>, // far, proj00, proj11, aspect
    ssao: vec4<f32>,     // radius, intensity, samples, bias (intensity 0 = off)
    ssr: vec4<f32>,      // intensity, max_distance, steps, fallback (0 env, 1 none)
    lens: vec4<f32>,     // grain amount, grain seed, chromatic aberration, distortion
    misc: vec4<f32>,     // frame, debug_on, contact_strength, lut_intensity
    stage_order: vec4<f32>,  // color stage codes: 0 grading, 1 lut, 2 lens, -1 end
    stage_order2: vec4<f32>,
    motion: vec4<f32>,   // velocity blur enabled, shutter scale, samples, ssr roughness gate
    view: mat4x4<f32>,
    env_fallback: vec4<f32>,
};
@group(0) @binding(0) var<uniform> u: PostUniforms;
@group(0) @binding(1) var hdr_texture: texture_2d<f32>;
@group(0) @binding(2) var hdr_sampler: sampler;
@group(0) @binding(3) var bloom_texture: texture_2d<f32>;
@group(0) @binding(4) var depth_texture: texture_depth_2d;
@group(0) @binding(5) var gbuffer_texture: texture_2d<f32>;
@group(0) @binding(6) var velocity_texture: texture_2d<f32>;
@group(0) @binding(7) var dof_texture: texture_2d<f32>;
@group(0) @binding(8) var lut_texture: texture_3d<f32>;
@group(0) @binding(9) var lut_sampler: sampler;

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

fn linear_depth(uv: vec2<f32>) -> f32 {
    let dims = vec2<f32>(textureDimensions(depth_texture));
    let coord = vec2<i32>(clamp(uv, vec2<f32>(0.0), vec2<f32>(0.9999)) * dims);
    let d = textureLoad(depth_texture, coord, 0);
    let near = u.dof_params.w;
    let far = u.cam_params.x;
    return (far * near) / max(far - d * (far - near), 1e-6);
}

fn view_position(uv: vec2<f32>, depth: f32) -> vec3<f32> {
    let ndc = vec2<f32>(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0);
    return vec3<f32>(
        ndc.x * depth / u.cam_params.y,
        ndc.y * depth / u.cam_params.z,
        -depth
    );
}

fn hash12(p: vec2<f32>) -> f32 {
    var h = fract(sin(dot(p, vec2<f32>(127.1, 311.7))) * 43758.5453);
    return h;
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
    let dir = u.texel.zw; // precomputed uv step (radius / target size)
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

fn apply_grading(color_in: vec3<f32>) -> vec3<f32> {
    var color = color_in * u.params.x;
    // Tone mapping with white point + highlight rolloff.
    if (u.bloom.y > 1.5) {
        if (u.grade.z > 0.0) {
            let w2 = u.grade.z * u.grade.z;
            color = (color * (vec3<f32>(1.0) + color / w2)) / (vec3<f32>(1.0) + color);
        } else {
            color = color / (vec3<f32>(1.0) + color);
        }
    } else if (u.bloom.y > 0.5) {
        if (u.grade.z > 0.0) {
            color = aces(color * 2.51 / u.grade.z);
        } else {
            color = aces(color);
        }
    }
    if (u.grade.w > 0.001) {
        let t = clamp((color - vec3<f32>(0.8)) / 0.2, vec3<f32>(0.0), vec3<f32>(1.0));
        let shoulder = vec3<f32>(0.8) + 0.2 * (vec3<f32>(1.0)
            - pow(vec3<f32>(1.0) - t, vec3<f32>(1.0 + u.grade.w)));
        color = select(color, shoulder, color > vec3<f32>(0.8));
    }
    // Lift / gamma / gain.
    color = pow(max(color * u.gain.rgb + u.lift.rgb, vec3<f32>(0.0)),
                vec3<f32>(1.0) / u.gamma.rgb);
    // Temperature / tint.
    let temp = vec3<f32>(
        1.0 + 0.12 * u.grade.x,
        1.0 + 0.03 * u.grade.x + 0.08 * u.grade.y,
        1.0 - 0.12 * u.grade.x
    );
    color = color * temp;
    // Contrast around mid-grey, then saturation.
    color = (color - vec3<f32>(0.5)) * u.params.z + vec3<f32>(0.5);
    let lum = dot(color, vec3<f32>(0.2126, 0.7152, 0.0722));
    color = mix(vec3<f32>(lum), color, u.params.y);
    return color;
}

fn apply_lut(color: vec3<f32>) -> vec3<f32> {
    if (u.misc.w <= 0.001) {
        return color;
    }
    let lut_color = textureSample(lut_texture, lut_sampler, clamp(color, vec3<f32>(0.0), vec3<f32>(1.0))).rgb;
    return mix(color, lut_color, clamp(u.misc.w, 0.0, 1.0));
}

fn apply_lens(color_in: vec3<f32>, uv: vec2<f32>) -> vec3<f32> {
    var color = color_in;
    // Vignette.
    let centered = uv - vec2<f32>(0.5);
    let vig = 1.0 - u.params.w * dot(centered, centered) * 2.0;
    color *= clamp(vig, 0.0, 1.0);
    // Seeded grain (deterministic per frame).
    if (u.lens.x > 0.001) {
        let seed = vec2<f32>(u.lens.y, u.misc.x);
        let grain = hash12(uv * vec2<f32>(1920.0, 1080.0) + seed) - 0.5;
        color += vec3<f32>(grain * u.lens.x * 0.35);
    }
    return color;
}

@fragment
fn fs_post(input: VertexOutput) -> @location(0) vec4<f32> {
    // Debug views bypass post (scene shader already encoded).
    if (u.misc.y > 0.5) {
        let c = textureSample(hdr_texture, hdr_sampler, input.uv);
        return vec4<f32>(clamp(c.rgb, vec3<f32>(0.0), vec3<f32>(1.0)), c.a);
    }
    // Lens distortion remaps the sampling uv (documented:
    // applied at fetch time, before the color-stage stack).
    var uv = input.uv;
    if (abs(u.lens.w) > 0.0001) {
        let centered = uv - vec2<f32>(0.5);
        let r2 = dot(centered, centered);
        uv = vec2<f32>(0.5) + centered * (1.0 + u.lens.w * r2 * 2.0);
    }
    var color: vec3<f32>;
    if (u.lens.z > 0.001) {
        // Chromatic aberration: radial channel offsets.
        let centered = uv - vec2<f32>(0.5);
        let offset = centered * u.lens.z * 0.02;
        color = vec3<f32>(
            textureSample(hdr_texture, hdr_sampler, uv + offset).r,
            textureSample(hdr_texture, hdr_sampler, uv).g,
            textureSample(hdr_texture, hdr_sampler, uv - offset).b
        );
    } else {
        color = textureSample(hdr_texture, hdr_sampler, uv).rgb;
    }

    // Velocity motion blur (RM-1286): gather along the
    // per-pixel velocity; legacy directional smear otherwise.
    if (u.motion.x > 0.5) {
        let velocity = textureSample(velocity_texture, hdr_sampler, uv).xy
            * u.motion.y;
        let samples = i32(u.motion.z);
        var accum = color;
        var count = 1.0;
        for (var i = 1; i < 16; i++) {
            if (i >= samples) { break; }
            let t = f32(i) / f32(samples) - 0.5;
            accum += textureSample(hdr_texture, hdr_sampler, uv + velocity * t).rgb;
            count += 1.0;
        }
        color = accum / count;
    } else if (u.bloom.w > 0.001) {
        let dir = vec2<f32>(u.bloom.w * 0.01, 0.0);
        var smear = color;
        smear += textureSample(hdr_texture, hdr_sampler, uv - dir).rgb;
        smear += textureSample(hdr_texture, hdr_sampler, uv - dir * 2.0).rgb;
        smear += textureSample(hdr_texture, hdr_sampler, uv - dir * 3.0).rgb;
        color = mix(color, smear * 0.25, clamp(u.bloom.w, 0.0, 1.0));
    }

    let depth = linear_depth(uv);
    let gbuffer = textureSample(gbuffer_texture, hdr_sampler, uv);
    let world_normal = normalize(gbuffer.xyz + vec3<f32>(1e-6));
    let roughness = gbuffer.w;

    // SSAO (RM-1287) + contact shadows (RM-1277): hemisphere
    // kernel in view space against the depth buffer.
    let ssao_intensity = u.ssao.y + u.misc.z;
    if (ssao_intensity > 0.001 && depth < u.cam_params.x * 0.999) {
        let view_pos = view_position(uv, depth);
        let view_normal = normalize((u.view * vec4<f32>(world_normal, 0.0)).xyz);
        let random_angle = hash12(uv * vec2<f32>(1280.0, 720.0)) * 6.2831853;
        let samples = i32(u.ssao.z);
        var occlusion = 0.0;
        for (var i = 0; i < 32; i++) {
            if (i >= samples) { break; }
            let fi = f32(i);
            let angle = random_angle + fi * 2.399963; // golden angle
            let radius = u.ssao.x * (0.25 + 0.75 * fract(fi * 0.618034));
            let offset = vec3<f32>(
                cos(angle) * radius,
                sin(angle) * radius,
                radius * 0.6
            );
            // Orient the kernel hemisphere along the normal.
            let sample_pos = view_pos
                + (offset - view_normal * dot(offset, view_normal))
                + view_normal * radius * 0.5;
            let sample_depth = -sample_pos.z;
            if (sample_depth <= 0.0) { continue; }
            let sample_ndc = vec2<f32>(
                sample_pos.x * u.cam_params.y / sample_depth,
                sample_pos.y * u.cam_params.z / sample_depth
            );
            let sample_uv = vec2<f32>(sample_ndc.x * 0.5 + 0.5, 0.5 - sample_ndc.y * 0.5);
            if (any(sample_uv < vec2<f32>(0.0)) || any(sample_uv > vec2<f32>(1.0))) {
                continue;
            }
            let scene_depth = linear_depth(sample_uv);
            let range_check = smoothstep(0.0, 1.0, u.ssao.x / max(abs(depth - scene_depth), 1e-4));
            if (scene_depth < sample_depth - u.ssao.w) {
                occlusion += range_check;
            }
        }
        let ao = clamp(1.0 - (occlusion / max(u.ssao.z, 1.0)) * ssao_intensity, 0.0, 1.0);
        color *= ao;
    }

    // SSR (RM-1288): view-space ray march; documented fallback
    // to environment average color on miss.
    if (u.ssr.x > 0.001 && depth < u.cam_params.x * 0.999 && roughness < 0.85) {
        let view_pos = view_position(uv, depth);
        let view_normal = normalize((u.view * vec4<f32>(world_normal, 0.0)).xyz);
        let view_dir = normalize(view_pos);
        let reflect_dir = reflect(view_dir, view_normal);
        let steps = i32(u.ssr.z);
        let step_size = u.ssr.y / max(u.ssr.z, 1.0);
        var hit_color = vec3<f32>(0.0);
        var hit = 0.0;
        for (var i = 1; i < 64; i++) {
            if (i >= steps) { break; }
            let ray_pos = view_pos + reflect_dir * step_size * f32(i)
                + view_normal * 0.02;
            let ray_depth = -ray_pos.z;
            if (ray_depth <= 0.0) { break; }
            let ray_ndc = vec2<f32>(
                ray_pos.x * u.cam_params.y / ray_depth,
                ray_pos.y * u.cam_params.z / ray_depth
            );
            let ray_uv = vec2<f32>(ray_ndc.x * 0.5 + 0.5, 0.5 - ray_ndc.y * 0.5);
            if (any(ray_uv < vec2<f32>(0.0)) || any(ray_uv > vec2<f32>(1.0))) {
                break;
            }
            let scene_depth = linear_depth(ray_uv);
            if (ray_depth > scene_depth && ray_depth - scene_depth < step_size * 2.0) {
                hit_color = textureSample(hdr_texture, hdr_sampler, ray_uv).rgb;
                hit = 1.0;
                break;
            }
        }
        let fallback = select(u.env_fallback.rgb, vec3<f32>(0.0), u.ssr.w > 0.5);
        let reflection = mix(fallback, hit_color, hit);
        let fresnel = pow(clamp(1.0 - max(dot(-view_dir, view_normal), 0.0), 0.0, 1.0), 5.0);
        color += reflection * u.ssr.x * (0.04 + 0.96 * fresnel) * (1.0 - roughness);
    }

    // Depth of field: depth-based CoC (RM-1285), legacy
    // amount mix when the new settings are off.
    if (u.bright.z > 0.5) {
        let focus = u.dof_params.x;
        let relative = abs(depth - focus) / max(focus, 0.01);
        let strength = clamp(2.8 / max(u.dof_params.y, 0.7), 0.1, 4.0);
        let coc = clamp(relative * strength, 0.0, 1.0) * u.dof_params.z;
        let blurred = textureSample(dof_texture, hdr_sampler, uv).rgb;
        color = mix(color, blurred, coc * 0.9);
    } else if (u.bright.w > 0.001) {
        let blurred = textureSample(dof_texture, hdr_sampler, uv).rgb;
        color = mix(color, blurred, clamp(u.bright.w, 0.0, 1.0) * 0.85);
    }

    if (u.bloom.z > 0.5) {
        color += textureSample(bloom_texture, hdr_sampler, uv).rgb * u.bloom.x;
    }

    // Compositor color-stage stack (RM-1290): authored order
    // for grading/LUT/lens, bypassed stages absent.
    for (var stage = 0; stage < 8; stage++) {
        var code = -1.0;
        if (stage < 4) {
            code = u.stage_order[stage];
        } else {
            code = u.stage_order2[stage - 4];
        }
        if (code < -0.5) { break; }
        if (code < 0.5) {
            color = apply_grading(color);
        } else if (code < 1.5) {
            color = apply_lut(color);
        } else {
            color = apply_lens(color, input.uv);
        }
    }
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
    env_sampler: wgpu::Sampler,
    lut_sampler: wgpu::Sampler,
    dummy_lut_view: wgpu::TextureView,
    /// 1x1 single-sample depth bound in post when the scene
    /// depth is multisampled (not sampleable as texture_depth_2d).
    dummy_depth_view: wgpu::TextureView,
    /// Scene pipelines keyed by (samples, transparent,
    /// double_sided, premultiplied) — the shader variant cache
    /// (RM-1270); count reported in diagnostics (RM-1297).
    scene_pipelines: std::collections::HashMap<(u32, bool, bool, bool), wgpu::RenderPipeline>,
    background_pipelines: std::collections::HashMap<u32, wgpu::RenderPipeline>,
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

fn texture_entry(binding: u32) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::FRAGMENT,
        ty: wgpu::BindingType::Texture {
            sample_type: wgpu::TextureSampleType::Float { filterable: true },
            view_dimension: wgpu::TextureViewDimension::D2,
            multisampled: false,
        },
        count: None,
    }
}
fn sampler_entry(binding: u32) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::FRAGMENT,
        ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
        count: None,
    }
}

impl AdvancedPipelines {
    fn new(device: &wgpu::Device, queue: &wgpu::Queue) -> AdvancedPipelines {
        // Shader validation diagnostics (RM-1269) run on the
        // built-in shaders before pipeline creation.
        for (name, source) in [
            ("scene", SCENE_SHADER),
            ("shadow", SHADOW_SHADER),
            ("post", POST_SHADER),
        ] {
            let diagnostics = rm_core::materials::validate_wgsl(source);
            debug_assert!(
                diagnostics.is_empty(),
                "{name} shader diagnostics: {diagnostics:?}"
            );
        }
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
                texture_entry(1),
                sampler_entry(2),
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
                texture_entry(5),
                sampler_entry(6),
                texture_entry(7),
                sampler_entry(8),
                texture_entry(9),
                sampler_entry(10),
                texture_entry(11),
                sampler_entry(12),
                texture_entry(13),
                sampler_entry(14),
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
                texture_entry(1),
                sampler_entry(2),
                texture_entry(3),
                wgpu::BindGroupLayoutEntry {
                    binding: 4,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Depth,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                texture_entry(5),
                texture_entry(6),
                texture_entry(7),
                wgpu::BindGroupLayoutEntry {
                    binding: 8,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D3,
                        multisampled: false,
                    },
                    count: None,
                },
                sampler_entry(9),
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

        // Scene pipelines per variant (samples x transparency x
        // sidedness x premultiplication), MRT color+gbuffer+
        // velocity. Blend applies to the color target only.
        let scene_pipeline_layout =
            device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("advanced scene pipeline layout"),
                bind_group_layouts: &[Some(&scene_layout)],
                immediate_size: 0,
            });
        let mut scene_pipelines = std::collections::HashMap::new();
        let mut background_pipelines = std::collections::HashMap::new();
        for samples in [1u32, 4] {
            // Environment background (fullscreen, depth always).
            let background = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                cache: None,
                label: Some("environment background pipeline"),
                layout: Some(&scene_pipeline_layout),
                vertex: wgpu::VertexState {
                    module: &scene_shader,
                    entry_point: Some("vs_background"),
                    buffers: &[],
                    compilation_options: Default::default(),
                },
                fragment: Some(wgpu::FragmentState {
                    module: &scene_shader,
                    entry_point: Some("fs_background"),
                    targets: &[
                        Some(wgpu::ColorTargetState {
                            format: HDR_FORMAT,
                            blend: None,
                            write_mask: wgpu::ColorWrites::ALL,
                        }),
                        Some(wgpu::ColorTargetState {
                            format: HDR_FORMAT,
                            blend: None,
                            write_mask: wgpu::ColorWrites::ALL,
                        }),
                        Some(wgpu::ColorTargetState {
                            format: HDR_FORMAT,
                            blend: None,
                            write_mask: wgpu::ColorWrites::ALL,
                        }),
                    ],
                    compilation_options: Default::default(),
                }),
                primitive: wgpu::PrimitiveState {
                    topology: wgpu::PrimitiveTopology::TriangleList,
                    front_face: wgpu::FrontFace::Ccw,
                    cull_mode: None,
                    ..Default::default()
                },
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: DEPTH_FORMAT,
                    depth_write_enabled: Some(false),
                    depth_compare: Some(wgpu::CompareFunction::Always),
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
            background_pipelines.insert(samples, background);
            for transparent in [false, true] {
                for double_sided in [false, true] {
                    for premultiplied in [false, true] {
                        let blend = if transparent && premultiplied {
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
                        };
                        let pipeline =
                            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                                cache: None,
                                label: Some("advanced scene pipeline"),
                                layout: Some(&scene_pipeline_layout),
                                vertex: wgpu::VertexState {
                                    module: &scene_shader,
                                    entry_point: Some("vs_main"),
                                    buffers: &[Some(vertex_layout()), Some(instance_layout())],
                                    compilation_options: Default::default(),
                                },
                                fragment: Some(wgpu::FragmentState {
                                    module: &scene_shader,
                                    entry_point: Some("fs_main"),
                                    targets: &[
                                        Some(wgpu::ColorTargetState {
                                            format: HDR_FORMAT,
                                            blend,
                                            write_mask: wgpu::ColorWrites::ALL,
                                        }),
                                        Some(wgpu::ColorTargetState {
                                            format: HDR_FORMAT,
                                            blend: None,
                                            write_mask: wgpu::ColorWrites::ALL,
                                        }),
                                        Some(wgpu::ColorTargetState {
                                            format: HDR_FORMAT,
                                            blend: None,
                                            write_mask: wgpu::ColorWrites::ALL,
                                        }),
                                    ],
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
        let env_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("environment sampler"),
            address_mode_u: wgpu::AddressMode::Repeat,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Linear,
            ..Default::default()
        });
        let lut_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("lut sampler"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        // 2x2x2 identity dummy LUT bound when no LUT is set.
        let dummy_lut = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("dummy lut"),
            size: wgpu::Extent3d {
                width: 2,
                height: 2,
                depth_or_array_layers: 2,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D3,
            format: wgpu::TextureFormat::Rgba16Float,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let mut lut_bytes = Vec::new();
        for b in 0..2 {
            for g in 0..2 {
                for r in 0..2 {
                    for channel in [r as f32, g as f32, b as f32, 1.0] {
                        lut_bytes.extend_from_slice(&crate::f32_to_f16(channel).to_le_bytes());
                    }
                }
            }
        }
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &dummy_lut,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            &lut_bytes,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(16),
                rows_per_image: Some(2),
            },
            wgpu::Extent3d {
                width: 2,
                height: 2,
                depth_or_array_layers: 2,
            },
        );
        let dummy_lut_view = dummy_lut.create_view(&wgpu::TextureViewDescriptor {
            dimension: Some(wgpu::TextureViewDimension::D3),
            ..Default::default()
        });
        let dummy_depth = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("rustmotion dummy depth"),
            size: wgpu::Extent3d {
                width: 1,
                height: 1,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: DEPTH_FORMAT,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        });
        let dummy_depth_view = dummy_depth.create_view(&wgpu::TextureViewDescriptor::default());

        AdvancedPipelines {
            scene_layout,
            shadow_layout,
            post_layout,
            shadow_pipeline,
            post_sampler,
            shadow_sampler,
            env_sampler,
            lut_sampler,
            dummy_lut_view,
            dummy_depth_view,
            scene_pipelines,
            background_pipelines,
            bright_pipeline,
            copy_pipeline,
            blur_pipeline,
            post_pipeline,
        }
    }

    fn variant_count(&self) -> u32 {
        (self.scene_pipelines.len() + self.background_pipelines.len()) as u32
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

/// Light color with optional Kelvin temperature applied.
fn light_rgb(color: Color, kelvin: Option<f32>) -> [f32; 3] {
    match kelvin {
        Some(k) => {
            let rgb = kelvin_to_rgb(k).unwrap_or([1.0, 1.0, 1.0]);
            [color.r * rgb[0], color.g * rgb[1], color.b * rgb[2]]
        }
        None => [color.r, color.g, color.b],
    }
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
    // RM-0177 CPU phase timing for the advanced path.
    let frame_start = Instant::now();
    let device = &renderer.device;
    let look = &project.look;
    let profile = look.render_profile;
    let scale = profile.resolution_scale();
    let inner_w = ((width as f32 * scale).round() as u32).max(1);
    let inner_h = ((height as f32 * scale).round() as u32).max(1);
    let effective = resolve_limits(
        inner_w,
        inner_h,
        look.effective_msaa_samples(),
        if look.shadow.map_size > 0 {
            look.shadow.map_size
        } else {
            profile.shadow_map_size()
        },
        BackendTier::Native,
        &renderer.capability_report().limits,
    );
    let mut samples = effective.msaa_samples;
    let inner_w = effective.width;
    let inner_h = effective.height;
    let mut diagnostics = GraphDiagnostics {
        notes: effective.notes.clone(),
        ..Default::default()
    };
    // Depth-based post (DOF/SSAO/SSR) samples the depth buffer;
    // multisampled depth is not sampleable as texture_depth_2d,
    // so those effects force single-sample with a named note
    // (limit-aware fallback, RM-1228 style).
    let post_on = profile.post_enabled();
    let depth_post = post_on
        && (look.dof.enabled
            || look.ssao.enabled
            || look.ssr.enabled
            || look.shadow.contact_strength > 0.0);
    if depth_post && samples > 1 {
        diagnostics.notes.push(format!(
            "depth-based post (dof/ssao/ssr) forces MSAA {samples} -> 1 for sampleable depth"
        ));
        samples = 1;
    }
    let post_order =
        resolve_post_stack(&look.post_stack).map_err(|e| RenderError::Asset(e.to_string()))?;
    let stage_active = |effect: PostEffectKind| post_order.contains(&effect);

    {
        let mut slot = renderer.advanced_pipelines.borrow_mut();
        if slot.is_none() {
            *slot = Some(AdvancedPipelines::new(device, &renderer.queue));
        }
    }
    let pipelines = renderer.advanced_pipelines.borrow();
    let pipelines = pipelines.as_ref().expect("advanced pipelines initialized");
    diagnostics.shader_variants = pipelines.variant_count();

    let prepare_start = Instant::now();
    let mut items = renderer.prepare_items_pub(project, assets, frame)?;
    let camera = renderer.effective_camera(project, frame);
    let aspect = inner_w as f32 / inner_h as f32;
    let view = Mat4::look_at(camera.position, camera.look_at, Vec3::new(0.0, 1.0, 0.0));
    let projection = camera_projection(&camera, aspect);
    let view_projection = projection * view;

    // Previous-frame models for velocity (RM-1286): pure
    // function of frame-1, matched by name + occurrence.
    let prev_models: std::collections::HashMap<(String, usize), Mat4> =
        if look.motion_blur_settings.enabled && frame > 0 {
            let prev_items = renderer.prepare_items_pub(project, assets, frame - 1)?;
            let mut counts: std::collections::HashMap<String, usize> = Default::default();
            let mut map = std::collections::HashMap::new();
            for item in prev_items {
                let occurrence = counts.entry(item.name.clone()).or_insert(0);
                map.insert((item.name.clone(), *occurrence), item.model);
                *occurrence += 1;
            }
            map
        } else {
            Default::default()
        };
    let prev_camera = renderer.effective_camera(project, frame.saturating_sub(1));
    let prev_view = Mat4::look_at(
        prev_camera.position,
        prev_camera.look_at,
        Vec3::new(0.0, 1.0, 0.0),
    );
    let prev_view_projection = camera_projection(&prev_camera, aspect) * prev_view;

    let prepare_ms = elapsed_ms(prepare_start);
    // Culling (RM-1218).
    let culling_start = Instant::now();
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
            let mut kept = Vec::new();
            for (item, candidate) in items.into_iter().zip(candidates.iter()) {
                let culled = (look.culling_distance > 0.0
                    && (candidate.center - camera.position).length() - candidate.radius
                        > look.culling_distance)
                    || !frustum.sphere_visible(candidate.center, candidate.radius);
                if !culled {
                    kept.push(item);
                }
            }
            items = kept;
        }
    }
    let culling_ms = elapsed_ms(culling_start);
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
    diagnostics.triangles_drawn = items
        .iter()
        .map(|i| (i.indices.len() / 3) as u64 * i.instance_count() as u64)
        .sum();
    diagnostics.overdraw_estimate =
        diagnostics.triangles_drawn as f64 / (inner_w as f64 * inner_h as f64).max(1.0);

    // Environment IBL resources (RM-1274) or probe SH (RM-1275).
    let (env_view, sh_coeffs, env_levels, env_mode) = match &look.environment {
        Some(settings) => {
            let (view, sh, levels) = renderer.environment_resources(assets, settings);
            (view, sh, levels, 1.0f32)
        }
        None => {
            if let Some(probe) = look.light_probes.iter().find(|p| p.coefficients.len() == 9) {
                let mut sh = [[0.0f32; 3]; 9];
                sh.copy_from_slice(&probe.coefficients);
                (renderer.white_texture_view.clone(), sh, 1, 2.0f32)
            } else {
                (
                    renderer.white_texture_view.clone(),
                    [[0.0; 3]; 9],
                    1,
                    0.0f32,
                )
            }
        }
    };

    // Directional shadow cascades (RM-1223).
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

    let hdr = renderer.cached_target(
        inner_w,
        inner_h,
        HDR_FORMAT,
        11,
        1,
        wgpu::TextureUsages::RENDER_ATTACHMENT
            | wgpu::TextureUsages::TEXTURE_BINDING
            | wgpu::TextureUsages::COPY_SRC,
    );
    let hdr_view = hdr.create_view(&wgpu::TextureViewDescriptor::default());
    let gbuffer = renderer.cached_target(
        inner_w,
        inner_h,
        HDR_FORMAT,
        17,
        1,
        wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
    );
    let gbuffer_view = gbuffer.create_view(&wgpu::TextureViewDescriptor::default());
    let velocity = renderer.cached_target(
        inner_w,
        inner_h,
        HDR_FORMAT,
        19,
        1,
        wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
    );
    let velocity_view = velocity.create_view(&wgpu::TextureViewDescriptor::default());
    let msaa_color = if samples > 1 {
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
    let msaa_gbuffer = if samples > 1 {
        Some(renderer.cached_target(
            inner_w,
            inner_h,
            HDR_FORMAT,
            18,
            samples,
            wgpu::TextureUsages::RENDER_ATTACHMENT,
        ))
    } else {
        None
    };
    let msaa_velocity = if samples > 1 {
        Some(renderer.cached_target(
            inner_w,
            inner_h,
            HDR_FORMAT,
            20,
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
        wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
    );
    let depth_view = depth.create_view(&wgpu::TextureViewDescriptor::default());
    let depth_bind_view = if samples > 1 {
        pipelines.dummy_depth_view.clone()
    } else {
        depth_view.clone()
    };

    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("rustmotion advanced encoder"),
    });
    let mut used_buffers: Vec<wgpu::Buffer> = Vec::new();
    // RM-0177/RM-0732 timestamp queries for shadow+scene.
    let mut gpu_timer = GpuPassTimer::new(renderer, 2);

    // Shadow passes.
    let shadow_start = Instant::now();
    let mut shadow_draws = 0u32;
    let mut shadow_encode_ms = 0.0f64;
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
            timestamp_writes: gpu_timer.register("shadow"),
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
    diagnostics.shadow_draw_calls = shadow_draws;
    if shadow_enabled {
        shadow_encode_ms = shadow_start.elapsed().as_secs_f64() * 1000.0;
        diagnostics.timings.push(PassTiming {
            pass: format!("shadow_cascades_x{cascades}"),
            kind: PassKind::Shadow,
            draw_calls: shadow_draws,
            encode_ms: shadow_start.elapsed().as_secs_f64() * 1000.0,
        });
    }

    // Camera basis for the environment background.
    let forward = normalize(camera.look_at - camera.position);
    let right = normalize(cross(forward, Vec3::new(0.0, 1.0, 0.0)));
    let up = cross(right, forward);
    let tan_half = (camera.fov_degrees.to_radians() / 2.0).tan();

    // Scene pass into HDR + G-buffer + velocity.
    let scene_start = Instant::now();
    let mut scene_draws = 0u32;
    {
        let bg = project.background;
        let debug = look.debug_view != DebugView::None;
        let clear = if debug {
            wgpu::Color::BLACK
        } else {
            wgpu::Color {
                r: bg.r as f64,
                g: bg.g as f64,
                b: bg.b as f64,
                a: bg.a as f64,
            }
        };
        let (color_view, color_resolve) = match &msaa_color {
            Some(texture) => (
                texture.create_view(&wgpu::TextureViewDescriptor::default()),
                Some(hdr_view.clone()),
            ),
            None => (hdr_view.clone(), None),
        };
        let (gbuffer_target, gbuffer_resolve) = match &msaa_gbuffer {
            Some(texture) => (
                texture.create_view(&wgpu::TextureViewDescriptor::default()),
                Some(gbuffer_view.clone()),
            ),
            None => (gbuffer_view.clone(), None),
        };
        let (velocity_target, velocity_resolve) = match &msaa_velocity {
            Some(texture) => (
                texture.create_view(&wgpu::TextureViewDescriptor::default()),
                Some(velocity_view.clone()),
            ),
            None => (velocity_view.clone(), None),
        };
        fn attachment<'a>(
            view: &'a wgpu::TextureView,
            resolve: Option<&'a wgpu::TextureView>,
            clear: wgpu::Color,
        ) -> Option<wgpu::RenderPassColorAttachment<'a>> {
            Some(wgpu::RenderPassColorAttachment {
                depth_slice: None,
                view,
                resolve_target: resolve,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(clear),
                    store: wgpu::StoreOp::Store,
                },
            })
        }
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("advanced scene pass"),
            color_attachments: &[
                attachment(&color_view, color_resolve.as_ref(), clear),
                attachment(
                    &gbuffer_target,
                    gbuffer_resolve.as_ref(),
                    wgpu::Color {
                        r: 0.0,
                        g: 1.0,
                        b: 0.0,
                        a: 1.0,
                    },
                ),
                attachment(
                    &velocity_target,
                    velocity_resolve.as_ref(),
                    wgpu::Color::BLACK,
                ),
            ],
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

        let show_background = look
            .environment
            .as_ref()
            .is_some_and(|env| env.show_background)
            || look.debug_view == DebugView::Environment;
        let mut occurrence: std::collections::HashMap<String, usize> = Default::default();
        // Background first (env sky), then items in sorted order.
        let mut draw_list: Vec<Option<&DrawItem>> = Vec::new();
        let background_item = {
            DrawItem {
                vertices: Vec::new(),
                indices: Vec::new(),
                model: Mat4::identity(),
                base_color: [1.0; 4],
                alpha_cutoff: -1.0,
                double_sided: true,
                texture_key: None,
                metallic: 0.0,
                roughness: 1.0,
                emissive: [0.0; 3],
                transparent: false,
                cast_shadow: false,
                receive_shadow: false,
                centroid: camera.position,
                name: "__background".into(),
                class: rm_core::render_graph::DrawClass::Opaque,
                radius: 1.0,
                premultiplied: false,
                instances: Vec::new(),
                material: rm_core::Material::default(),
                slots: empty_slots(),
                object_id: 0,
            }
        };
        if show_background && env_mode > 0.5 {
            draw_list.push(None);
        }
        for item in &items {
            draw_list.push(Some(item));
        }
        for entry in draw_list {
            let is_background = entry.is_none();
            let item = match entry {
                Some(item) => item,
                None => &background_item,
            };
            if !is_background && (item.indices.is_empty() || item.vertices.is_empty()) {
                continue;
            }
            if is_background {
                let pipeline = pipelines
                    .background_pipelines
                    .get(&samples)
                    .expect("background pipeline variant");
                pass.set_pipeline(pipeline);
            } else {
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
            }
            let occ = {
                let counter = occurrence.entry(item.name.clone()).or_insert(0);
                let value = *counter;
                *counter += 1;
                value
            };
            let prev_model = prev_models
                .get(&(item.name.clone(), occ))
                .copied()
                .unwrap_or(item.model);
            let uniforms = pack_uniforms(&PackUniforms {
                project,
                lights,
                item,
                view_projection,
                prev_view_projection,
                prev_model,
                light_vps,
                cascade_splits,
                cascades,
                shadow_enabled,
                shadow_size,
                camera_pos: camera.position,
                camera_far: camera.far,
                frame,
                env_levels,
                env_mode,
                sh_coeffs,
                bg_right: right,
                bg_up: up,
                bg_forward: forward,
                tan_half,
                aspect,
            });
            let uniform = renderer.pooled_buffer(
                wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                &uniforms,
            );
            // Slot views/samplers with defaults for unbound slots.
            let slot_view = |index: usize| -> wgpu::TextureView {
                match &item.slots[index] {
                    Some(binding) => renderer.slot_texture_view(assets, binding),
                    None => {
                        if index == 2 {
                            renderer.flat_normal_view.clone()
                        } else if index == 0 {
                            renderer.texture_view_pub(assets, &item.texture_key)
                        } else {
                            renderer.white_texture_view.clone()
                        }
                    }
                }
            };
            let slot_sampler = |index: usize| -> wgpu::Sampler {
                match &item.slots[index] {
                    Some(binding) => renderer.sampler_for(&binding.sampler),
                    None => renderer.sampler.clone(),
                }
            };
            let base_view = slot_view(0);
            let base_sampler = slot_sampler(0);
            let normal_view = slot_view(2);
            let normal_sampler = slot_sampler(2);
            let mr_view = slot_view(1);
            let mr_sampler = slot_sampler(1);
            let ao_view = slot_view(3);
            let ao_sampler = slot_sampler(3);
            let emissive_view = slot_view(4);
            let emissive_sampler = slot_sampler(4);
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
                        resource: wgpu::BindingResource::TextureView(&base_view),
                    },
                    wgpu::BindGroupEntry {
                        binding: 2,
                        resource: wgpu::BindingResource::Sampler(&base_sampler),
                    },
                    wgpu::BindGroupEntry {
                        binding: 3,
                        resource: wgpu::BindingResource::TextureView(&shadow_view),
                    },
                    wgpu::BindGroupEntry {
                        binding: 4,
                        resource: wgpu::BindingResource::Sampler(&pipelines.shadow_sampler),
                    },
                    wgpu::BindGroupEntry {
                        binding: 5,
                        resource: wgpu::BindingResource::TextureView(&normal_view),
                    },
                    wgpu::BindGroupEntry {
                        binding: 6,
                        resource: wgpu::BindingResource::Sampler(&normal_sampler),
                    },
                    wgpu::BindGroupEntry {
                        binding: 7,
                        resource: wgpu::BindingResource::TextureView(&mr_view),
                    },
                    wgpu::BindGroupEntry {
                        binding: 8,
                        resource: wgpu::BindingResource::Sampler(&mr_sampler),
                    },
                    wgpu::BindGroupEntry {
                        binding: 9,
                        resource: wgpu::BindingResource::TextureView(&ao_view),
                    },
                    wgpu::BindGroupEntry {
                        binding: 10,
                        resource: wgpu::BindingResource::Sampler(&ao_sampler),
                    },
                    wgpu::BindGroupEntry {
                        binding: 11,
                        resource: wgpu::BindingResource::TextureView(&emissive_view),
                    },
                    wgpu::BindGroupEntry {
                        binding: 12,
                        resource: wgpu::BindingResource::Sampler(&emissive_sampler),
                    },
                    wgpu::BindGroupEntry {
                        binding: 13,
                        resource: wgpu::BindingResource::TextureView(&env_view),
                    },
                    wgpu::BindGroupEntry {
                        binding: 14,
                        resource: wgpu::BindingResource::Sampler(&pipelines.env_sampler),
                    },
                ],
            });
            pass.set_bind_group(0, &bind_group, &[]);
            if is_background {
                pass.draw(0..3, 0..1);
            } else {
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
                pass.set_vertex_buffer(0, vb.slice(..));
                pass.set_vertex_buffer(1, inst.slice(..));
                pass.set_index_buffer(ib.slice(..), wgpu::IndexFormat::Uint32);
                pass.draw_indexed(0..item.indices.len() as u32, 0, 0..item.instance_count());
                used_buffers.push(vb);
                used_buffers.push(ib);
                used_buffers.push(inst);
            }
            scene_draws += 1;
            used_buffers.push(uniform);
        }
    }
    let scene_encode_ms = scene_start.elapsed().as_secs_f64() * 1000.0;
    diagnostics.timings.push(PassTiming {
        pass: "scene".into(),
        kind: PassKind::Opaque,
        draw_calls: scene_draws,
        encode_ms: scene_encode_ms,
    });
    diagnostics.total_draw_calls = shadow_draws + scene_draws;
    diagnostics.instances_drawn = items.iter().map(|i| i.instance_count()).sum();

    gpu_timer.resolve_into(&mut encoder);
    renderer.queue.submit(Some(encoder.finish()));
    for buffer in used_buffers {
        renderer.return_buffer(buffer);
    }

    // Auto-exposure metering (RM-1280): read back this frame's
    // HDR buffer and compute log-average luminance. Locked
    // state skips metering entirely.
    let mut exposure = look.exposure;
    if post_on && look.auto_exposure.enabled {
        if look.auto_exposure.locked {
            exposure = look.auto_exposure.locked_exposure;
        } else {
            let row_bytes = inner_w * 8;
            let padded = row_bytes.div_ceil(256) * 256;
            let meter = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("auto-exposure meter"),
                size: (padded * inner_h) as u64,
                usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
                mapped_at_creation: false,
            });
            let mut meter_encoder =
                device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
                    label: Some("auto-exposure encoder"),
                });
            meter_encoder.copy_texture_to_buffer(
                wgpu::TexelCopyTextureInfo {
                    texture: &hdr,
                    mip_level: 0,
                    origin: wgpu::Origin3d::ZERO,
                    aspect: wgpu::TextureAspect::All,
                },
                wgpu::TexelCopyBufferInfo {
                    buffer: &meter,
                    layout: wgpu::TexelCopyBufferLayout {
                        offset: 0,
                        bytes_per_row: Some(padded),
                        rows_per_image: Some(inner_h),
                    },
                },
                wgpu::Extent3d {
                    width: inner_w,
                    height: inner_h,
                    depth_or_array_layers: 1,
                },
            );
            renderer.queue.submit(Some(meter_encoder.finish()));
            let slice = meter.slice(..);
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
            let mut pixels = Vec::with_capacity((inner_w * inner_h) as usize);
            for y in 0..inner_h as usize {
                for x in 0..inner_w as usize {
                    let offset = y * padded as usize + x * 8;
                    let channel = |i: usize| {
                        f16_to_f32(u16::from_le_bytes([
                            mapped[offset + i * 2],
                            mapped[offset + i * 2 + 1],
                        ]))
                    };
                    pixels.push([channel(0), channel(1), channel(2)]);
                }
            }
            drop(mapped);
            meter.unmap();
            let mean = rm_core::materials::mean_log_luminance(&pixels);
            exposure = look.auto_exposure.exposure_for_luminance(mean);
            diagnostics.notes.push(format!(
                "auto-exposure metered mean luminance {mean:.4} -> exposure {exposure:.3}"
            ));
        }
    }

    // Post chain (RM-1289 compositor stack).
    let post_start = Instant::now();
    let bloom_on = post_on && look.bloom.enabled && stage_active(PostEffectKind::Bloom);
    let dof_blur_on = post_on
        && ((look.dof.enabled && stage_active(PostEffectKind::DepthOfField))
            || look.depth_of_field > 0.0);
    let (bloom_iterations, bloom_divisor) = look.bloom.quality.chain();
    let bloom_w = (inner_w / bloom_divisor).max(1);
    let bloom_h = (inner_h / bloom_divisor).max(1);
    let bloom_a = renderer.cached_target(
        bloom_w,
        bloom_h,
        HDR_FORMAT,
        14,
        1,
        wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
    );
    let bloom_b = renderer.cached_target(
        bloom_w,
        bloom_h,
        HDR_FORMAT,
        15,
        1,
        wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
    );
    let bloom_a_view = bloom_a.create_view(&wgpu::TextureViewDescriptor::default());
    let bloom_b_view = bloom_b.create_view(&wgpu::TextureViewDescriptor::default());
    let dof_target = renderer.cached_target(
        inner_w,
        inner_h,
        HDR_FORMAT,
        21,
        1,
        wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
    );
    let dof_view = dof_target.create_view(&wgpu::TextureViewDescriptor::default());
    let dof_target_b = renderer.cached_target(
        inner_w,
        inner_h,
        HDR_FORMAT,
        22,
        1,
        wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
    );
    let dof_b_view = dof_target_b.create_view(&wgpu::TextureViewDescriptor::default());
    let output = renderer.cached_target(
        inner_w,
        inner_h,
        OUT_FORMAT,
        16,
        1,
        wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
    );
    let output_view = output.create_view(&wgpu::TextureViewDescriptor::default());

    let lut_view = look
        .lut
        .as_ref()
        .and_then(|lut| renderer.lut_texture_view(assets, &lut.path))
        .unwrap_or_else(|| pipelines.dummy_lut_view.clone());

    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("rustmotion post encoder"),
    });
    let mut used_buffers: Vec<wgpu::Buffer> = Vec::new();
    let mut post_draws = 0u32;
    // RM-0177/RM-0732 timestamp queries for post passes
    // (bright/blur/dof/post, count varies with the stack).
    let mut post_timer = GpuPassTimer::new(renderer, 32);
    let post_cpu_ms = std::cell::RefCell::new(Vec::<f64>::new());
    // bind_bloom/bind_dof are separate from the fixed bloom/dof
    // views: a pass may not bind its own render target as a
    // resource (wgpu usage conflict), so blur/copy passes pass
    // a dummy view for the slots they do not sample.
    let encode_pass = |encoder: &mut wgpu::CommandEncoder,
                       timer: &mut GpuPassTimer,
                       name: &str,
                       pipeline: &wgpu::RenderPipeline,
                       target: &wgpu::TextureView,
                       source: &wgpu::TextureView,
                       bind_bloom: &wgpu::TextureView,
                       bind_dof: &wgpu::TextureView,
                       uniforms: Vec<u8>,
                       used: &mut Vec<wgpu::Buffer>| {
        let pass_encode_start = Instant::now();
        let uniform = renderer.pooled_buffer(
            wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            &uniforms,
        );
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("post bind group"),
            layout: &pipelines.post_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: uniform.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(source),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(&pipelines.post_sampler),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: wgpu::BindingResource::TextureView(bind_bloom),
                },
                wgpu::BindGroupEntry {
                    binding: 4,
                    resource: wgpu::BindingResource::TextureView(&depth_bind_view),
                },
                wgpu::BindGroupEntry {
                    binding: 5,
                    resource: wgpu::BindingResource::TextureView(&gbuffer_view),
                },
                wgpu::BindGroupEntry {
                    binding: 6,
                    resource: wgpu::BindingResource::TextureView(&velocity_view),
                },
                wgpu::BindGroupEntry {
                    binding: 7,
                    resource: wgpu::BindingResource::TextureView(bind_dof),
                },
                wgpu::BindGroupEntry {
                    binding: 8,
                    resource: wgpu::BindingResource::TextureView(&lut_view),
                },
                wgpu::BindGroupEntry {
                    binding: 9,
                    resource: wgpu::BindingResource::Sampler(&pipelines.lut_sampler),
                },
            ],
        });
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
            timestamp_writes: timer.register(name),
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_pipeline(pipeline);
        pass.set_bind_group(0, &bind_group, &[]);
        pass.draw(0..3, 0..1);
        used.push(uniform);
        post_cpu_ms
            .borrow_mut()
            .push(pass_encode_start.elapsed().as_secs_f64() * 1000.0);
    };

    let post_uniforms = |blur_dir: [f32; 2]| {
        pack_post(&PackPost {
            project,
            exposure,
            frame,
            width: inner_w,
            height: inner_h,
            blur_dir,
            camera: &camera,
            aspect,
            view,
            post_order: &post_order,
            bloom_active: bloom_on,
            dof_active: dof_blur_on,
            post_on,
        })
    };
    if bloom_on {
        encode_pass(
            &mut encoder,
            &mut post_timer,
            "post_bright",
            &pipelines.bright_pipeline,
            &bloom_a_view,
            &hdr_view,
            &velocity_view,
            &velocity_view,
            post_uniforms([1.0 / bloom_w as f32, 0.0]),
            &mut used_buffers,
        );
        post_draws += 1;
        for _ in 0..bloom_iterations {
            encode_pass(
                &mut encoder,
                &mut post_timer,
                "post_blur",
                &pipelines.blur_pipeline,
                &bloom_b_view,
                &bloom_a_view,
                &velocity_view,
                &velocity_view,
                post_uniforms([look.bloom.radius / bloom_w as f32, 0.0]),
                &mut used_buffers,
            );
            encode_pass(
                &mut encoder,
                &mut post_timer,
                "post_blur",
                &pipelines.blur_pipeline,
                &bloom_a_view,
                &bloom_b_view,
                &velocity_view,
                &velocity_view,
                post_uniforms([0.0, look.bloom.radius / bloom_h as f32]),
                &mut used_buffers,
            );
            post_draws += 2;
        }
    }
    if dof_blur_on {
        encode_pass(
            &mut encoder,
            &mut post_timer,
            "post_dof_copy",
            &pipelines.copy_pipeline,
            &dof_view,
            &hdr_view,
            &velocity_view,
            &velocity_view,
            post_uniforms([1.0 / inner_w as f32, 0.0]),
            &mut used_buffers,
        );
        post_draws += 1;
        for _ in 0..2 {
            encode_pass(
                &mut encoder,
                &mut post_timer,
                "post_dof_blur",
                &pipelines.blur_pipeline,
                &dof_b_view,
                &dof_view,
                &velocity_view,
                &velocity_view,
                post_uniforms([look.dof.max_blur / inner_w as f32, 0.0]),
                &mut used_buffers,
            );
            encode_pass(
                &mut encoder,
                &mut post_timer,
                "post_dof_blur",
                &pipelines.blur_pipeline,
                &dof_view,
                &dof_b_view,
                &velocity_view,
                &velocity_view,
                post_uniforms([0.0, look.dof.max_blur / inner_h as f32]),
                &mut used_buffers,
            );
            post_draws += 2;
        }
    }
    encode_pass(
        &mut encoder,
        &mut post_timer,
        "post",
        &pipelines.post_pipeline,
        &output_view,
        &hdr_view,
        &bloom_a_view,
        &dof_view,
        post_uniforms([0.0, 0.0]),
        &mut used_buffers,
    );
    post_draws += 1;
    let post_encode_ms = post_start.elapsed().as_secs_f64() * 1000.0;
    diagnostics.timings.push(PassTiming {
        pass: "post".into(),
        kind: PassKind::Post,
        draw_calls: post_draws,
        encode_ms: post_encode_ms,
    });
    diagnostics.total_draw_calls += post_draws;

    // Readback.
    let readback_start = Instant::now();
    let row_bytes = inner_w * 4;
    let padded = row_bytes.div_ceil(256) * 256;
    let readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("advanced readback"),
        size: (padded * inner_h) as u64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            texture: &output,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::TexelCopyBufferInfo {
            buffer: &readback,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(padded),
                rows_per_image: Some(inner_h),
            },
        },
        wgpu::Extent3d {
            width: inner_w,
            height: inner_h,
            depth_or_array_layers: 1,
        },
    );
    post_timer.resolve_into(&mut encoder);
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
    let mut pixels = Vec::with_capacity((inner_w * inner_h * 4) as usize);
    for y in 0..inner_h as usize {
        let start = y * padded as usize;
        pixels.extend_from_slice(&mapped[start..start + row_bytes as usize]);
    }
    drop(mapped);
    readback.unmap();
    if scale != 1.0 || inner_w != width || inner_h != height {
        pixels = resize_nearest(&pixels, inner_w, inner_h, width, height);
    }
    let readback_ms = elapsed_ms(readback_start);

    // RM-0177/RM-0732: decode both encoders' GPU timestamps
    // and publish the per-pass breakdown.
    let scene_cpu: Vec<f64> = if shadow_enabled {
        vec![shadow_encode_ms, scene_encode_ms]
    } else {
        vec![scene_encode_ms]
    };
    let (mut passes, scene_note) = gpu_timer.read(renderer, &scene_cpu);
    let (post_passes, post_note) = post_timer.read(renderer, &post_cpu_ms.borrow());
    passes.extend(post_passes);
    let upload_ms = renderer.upload_ms();
    let mut report = renderer.timing_report_shell("advanced", width, height);
    report.notes.push(
        "advanced path: upload_ms counts pooled-buffer staging copies; auto-exposure metering readback is excluded from readback_ms".into(),
    );
    if let Some(note) = scene_note {
        report.notes.push(note);
    }
    if let Some(note) = post_note {
        report.notes.push(note);
    }
    let report = finish_report(
        report,
        CpuPhaseTimings {
            prepare_ms,
            culling_ms,
            upload_ms,
            draw_encode_ms: (shadow_encode_ms + scene_encode_ms + post_encode_ms - upload_ms)
                .max(0.0),
            readback_ms,
            total_ms: elapsed_ms(frame_start),
        },
        passes,
    );
    renderer.store_timing(report);

    *renderer.diagnostics.borrow_mut() = diagnostics;
    Ok(RenderedFrame {
        width,
        height,
        rgba: pixels,
    })
}

/// Nearest-neighbour RGBA8 resize for render-profile scaling.
fn resize_nearest(pixels: &[u8], src_w: u32, src_h: u32, dst_w: u32, dst_h: u32) -> Vec<u8> {
    let mut out = Vec::with_capacity((dst_w * dst_h * 4) as usize);
    for y in 0..dst_h {
        let sy = (y as u64 * src_h as u64 / dst_h.max(1) as u64) as u32;
        for x in 0..dst_w {
            let sx = (x as u64 * src_w as u64 / dst_w.max(1) as u64) as u32;
            let start = ((sy * src_w + sx) * 4) as usize;
            out.extend_from_slice(&pixels[start..start + 4]);
        }
    }
    out
}

struct PackUniforms<'a> {
    project: &'a Project,
    lights: &'a Lights,
    item: &'a DrawItem,
    view_projection: Mat4,
    prev_view_projection: Mat4,
    prev_model: Mat4,
    light_vps: [Mat4; 4],
    cascade_splits: [f32; 4],
    cascades: u32,
    shadow_enabled: bool,
    shadow_size: u32,
    camera_pos: Vec3,
    camera_far: f32,
    frame: u64,
    env_levels: u32,
    env_mode: f32,
    sh_coeffs: [[f32; 3]; 9],
    bg_right: Vec3,
    bg_up: Vec3,
    bg_forward: Vec3,
    tan_half: f32,
    aspect: f32,
}

fn normalize(v: Vec3) -> Vec3 {
    let len = v.length();
    if len < 1e-9 {
        Vec3::new(0.0, 1.0, 0.0)
    } else {
        Vec3::new(v.x / len, v.y / len, v.z / len)
    }
}

fn cross(a: Vec3, b: Vec3) -> Vec3 {
    Vec3::new(
        a.y * b.z - a.z * b.y,
        a.z * b.x - a.x * b.z,
        a.x * b.y - a.y * b.x,
    )
}

fn pack_uniforms(args: &PackUniforms) -> Vec<u8> {
    let look = &args.project.look;
    let lights = args.lights;
    let item = args.item;
    let material = &item.material;
    let mut v: Vec<f32> = Vec::with_capacity(612);
    let push4 = |v: &mut Vec<f32>, x: f32, y: f32, z: f32, w: f32| {
        v.extend_from_slice(&[x, y, z, w]);
    };
    v.extend_from_slice(&(args.view_projection * item.model).0);
    v.extend_from_slice(&item.model.0);
    v.extend_from_slice(&(args.prev_view_projection * args.prev_model).0);
    for vp in args.light_vps {
        v.extend_from_slice(&vp.0);
    }
    v.extend_from_slice(&args.cascade_splits);
    v.extend_from_slice(&item.base_color);
    push4(
        &mut v,
        item.emissive[0],
        item.emissive[1],
        item.emissive[2],
        item.metallic,
    );
    // params: roughness, alpha_cutoff, receive_shadow, pbr.
    let pbr = look.pbr_enabled || material.advanced_features();
    push4(
        &mut v,
        item.roughness,
        item.alpha_cutoff,
        if item.receive_shadow { 1.0 } else { 0.0 },
        if pbr { 1.0 } else { 0.0 },
    );
    push4(
        &mut v,
        args.camera_pos.x,
        args.camera_pos.y,
        args.camera_pos.z,
        1.0,
    );
    let units = lights.units;
    let shadow_bias = match &lights.directional {
        Some(light) => {
            let dir = normalize(light.direction);
            let rgb = light_rgb(light.color, light.color_temperature_kelvin);
            let intensity = light.intensity * units.directional_scale();
            push4(&mut v, dir.x, dir.y, dir.z, intensity);
            push4(&mut v, rgb[0], rgb[1], rgb[2], light.color.a);
            light.shadow_bias
        }
        None => {
            push4(&mut v, 0.0, 1.0, 0.0, 0.0);
            push4(&mut v, 0.0, 0.0, 0.0, 0.0);
            0.0005
        }
    };
    // ambient: rgb color, w intensity (legacy layout).
    {
        let ambient = &lights.ambient;
        let rgb = light_rgb(ambient.color, ambient.color_temperature_kelvin);
        push4(
            &mut v,
            rgb[0],
            rgb[1],
            rgb[2],
            ambient.intensity * units.directional_scale(),
        );
    }
    match &lights.hemisphere {
        Some(light) => {
            push4(
                &mut v,
                light.sky_color.r,
                light.sky_color.g,
                light.sky_color.b,
                light.intensity * units.directional_scale(),
            );
            push4(
                &mut v,
                light.ground_color.r,
                light.ground_color.g,
                light.ground_color.b,
                1.0,
            );
        }
        None => {
            push4(&mut v, 0.0, 0.0, 0.0, -1.0);
            push4(&mut v, 0.0, 0.0, 0.0, 1.0);
        }
    }
    match &look.fog {
        Some(fog) => {
            push4(&mut v, fog.color.r, fog.color.g, fog.color.b, fog.color.a);
            push4(
                &mut v,
                match fog.mode {
                    rm_core::FogMode::Linear => 0.0,
                    rm_core::FogMode::Exponential => 1.0,
                },
                fog.near,
                fog.far,
                fog.density,
            );
        }
        None => {
            push4(&mut v, 0.0, 0.0, 0.0, 1.0);
            push4(&mut v, -1.0, 0.0, 1.0, 0.0);
        }
    }
    // shadow_params: enabled, bias, atlas texel, cascade count.
    push4(
        &mut v,
        if args.shadow_enabled { 1.0 } else { 0.0 },
        shadow_bias,
        1.0 / (args.shadow_size * args.cascades.max(1)) as f32,
        args.cascades as f32,
    );
    push4(
        &mut v,
        look.shadow.pcf_radius as f32,
        look.shadow.softness,
        look.shadow.normal_bias,
        look.shadow.contact_strength,
    );
    let points: Vec<_> = lights.point.iter().take(8).collect();
    let spots: Vec<_> = lights.spot.iter().take(8).collect();
    let areas: Vec<_> = lights.area.iter().take(4).collect();
    push4(
        &mut v,
        points.len() as f32,
        spots.len() as f32,
        areas.len() as f32,
        args.env_levels as f32,
    );
    // Uniform arrays are contiguous per field: pos[8], color[8],
    // params[8] (never interleaved per light).
    for i in 0..8 {
        match points.get(i) {
            Some(light) => push4(
                &mut v,
                light.position.x,
                light.position.y,
                light.position.z,
                1.0,
            ),
            None => push4(&mut v, 0.0, 0.0, 0.0, 0.0),
        }
    }
    for i in 0..8 {
        match points.get(i) {
            Some(light) => {
                let rgb = light_rgb(light.color, light.color_temperature_kelvin);
                push4(
                    &mut v,
                    rgb[0],
                    rgb[1],
                    rgb[2],
                    light.intensity * units.point_scale(),
                );
            }
            None => push4(&mut v, 0.0, 0.0, 0.0, 0.0),
        }
    }
    for i in 0..8 {
        match points.get(i) {
            Some(light) => push4(&mut v, light.range, 0.0, 0.0, 0.0),
            None => push4(&mut v, 0.0, 0.0, 0.0, 0.0),
        }
    }
    for i in 0..8 {
        match spots.get(i) {
            Some(light) => push4(
                &mut v,
                light.position.x,
                light.position.y,
                light.position.z,
                1.0,
            ),
            None => push4(&mut v, 0.0, 0.0, 0.0, 0.0),
        }
    }
    for i in 0..8 {
        match spots.get(i) {
            Some(light) => {
                let dir = normalize(light.direction);
                push4(&mut v, dir.x, dir.y, dir.z, 0.0);
            }
            None => push4(&mut v, 0.0, 0.0, 0.0, 0.0),
        }
    }
    for i in 0..8 {
        match spots.get(i) {
            Some(light) => {
                let rgb = light_rgb(light.color, light.color_temperature_kelvin);
                push4(
                    &mut v,
                    rgb[0],
                    rgb[1],
                    rgb[2],
                    light.intensity * units.point_scale(),
                );
            }
            None => push4(&mut v, 0.0, 0.0, 0.0, 0.0),
        }
    }
    for i in 0..8 {
        match spots.get(i) {
            // spot_params: range, cos(inner), cos(outer), 0.
            Some(light) => push4(
                &mut v,
                light.range,
                light.inner_cone_degrees.to_radians().cos(),
                light.outer_cone_degrees.to_radians().cos(),
                0.0,
            ),
            None => push4(&mut v, 0.0, 0.0, 0.0, 0.0),
        }
    }
    // Area arrays: pos, dir(+width), right(+height), up, color,
    // params(range).
    let area_frame = |light: &rm_core::materials::AreaLight| {
        let dir = normalize(light.direction);
        let reference = if dir.y.abs() > 0.95 {
            Vec3::new(1.0, 0.0, 0.0)
        } else {
            Vec3::new(0.0, 1.0, 0.0)
        };
        let right = normalize(cross(reference, dir));
        let up = cross(dir, right);
        (dir, right, up)
    };
    for i in 0..4 {
        match areas.get(i) {
            Some(light) => push4(
                &mut v,
                light.position.x,
                light.position.y,
                light.position.z,
                1.0,
            ),
            None => push4(&mut v, 0.0, 0.0, 0.0, 0.0),
        }
    }
    for i in 0..4 {
        match areas.get(i) {
            Some(light) => {
                let (dir, _, _) = area_frame(light);
                push4(&mut v, dir.x, dir.y, dir.z, light.width);
            }
            None => push4(&mut v, 0.0, -1.0, 0.0, 0.0),
        }
    }
    for i in 0..4 {
        match areas.get(i) {
            Some(light) => {
                let (_, right, _) = area_frame(light);
                push4(&mut v, right.x, right.y, right.z, light.height);
            }
            None => push4(&mut v, 1.0, 0.0, 0.0, 0.0),
        }
    }
    for i in 0..4 {
        match areas.get(i) {
            Some(light) => {
                let (_, _, up) = area_frame(light);
                push4(&mut v, up.x, up.y, up.z, 0.0);
            }
            None => push4(&mut v, 0.0, 1.0, 0.0, 0.0),
        }
    }
    for i in 0..4 {
        match areas.get(i) {
            Some(light) => {
                let rgb = light_rgb(light.color, light.color_temperature_kelvin);
                push4(
                    &mut v,
                    rgb[0],
                    rgb[1],
                    rgb[2],
                    light.intensity * units.area_scale(),
                );
            }
            None => push4(&mut v, 0.0, 0.0, 0.0, 0.0),
        }
    }
    for i in 0..4 {
        match areas.get(i) {
            Some(light) => push4(&mut v, light.range, 0.0, 0.0, 0.0),
            None => push4(&mut v, 0.0, 0.0, 0.0, 0.0),
        }
    }
    push4(
        &mut v,
        material.clearcoat,
        material.clearcoat_roughness,
        material.sheen,
        material.anisotropy,
    );
    push4(
        &mut v,
        material.transmission,
        material.ior,
        material.thickness,
        material.subsurface,
    );
    push4(
        &mut v,
        material.iridescence,
        material.normal_scale,
        material.ao_strength,
        material.emissive_intensity,
    );
    push4(
        &mut v,
        material.sheen_color.r,
        material.sheen_color.g,
        material.sheen_color.b,
        0.0,
    );
    push4(
        &mut v,
        material.subsurface_color.r,
        material.subsurface_color.g,
        material.subsurface_color.b,
        0.0,
    );
    push4(
        &mut v,
        material.attenuation_color.r,
        material.attenuation_color.g,
        material.attenuation_color.b,
        0.0,
    );
    for binding in &item.slots {
        let uv = binding.as_ref().map(|b| b.uv).unwrap_or_default();
        push4(&mut v, uv.offset.x, uv.offset.y, uv.tiling.x, uv.tiling.y);
    }
    for (slot, binding) in item.slots.iter().enumerate() {
        // uv_b: cos(rotation), sin(rotation), present, extra.
        let binding = binding.as_ref();
        let uv = binding.map(|b| b.uv).unwrap_or_default();
        let present = if binding.is_some() || (slot == 0 && item.texture_key.is_some()) {
            1.0
        } else {
            0.0
        };
        let extra = if slot == 0 {
            material.anisotropy_rotation.to_radians()
        } else {
            0.0
        };
        let rotation = uv.rotation_degrees.to_radians();
        push4(&mut v, rotation.cos(), rotation.sin(), present, extra);
    }
    let env = look.environment.as_ref();
    push4(
        &mut v,
        env.map(|e| e.intensity).unwrap_or(1.0),
        env.map(|e| e.rotation_degrees.to_radians()).unwrap_or(0.0),
        env.map(|e| e.irradiance_strength).unwrap_or(1.0),
        args.env_mode,
    );
    for coeff in args.sh_coeffs {
        push4(&mut v, coeff[0], coeff[1], coeff[2], 0.0);
    }
    push4(
        &mut v,
        look.debug_view.shader_code(),
        item.object_id as f32,
        args.camera_far,
        args.frame as f32,
    );
    // bg_right.w = tan(fov/2)*aspect, bg_up.w = tan(fov/2).
    push4(
        &mut v,
        args.bg_right.x,
        args.bg_right.y,
        args.bg_right.z,
        args.tan_half * args.aspect,
    );
    push4(
        &mut v,
        args.bg_up.x,
        args.bg_up.y,
        args.bg_up.z,
        args.tan_half,
    );
    push4(
        &mut v,
        args.bg_forward.x,
        args.bg_forward.y,
        args.bg_forward.z,
        if look.debug_view == DebugView::Environment {
            1.0
        } else {
            0.0
        },
    );
    debug_assert_eq!(v.len(), 612, "scene uniform float count");
    pack_f32s(&v)
}

struct PackPost<'a> {
    project: &'a Project,
    exposure: f32,
    frame: u64,
    width: u32,
    height: u32,
    blur_dir: [f32; 2],
    camera: &'a rm_core::Camera,
    aspect: f32,
    view: Mat4,
    post_order: &'a [PostEffectKind],
    bloom_active: bool,
    dof_active: bool,
    post_on: bool,
}

fn pack_post(args: &PackPost) -> Vec<u8> {
    let look = &args.project.look;
    let post_on = args.post_on;
    let mut v: Vec<f32> = Vec::with_capacity(88);
    let push4 = |v: &mut Vec<f32>, x: f32, y: f32, z: f32, w: f32| {
        v.extend_from_slice(&[x, y, z, w]);
    };
    // Preview profile bypasses grading/tone mapping/bloom
    // (post pass still converts HDR to sRGB + upscales).
    let (exposure, saturation, contrast, vignette) = if post_on {
        (args.exposure, look.saturation, look.contrast, look.vignette)
    } else {
        (1.0, 1.0, 1.0, 0.0)
    };
    let (lift, gamma, gain) = if post_on {
        (look.lift, look.gamma, look.gain)
    } else {
        (Vec3::ZERO, Vec3::ONE, Vec3::ONE)
    };
    push4(&mut v, exposure, saturation, contrast, vignette);
    push4(&mut v, lift.x, lift.y, lift.z, 0.0);
    push4(&mut v, gamma.x, gamma.y, gamma.z, 0.0);
    push4(&mut v, gain.x, gain.y, gain.z, 0.0);
    // bloom: intensity, tone_mapping, bloom_enabled, motion_legacy.
    push4(
        &mut v,
        look.bloom.intensity,
        if post_on {
            match look.tone_mapping {
                rm_core::ToneMapping::None => 0.0,
                rm_core::ToneMapping::Aces => 1.0,
                rm_core::ToneMapping::Reinhard => 2.0,
            }
        } else {
            0.0
        },
        if args.bloom_active { 1.0 } else { 0.0 },
        if post_on { look.motion_blur } else { 0.0 },
    );
    push4(
        &mut v,
        1.0 / args.width as f32,
        1.0 / args.height as f32,
        args.blur_dir[0],
        args.blur_dir[1],
    );
    // bright: threshold, radius, dof_enabled, dof_legacy_amount.
    push4(
        &mut v,
        look.bloom.threshold,
        look.bloom.radius,
        if args.dof_active && look.dof.enabled {
            1.0
        } else {
            0.0
        },
        if post_on { look.depth_of_field } else { 0.0 },
    );
    push4(
        &mut v,
        if post_on { look.temperature } else { 0.0 },
        if post_on { look.tint } else { 0.0 },
        if post_on { look.white_point } else { 0.0 },
        if post_on { look.highlight_rolloff } else { 0.0 },
    );
    let focus = look.dof.focus_at(args.frame, args.project.duration_frames);
    push4(
        &mut v,
        focus,
        look.dof.aperture,
        look.dof.max_blur,
        args.camera.near,
    );
    let f = 1.0 / (args.camera.fov_degrees.to_radians() / 2.0).tan();
    push4(&mut v, args.camera.far, f / args.aspect, f, args.aspect);
    // ssao: radius, intensity (0 = off), samples, bias.
    let ssao_on = post_on && look.ssao.enabled && args.post_order.contains(&PostEffectKind::Ssao);
    push4(
        &mut v,
        look.ssao.radius,
        if ssao_on { look.ssao.intensity } else { 0.0 },
        look.ssao.samples.max(1) as f32,
        look.ssao.bias,
    );
    // ssr: intensity (0 = off), max_distance, steps, fallback.
    let ssr_on = post_on && look.ssr.enabled && args.post_order.contains(&PostEffectKind::Ssr);
    push4(
        &mut v,
        if ssr_on { look.ssr.intensity } else { 0.0 },
        look.ssr.max_distance,
        look.ssr.steps as f32,
        match look.ssr.fallback {
            rm_core::materials::SsrFallback::Environment => 0.0,
            rm_core::materials::SsrFallback::None => 1.0,
        },
    );
    // lens: grain amount, grain seed, chromatic aberration,
    // distortion. Lens stage bypass zeroes the whole stage.
    let lens_on = post_on && args.post_order.contains(&PostEffectKind::Lens);
    push4(
        &mut v,
        if lens_on { look.lens.grain_amount } else { 0.0 },
        look.lens.grain_seed as f32,
        if lens_on {
            look.lens.chromatic_aberration
        } else {
            0.0
        },
        if lens_on { look.lens.distortion } else { 0.0 },
    );
    // misc: frame, debug_on, contact_strength, lut_intensity.
    let lut_intensity = if post_on {
        look.lut.as_ref().map(|lut| lut.intensity).unwrap_or(0.0)
    } else {
        0.0
    };
    push4(
        &mut v,
        args.frame as f32,
        if look.debug_view != DebugView::None && look.debug_view != DebugView::Beauty {
            1.0
        } else {
            0.0
        },
        if post_on {
            look.shadow.contact_strength
        } else {
            0.0
        },
        lut_intensity,
    );
    // Color stage order (grading 0, lut 1, lens 2, end -1),
    // eight slots across stage_order + stage_order2.
    let mut stages = [-1.0f32; 8];
    if post_on {
        let mut index = 0;
        for effect in args.post_order {
            let code = match effect {
                PostEffectKind::Grading => Some(0.0),
                PostEffectKind::Lut => Some(1.0),
                PostEffectKind::Lens => Some(2.0),
                _ => None,
            };
            if let Some(code) = code {
                if index < 8 {
                    stages[index] = code;
                    index += 1;
                }
            }
        }
    } else {
        stages[0] = 0.0;
    }
    push4(&mut v, stages[0], stages[1], stages[2], stages[3]);
    push4(&mut v, stages[4], stages[5], stages[6], stages[7]);
    let motion_on = post_on
        && look.motion_blur_settings.enabled
        && args.post_order.contains(&PostEffectKind::MotionBlur);
    push4(
        &mut v,
        if motion_on { 1.0 } else { 0.0 },
        look.motion_blur_settings.shutter_angle / 360.0,
        look.motion_blur_settings.samples as f32,
        0.0,
    );
    v.extend_from_slice(&args.view.0);
    // Environment average color for SSR fallback.
    let env_avg = match &look.environment {
        Some(settings) => {
            let image = rm_core::materials::procedural_environment(settings.preset, 16, 8);
            let mut sum = [0.0f32; 3];
            for pixel in &image {
                sum[0] += pixel[0];
                sum[1] += pixel[1];
                sum[2] += pixel[2];
            }
            let n = image.len().max(1) as f32;
            [sum[0] / n, sum[1] / n, sum[2] / n]
        }
        None => [0.1, 0.1, 0.12],
    };
    push4(&mut v, env_avg[0], env_avg[1], env_avg[2], 0.0);
    debug_assert_eq!(v.len(), 88, "post uniform float count");
    pack_f32s(&v)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn built_in_shaders_pass_validation() {
        for source in [SCENE_SHADER, SHADOW_SHADER, POST_SHADER] {
            let diagnostics = rm_core::materials::validate_wgsl(source);
            assert!(diagnostics.is_empty(), "{diagnostics:?}");
        }
    }
}
