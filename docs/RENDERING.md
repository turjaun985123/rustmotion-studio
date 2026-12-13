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

## Renderer architecture (Wave 10)

The renderer is declared, not implicit. `rm-core::render_graph`
holds the pure architecture shared by the native renderer, the
wasm web tier, CLI, and session/MCP tools; `rm-render` executes
it on wgpu.

### Render graph and contract

`graph_for_project` declares passes with inputs, outputs,
dependencies, and per-pass draw-call bounds: shadow cascade
passes, opaque, alpha-tested, transparent, post (bloom/DOF
bright + blur ping-pong), composite, readback. Transient
resources carry format/size/samples; compile computes
first/last-use lifetimes and a greedy aliasing plan (same
shape/format/samples, disjoint lifetimes share a slot).
Feedback (a pass reading and writing one resource), cycles,
unknown dependencies/resources, and unbounded passes are typed
errors. Honest executor note: the native executor encodes the
opaque/alpha-tested/transparent classes in graph order inside
one GPU scene pass (stable-sorted), shadow cascades as
viewport slices of one atlas pass, and post/composite as
fullscreen passes — the graph is the dependency/order contract,
not a promise of one GPU render pass per node.

`RendererContract::validate` rejects unsupported combinations
with typed codes (`renderer_unsupported_combination`,
`renderer_invalid_msaa`, `renderer_invalid_cascades`,
`renderer_invalid_resolution`, `renderer_duplicate_post_effect`):
tone mapping without HDR, duplicate post effects, and anything
beyond the backend tier's feature set. CLI:
`rustmotion renderer contract --backend webgl2 --hdr` exits 2
naming the fix. Session/MCP: `renderer_contract`,
`render_graph`, `renderer_capabilities`.

### Adapters, limits, device loss

Adapters are enumerated and scored (discrete > integrated >
virtual > CPU; name/backend filters; low-power preference;
capability headroom). Selection is explicit:
`--adapter NAME` / `--backend BACKEND` on
`renderer capabilities`, or `RUSTMOTION_ADAPTER`,
`RUSTMOTION_BACKEND`, `RUSTMOTION_POWER` env. A preference that
matches nothing is a typed error listing what was enumerated —
never a silent fallback. The capability report (selected
adapter/backend/driver/limits/features + scored candidates +
feature matrix) is available via CLI and session/MCP.

Limit-aware fallbacks (`resolve_limits`): resolution scales to
the adapter's max texture dimension, MSAA caps at the tier max
(4) and steps down to a power of two, shadow maps cap at the
texture limit; every reduction is named in diagnostics notes.
Device loss is detected via wgpu's lost callback; rendering
after loss is a typed `device lost` error, and `restart()`
recreates device/resources with the same preference. Project
state is never touched by the renderer. CI runs a simulated
loss drill (render → lose → typed error → restart → identical
frame hash). Real adapter removal is unproven.

### Resources

Vertex/index/uniform/instance buffers come from a bounded pool
(64) with size classes; render targets (HDR, MSAA, depth,
shadow atlas, blur) are cached by size/format/samples, so
resize is a cache-key change, not a rebuild of the renderer.
Character textures upload a full CPU-generated mip chain
(box filter in byte space — an approximation, documented) with
linear mip sampling. Texture format/size validation, bind-group
layout validation (duplicate/unknown/kind/undersized entries
with actionable messages), camera/lighting uniform packing
with 16-byte alignment checks, and pipeline variant keys
(samples × transparency × sidedness × premultiplication) are
pure helpers with unit tests. Shader compile diagnostics carry
pass + shader + line:col context; shader hot reload is a
dev-only decision helper (reload on source change) — the live
reload runtime is not built yet.

### Quality

- MSAA 1/4 effective (`look.msaa_samples`, 0 = profile);
  requesting 8 falls back to 4 and 2 resolves to 4 (HDR
  `Rgba16Float` guarantees only 1/4 samples), each with a
  diagnostics note.
