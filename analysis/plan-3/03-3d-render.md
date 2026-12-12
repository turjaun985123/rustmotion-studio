# Domain C — 3D Engine & Rendering

Range: RM-4001 to RM-5000. 20 workstreams × 50 dimensions. Goal: make the 3D engine visually credible, fast, and measurable against Three.js-style workflows.

| Workstream | Cell range | Major outcome | Proof artifact |
| --- | --- | --- | --- |
| C01 Scene graph | RM-4001–RM-4050 | A stable, production-aware 3D hierarchy with groups, prefabs, and references. | Scene-graph conformance fixtures. |
| C02 Transform hierarchy | RM-4051–RM-4100 | Local/world transforms, pivots, parenting, and cycle safety are exact. | Transform math and hierarchy tests. |
| C03 Geometry and mesh | RM-4101–RM-4150 | Meshes, primitives, bounds, tangents, and validation support real content. | Mesh import/render golden scenes. |
| C04 Materials and PBR | RM-4151–RM-4200 | Material graphs, PBR inputs, variants, and compile diagnostics work across runtimes. | Material render matrix. |
| C05 Textures and samplers | RM-4201–RM-4250 | Texture formats, color spaces, sampling, mips, and compression are correct. | Texture validation and render fixtures. |
| C06 Lighting | RM-4251–RM-4300 | Directional, point, spot, area, ambient, and IBL lighting are controllable. | Lighting comparison scenes. |
| C07 Shadows | RM-4301–RM-4350 | Stable shadow maps, cascades, filtering, and contact shadows are production-ready. | Shadow golden images and perf report. |
| C08 Cameras | RM-4351–RM-4400 | Perspective/orthographic cameras, shots, clipping, and framing are first-class. | Camera conformance and framing tests. |
| C09 Culling and LOD | RM-4401–RM-4450 | Frustum, occlusion, distance, and LOD rules scale to large scenes. | Large-scene culling benchmark. |
| C10 Instancing and batching | RM-4451–RM-4500 | Repeated geometry and materials render efficiently without losing identity. | Draw-call and instancing benchmark. |
| C11 Render graph | RM-4501–RM-4550 | Pass dependencies, transients, and debug views are explicit and testable. | Render-graph snapshots and pass tests. |
| C12 WebGPU backend | RM-4551–RM-4600 | Native-quality rendering with capability-aware WebGPU features. | WebGPU feature matrix and golden frames. |
| C13 WebGL2 fallback | RM-4601–RM-4650 | A documented, usable fallback for browsers without WebGPU. | Fallback render comparison report. |
| C14 Post-processing | RM-4651–RM-4700 | Bloom, DOF, blur, grading, and effects are composable and deterministic. | Post-effect golden scenes. |
| C15 Color management | RM-4701–RM-4750 | Working, display, and output color spaces remain coherent end to end. | Color-space round-trip tests. |
| C16 Particles and effects | RM-4751–RM-4800 | Particle, trail, beam, and effect primitives are production-ready. | Deterministic effect scenes. |
| C17 Terrain and environment | RM-4801–RM-4850 | Ground, sky, fog, IBL, and terrain contexts support placement and atmosphere. | Environment acceptance scene. |
| C18 Text and 2D overlays | RM-4851–RM-4900 | 2D/3D text and overlays render with correct shaping and compositing. | Text overlay golden frames. |
| C19 Performance and GPU memory | RM-4901–RM-4950 | Frame time, draw calls, memory, and uploads have budgets and telemetry. | GPU benchmark dashboard. |
| C20 Renderer verification | RM-4951–RM-5000 | Native/WebGPU/WebGL2 behavior is compared and documented honestly. | Renderer compatibility matrix. |
