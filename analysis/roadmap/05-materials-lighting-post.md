# 05 — Materials, Lighting & Post-Processing

Scope: move visual quality from basic shaded geometry toward a controllable PBR and post-production system that remains deterministic and agent-inspectable.

Legend: see `analysis/07-upgrade-roadmap-index.md` for priority and effort definitions.

- [x] **RM-0201** P0/H — Define a versioned material schema shared by the renderer, editor, session API, and import pipeline.
- [ ] **RM-0202** P0/H — Implement physically based metallic-roughness shading with validated albedo, metallic, roughness, normal, and emissive inputs.
- [ ] **RM-0203** P1/M — Add material instances and parameter overrides so variants do not duplicate shader graphs or textures.
- [ ] **RM-0204** P1/M — Add texture transform metadata including tiling, offset, rotation, wrap mode, and color-space intent.
- [ ] **RM-0205** P1/H — Add normal mapping with tangent fallback and clear diagnostics for meshes missing tangent data.
- [ ] **RM-0206** P1/M — Add ambient occlusion texture support and a screen-space fallback with quality controls.
- [ ] **RM-0207** P1/M — Add clearcoat, sheen, and anisotropy extensions for product and stylized materials.
- [ ] **RM-0208** P2/H — Add transmission and refraction for glass, liquids, and transparent product renders.
- [ ] **RM-0209** P2/M — Add subsurface scattering approximations for skin, wax, and soft translucent materials.
- [ ] **RM-0210** P2/M — Add iridescence and thin-film effects with bounded, deterministic sampling.
- [ ] **RM-0211** P1/M — Add alpha modes for opaque, cutout, blend, and premultiplied transparency with explicit sorting behavior.
- [x] **RM-0212** P0/H — Add a lighting model with directional, point, spot, and ambient lights using physically meaningful units.
- [ ] **RM-0213** P1/M — Add light intensity, color temperature, and exposure controls with presets for daylight, studio, and night.
- [ ] **RM-0214** P1/H — Add shadow mapping with cascade controls, bias tuning, and per-light enable/disable behavior.
- [ ] **RM-0215** P2/H — Add contact shadows and soft shadow filtering for grounded character and product shots.
- [ ] **RM-0216** P2/M — Add image-based lighting with environment maps and configurable diffuse/specular contributions.
- [ ] **RM-0217** P1/M — Add environment rotation, intensity, and background visibility controls for quick look development.
- [ ] **RM-0218** P2/M — Add light probes or spherical harmonics for cheaper indirect lighting in larger scenes.
- [ ] **RM-0219** P2/H — Add baked lightmap import and validation for static architectural and product environments.
- [ ] **RM-0220** P1/M — Add a light mixer that exposes all scene lights with labels, groups, and solo/mute states.
- [ ] **RM-0221** P1/M — Add a tone-mapping stage with selectable operators and exposure/white-point controls.
- [ ] **RM-0222** P1/M — Add color grading controls for lift, gamma, gain, temperature, tint, saturation, and contrast.
- [ ] **RM-0223** P2/M — Add LUT import with validation and a deterministic LUT application order.
- [x] **RM-0224** P1/M — Add bloom with threshold, intensity, radius, and quality settings that do not alter opaque geometry.
- [ ] **RM-0225** P2/M — Add depth of field with focus distance, aperture, and bokeh quality controls.
- [ ] **RM-0226** P2/M — Add motion blur hooks tied to camera, object, and deformation motion vectors.
- [ ] **RM-0227** P2/M — Add chromatic aberration, vignette, grain, and lens distortion as compositor effects with safe defaults.
- [ ] **RM-0228** P2/H — Add screen-space reflections with fallback behavior and explicit performance budgets.
- [ ] **RM-0229** P2/H — Add screen-space global illumination or ambient occlusion enhancements with quality tiers.
- [ ] **RM-0230** P1/M — Add an effect stack with stable ordering, enable flags, and parameter validation per frame.
- [ ] **RM-0231** P1/M — Add material and post-effect previews in the editor without requiring a full render.
- [ ] **RM-0232** P1/M — Add a shader include system with dependency tracking and clear compile-error source locations.
- [ ] **RM-0233** P2/M — Add shader variant caching keyed by source digest, defines, and pipeline state.
- [ ] **RM-0234** P2/H — Add a node-based material graph with a deterministic compiler and inspectable intermediate representation.
- [ ] **RM-0235** P1/M — Add texture compression policy selection based on usage, alpha needs, and target platform.
- [ ] **RM-0236** P2/M — Add texture atlas and channel-packing tools for efficient stylized and mobile-oriented content.
- [ ] **RM-0237** P1/M — Add texture import validation for dimensions, color space, alpha, and unsupported formats.
- [ ] **RM-0238** P2/M — Add material presets for common looks such as clay, metal, glass, skin, fabric, and emissive UI.
- [ ] **RM-0239** P2/M — Add a color-blind-safe preview mode for checking information-bearing color choices.
- [ ] **RM-0240** P2/L — Add support for procedural noise and gradient textures with deterministic seeds.
- [ ] **RM-0241** P1/M — Add a lighting debug view showing raw normals, light contribution, shadow masks, and material channels.
- [ ] **RM-0242** P2/M — Add exposure and white-balance scopes to the preview system for objective look evaluation.
- [ ] **RM-0243** P1/M — Add color-space conversion tests for textures, render targets, and encoded output.
- [ ] **RM-0244** P2/M — Add per-shot look overrides so scenes can share a project look while individual shots differ.
- [ ] **RM-0245** P2/H — Add render-pass compositing controls for separating beauty, shadow, depth, normals, and UI.
- [ ] **RM-0246** P1/M — Add A/B comparison rendering and cached preview snapshots for look-development review.
- [ ] **RM-0247** P2/M — Add deterministic sample sequences for stochastic effects so repeated renders converge identically.
- [ ] **RM-0248** P2/L — Add a post-effect plugin contract with CPU-safe fallbacks and capability declarations.
- [ ] **RM-0249** P1/M — Add golden-image tests for exposure, transparency, shadows, bloom, and color grading.
- [x] **RM-0250** P0/M — Document visual-quality invariants and reject unsupported material or lighting combinations with typed errors.
