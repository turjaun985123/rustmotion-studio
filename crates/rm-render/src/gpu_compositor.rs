//! GPU compositor blend execution (RM-0537 GPU leg).
//!
//! A wgpu compute shader blends two same-sized RGBA8 images
//! with the compositor blend modes, an optional per-pixel
//! mask, opacity, and an effect applied to the top layer.
//! The CPU reference with identical math lives in
//! `rm-compositor::blend`; parity tests there compare every
//! mode/mask/effect against this path within 2 LSB.
//!
//! Semantics (shared with the CPU reference, sRGB-encoded
//! byte space, matching `rm-compositor::blend_pixel`):
//! `weight = opacity * top_alpha * mask`,
//! `rgb = mix(base_rgb, blend(base_rgb, effect(top_rgb)), weight)`,
//! `alpha = base_alpha + weight * (1 - base_alpha)`.
//! `Normal` blend is the top color itself, so over an opaque
//! base it reproduces `blend_pixel` exactly.

use std::sync::mpsc;

use crate::{RenderError, Renderer};

/// Compositor blend modes (per-channel, byte-space).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GpuBlendMode {
    Normal,
    Multiply,
    Screen,
    Overlay,
    SoftLight,
    HardLight,
    Difference,
    Exclusion,
    Darken,
    Lighten,
    ColorDodge,
    ColorBurn,
}

impl GpuBlendMode {
    pub fn all() -> [GpuBlendMode; 12] {
        [
            GpuBlendMode::Normal,
            GpuBlendMode::Multiply,
            GpuBlendMode::Screen,
            GpuBlendMode::Overlay,
            GpuBlendMode::SoftLight,
            GpuBlendMode::HardLight,
            GpuBlendMode::Difference,
            GpuBlendMode::Exclusion,
            GpuBlendMode::Darken,
            GpuBlendMode::Lighten,
            GpuBlendMode::ColorDodge,
            GpuBlendMode::ColorBurn,
        ]
    }

    pub fn name(&self) -> &'static str {
        match self {
            GpuBlendMode::Normal => "normal",
            GpuBlendMode::Multiply => "multiply",
            GpuBlendMode::Screen => "screen",
            GpuBlendMode::Overlay => "overlay",
            GpuBlendMode::SoftLight => "soft-light",
            GpuBlendMode::HardLight => "hard-light",
            GpuBlendMode::Difference => "difference",
            GpuBlendMode::Exclusion => "exclusion",
            GpuBlendMode::Darken => "darken",
            GpuBlendMode::Lighten => "lighten",
            GpuBlendMode::ColorDodge => "color-dodge",
            GpuBlendMode::ColorBurn => "color-burn",
        }
    }

    fn index(&self) -> u32 {
        match self {
            GpuBlendMode::Normal => 0,
            GpuBlendMode::Multiply => 1,
            GpuBlendMode::Screen => 2,
            GpuBlendMode::Overlay => 3,
            GpuBlendMode::SoftLight => 4,
            GpuBlendMode::HardLight => 5,
            GpuBlendMode::Difference => 6,
            GpuBlendMode::Exclusion => 7,
            GpuBlendMode::Darken => 8,
            GpuBlendMode::Lighten => 9,
            GpuBlendMode::ColorDodge => 10,
            GpuBlendMode::ColorBurn => 11,
        }
    }
}

/// Effect applied to the top layer's RGB before blending.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum GpuCompositeEffect {
    None,
    Invert,
    /// Multiply RGB by the factor (clamped to 0..=1).
    Brightness(f32),
    Grayscale,
}

impl GpuCompositeEffect {
    fn index_amount(&self) -> (u32, f32) {
        match self {
            GpuCompositeEffect::None => (0, 0.0),
            GpuCompositeEffect::Invert => (1, 0.0),
            GpuCompositeEffect::Brightness(amount) => (2, *amount),
            GpuCompositeEffect::Grayscale => (3, 0.0),
        }
    }
}