- HDR `Rgba16Float` scene target; tone mapping (ACES/Reinhard)
  happens only at the composite boundary, then sRGB encode.
  Authoring colors are linear; hex colors convert sRGB→linear
  at the boundary; textures decode sRGB in hardware.
- Depth: `Depth32Float`, test Less, writes for opaque only.
  Stencil is not implemented (no stencil attachment yet).
- Culling: frustum (wgpu clip z∈[0,1]), distance
  (`look.culling_distance`), layer, and visibility, with
  per-reason counts in diagnostics. Coarse occlusion is a
  conservative helper for diagnostics, not a final-frame gate.
- Stable sorting: opaque → alpha-tested → transparent
  (back-to-front) → overlay, authoring index breaks ties.
  Overlapping transparent bounds produce sorting diagnostics.
- Instancing: `InstancedMesh` node with per-instance
  transform + color; one instanced draw in the advanced path
  (legacy path expands). LOD: primitive geometry chain with
  distance thresholds and 10% hysteresis.
- Shadow cascades: `look.shadow_cascades` 1–4, atlas slices,
  cascade selection by camera distance; one cascade reproduces
  the pre-Wave-10 sampling.
- Transparency: straight alpha by default; material
  `premultiplied` switches blend factors (src One) — author
  colors premultiplied when set. Post graph nodes: bloom,
  grading, vignette (production), depth of field (blur-mix
  approximation, not depth-based), motion blur (directional
  smear approximation, no velocity buffer).

### Backends and compatibility matrix

| Feature | Native (wgpu) | WebGPU (wasm) | WebGL2 tier |
|---|---|---|---|
| HDR targets | yes | yes | no |
| MSAA max | 4 | 4 | 4 |
| Shadow cascades max | 4 | 4 | 1 |
| Storage buffers / compute | yes | yes | no |
| Instancing | yes | yes | yes |
| Post graph | yes | yes | no |
| Premultiplied alpha | yes | yes | yes |
| Orthographic camera | yes | yes | yes |
| Frame readback / headless | yes | not proven | no |
| Canvas / worker presentation | n/a | protocol only | protocol only |

Proof status, honestly: native is proven in CI on llvmpipe
(software Vulkan). The web tier (`rm-web`) compiles and links
for `wasm32-unknown-unknown` in CI with the wgpu WebGPU
backend, and the canvas descriptor / worker message protocol /
tier selection are unit-tested — but no browser runtime render
has been run, so canvas presentation, offscreen canvas, and
worker rendering are **not proven**. WebGL2 is a specified
capability tier enforced by the contract and this matrix; no
GL renderer exists yet. `select_web_tier` prefers WebGPU,
falls back to WebGL2, else unsupported.

### Three.js parity and migration

Parity fixtures (`rustmotion renderer parity`) render stills +
frame-stats + hashes in CI for: scene/mesh/materials,
orthographic camera, lights + fog, instancing/LOD/culling,
the product scene, and Fox animation/skinning (glTF morph
targets blend statically before skinning; animated morph
weights are not supported yet). Intentional differences from
Three.js: clip-space z∈[0,1] (wgpu) vs [-1,1] (WebGL);
linear internal colors with sRGB conversion at boundaries;
point/spot intensity is candela-like with range falloff;
transparent sorting is per-object; picking is bounds/ray
(Wave 9) not triangle raycast; primitive geometries only in
the migration subset.

Migration bridge: `rustmotion renderer three-convert
scene.json --output DIR --rmscript FILE` converts a documented
subset (Scene/Group/Mesh/InstancedMesh, Box/Sphere/Plane
geometries, Standard/Physical/Phong/Lambert/Basic materials,
Directional/Point/Spot/Ambient/Hemisphere lights,
Perspective/Orthographic cameras, background, linear/exp2
fog) into a project + RMScript. Outside the subset (other
geometries, SkinnedMesh, texture maps) it fails with typed
`three_unsupported` errors naming the JSON path, or warns
(texture maps are not converted). The acceptance demo
`examples/scripts/product-scene.rms` rebuilds the same
product scene in RMScript; CI renders both and the stills are
visually inspected.

