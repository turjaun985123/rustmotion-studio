# Renderer parity: CPU reference vs GPU paths (RM-0789)

RustMotion has three rendering implementations whose agreement is
measured, not assumed:

| Path | Where | Scope |
| --- | --- | --- |
| GPU legacy | `crates/rm-render/src/lib.rs` | Single-pass directional + ambient shading, `Rgba8UnormSrgb` target |
| GPU advanced | `crates/rm-render/src/advanced.rs` | HDR PBR, shadows, post chain; taken when the look/materials request it |
| CPU reference | `crates/rm-render/src/cpu_reference.rs` | Software rasterizer implementing the legacy shading model exactly |

The GPU compositor blend (`crates/rm-render/src/gpu_compositor.rs`)
and its CPU twin (`crates/rm-compositor/src/blend.rs`) are covered
by RM-0537 parity tests: all twelve blend modes, mask on/off, and
the invert/brightness/grayscale effects must agree within **2 LSB**
per channel (f32 rounding only).

## CPU reference subset

The CPU reference deliberately covers only what it can implement
identically:

- visible primitive scene objects (cube/plane/sphere) with static
  transforms;
- opaque, alpha-mask, and alpha-blend materials without textures
  or advanced (Wave 11) features;
- legacy shading: `albedo = base_color * vertex_color`,
  `lighting = ambient + directional * max(dot(n, l), 0)`, sRGB
  encode on store — the same formulas as the legacy WGSL.

Anything outside the subset (scene nodes, characters, animation,
advanced look/materials) is reported in
`CpuRenderReport::notes` and skipped, never silently approximated.
A comparison against a project with notes is not meaningful and
the test suite only compares note-free scenes.

## Documented differences (CPU reference vs GPU legacy)

1. **Edge rasterization.** Both paths sample pixel centers with no
   antialiasing, but fill rules differ in detail (GPU top-left rule
   vs the CPU barycentric `>= 0` test). Silhouette pixels can flip
   between background and object color. This is the dominant
   difference and is confined to object edges.
2. **Interpolation.** The GPU interpolates normals/colors
   perspective-correctly; the CPU reference interpolates
   screen-space-linearly. For cube/plane (flat per-face normals,
   white vertex colors) this is exact; on spheres interiors can
   differ by a few LSB.
3. **Clipping.** The GPU clips triangles against the frustum; the
   CPU reference rejects a triangle whole when any vertex is
   behind the near plane. Scenes with geometry crossing the near
   plane will differ visibly and are outside the comparison
   subset.
4. **Depth precision.** GPU `Depth32Float` vs CPU f32 NDC-z
   interpolation: coplanar/near-coplanar surfaces may resolve
   differently (z-fighting winners can differ).
5. **sRGB encode.** The CPU uses the exact sRGB piecewise formula;
   hardware encode may differ by 1 LSB on some values.
6. **Alpha blending space.** Legacy GPU blending happens on the
   sRGB target; the CPU reference blends the encoded byte values
   to match. Premultiplied materials are not special-cased in the
   CPU reference.
7. **Background clear.** The CPU encodes the linear background
   color with the sRGB formula. Comparison scenes use a black
   background so clear-value conversion semantics cannot hide a
   real difference.

## Comparison tolerance (enforced by test)

`cpu_reference::tests::cpu_vs_gpu_renderer_comparison_within_documented_tolerance`
renders the shared simple scene (lit rotated cube on a plane,
128x128) through both paths and requires:

- mean absolute channel difference **<= 2.0 LSB**;
- at least **97% of pixels within 4 LSB** on every channel.

The remaining pixels are the documented edge cases above. If a
change to either path breaks these bounds, the change — not the
tolerance — is what gets investigated first.

## What is not claimed

- The advanced GPU path (PBR/post/shadows) has no CPU twin; its
  correctness evidence is the golden/parity fixtures, not this
  comparison.
- llvmpipe (CI software Vulkan) results prove the math and the
  wiring, not hardware-GPU pixel identity. Adapter identity is
  reported with every frame timing report (RM-0177/RM-0732) so
  software numbers cannot be quoted as GPU numbers.
- Shader hot-reload (RM-0196) covers the legacy scene pipelines
  only; advanced pipelines keep embedded shaders.