const BLEND_SHADER: &str = r#"
struct Params {
    width: u32,
    height: u32,
    mode: u32,
    effect: u32,
    opacity: f32,
    effect_amount: f32,
    use_mask: u32,
    _pad: u32,
};

@group(0) @binding(0) var<uniform> params: Params;
@group(0) @binding(1) var<storage, read> base_px: array<u32>;
@group(0) @binding(2) var<storage, read> top_px: array<u32>;
@group(0) @binding(3) var<storage, read> mask_px: array<f32>;
@group(0) @binding(4) var<storage, read_write> out_px: array<u32>;

fn unpack(packed: u32) -> vec4<f32> {
    return vec4<f32>(
        f32(packed & 0xffu),
        f32((packed >> 8u) & 0xffu),
        f32((packed >> 16u) & 0xffu),
        f32((packed >> 24u) & 0xffu),
    ) / 255.0;
}

fn pack(color: vec4<f32>) -> u32 {
    let c = clamp(color, vec4<f32>(0.0), vec4<f32>(1.0));
    let r = u32(round(c.r * 255.0));
    let g = u32(round(c.g * 255.0));
    let b = u32(round(c.b * 255.0));
    let a = u32(round(c.a * 255.0));
    return r | (g << 8u) | (b << 16u) | (a << 24u);
}

fn blend_channel(mode: u32, base: f32, top: f32) -> f32 {
    var result = top;
    switch mode {
        case 1u: { result = base * top; }
        case 2u: { result = 1.0 - (1.0 - base) * (1.0 - top); }
        case 3u: {
            if (base < 0.5) { result = 2.0 * base * top; }
            else { result = 1.0 - 2.0 * (1.0 - base) * (1.0 - top); }
        }
        case 4u: {
            if (top < 0.5) { result = base - (1.0 - 2.0 * top) * base * (1.0 - base); }
            else { result = base + (2.0 * top - 1.0) * (sqrt(base) - base); }
        }
        case 5u: {
            if (top < 0.5) { result = 2.0 * base * top; }
            else { result = 1.0 - 2.0 * (1.0 - base) * (1.0 - top); }
        }
        case 6u: { result = abs(base - top); }
        case 7u: { result = base + top - 2.0 * base * top; }
        case 8u: { result = min(base, top); }
        case 9u: { result = max(base, top); }
        case 10u: {
            if (top >= 1.0) { result = 1.0; }
            else { result = min(base / (1.0 - top), 1.0); }
        }
        case 11u: {
            if (top <= 0.0) { result = 0.0; }
            else { result = 1.0 - min((1.0 - base) / top, 1.0); }
        }
        default: { result = top; }
    }
    return clamp(result, 0.0, 1.0);
}

fn apply_effect(effect: u32, amount: f32, rgb: vec3<f32>) -> vec3<f32> {
    switch effect {
        case 1u: { return vec3<f32>(1.0) - rgb; }
        case 2u: { return clamp(rgb * amount, vec3<f32>(0.0), vec3<f32>(1.0)); }
        case 3u: {
            let luma = 0.2126 * rgb.r + 0.7152 * rgb.g + 0.0722 * rgb.b;
            return vec3<f32>(luma);
        }
        default: { return rgb; }
    }
}

@compute @workgroup_size(8, 8)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    if (gid.x >= params.width || gid.y >= params.height) {
        return;
    }
    let index = gid.y * params.width + gid.x;
    let base = unpack(base_px[index]);
    let top = unpack(top_px[index]);
    let top_rgb = apply_effect(params.effect, params.effect_amount, top.rgb);
    var mask = 1.0;
    if (params.use_mask != 0u) {
        mask = clamp(mask_px[index], 0.0, 1.0);
    }
    let weight = clamp(params.opacity, 0.0, 1.0) * top.a * mask;
    let blended = vec3<f32>(
        blend_channel(params.mode, base.r, top_rgb.r),
        blend_channel(params.mode, base.g, top_rgb.g),
        blend_channel(params.mode, base.b, top_rgb.b),
    );
    let rgb = mix(base.rgb, blended, weight);
    let alpha = base.a + weight * (1.0 - base.a);
    out_px[index] = pack(vec4<f32>(rgb, alpha));
}
"#;

