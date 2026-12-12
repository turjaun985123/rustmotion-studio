# Agent Skill Design

## Skill Location

The working scaffold lives at `skills/rustmotion-control/`:

- `SKILL.md` — routing, preflight, control loop, safety rules.
- `references/control-contract.md` — target MCP/CLI surface and error behavior.

## Why a Skill, Not Just a Prompt

A prompt can describe an ideal workflow. A skill can encode the operational contract that prevents common agent failures:

- editing before inspecting;
- using guessed IDs;
- applying half-valid batches;
- rendering without validation;
- claiming an export exists without checking the manifest;
- treating a preview as final output;
- running destructive commands without approval;
- inventing tool results when the control plane is unavailable.

## Skill Activation

The description should route on RustMotion projects, RMScript, 3D scene authoring, rigging, animation, and deterministic video production. It should not activate for generic Rust work or unrelated 3D file questions.

## Control Loop

```text
1. Discover project + control surface
2. Read state, scene, assets, validation
3. Form a minimal change plan with stable IDs
4. Apply one atomic batch
5. Re-read state and validate
6. Preview the affected frames
7. Compare with the requested outcome
8. Export only after approval and validation
9. Return the proof manifest and residual risks
```

## Safety Contract

- Workspace-root confinement.
- Capability scopes for read, edit, render, export, asset import, and network.
- Explicit approval before delete, overwrite, final export, paid render, or external upload.
- No arbitrary shell execution.
- No silent fallback from a failed tool to a fabricated success.
- No local build/test/app run unless the user explicitly requests it.

## Evaluation Cases

The skill is credible only if it passes scenarios such as:

1. Open a project, inspect a character rig, change a bone pose, preview, and undo.
2. Add a 3D object through RMScript, validate it, and render a frame.
3. Detect a missing asset and relink it without changing unrelated project data.
4. Reject a batch edit that references a stale entity ID.
5. Refuse to export when validation reports a missing font or broken rig.
6. Explain a render failure with an actionable error and a reproduction command.
7. Stop when the MCP server is unavailable rather than pretending to edit.

## Packaging

The skill should be installable from this repository after the control plane is stable. It should be versioned with the MCP tool schema and tested against the same conformance fixtures as the editor and CLI.

The skill is not a substitute for tool design. If an operation needs ten brittle steps, the correct fix is a better command or workflow tool, not a longer skill prompt.
