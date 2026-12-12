# Rendering: materials, lighting, shadows, post (Wave 3)

Wave 3 adds production render quality on top of the Phase 1–2
renderer. The design rule that protects existing projects:
**defaults reproduce the legacy image exactly.** A project whose
`look` requests no Wave 3 feature renders through the original
diffuse pipeline (golden frames byte-identical); enabling any
advanced feature switches that scene to the HDR pipeline
described here.

## Look settings

Per project (single-scene) or per scene (multi-scene), additive
in format v4 — older files parse with legacy defaults:

```ron
look: (
    pbr_enabled: true,
    tone_mapping: Aces,          // None | Aces | Reinhard
    exposure: 1.15,
    saturation: 1.1,
    contrast: 1.03,
    lift: (x: 0.0, y: 0.0, z: 0.0),
    gamma: (x: 1.0, y: 1.0, z: 1.0),
    gain: (x: 1.0, y: 1.0, z: 1.0),
    bloom: (enabled: true, threshold: 0.75, intensity: 0.7, radius: 3.0),
    vignette: 0.25,
    fog: Some((mode: Linear, near: 10.0, far: 28.0,
               color: (r: 0.03, g: 0.05, b: 0.09, a: 1.0))),
    render_profile: Standard,    // Preview | Standard | Film
)
```

The advanced (HDR) path runs when any of: PBR enabled, tone
mapping ≠ None, exposure/saturation/contrast ≠ 1, lift/gamma/gain
≠ identity, bloom enabled, vignette > 0, fog present, point/spot/
hemisphere lights present, or directional `cast_shadow: true`.

## Materials

```ron
material: (
    base_color: (r: 0.83, g: 0.55, b: 0.12, a: 1.0),  // linear
    metallic: 1.0,        // 0..=1
    roughness: 0.22,      // 0..=1
    emissive: (r: 1.6, g: 0.55, b: 0.1, a: 1.0),     // may exceed 1 (bloom)
    alpha_mode: Blend,    // Opaque | Mask | Blend
    alpha_cutoff: 0.5,    // Mask only
    double_sided: true,
    cast_shadow: true,
    receive_shadow: true,
)
```

With `pbr_enabled`, shading is Cook–Torrance GGX metallic-
roughness (Schlick Fresnel, Smith geometry). Without it, the
advanced pass still uses legacy diffuse for direct lights, so
fog/shadows/post can be adopted without changing material
response. glTF characters contribute their
`metallicFactor`/`roughnessFactor`/`emissiveFactor` and
`alphaMode: BLEND` now renders in the transparent pass instead
of erroring. Normal/occlusion/emissive *textures* and
metallic-roughness textures remain typed load errors (documented
deferral, not silent wrong pixels). There is no image-based
lighting yet, so polished metals reflect only direct lights —
ambient + hemisphere terms are the cheap indirect approximation.

Transparency: `Blend` items draw after opaque items, sorted
back-to-front by centroid distance, depth-write off,
alpha blending on. Sorting is per-object, not per-triangle.

## Lights

- **Directional** (existing) + `cast_shadow`, `shadow_bias`,
  `shadow_extent` (orthographic shadow camera half-extent).
- **Point** `lights.point: [...]` — position, color, intensity,
  range (0 = inverse-square only; otherwise quadratic falloff
  to zero at range). Max 8 shaded.
- **Spot** `lights.spot: [...]` — position, direction (shining
  toward), inner/outer cone degrees, range. Max 8 shaded.
- **Hemisphere** `lights.hemisphere` — sky/ground colors blended
  by normal Y, in addition to flat ambient.

Point/spot intensities are in candela-like units: with
inverse-square falloff, values around 10–40 are typical at
metre scale (see the showcase example).

## Shadows

Directional shadow mapping with a 3×3 PCF kernel. Casters:
opaque/mask primitives and characters with `cast_shadow`.
Receivers: `receive_shadow` materials. The shadow camera is an
orthographic box of `shadow_extent` around the camera look-at
point, aligned to the light direction. Bias is configurable
(`shadow_bias`, default 0.0005) plus a depth-bias state in the
shadow pass; front-face culling in the shadow pass reduces
acne. Point/spot shadow maps are a documented deferral.
Shadow-map size comes from the render profile.

## Post chain

HDR (`Rgba16Float`) scene → optional bloom (bright pass +
separable Gaussian blur ping-pong at half resolution) →
composite: exposure, tone mapping (ACES filmic approximation /
Reinhard / none), lift/gamma/gain, contrast, saturation,
vignette → sRGB output. Fog is applied in the scene shader
(linear or exponential) before tone mapping.

## Render profiles

| Profile | Resolution scale | Shadow map | MSAA | Post |
| --- | --- | --- | --- | --- |
| Preview | 0.5× (upscaled) | 512 | 1 | bypassed |
| Standard | 1× | 1024 | 1 | on |
| Film | 1× | 2048 | 4 | on |

Selectable per project/scene (`look.render_profile`), per CLI
command (`--render-profile`), per session/MCP call
(`render_profile` argument), and in the editor Look inspector.
The effective profile is printed in render/export logs and
manifests. Note `--profile` (resource governance) is a
different axis: workers/memory/resolution cap.

## Performance

- Persistent GPU resources: pipelines, textures, render targets
  (cached by size/format/samples) and a buffer pool are reused
  across frames; per-frame allocation is bind groups only.
- Frame-parallel rendering: `rustmotion render --parallel N`
  (bounded by governance `--workers`) renders contiguous frame
  slices on N workers, each with its own renderer. Per-frame
  evaluation is pure, so output is identical to sequential —
  CI proves frame-stats equality.
- Bench numbers in CI are llvmpipe (software Vulkan) and are
  labeled as such; real-GPU performance is measured on the
  production PC, not claimed from CI.

## Encoder options (Wave 3)

`rustmotion export --codec h264|hevc|av1` (typed error naming
the missing encoder if ffmpeg lacks it), `--loudnorm`
(two-pass loudnorm to −14 LUFS with measured values reported),
and chapter metadata generated from scene boundaries in
multi-scene projects. See docs/EXPORT.md.

## Example

`projects/examples/render-quality-showcase` — PBR sphere row
(gold/chrome/glossy/matte/emissive), shadow-casting fox,
alpha-blend glass cube, point + spot + hemisphere lights, fog,
ACES + bloom + vignette, Bangla dialogue. CI renders stills,
exports the MP4, and compares sequential vs parallel frame
statistics.