fn storage_buffer(
    renderer: &Renderer,
    label: &str,
    data: &[u8],
    usage: wgpu::BufferUsages,
) -> wgpu::Buffer {
    let buffer = renderer.device.create_buffer(&wgpu::BufferDescriptor {
        label: Some(label),
        size: (data.len() as u64).max(4),
        usage: usage | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    if !data.is_empty() {
        renderer.queue.write_buffer(&buffer, 0, data);
    }
    buffer
}

/// Blend `top` over `base` (both tight RGBA8, `width`x`height`)
/// on the GPU. `mask` is one byte per pixel when present.
/// Returns tight RGBA8. Dimension mismatches are typed
/// errors; the compute dispatch itself never falls back to
/// CPU silently.
#[allow(clippy::too_many_arguments)]
pub fn gpu_composite(
    renderer: &Renderer,
    base: &[u8],
    top: &[u8],
    width: u32,
    height: u32,
    mode: GpuBlendMode,
    opacity: f32,
    mask: Option<&[u8]>,
    effect: GpuCompositeEffect,
) -> Result<Vec<u8>, RenderError> {
    renderer.check_device()?;
    let pixels = (width as usize)
        .checked_mul(height as usize)
        .ok_or_else(|| {
            RenderError::Asset(format!("composite dimensions {width}x{height} overflow"))
        })?;
    let expected = pixels * 4;
    if base.len() != expected || top.len() != expected {
        return Err(RenderError::Asset(format!(
            "composite inputs must be {expected} bytes for {width}x{height}, got base={} top={}",
            base.len(),
            top.len()
        )));
    }
    if let Some(mask) = mask {
        if mask.len() != pixels {
            return Err(RenderError::Asset(format!(
                "composite mask must be {pixels} bytes for {width}x{height}, got {}",
                mask.len()
            )));
        }
    }
    if pixels == 0 {
        return Ok(Vec::new());
    }
    let device = &renderer.device;
    let (effect_index, effect_amount) = effect.index_amount();
    let mut params = Vec::with_capacity(32);
    for value in [width, height, mode.index(), effect_index] {
        params.extend_from_slice(&value.to_le_bytes());
    }
    params.extend_from_slice(&opacity.clamp(0.0, 1.0).to_le_bytes());
    params.extend_from_slice(&effect_amount.to_le_bytes());
    params.extend_from_slice(&(mask.is_some() as u32).to_le_bytes());
    params.extend_from_slice(&0u32.to_le_bytes());

    let mask_floats: Vec<u8> = match mask {
        Some(mask) => mask
            .iter()
            .flat_map(|value| (*value as f32 / 255.0).to_le_bytes())
            .collect(),
        None => vec![0u8; 4],
    };
    let params_buffer = storage_buffer(
        renderer,
        "composite params",
        &params,
        wgpu::BufferUsages::UNIFORM,
    );
    let base_buffer = storage_buffer(
        renderer,
        "composite base",
        base,
        wgpu::BufferUsages::STORAGE,
    );
    let top_buffer = storage_buffer(renderer, "composite top", top, wgpu::BufferUsages::STORAGE);
    let mask_buffer = storage_buffer(
        renderer,
        "composite mask",
        &mask_floats,
        wgpu::BufferUsages::STORAGE,
    );
    let out_buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("composite output"),
        size: expected as u64,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
        mapped_at_creation: false,
    });
    let staging = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("composite staging"),
        size: expected as u64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });

    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("rustmotion composite blend shader"),
        source: wgpu::ShaderSource::Wgsl(BLEND_SHADER.into()),
    });
    let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("composite layout"),
        entries: &[
            wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::COMPUTE,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            },
            storage_entry(1, true),
            storage_entry(2, true),
            storage_entry(3, true),
            storage_entry(4, false),
        ],
    });
    let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("composite pipeline layout"),
        bind_group_layouts: &[Some(&layout)],
        immediate_size: 0,
    });
    let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some("composite blend pipeline"),
        layout: Some(&pipeline_layout),
        module: &shader,
        entry_point: Some("main"),
        compilation_options: Default::default(),
        cache: None,
    });
    let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("composite bind group"),
        layout: &layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: params_buffer.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: base_buffer.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: top_buffer.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 3,
                resource: mask_buffer.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 4,
                resource: out_buffer.as_entire_binding(),
            },
        ],
    });
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("composite encoder"),
    });
    {
        let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
            label: Some("composite blend pass"),
            timestamp_writes: None,
        });
        pass.set_pipeline(&pipeline);
        pass.set_bind_group(0, &bind_group, &[]);
        pass.dispatch_workgroups(width.div_ceil(8), height.div_ceil(8), 1);
    }
    encoder.copy_buffer_to_buffer(&out_buffer, 0, &staging, 0, expected as u64);
    renderer.queue.submit(Some(encoder.finish()));

    let slice = staging.slice(..);
    let (tx, rx) = mpsc::channel();
    slice.map_async(wgpu::MapMode::Read, move |result| {
        let _ = tx.send(result);
    });
    device
        .poll(wgpu::PollType::Wait {
            submission_index: None,
            timeout: None,
        })
        .map_err(|e| RenderError::Readback(format!("composite poll: {e}")))?;
    rx.recv()
        .map_err(|_| RenderError::Readback("composite map channel closed".into()))?
        .map_err(|e| RenderError::Readback(e.to_string()))?;
    let mapped = slice
        .get_mapped_range()
        .map_err(|e| RenderError::Readback(e.to_string()))?;
    let out = mapped.to_vec();
    drop(mapped);
    staging.unmap();
    Ok(out)
}

