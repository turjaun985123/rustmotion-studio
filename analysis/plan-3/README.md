# Plan 3 — 8,000-Cell Mega Program

Date: 2026-12-12

## Purpose

Plan 3 adds **8,000 major upgrade cells** to the existing 2,000-item program, bringing the total to **10,000**. It is deliberately structured as a matrix rather than 8,000 free-form bullets:

```text
160 workstreams × 50 mandatory delivery dimensions = 8,000 actionable cells
```

IDs run from `RM-2001` through `RM-10000`. Every cell belongs to exactly one workstream and one dimension. A cell is not marked complete until its dimension has a real artifact: schema, command, UI, test, benchmark, proof manifest, or runbook.

This is the “mega plan” layer: it covers the entire production engine, the agentic studio, RMScript, 3D, rigging, editor, web/XR runtime, cloud pipeline, and the trust/ecosystem around it.

## Domains

| Domain | Scope | Range |
| --- | --- | --- |
| A | Agentic Studio & Autonomy | RM-2001–RM-3000 |
| B | RMScript & Runtime | RM-3001–RM-4000 |
| C | 3D Engine & Rendering | RM-4001–RM-5000 |
| D | Rigging, Animation & Simulation | RM-5001–RM-6000 |
| E | Editor & Human-Computer Interaction | RM-6001–RM-7000 |
| F | Web, XR & Real-time Runtime | RM-7001–RM-8000 |
| G | Production Pipeline & Cloud | RM-8001–RM-9000 |
| H | Trust, Ecosystem & Business | RM-9001–RM-10000 |

Each domain contains 20 workstreams of 50 cells. The 50 dimensions are defined in `00-dimensions.md`.

## Cell Semantics

If a workstream is `W` and a dimension is `D`, the cell means:

> Apply the required delivery outcome of `D` to `W`, with the workstream’s domain constraints and the dimension’s proof requirement.

Example: workstream `A01 Agent skill routing` plus dimension `D14 Security and capability` means “design, implement, test, document, and prove capability-safe skill routing.”

This is intentionally more complete than a list of feature names. It forces every workstream through product definition, API design, editor surface, agent control, validation, tests, docs, security, distribution, and ownership.

## Priority Model

- `P0` — dimensions 01–10: definition, contracts, and safety foundations.
- `P1` — dimensions 11–30: implementation, determinism, tooling, tests, and runtime.
- `P2` — dimensions 31–45: hardening, distribution, interoperability, and productization.
- `P3` — dimensions 46–50: long-horizon compatibility, deprecation, releases, acceptance, proof, and ownership.

Priority is inherited by the cell. A P0 cell blocks later cells in the same workstream when it reveals an unresolved contract or safety issue.

## Execution Rules

1. Pick one workstream, not one domain.
2. Complete or explicitly defer all 50 dimensions before calling the workstream done.
3. If a dimension is genuinely inapplicable, record `N/A` with a technical reason. `N/A` is not completion.
4. Every completed cell needs a proof artifact: test, golden fixture, benchmark, manifest, decision record, or demo.
5. Do not start P2/P3 optimization while a P0 contract is unresolved.
6. Keep native, web, editor, CLI, MCP, and RMScript semantics aligned.
7. No “better than Three.js” claim without the benchmark and acceptance evidence in domain C/F.

## First 90 Days

1. Finish Plan 1’s `rm-session` and `rm-mcp` control plane.
2. Ship Plan 3 domain A, workstreams A01–A05: skill routing, intent, planning, typed commands, and RMScript generation.
3. Ship domain B, workstreams B01–B06: grammar, types, stdlib, scene, animation, and rig APIs.
4. Ship domain C, workstreams C01–C08: scene graph, transforms, geometry, materials, textures, lights, shadows, and cameras.
5. Ship domain D, workstreams D01–D06: skeleton, skinning, rig builder, auto-rig, IK, and retargeting.
6. Ship domain E, workstreams E01–E05: viewport, outliner, inspector, timeline, and curve editor.
7. Ship domain F, workstreams F01–F05: WASM, WebGPU, fallback, JS API, and embed player.
8. Prove one 3D short end to end with a rigged character, RMScript, preview, web player, MP4, and manifest.

## Relationship to Earlier Plans

- Plan 1 (`RM-0001`–`RM-1000`): agent control, CLI/SDK, and production readiness.
- Plan 2 (`RM-1001`–`RM-2000`): the first 3D, RMScript, rigging, editor, and web-runtime program.
- Plan 3 (`RM-2001`–`RM-10000`): the full 8,000-cell completeness and hardening matrix.

Plan 3 is not a promise to build all 8,000 cells simultaneously. It is the map that prevents the team from calling a subsystem “done” after only the happy path.

No build, test, render, or application execution is part of this planning pass.
