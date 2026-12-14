//! Compositor blend modes: CPU reference + GPU parity
//! (RM-0537).
//!
//! `blend_images` is the CPU implementation of the twelve
//! compositor blend modes with per-pixel mask, opacity, and
//! a top-layer effect. `rm_render::gpu_compositor` implements
//! the identical math in a wgpu compute shader; the parity
//! tests below run every mode, the mask path, and every
//! effect through both and require agreement within 2 LSB
//! (f32 rounding differences only).
//!
//! Semantics (sRGB-encoded byte space, matching
//! `blend_pixel`): `weight = opacity * top_alpha * mask`,
//! `rgb = mix(base_rgb, blend(base_rgb, effect(top_rgb)), weight)`,
//! `alpha = base_alpha + weight * (1 - base_alpha)`.
//! `Normal` over an opaque base reproduces `blend_pixel`.

use rm_render::gpu_compositor::{GpuBlendMode, GpuCompositeEffect};
use rm_render::Renderer;

use crate::CompositorError;

/// Compositor blend modes (per-channel, byte-space).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlendMode {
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

impl BlendMode {
    pub fn all() -> [BlendMode; 12] {
        [
            BlendMode::Normal,
            BlendMode::Multiply,
            BlendMode::Screen,
            BlendMode::Overlay,
            BlendMode::SoftLight,
            BlendMode::HardLight,
            BlendMode::Difference,
            BlendMode::Exclusion,
            BlendMode::Darken,
            BlendMode::Lighten,
            BlendMode::ColorDodge,
            BlendMode::ColorBurn,
        ]
    }

    pub fn name(&self) -> &'static str {
        self.to_gpu().name()
    }

    pub fn to_gpu(&self) -> GpuBlendMode {
        match self {
            BlendMode::Normal => GpuBlendMode::Normal,
            BlendMode::Multiply => GpuBlendMode::Multiply,
            BlendMode::Screen => GpuBlendMode::Screen,
            BlendMode::Overlay => GpuBlendMode::Overlay,
            BlendMode::SoftLight => GpuBlendMode::SoftLight,
            BlendMode::HardLight => GpuBlendMode::HardLight,
            BlendMode::Difference => GpuBlendMode::Difference,
            BlendMode::Exclusion => GpuBlendMode::Exclusion,
            BlendMode::Darken => GpuBlendMode::Darken,
            BlendMode::Lighten => GpuBlendMode::Lighten,
            BlendMode::ColorDodge => GpuBlendMode::ColorDodge,
            BlendMode::ColorBurn => GpuBlendMode::ColorBurn,
        }
    }
}

/// Effect applied to the top layer's RGB before blending.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CompositeEffect {
    None,
    Invert,
    /// Multiply RGB by the factor (clamped to 0..=1).
    Brightness(f32),
    Grayscale,
}

impl CompositeEffect {
    pub fn to_gpu(&self) -> GpuCompositeEffect {
        match self {
            CompositeEffect::None => GpuCompositeEffect::None,
            CompositeEffect::Invert => GpuCompositeEffect::Invert,
            CompositeEffect::Brightness(amount) => GpuCompositeEffect::Brightness(*amount),
            CompositeEffect::Grayscale => GpuCompositeEffect::Grayscale,
        }
    }
}

/// One blend-mode channel, inputs/outputs in 0..=1. This is
/// the formula set the GPU shader mirrors exactly.
pub fn blend_channel(mode: BlendMode, base: f32, top: f32) -> f32 {
    let result = match mode {
        BlendMode::Normal => top,
        BlendMode::Multiply => base * top,
        BlendMode::Screen => 1.0 - (1.0 - base) * (1.0 - top),
        BlendMode::Overlay => {
            if base < 0.5 {
                2.0 * base * top
            } else {
                1.0 - 2.0 * (1.0 - base) * (1.0 - top)
            }
        }
        BlendMode::SoftLight => {
            if top < 0.5 {
                base - (1.0 - 2.0 * top) * base * (1.0 - base)
            } else {
                base + (2.0 * top - 1.0) * (base.sqrt() - base)
            }
        }
        BlendMode::HardLight => {
            if top < 0.5 {
                2.0 * base * top
            } else {
                1.0 - 2.0 * (1.0 - base) * (1.0 - top)
            }
        }
        BlendMode::Difference => (base - top).abs(),
        BlendMode::Exclusion => base + top - 2.0 * base * top,
        BlendMode::Darken => base.min(top),
        BlendMode::Lighten => base.max(top),
        BlendMode::ColorDodge => {
            if top >= 1.0 {
                1.0
            } else {
                (base / (1.0 - top)).min(1.0)
            }
        }
        BlendMode::ColorBurn => {
            if top <= 0.0 {
                0.0
            } else {
                1.0 - ((1.0 - base) / top).min(1.0)
            }
        }
    };
    result.clamp(0.0, 1.0)
}