fn storage_entry(binding: u32, read_only: bool) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::COMPUTE,
        ty: wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Storage { read_only },
            has_dynamic_offset: false,
            min_binding_size: None,
        },
        count: None,
    }
}

impl Renderer {
    /// GPU compositor blend on this renderer's device
    /// (RM-0537); see [`gpu_composite`].
    #[allow(clippy::too_many_arguments)]
    pub fn gpu_composite(
        &self,
        base: &[u8],
        top: &[u8],
        width: u32,
        height: u32,
        mode: GpuBlendMode,
        opacity: f32,
        mask: Option<&[u8]>,
        effect: GpuCompositeEffect,
    ) -> Result<Vec<u8>, RenderError> {
        gpu_composite(self, base, top, width, height, mode, opacity, mask, effect)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gpu_composite_multiply_known_values() {
        let renderer = match Renderer::new(true) {
            Ok(renderer) => renderer,
            Err(error) => {
                eprintln!("skipping GPU compositor test: {error}");
                return;
            }
        };
        // 2x1: opaque base, opaque top, multiply at full
        // opacity: (128*255/255, 64*128/255, 255*0) = (128,32,0).
        let base = [128u8, 64, 255, 255, 10, 20, 30, 255];
        let top = [255u8, 128, 0, 255, 255, 255, 255, 128];
        let out = renderer
            .gpu_composite(
                &base,
                &top,
                2,
                1,
                GpuBlendMode::Multiply,
                1.0,
                None,
                GpuCompositeEffect::None,
            )
            .expect("gpu composite");
        assert_eq!(&out[0..4], &[128, 32, 0, 255]);
        // Second pixel: weight = 128/255, blend = base (top
        // white), so rgb stays base; alpha stays 255.
        assert_eq!(&out[4..8], &[10, 20, 30, 255]);
        assert!(renderer
            .gpu_composite(
                &base,
                &top,
                3,
                1,
                GpuBlendMode::Normal,
                1.0,
                None,
                GpuCompositeEffect::None
            )
            .is_err());
    }
}
