# Plan 2 — RustMotion as a Production 3D Engine and Three.js Replacement

Date: 2026-12-12

## Purpose

Plan 1 made RustMotion agent-operable and production-useful. Plan 2 answers the larger product question:

> Can RustMotion become the 3D engine, scripting environment, rigging system, editor, and production pipeline that replaces Three.js for serious agent-directed work?

The answer should not be “clone Three.js in Rust.” Three.js is a browser scene library. RustMotion should be a **deterministic production engine**: a built-in scripting language, a first-class scene graph, a real editor, a rigging and animation stack, a web runtime, and a verifiable render pipeline behind one control plane.

## Product Thesis

```text
Natural language / RMScript / visual editor
                    |
                    v
               rm-session
                    |
     +--------------+--------------+
     |              |              |
 rm-world       rm-runtime      rm-editor
 3D graph       RMScript        viewport/UI
     |              |              |
     +--------------+--------------+
                    |
          rm-render / rm-rig / rm-anim
                    |
          rm-produce: audio, subtitles,
          encode, manifests, distributed jobs
```

The engine is useful when an agent can:

1. Create or open a 3D production.
2. Inspect every scene, mesh, material, rig, clip, and asset.
3. Write RMScript or typed commands to change the production.
4. Preview the result live and compare it with a reference.
5. Validate geometry, rigs, animation, text, audio, and performance.
6. Render deterministically and return proof-carrying artifacts.

## What Replacing Three.js Means

This plan does **not** promise a line-for-line Three.js API clone. It promises a migration and capability path:

- glTF/GLB as the primary interchange format.
- A scene graph with equivalent primitives: scene, group, mesh, camera, light, material, texture, animation, morph, and instancing.
- A built-in deterministic scripting language for scene construction and behavior.
- WebGPU-first rendering with WebGL2 fallback where practical.
- A browser runtime and embeddable player so output is not tied to the desktop editor.
- A real editor with timeline, rigging, graph editing, asset management, and live agent control.
- A Three.js migration guide and optional compatibility bridge for common concepts, not a dependency on Three.js internals.

The differentiators beyond Three.js are production features: deterministic evaluation, proof manifests, rigging, audio/video finishing, subtitles, distributed rendering, versioning, review, and an agent control contract.

## Agent Skill

The working skill scaffold is in `skills/rustmotion-control/`. It is intentionally conservative:

- It inspects before editing.
- It uses stable IDs and atomic batches.
- It validates and previews before export.
- It never fabricates tool results.
- It stops if the live control plane is unavailable.
- It asks for approval before destructive, expensive, or external actions.

The skill becomes fully operational after Plan 1’s `rm-session` and `rm-mcp` tools exist. Until then, it is a contract for implementation and testing.

## 1,000-Item Program

Plan 2 is organized as 20 workstreams of 50 items each, numbered `RM-1001` through `RM-2000`.

| Range | Workstream | File |
| --- | --- | --- |
| RM-1001–RM-1050 | Agent skill and natural-language control | `roadmap/01-agent-skill-control.md` |
| RM-1051–RM-1100 | RMScript language core | `roadmap/02-script-language-core.md` |
| RM-1101–RM-1150 | RMScript runtime, debugger, and tooling | `roadmap/03-script-runtime-tooling.md` |
| RM-1151–RM-1200 | 3D scene graph and world model | `roadmap/04-scene-graph-3d.md` |
| RM-1201–RM-1250 | Renderer, WebGPU, and Three.js parity | `roadmap/05-renderer-webgpu-parity.md` |
| RM-1251–RM-1300 | Materials, lighting, shadows, and post | `roadmap/06-materials-lighting-post.md` |
| RM-1301–RM-1350 | Animation, curves, timeline, and state machines | `roadmap/07-animation-timeline.md` |
| RM-1351–RM-1400 | Rigging engine and skinning | `roadmap/08-rigging-engine.md` |
| RM-1401–RM-1450 | Character animation, IK, retargeting, and facial | `roadmap/09-character-animation-facial.md` |
| RM-1451–RM-1500 | Physics, cloth, hair, particles, and simulation | `roadmap/10-physics-simulation.md` |
| RM-1501–RM-1550 | Editor viewport and direct manipulation | `roadmap/11-editor-viewport.md` |
| RM-1551–RM-1600 | Editor workflows beyond Three.js editor | `roadmap/12-editor-workflows.md` |
| RM-1601–RM-1650 | Assets, DCC interchange, and scene import/export | `roadmap/13-assets-dcc-interchange.md` |
| RM-1651–RM-1700 | Web runtime, WASM, embedding, and JS bridge | `roadmap/14-web-runtime-embedding.md` |
| RM-1701–RM-1750 | Production rendering, audio, subtitles, and finishing | `roadmap/15-production-rendering-av.md` |
| RM-1751–RM-1800 | Pipeline, distributed rendering, and collaboration | `roadmap/16-pipeline-distributed-collab.md` |
| RM-1801–RM-1850 | Performance, GPU, memory, and scale | `roadmap/17-performance-scalability.md` |
| RM-1851–RM-1900 | Verification, security, and governance | `roadmap/18-verification-security.md` |
| RM-1901–RM-1950 | Plugins, extensions, and ecosystem | `roadmap/19-plugin-ecosystem.md` |
| RM-1951–RM-2000 | Productization, docs, templates, and community | `roadmap/20-product-docs-community.md` |

## First 90 Days

1. Finish the Plan 1 control plane: `rm-session`, `rm-mcp`, job events, and editor bridge.
2. Ship the first RMScript vertical slice: scene creation, transforms, materials, camera, and animation.
3. Add scene graph primitives and WebGPU parity fixtures for a Three.js-style demo.
4. Build the first rigging vertical slice: skeleton import, skinning, bone inspection, and pose commands.
5. Make the editor viewport live and agent-visible.
6. Prove one end-to-end 3D short with deterministic output and a manifest.

## Proof Gates

- An agent creates a lit 3D scene through RMScript without hand-editing engine files.
- A glTF character imports, rigs, animates, previews, and exports.
- The same scene renders through CLI, editor, and web runtime with documented differences.
- A Three.js-style scene can be recreated without Three.js as a dependency.
- Every final render has a manifest, hashes, and validation results.

No build, test, render, or application execution is part of this documentation pass.

## Continue to Plan 3

The 8,000-cell mega program is in `../plan-3/README.md`, covering the full production engine, agentic studio, RMScript, 3D, rigging, editor, web/XR, cloud, and trust/ecosystem matrix.