fn apply_effect(effect: CompositeEffect, rgb: [f32; 3]) -> [f32; 3] {
    match effect {
        CompositeEffect::None => rgb,
        CompositeEffect::Invert => [1.0 - rgb[0], 1.0 - rgb[1], 1.0 - rgb[2]],
        CompositeEffect::Brightness(amount) => [
            (rgb[0] * amount).clamp(0.0, 1.0),
            (rgb[1] * amount).clamp(0.0, 1.0),
            (rgb[2] * amount).clamp(0.0, 1.0),
        ],
        CompositeEffect::Grayscale => {
            let luma = 0.2126 * rgb[0] + 0.7152 * rgb[1] + 0.0722 * rgb[2];
            [luma, luma, luma]
        }
    }
}

fn validate(
    base: &[u8],
    top: &[u8],
    width: u32,
    height: u32,
    mask: Option<&[u8]>,
) -> Result<usize, CompositorError> {
    let pixels = (width as usize)
        .checked_mul(height as usize)
        .ok_or_else(|| {
            CompositorError::Validation(format!("dimensions {width}x{height} overflow"))
        })?;
    let expected = pixels * 4;
    if base.len() != expected || top.len() != expected {
        return Err(CompositorError::Validation(format!(
            "blend inputs must be {expected} bytes for {width}x{height}, got base={} top={}",
            base.len(),
            top.len()
        )));
    }
    if let Some(mask) = mask {
        if mask.len() != pixels {
            return Err(CompositorError::Validation(format!(
                "blend mask must be {pixels} bytes for {width}x{height}, got {}",
                mask.len()
            )));
        }
    }
    Ok(pixels)
}

/// CPU blend of `top` over `base` (tight RGBA8). The GPU
/// twin is [`blend_images_gpu`].
#[allow(clippy::too_many_arguments)]
pub fn blend_images(
    base: &[u8],
    top: &[u8],
    width: u32,
    height: u32,
    mode: BlendMode,
    opacity: f32,
    mask: Option<&[u8]>,
    effect: CompositeEffect,
) -> Result<Vec<u8>, CompositorError> {
    validate(base, top, width, height, mask)?;
    let opacity = opacity.clamp(0.0, 1.0);
    let mut out = Vec::with_capacity(base.len());
    for (index, (base_px, top_px)) in base.chunks_exact(4).zip(top.chunks_exact(4)).enumerate() {
        let base_rgb = [
            base_px[0] as f32 / 255.0,
            base_px[1] as f32 / 255.0,
            base_px[2] as f32 / 255.0,
        ];
        let base_alpha = base_px[3] as f32 / 255.0;
        let top_rgb = apply_effect(
            effect,
            [
                top_px[0] as f32 / 255.0,
                top_px[1] as f32 / 255.0,
                top_px[2] as f32 / 255.0,
            ],
        );
        let top_alpha = top_px[3] as f32 / 255.0;
        let mask_value = mask.map(|m| m[index] as f32 / 255.0).unwrap_or(1.0);
        let weight = opacity * top_alpha * mask_value;
        for channel in 0..3 {
            let blended = blend_channel(mode, base_rgb[channel], top_rgb[channel]);
            let value = base_rgb[channel] * (1.0 - weight) + blended * weight;
            out.push((value.clamp(0.0, 1.0) * 255.0).round() as u8);
        }
        let alpha = base_alpha + weight * (1.0 - base_alpha);
        out.push((alpha.clamp(0.0, 1.0) * 255.0).round() as u8);
    }
    Ok(out)
}

