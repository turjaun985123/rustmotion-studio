# 04 — Scene Graph & Renderer

Scope: strengthen the renderer from a flat object list into a scalable, predictable scene system with reusable GPU resources and deterministic visual output.

Legend: see `analysis/07-upgrade-roadmap-index.md` for priority and effort definitions.

- [ ] **RM-0151** P0/H — Introduce an explicit scene graph with parent transforms, stable ordering, and cycle-safe hierarchy validation.
- [ ] **RM-0152** P0/H — Separate world, local, and parent-relative transforms so animation, constraints, and editor gizmos share one convention.
- [ ] **RM-0153** P1/M — Add empty transform nodes and attach points for organizing, pivoting, and camera-targeting scene content.
- [ ] **RM-0154** P1/M — Add per-node visibility, renderable, selectable, and lockable flags with consistent editor and MCP semantics.
- [ ] **RM-0155** P0/M — Build a render graph that culls invisible, zero-scale, off-camera, and out-of-range objects before GPU submission.
- [ ] **RM-0156** P1/H — Add frustum culling with conservative bounds and an override for effects that must always render.
- [ ] **RM-0157** P1/M — Add occlusion and distance-based culling controls for large scenes, with counters exposed for profiling.
- [ ] **RM-0158** P1/H — Introduce GPU instancing for repeated meshes and materials to reduce draw calls in crowds and particle scenes.
- [ ] **RM-0159** P1/M — Add LOD groups with deterministic switch thresholds and hysteresis to avoid visible popping.
- [ ] **RM-0160** P1/M — Reuse vertex, index, texture, and uniform buffers through a resource cache keyed by content digest.
- [ ] **RM-0161** P1/H — Add explicit GPU resource lifetimes and deferred destruction so frames do not block on uploads or frees.
- [ ] **RM-0162** P0/M — Define a stable render ordering model for opaque, alpha-tested, transparent, overlay, and post-process passes.
- [ ] **RM-0163** P1/M — Add render layers and camera masks so objects can be selectively rendered by different cameras or passes.
- [ ] **RM-0164** P1/M — Add support for 2D sprites, nine-slice panels, and screen-space overlays within the same compositor pipeline.
- [ ] **RM-0165** P2/M — Add billboards and camera-facing quads with configurable axis locking and pivot rules.
- [ ] **RM-0166** P1/M — Add mesh bounds, tangents, and normal validation at import so malformed geometry fails with actionable messages.
- [ ] **RM-0167** P1/M — Support more mesh formats through a normalized internal mesh representation rather than glTF-only assumptions.
- [ ] **RM-0168** P2/H — Add procedural mesh primitives such as rounded boxes, capsules, planes, rings, and text-safe geometry.
- [ ] **RM-0169** P2/M — Add mesh merging and batching tools for static content while preserving per-object editability before bake.
- [ ] **RM-0170** P2/M — Add skinning support for multiple joint influences per vertex with deterministic weight normalization.
- [ ] **RM-0171** P2/H — Add morph-target and blend-shape evaluation in the renderer with explicit weight validation.
- [ ] **RM-0172** P1/M — Add per-object motion vectors and stable IDs to support future motion blur and temporal effects.
- [ ] **RM-0173** P2/H — Introduce a frame graph with explicit pass dependencies, transient textures, and debug visualization.
- [ ] **RM-0174** P1/M — Add deterministic random seeds to procedural renderer features so repeated renders remain identical.
- [ ] **RM-0175** P0/M — Define and test a renderer contract for frame time, sample count, and output digest reproducibility.
- [ ] **RM-0176** P1/M — Add a debug render mode for bounds, normals, UVs, bones, lights, and material complexity.
- [ ] **RM-0177** P1/M — Add GPU timestamp queries and CPU phase timings around upload, culling, draw, and readback stages.
- [ ] **RM-0178** P1/M — Add a renderer capability report describing adapter, backend, limits, features, and fallback choices.
- [ ] **RM-0179** P0/H — Implement device-loss detection with a clear recovery path and resumable render state.
- [ ] **RM-0180** P1/M — Add CPU fallback validation paths for tests and machines without Vulkan, Metal, or DirectX support.
- [ ] **RM-0181** P1/M — Add sRGB-correct texture sampling and output conversion checks to prevent washed-out or crushed renders.
- [ ] **RM-0182** P2/H — Add support for HDR render targets and explicit tone mapping at the compositor boundary.
- [ ] **RM-0183** P2/M — Add multi-sample and supersampling controls with predictable quality/cost presets.
- [ ] **RM-0184** P2/M — Add temporal anti-aliasing primitives while keeping deterministic still-frame rendering available.
- [ ] **RM-0185** P1/M — Add a renderer-side scene snapshot format so distributed workers receive exactly what the planner measured.
- [ ] **RM-0186** P2/M — Add visibility and shadow-caster flags that are independent of material and color settings.
- [ ] **RM-0187** P2/M — Add decal and projection primitives for product labels, signage, and surface detail without new meshes.
- [ ] **RM-0188** P2/H — Add volumetric and atmospheric rendering hooks with explicit quality tiers and bounded step counts.
- [ ] **RM-0189** P2/M — Add particle and trail rendering primitives with deterministic sorting rules.
- [ ] **RM-0190** P2/H — Add a render graph visualizer that can be exported as an image or JSON for debugging.
- [ ] **RM-0191** P1/M — Add headless frame capture with stable naming, metadata sidecars, and resumable output directories.
- [ ] **RM-0192** P1/M — Add per-frame digest generation and manifest verification for render integrity.
- [ ] **RM-0193** P2/M — Add partial-frame rendering and region-of-interest support for faster iteration and review.
- [ ] **RM-0194** P2/M — Add renderer presets for preview, draft, final, and archival quality without duplicating scene state.
- [ ] **RM-0195** P1/M — Add robust error reporting for shader compilation, pipeline creation, and resource binding failures.
- [ ] **RM-0196** P1/M — Add shader hot-reload support in development mode while keeping production builds immutable.
- [ ] **RM-0197** P2/L — Add a plugin-safe renderer extension boundary for custom passes and procedural effects.
- [ ] **RM-0198** P1/M — Add renderer regression scenes covering transparency, skinning, shadows, text, and color conversion.
- [ ] **RM-0199** P2/M — Add scene statistics such as draw calls, triangles, texture memory, and pass duration to session telemetry.
- [ ] **RM-0200** P0/M — Document renderer invariants and make unsupported combinations fail explicitly instead of rendering approximately.
