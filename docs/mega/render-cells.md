# Mega write-all — 3D Engine & Rendering pack (Phase A, batch 2)

Branch `mega/render` off `origin/mega-write-all` (35dd1da).
Scope: Plan 3 domain C, RM-4001..5000 (C01..C20 x 50 dimensions).

**Phase A law:** new files only, nothing wired into `lib.rs`,
nothing compiled or tested locally. "Code-exists" means pure logic
plus unit tests are written; it does **not** close any ledger item.
Existing `rm-core::{materials,render_graph,world}` and
`rm-render::{advanced,geometry,parity}` plus batch-1 `perf_*`
already cover much of this domain in the wired renderer; this pack
adds the missing planning/reference layer beside them, with
disjoint `pack_*` / `render_pack_*` filenames.

**GPU law:** no performance or visual-quality number is claimed.
Real-GPU proof belongs to the user's Vega 7 PC; CI llvmpipe is
correctness proof only.

## Files

| File | Lines | Tests | Contents |
| --- | ---: | ---: | --- |
| `crates/rm-core/src/render_pack_scene.rs` | 584 | 11 | Hierarchy validation (cycle/depth/dup), TRS+pivot matrices, world matrices, visibility/layer inheritance, prefab-override loss reporting, semantic diff, content hash |
| `crates/rm-core/src/render_pack_material.rs` | 470 | 9 | PBR sanitize-with-diagnostics, F0, Schlick Fresnel, GGX+Smith CPU reference BRDF, clearcoat lobe, texture format/mip memory math, sampler sanitize, slot color-space rules, variant keys |
| `crates/rm-core/src/render_pack_lighting.rs` | 392 | 9 | Inverse-square + range window, spot cone, irradiance estimate, budgeted light/shadow selection, CSM splits, texel snap, slope bias, PCF/PCSS, Kelvin |
| `crates/rm-core/src/render_pack_camera.rs` | 382 | 9 | Perspective/ortho projection (wgpu clip), focal/FOV, frustum corners, DOF optics + CoC, EV exposure, fit-to-bounds, safe frame, shot scale, seeded shake |
| `crates/rm-core/src/render_pack_color.rs` | 467 | 7 | sRGB/linear, XYZ, gamut soft-clamp, Reinhard/ACES/AgX-approx/Khronos-Neutral, lift-gamma-gain grade, 3D LUT trilinear, histogram, auto-exposure, HDR10 metadata, PQ |
| `crates/rm-render/src/pack_geometry.rs` | 505 | 8 | Mesh validation, bounds/sphere/area, area-weighted normals, UV tangents + handedness, welding, cluster decimation, box UVs, winding flip, flat expansion, cube/sphere/plane |
| `crates/rm-render/src/pack_ray_bvh.rs` | 540 | 6 | Ray-AABB/sphere/plane, Moller-Trumbore, median-split BVH (nearest/any/box query, depth, traversal cost), occlusion fraction |
| `crates/rm-render/src/pack_graph.rs` | 554 | 6 | Pass DAG compile (cycle/read-before-write), lifetimes, transient aliasing, barrier inference, capability tiers + named downgrades, debug views |
| `crates/rm-render/src/pack_post.rs` | 519 | 8 | Bloom chain + soft-knee threshold, Gaussian kernel, vignette, chromatic offsets, DOF CoC/gather taps, motion-blur taps, temporal weight, fog/height fog, sky gradient, heightfield sample/normal, seeded particles, trail/beam ribbons |
| `crates/rm-render/src/pack_instancing.rs` | 455 | 7 | Instance grouping, 64-bit draw sort keys, state-change counting, overdraw, LOD chain + hysteresis + fade, glyph-atlas shelf packing, overlay batches, frame-cost budget violations |

Total: 4,868 lines, 80 unit tests (written, not run).

## Workstream mapping (RM-4001..5000)

Evidence below is code-exists for the listed dimension subset
(mostly D02 model, D09 validation, D10 errors, D11 determinism,
D12/D13 budgets as counts, D21 unit tests). All other dimensions
(D04-D08 surfaces, D22-D25 integration/golden/CI, D26-D50
enable/harden/govern/prove) remain open for every workstream
until Phase B wiring.

