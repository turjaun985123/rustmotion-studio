---
name: rustmotion-control
description: Operate a RustMotion Studio project through its live MCP or CLI control contract for 3D scene authoring, RMScript, rigging, animation, preview, render, and export. Use when the task involves RustMotion projects, RMScript, agent-directed 3D production, or deterministic video output.
metadata:
  short-description: Control RustMotion Studio safely through typed commands
---

# RustMotion Control

Use this skill when working inside a RustMotion Studio repository or project. The goal is to make a real, inspectable, reversible change, then prove it with validation and previews.

## Preflight

1. Find the project root and confirm the control surface available: the `rustmotion-studio` MCP server (`rustmotion-mcp` binary or `rustmotion mcp --workspace-root <root>`, see docs/MCP.md), or documented CLI commands. The MCP server is real since Wave 1 — 29 tools, resources, async jobs, workspace-root scope, audit log.
2. If no live control surface is available, do not pretend to edit. Report what is missing and use read-only inspection only.
3. Confirm the workspace root and whether the task permits edits, rendering, exporting, network access, or paid compute.
4. Do not run builds, tests, render farms, or the desktop app unless the user explicitly requests them.

## Non-Negotiable Rules

- Inspect before editing.
- Use entity IDs returned by the session (objects/characters/layers/audio have string IDs; actions/dialogue/cues are index-addressed until format v4 stable IDs land — re-read timeline_summary after structural edits instead of caching indices).
- Apply edits in one atomic batch when possible.
- Validate after every mutation.
- Preview affected frames before final export.
- Never fabricate tool results, image output, manifests, or job status.
- Ask before destructive, expensive, external-network, or final-delivery actions.
- Stay inside the approved project and asset roots.
- Preserve unknown project fields and unrelated state.

## Control Loop

1. **Discover** — read project state, scene summary, asset list, active jobs, and validation report.
2. **Plan** — identify the smallest set of typed commands or RMScript changes and the proof frames needed.
3. **Apply** — use the command batch API; stop on the first validation failure.
4. **Verify** — re-read state, validate references, rig health, animation ranges, and output settings.
5. **Preview** — render the affected frame or short range and inspect the actual result.
6. **Iterate** — correct the scene, not the preview metadata.
7. **Export** — render final output only after approval and a clean preflight.
8. **Report** — return changed IDs, commands, preview paths, output path, manifest hash, and residual risks.

## 3D and Rigging Work

- Prefer RMScript for procedural construction and reusable behavior; prefer typed commands for live session edits.
- Before changing a rig, inspect skeleton hierarchy, bind pose, bone names, skin-weight health, and active animation clips.
- Check camera framing, near/far planes, material color space, and render profile before judging a preview.
- Treat glTF import as untrusted input and report unsupported skinning, morph, or animation features.
- For Three.js migration, map scene concepts and assets into RustMotion; do not add Three.js as a hidden dependency.

## Failure Handling

When a tool returns an error:

1. Read the stable error code and details.
2. Explain the likely cause and the smallest safe fix.
3. Preserve completed work and undo partial mutations when the API supports it.
4. Re-validate before retrying.
5. If the control plane fails, stop and report the exact missing capability.

## Reference

Read `references/control-contract.md` when you need the target tool names, expected arguments, and proof fields.