/// GPU blend of `top` over `base` on the renderer's device
/// (RM-0537); identical semantics to [`blend_images`].
#[allow(clippy::too_many_arguments)]
pub fn blend_images_gpu(
    renderer: &Renderer,
    base: &[u8],
    top: &[u8],
    width: u32,
    height: u32,
    mode: BlendMode,
    opacity: f32,
    mask: Option<&[u8]>,
    effect: CompositeEffect,
) -> Result<Vec<u8>, CompositorError> {
    validate(base, top, width, height, mask)?;
    renderer
        .gpu_composite(
            base,
            top,
            width,
            height,
            mode.to_gpu(),
            opacity,
            mask,
            effect.to_gpu(),
        )
        .map_err(|error| CompositorError::Validation(format!("gpu composite: {error}")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::blend_pixel;
    use rm_core::SrgbColor;

    /// Deterministic pseudo-random image (LCG), alpha varied.
    fn test_image(width: u32, height: u32, seed: u32) -> Vec<u8> {
        let mut state = seed;
        let mut next = move || {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            (state >> 24) as u8
        };
        (0..width * height * 4).map(|_| next()).collect()
    }

    fn max_diff(a: &[u8], b: &[u8]) -> u32 {
        a.iter()
            .zip(b.iter())
            .map(|(x, y)| (*x as i32 - *y as i32).unsigned_abs())
            .max()
            .unwrap_or(0)
    }

    #[test]
    fn normal_blend_matches_blend_pixel_over_opaque_base() {
        let mut dst = [40u8, 90, 160, 255];
        blend_pixel(&mut dst, SrgbColor::new(200, 30, 90, 128), 0.75);
        let out = blend_images(
            &[40, 90, 160, 255],
            &[200, 30, 90, 128],
            1,
            1,
            BlendMode::Normal,
            0.75,
            None,
            CompositeEffect::None,
        )
        .expect("cpu blend");
        assert!(
            max_diff(&out, &dst) <= 1,
            "cpu {out:?} vs blend_pixel {dst:?}"
        );
    }

    #[test]
    fn cpu_blend_known_values_and_validation() {
        // Multiply opaque: (128,32,0) as in the GPU test.
        let out = blend_images(
            &[128, 64, 255, 255],
            &[255, 128, 0, 255],
            1,
            1,
            BlendMode::Multiply,
            1.0,
            None,
            CompositeEffect::None,
        )
        .expect("multiply");
        assert_eq!(out, vec![128, 32, 0, 255]);
        // Mask 0 keeps the base untouched for every mode.
        for mode in BlendMode::all() {
            let out = blend_images(
                &[10, 20, 30, 200],
                &[250, 240, 230, 255],
                1,
                1,
                mode,
                1.0,
                Some(&[0]),
                CompositeEffect::Invert,
            )
            .expect("masked blend");
            assert_eq!(out, vec![10, 20, 30, 200], "mode {}", mode.name());
        }
        assert!(blend_images(
            &[0; 4],
            &[0; 8],
            1,
            1,
            BlendMode::Normal,
            1.0,
            None,
            CompositeEffect::None
        )
        .is_err());
        assert!(blend_images(
            &[0; 4],
            &[0; 4],
            1,
            1,
            BlendMode::Normal,
            1.0,
            Some(&[0, 0]),
            CompositeEffect::None
        )
        .is_err());
    }

    /// RM-0537 parity: every blend mode, mask on/off, and
    /// every effect, GPU compute vs CPU reference.
    #[test]
    fn gpu_cpu_compositor_parity_all_modes_mask_effects() {
        let renderer = match Renderer::new(true) {
            Ok(renderer) => renderer,
            Err(error) => {
                eprintln!("skipping GPU/CPU compositor parity test: {error}");
                return;
            }
        };
        let (width, height) = (37, 23);
        let base = test_image(width, height, 0x1234_5678);
        let top = test_image(width, height, 0x9abc_def0);
        let mask: Vec<u8> = (0..width * height)
            .map(|i| ((i * 37) % 256) as u8)
            .collect();
        for mode in BlendMode::all() {
            for (opacity, mask_arg) in [(1.0, None), (0.65, Some(mask.as_slice()))] {
                let cpu = blend_images(
                    &base,
                    &top,
                    width,
                    height,
                    mode,
                    opacity,
                    mask_arg,
                    CompositeEffect::None,
                )
                .expect("cpu blend");
                let gpu = blend_images_gpu(
                    &renderer,
                    &base,
                    &top,
                    width,
                    height,
                    mode,
                    opacity,
                    mask_arg,
                    CompositeEffect::None,
                )
                .expect("gpu blend");
                let diff = max_diff(&cpu, &gpu);
                assert!(
                    diff <= 2,
                    "mode {} opacity {opacity} mask={} max diff {diff} LSB",
                    mode.name(),
                    mask_arg.is_some()
                );
            }
        }
        for effect in [
            CompositeEffect::Invert,
            CompositeEffect::Brightness(1.4),
            CompositeEffect::Brightness(0.5),
            CompositeEffect::Grayscale,
        ] {
            let cpu = blend_images(
                &base,
                &top,
                width,
                height,
                BlendMode::Overlay,
                0.8,
                Some(&mask),
                effect,
            )
            .expect("cpu effect blend");
            let gpu = blend_images_gpu(
                &renderer,
                &base,
                &top,
                width,
                height,
                BlendMode::Overlay,
                0.8,
                Some(&mask),
                effect,
            )
            .expect("gpu effect blend");
            let diff = max_diff(&cpu, &gpu);
            assert!(diff <= 2, "effect {effect:?} max diff {diff} LSB");
        }
    }
}