### Benchmarks and determinism

`rustmotion renderer bench` renders small/medium/instanced
scenes (legacy vs advanced shadow+post), reporting mean frame
ms, draw calls, instances, and SHA-256 frame hashes; hash
stability across repeated and parallel-vs-sequential renders
is asserted in CI. CI numbers are llvmpipe software rendering
and labeled as such in the report note; memory is measured by
CI wrapping the bench in `/usr/bin/time -v`. Frame pacing
(`FramePacing`) caps catch-up and counts dropped frames for
presentation paths.

## Materials, lighting & post (Wave 11)

Material schema v2 (`MATERIAL_SCHEMA_VERSION = 2`, additive:
v1–v4 projects load unchanged through serde defaults) is
shared by the native renderer, editor, session/MCP tools,
RMScript, and CLI (`rustmotion material ...`). The showcase
is `projects/examples/material-studio` (preset spheres,
glass, textured floor, area softbox, IBL, DOF focus pull,
Bangla subtitle; assets regenerate deterministically with
`generate_assets.py`).

### Materials

- Fields beyond Wave 3: `clearcoat`/`clearcoat_roughness`,
  `sheen`/`sheen_color`, `anisotropy`/`anisotropy_rotation`,
  `transmission`/`ior`/`thickness`/`attenuation_color`,
  `subsurface`/`subsurface_color`, `iridescence`,
  `normal_scale`, `ao_strength`, `emissive_intensity`,
  `premultiplied`, texture slots, and an optional material
  graph. All ranges are validated with typed errors
  (`material_value_out_of_range`,
  `material_unsupported_combination`, ...); nothing is
  silently clamped.
- Presets: `metal`, `brushed-metal`, `glass`, `skin`,
  `fabric`, `plastic`, `emissive`, `car-paint`, `ceramic`.
  Named materials and instances live in the project library
  (`materials`, `material_instances`); an instance references
  a named material or `preset:<name>` plus parameter
  overrides, resolved per object via `material_instance`.
- Texture slots: base color, metallic-roughness
  (G = roughness, B = metallic), normal (tangent space),
  occlusion (R), emissive. Project texture assets carry
  color space (`Srgb`/`Linear`/`Data`), alpha semantics
  (`Straight`/`Premultiplied`/`Opaque`/`Mask`), sampler
  controls (wrap U/V, mag/min/mip filters, anisotropy
  1–16, comparison flag), and UV transform (offset, tiling,
  rotation, channel). Base/emissive slots require sRGB;
  data slots require linear/data; mismatches are typed
  errors before rendering. Only UV channel 0 exists on
  built-in geometry; channel > 0 is a typed
  `missing_uv_channel` diagnostic. Normal mapping uses a
  derivative tangent-frame fallback when no tangents exist.
- Alpha modes: `Opaque` and `Mask` (cutout) write depth;
  `Blend` and premultiplied are transparent, sorted
  back-to-front per object, depth-write off. Double-sided
  flips the shading normal for back faces.
- Material graph: constant/texture/multiply/add/mix/Fresnel
  nodes compile deterministically to inspectable IR plus
  generated WGSL (`rustmotion material graph-compile`).
  Constant graphs CPU-evaluate into material parameters.
  Honest boundary: texture/Fresnel graph WGSL is generated
  for inspection but is not injected into the scene shader
  yet. Shader validation (`material shader-validate`) is
  lexical/structural with line/column diagnostics; full
  type checking remains wgpu/naga at pipeline creation.
  Shader variants are keyed by graph hash + defines +
  pipeline state in a bounded cache with hit/miss metrics.
- Approximation labels: transmission refracts the
  environment (no scene-color transmission pass);
  anisotropy narrows the highlight (not full anisotropic
  GGX); sheen/subsurface/iridescence are shader
  approximations with validated ranges.

### Lighting

- Units: `Legacy` (default, unchanged image) or `Physical`
  (directional/ambient lux, point/spot candela, area nits,
  with documented scale factors). `color_temperature_kelvin`
  (1000–12000 K) multiplies light color via a Tanner
  Helland approximation.
