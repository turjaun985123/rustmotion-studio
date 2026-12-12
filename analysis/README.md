# RustMotion Studio — Full Repository Analysis and 10,000-Item Program

Date: 2026-12-12

## What this repository is

RustMotion Studio is a Rust-first, code-authorable animation and video production system. A project is a versioned RON file plus local assets. The engine loads and validates that file, samples deterministic keyframes, imports glTF/GLB characters, renders exact frames headlessly with wgpu, composites 2D overlays and subtitles, mixes audio, and exports a verified MP4 through FFmpeg. A Tauri + React editor provides a visual surface over the same core.

It is not a general-purpose NLE, a Blender replacement, or a GPU render farm. Its strongest identity is:

> Deterministic, agent-authorable video production with proof-carrying renders.

## What it is for

- Code-first motion graphics, explainers, shorts, title sequences, and character scenes.
- Reproducible CI rendering where pixels and manifests can be verified.
- Local-first production on modest hardware, including a low-resource profile.
- AI-agent workflows through JSON-lines CLI output and, after this plan, live MCP control.
- Bangla + English subtitle and dialogue work with real shaping, not tofu.

## Current status at a glance

- Version: `0.1.0`, project format v3.
- Workspace: 10 Rust crates plus a separate Tauri editor shell.
- Core proof: CI renders examples on Mesa llvmpipe software Vulkan.
- Real-GPU rendering and real-display editor use are explicitly unverified.
- No MCP server, live control plane, multi-scene timeline, PBR, shadows, physics, particles, or embedded 3D viewport yet.

## Biggest finding

The engine is credible. The product is incomplete. The highest-leverage upgrade is not another primitive or shader. It is a **live control plane** that lets an IDE agent open a project, inspect state, apply typed edits, render previews, export, and recover from errors through a stable MCP contract.

## Top 10 leverage upgrades

1. Add `rm-mcp`: a real stdio MCP server with session-scoped project control, preview rendering, export, undo/redo, and structured errors.
2. Add a live render/preview service with frame streaming and cancellation instead of one-shot subprocess calls.
3. Introduce project format v4 with multi-scene sequencing, scene graph nodes, groups, reusable components, and migration tooling.
4. Replace the monolithic React editor state with a typed command/event store shared with MCP.
5. Add GPU capability reporting, device selection, real-GPU benchmarks, and frame-parallel rendering.
6. Add PBR materials, shadows, transparency, tone mapping, and post-processing as an opt-in render profile.
7. Add a proper timeline engine: nested sequences, transitions across scenes, markers, regions, and audio ducking.
8. Add production asset management: import, copy, hash, deduplicate, relink, cache, and license metadata.
9. Add agent-grade verification: render fingerprints, pixel/stat regressions, deterministic replay, and artifact provenance.
10. Turn the editor into a useful daily tool: embedded viewport, drag-and-drop assets, inspector for every model type, keyboard-first workflow, and crash-safe autosave.

## Folder map

- `01-repo-inventory.md` — observed files, crates, commands, examples, CI.
- `02-architecture-map.md` — data flow, boundaries, strengths, coupling.
- `03-capability-and-proof.md` — what is proven, partial, missing, or unverified.
- `04-gap-analysis-and-risks.md` — product, engineering, security, and operations gaps.
- `05-product-strategy.md` — positioning and the “unbelievable” product direction.
- `06-live-mcp-control-spec.md` — concrete MCP live-control architecture and tool contract.
- `07-upgrade-roadmap-index.md` — the Plan 1 index, with links to Plan 2 and Plan 3.
- `08-execution-plan.md` — 30/60/90-day and multi-year execution plan.
- `09-decision-log.md` — architecture decisions to make now.
- `10-verification-checklist.md` — gates to run later, not executed locally.
- `roadmap/` — 20 workstreams x 50 upgrades = 1,000 items.
- `plan-2/` — second 1,000-item program for the 3D engine, RMScript, editor, rigging, web runtime, and production engine.
- `plan-3/` — 8,000-cell mega matrix across agentic studio, script runtime, 3D, rigging, editor, web/XR, cloud, and trust/ecosystem.

The agent-control skill scaffold is at `skills/rustmotion-control/`.

Roadmap status: the combined program contains 10,000 items. Plan 1 and Plan 2 are 1,000-item bullet roadmaps; Plan 3 is a 160-workstream × 50-dimension matrix covering `RM-2001` through `RM-10000`.

## Plan 2: 3D Engine and Three.js Replacement

`plan-2/` answers the larger product question: can RustMotion become the built-in-scripting 3D engine, rigging system, editor, web runtime, and production pipeline that replaces Three.js for agent-directed work?

Its 20 workstreams cover RMScript, WebGPU/WebGL2 rendering, scene graph design, materials, animation, a dedicated rigging engine, character/facial animation, physics, editor viewport and workflows, DCC interchange, web embedding, production A/V finishing, distributed jobs, security, plugins, and productization.

Read `plan-2/README.md` first, then use `plan-2/roadmap/` for items `RM-1001` through `RM-2000`.

## Plan 3: 8,000-Cell Mega Program

`plan-3/` expands the program to 10,000 total items using a high-signal matrix instead of 8,000 repetitive bullets:

```text
160 workstreams × 50 mandatory delivery dimensions = 8,000 actionable cells
```

The eight domains cover the agentic studio, RMScript/runtime, 3D rendering, rigging/animation/simulation, editor/HCI, web/XR runtime, production/cloud, and trust/ecosystem. Start with `plan-3/README.md`, then use `plan-3/00-dimensions.md` and the eight domain matrices. Execution gates are in `plan-3/09-execution-gates.md`.

## Reading the roadmap

Plan 1 uses IDs `RM-0001` through `RM-1000`; Plan 2 uses `RM-1001` through `RM-2000`; Plan 3 uses `RM-2001` through `RM-10000`. Plan 1/2 items have priority and effort fields; Plan 3 cells inherit priority from the 50-dimension model. The roadmap is a menu, not a commitment to build all 10,000 at once. The execution plan selects the first 100 of Plan 1.

## Important honesty note

This analysis is based on static reading of the repository. No build, test, render, or app execution was performed after the instruction to stop local runs. Claims marked “CI-proven” come from the repository’s own documentation and workflows, not from a fresh local verification.
