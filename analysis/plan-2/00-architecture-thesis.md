# Architecture Thesis

## The Product Boundary

RustMotion should not be a general-purpose game engine. It should be the best engine for **deterministic, agent-authorable, production-ready 3D video**. That means taking three normally separate products and making them one:

1. A 3D engine with a scene graph and renderer.
2. A production editor with timeline, rigging, and asset management.
3. An automation runtime with a scripting language and live agent control.

Three.js is excellent at putting 3D on a web page. It is not an editor, a production pipeline, a rigging system, or a proof-carrying render engine. RustMotion should compete on the whole workflow, not on raw triangle throughput alone.

## New Core Crates

```text
rm-session      typed commands, events, undo, jobs, capability scopes
rm-script       lexer, parser, type checker, compiler, VM, debugger
rm-world        scene graph, nodes, components, prefabs, stable IDs
rm-render       render graph, WebGPU/native backends, culling, passes
rm-rig          skeletons, skinning, constraints, IK, retargeting
rm-anim         curves, clips, state machines, timeline sampling
rm-physics      deterministic rigid bodies, cloth, particles
rm-editor       typed editor state and viewport bridge
rm-web          WASM bindings, browser runtime, embed API
rm-produce      audio, subtitles, encode, manifests, distributed output
```

These names are proposed boundaries, not a requirement to create ten crates immediately. The important rule is dependency direction: the session and world model must not depend on the editor UI, and the web runtime must not fork the scene model.

## The Built-in Scripting Language

RMScript should be a purpose-built language for scene construction, behavior, animation, and data-driven production. It should feel approachable like a component script, but remain deterministic and sandboxed.

Non-negotiable properties:

- Explicit types for scene, node, asset, transform, material, camera, rig, and clip handles.
- Deterministic evaluation and seeded randomness.
- No implicit filesystem or network access.
- Capability-based APIs for assets, rendering, and external data.
- Hot reload with state preservation where safe.
- A debugger and profiler that agents can query.
- An editor-visible AST and change history.
- Escape hatches through typed plugin commands, not arbitrary native code.

## Agent Control Model

Agents should not drive the UI by clicking pixels. They should use the same command layer as the editor:

```text
natural language -> agent plan -> typed commands/RMScript -> session -> world
                                                     -> validation
                                                     -> preview
                                                     -> render/export
```

Every command returns a stable result and every mutation emits an event. Destructive or expensive actions require explicit approval. The agent should be able to explain what it changed, why, and which proof artifact confirms it.

## Editor Thesis

The editor should not be a demo shell around a renderer. It should be a production cockpit:

- live viewport with camera controls and debug passes;
- scene graph, inspector, asset browser, timeline, curve editor, and rig inspector;
- scripting console and script-aware property bindings;
- direct manipulation plus exact numeric entry;
- validation overlays, performance overlays, and render manifests;
- human approval and agent activity visibility;
- crash-safe saves and semantic diffs.

## Rigging Thesis

Rigging must be a first-class engine subsystem rather than an import-time side effect. The minimum credible stack is:

- skeleton and bind-pose model;
- skin weights and deterministic deformation;
- constraints and IK;
- pose libraries and retargeting;
- facial and viseme channels;
- rig validation and repair reports;
- editor tools for bone inspection, weights, and constraints.

The long-term goal is a rig authoring system that can build, validate, animate, and retarget humanoid and stylized characters without a separate DCC for common cases.

## Web Thesis

A web runtime is essential if RustMotion is to replace Three.js in browser-facing work. The web target should share the same scene model and renderer semantics, then package them through:

- WASM core;
- WebGPU first, WebGL2 fallback where practical;
- a small embed API;
- an iframe-safe editor and player;
- asset and manifest URLs with explicit trust rules;
- documented performance and feature differences from native.

## Non-Goals

- Beating Blender at general modeling.
- Replacing Unity or Unreal for games.
- Executing arbitrary untrusted native plugins without isolation.
- Claiming deterministic output on unsupported GPU/driver combinations without evidence.
- Shipping a JavaScript API that quietly becomes the real engine while RMScript rots.