| WS | Cells | Code-exists evidence | Remaining / blocked |
| --- | --- | --- | --- |
| C01 Scene graph | RM-4001..4050 | `render_pack_scene::{Hierarchy,resolve_prefab_overrides,diff_hierarchies,expand_selection}` | Wire to world evaluation/editor/session; prefab scene-ref loading |
| C02 Transform hierarchy | RM-4051..4100 | `Trs::to_matrix` (pivot), `world_matrices`, `mat_det3`, cycle/depth checks | Adopt in evaluator; non-uniform-scale normal matrix path |
| C03 Geometry and mesh | RM-4101..4150 | `pack_geometry` whole file | Import pipeline adoption; golden scenes; skinned/morph geometry |
| C04 Materials and PBR | RM-4151..4200 | `render_pack_material::{PbrParams,eval_brdf,variant_features}` | Shader parity check vs CPU reference; material graph compile |
| C05 Textures and samplers | RM-4201..4250 | `TextureFormatPlan`, `mip_chain`, `SamplerPlan::sanitized`, slot rules | GPU upload/compression encode; KTX2 path wiring |
| C06 Lighting | RM-4251..4300 | `render_pack_lighting::{distance_attenuation,spot_attenuation,select_lights,kelvin_to_linear_rgb}` | IBL/probe sampling in shader; lightmap bake |
| C07 Shadows | RM-4301..4350 | `cascade_splits`, `snap_to_texel`, `shadow_bias`, `pcf_offsets`, `pcss_penumbra` | Shadow-map rendering + golden images; **real-GPU check on user's PC** |
| C08 Cameras | RM-4351..4400 | `render_pack_camera` whole file | Camera rig/animation wiring; anamorphic/tilt-shift |
| C09 Culling and LOD | RM-4401..4450 | `pack_ray_bvh::BvhPlan`, `pack_instancing::LodChainPlan` (+ batch-1 `perf_culling`) | Feed from world eval; occlusion queries on GPU; large-scene bench |
| C10 Instancing and batching | RM-4451..4500 | `plan_instancing`, `draw_sort_key`, `count_state_changes` | GPU instance-buffer submission; identity/picking per instance |
| C11 Render graph | RM-4501..4550 | `pack_graph::RenderGraphPlan::{compile,lifetimes,aliasing_plan}` | Replace/augment wired graph; transient allocation on wgpu |
| C12 WebGPU backend | RM-4551..4600 | `CapabilityPlan::tier/downgrades` (planning only) | Browser WebGPU run + feature matrix from real browsers |
| C13 WebGL2 fallback | RM-4601..4650 | `BackendTierPlan::WebGl2Fallback` + named downgrades | Fallback renderer execution + comparison report |
| C14 Post-processing | RM-4651..4700 | `pack_post` bloom/blur/DOF/temporal + `render_pack_color` grade/LUT | GPU passes + golden scenes; SSR/SSAO execution |
| C15 Color management | RM-4701..4750 | `render_pack_color` whole file | End-to-end pipeline adoption; display calibration proof |
| C16 Particles and effects | RM-4751..4800 | `spawn_cone`, `step_particles`, `trail_ribbon`, `beam_quad` | GPU particle pass; editor emitter authoring |
| C17 Terrain and environment | RM-4801..4850 | fog/height-fog/sky/heightfield in `pack_post` | Terrain mesh LOD + splat; IBL environment capture |
| C18 Text and 2D overlays | RM-4851..4900 | `pack_glyph_atlas`, `plan_overlay_batches`, `sdf_distance_range` | Shaping (Bangla conjuncts) + overlay renderer wiring |
| C19 Performance/GPU memory | RM-4901..4950 | `FrameCostPlan::budget_violations`, `overdraw_estimate`, aliasing bytes | **Blocked: measured numbers only on user's Vega 7**; timestamp queries |
| C20 Renderer verification | RM-4951..5000 | `DebugViewPlan`, CPU BRDF reference, BVH occlusion | Native/WebGPU/WebGL2 comparison matrix from real runs |

## Honest status

- Cells with code-exists evidence: the D02/D09/D10/D11/D21 subset
  across C01..C20 (roughly 5 of 50 dimensions per workstream,
  ~100 of 1,000 cells touched, **0 closed**).
- Not done: lib.rs wiring, compilation, test execution, CI,
  golden images, editor/session/MCP/RMScript surfaces, docs
  beyond this file, any GPU execution.
- Phase B next step: declare the 10 modules, run CI, fix what
  the compiler/clippy/tests report, then adopt piece by piece
  behind the existing renderer paths.