- Area lights are rectangles shaded by closest point on the
  rectangle with facing falloff — an honest approximation,
  not LTC, and without area shadow maps. Point/spot/area
  shadow flags exist in the model; shadow maps for those
  types are rejected with typed `light_shadow_unsupported`
  (only directional cascades render shadows).
- Light mixer: every light carries label/group/muted/solo;
  solo wins over mute. Lighting presets:
  `three-point-studio`, `golden-hour`, `overcast`,
  `night-neon`, `product-softbox`.
- IBL: `look.environment` selects a preset (`Studio`,
  `Daylight`, `Night`, `Product`, `Stylized` — procedural,
  deterministic, HDR-valued) or a loaded equirect PNG map
  (`map_path`; Radiance `.hdr` is not implemented), with
  intensity, rotation, background display, and irradiance
  strength. Specular prefiltering is a deterministic CPU
  box-filter mip chain (not GGX importance sampling);
  diffuse irradiance is order-2 spherical harmonics.
  Light probes store baked SH coefficients; the first probe
  is used as SH-only fallback when no environment is set
  (no spatial blending yet).
- Shadows: cascade count, map size override, PCF radius,
  PCSS-lite softness (blocker-depth radius scaling), normal
  bias, and contact strength (PCSS + SSAO grounding; no
  dedicated contact pass).

### Post

- Exposure plus deterministic same-frame auto-exposure
  metering (mean log luminance, target/min/max, lock state;
  no temporal state, so chunk renders stay identical).
- Tone mapping: ACES/Reinhard with optional white point
  (0 = legacy curve) and highlight-rolloff shoulder.
  Grading: lift/gamma/gain, temperature, tint, saturation,
  contrast. `.cube` LUT import is strictly validated
  (size 2–64, exact row count, values in [0,1]) and applied
  in compositor-stack order with intensity mix.
- Bloom quality tiers (`Low`/`Medium`/`High`/`Ultra`;
  Medium reproduces the Wave 3 chain). Depth of field is
  depth-based CoC with focus distance, optional focus-pull
  end over the shot, aperture, and max blur; bokeh blade
  count is modeled/validated but the kernel is Gaussian,
  not polygonal. Motion blur gathers along per-object
  velocity from the previous frame's evaluated transforms
  (deterministic, chunk-safe). SSAO and SSR are
  screen-space approximations with sample/step budgets;
  SSR falls back to the environment average or black.
  Lens stage: vignette, seeded deterministic grain,
  chromatic aberration, distortion. Note: vignette lives in
  the lens stage — bypassing `Lens` in the post stack also
  removes vignette.
- Compositor stack: depth stages (SSAO/SSR/motion/DOF/
  bloom) keep canonical order; color stages (grading/LUT/
  lens) follow authored order; entries can be disabled or
  bypassed; duplicates are typed errors. Empty stack =
  canonical order.
- Debug views: normals, UV, base color, metallic,
  roughness, lights, shadow mask, depth, alpha, object ID,
  velocity, environment. Pass outputs (beauty, depth,
  normals, alpha, shadow mask, object ID, velocity) render
  via `rustmotion material passes`. A/B comparison
  (`material compare`) reports mean/max diff, changed
  pixels, and PSNR. Material thumbnails
  (`material thumbnail`) render through the real engine.
  Diagnostics report shader variants, overdraw estimate
  (drawn triangles per pixel, labeled an estimate), shadow
  draw calls, and triangles drawn.
- Visual invariants: legacy projects render unchanged
  (defaults are identity); every new effect is opt-in via
  look/material fields; unsupported combinations
  (transmission + Mask, transmission + metallic,
  premultiplied + Mask, transmission/iridescence without
  PBR, non-directional shadow maps, out-of-range values)
  are rejected with typed errors, never clamped or ignored.
  CI numbers are llvmpipe software rendering; real-GPU
  (Vega 7) and real-display verdicts remain the user's.
