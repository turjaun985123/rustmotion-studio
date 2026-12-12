# Three.js Replacement Specification

## Objective

Make RustMotion the default choice for agent-directed 3D production that currently reaches for Three.js, without requiring Three.js as a runtime dependency.

## Migration Surface

Map the concepts users rely on most:

| Three.js concept | RustMotion equivalent |
| --- | --- |
| Scene | `Scene` / `rm-world` scene document |
| Object3D | scene node with stable ID and optional components |
| Group | group node with nested transform and visibility |
| Mesh | mesh node with geometry and material references |
| PerspectiveCamera | camera entity with projection and shot metadata |
| OrthographicCamera | orthographic camera entity |
| DirectionalLight | directional light component |
| PointLight | point light component |
| SpotLight | spot light component |
| MeshStandardMaterial | PBR material asset |
| Texture | texture asset with color space and sampler |
| AnimationMixer | animation clip player or state machine |
| Skeleton / SkinnedMesh | skeleton and skinned mesh model |
| GLTFLoader | normalized glTF/GLB importer |
| WebGLRenderer | native/WebGPU renderer with web target |
| Raycaster | picking and hit-testing API |
| OrbitControls | editor camera controls and orbit rig |

## Required Capabilities

- Scene construction through RMScript and typed commands.
- Deterministic transforms, animation, and seeded procedural behavior.
- PBR materials, textures, lights, shadows, tone mapping, and post effects.
- glTF/GLB import with animations, morph targets, and skinning.
- Instancing, LOD, culling, and reasonable large-scene behavior.
- A browser runtime with WebGPU and a documented fallback tier.
- A real editor with viewport, timeline, scene graph, inspector, and rig tools.
- Export to video, image sequences, and embeddable web players.
- Proof manifests and reproducible render settings.

## Compatibility Bridge

Offer an optional migration layer that converts common Three.js scene descriptions and glTF assets into RMScript or the project model. The bridge should:

- be a converter, not a hidden Three.js runtime;
- report unsupported features explicitly;
- preserve stable asset references and transforms;
- generate readable RMScript, not opaque serialized state;
- include before/after scene snapshots for review.

## Performance Contract

Do not claim “better than Three.js” without measurement. Define benchmarks for:

- startup and scene load;
- draw calls and frame time;
- animation and skinning throughput;
- memory use;
- large-scene culling;
- web runtime frame pacing;
- deterministic render time.

## Acceptance Demo

A Three.js-style product scene with a glTF character, PBR materials, animated camera, shadows, a title overlay, and audio must be rebuilt entirely in RMScript, previewed in the editor, exported as MP4, and embedded as a web player, with a manifest proving the source and output hashes.
