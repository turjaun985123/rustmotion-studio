# Plan 3 — Execution Gates

The 8,000 cells are only useful if the organization knows what to prove before moving on. These gates prevent a broad matrix from becoming broad theater.

## Gate 0 — Plan Integrity

- Domains A–H and all 160 workstreams are mapped.
- IDs cover `RM-2001` through `RM-10000` without gaps or duplicates.
- Every workstream has a range, outcome, and proof artifact.
- The 50 dimensions are versioned and reviewed.

## Gate 1 — Agent-Controlled 3D Session

- Agent opens a 3D project and inspects scene, assets, rigs, and validation.
- Agent applies an atomic RMScript or typed-command batch.
- Agent previews the affected frame and explains the difference.
- Undo restores the previous state exactly.

## Gate 2 — 3D Vertical Slice

- A lit scene with camera, materials, text, and animation renders through CLI, editor, and web runtime.
- Three.js-parity fixtures pass for the supported feature tier.
- Performance and memory budgets are recorded.
- Unsupported features fail explicitly.

## Gate 3 — Rigged Character

- glTF character imports with skeleton, skin, morphs, and clips.
- Rig validation catches missing bones, bad weights, and incompatible clips.
- Character poses, retargets, animates, previews, and exports.
- Facial/viseme timing works for a short dialogue shot.

## Gate 4 — Editor Production Cockpit

- Viewport, outliner, inspector, timeline, curve editor, and rig panel run on session commands.
- Every mutation is undoable and crash-safe.
- Agent activity is visible and approval gates work.
- A new user can make a 30-second 3D scene without hand-editing project files.

## Gate 5 — Web Runtime

- The same scene runs through native, WebGPU, and documented fallback tiers.
- A player embeds with captions and manifest verification.
- Asset loading, caching, teardown, and error states are tested.
- Browser limitations are documented, not hidden.

## Gate 6 — Production Delivery

- A complete 3D short renders with audio, subtitles, color, and metadata.
- Every artifact is hash-verified and has a manifest.
- Distributed rendering resumes after interruption without corrupting output.
- Review and approval records are attached to the release.

## Gate 7 — Platform Trust

- Security, privacy, sandbox, plugin, and supply-chain gates pass.
- Scene, script, web, and plugin compatibility matrices are published.
- Release rollback and incident response are drilled.
- Benchmarks and showcase claims are reproducible.

## Gate 8 — Ecosystem

- At least one external plugin, template, and partner integration work without core forks.
- The agent skill passes its production evaluation suite.
- Documentation and migration guides are version-matched.
- The roadmap has owners, evidence, and proof for every completed cell.

## Cell Completion Checklist

- [ ] Outcome is specified and linked to a user-facing capability.
- [ ] Model, API, editor, agent, and script surfaces are aligned where applicable.
- [ ] Validation and error codes exist.
- [ ] Determinism and performance implications are measured or documented.
- [ ] Security and capability boundaries are reviewed.
- [ ] Unit/integration/golden/fuzz tests exist where applicable.
- [ ] Documentation and example exist.
- [ ] Web/native/distributed implications are addressed or marked N/A with reason.
- [ ] Proof artifact is committed and reproducible.
- [ ] Owner and runbook are named.
