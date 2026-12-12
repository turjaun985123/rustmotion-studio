# Execution Plan

## Principle

Do not build 1,000 features in parallel. Build the smallest coherent system that makes agents genuinely useful, prove it end to end, then widen.

## Phase 0 — Stabilize the baseline (week 1)

Goal: know exactly what works.

- Freeze a `v0.1.x` branch.
- Run the existing CI gates in CI, not locally.
- Record real-GPU and real-display results in a hardware matrix.
- Inventory every known limitation and typed error.
- Add an ADR for the command/session layer and MCP.

Gate: baseline CI green, limitations documented, no unowned P0 risk.

## Phase 1 — Agent-controlled studio MVP (weeks 2–8)

Goal: an agent can direct a real edit session.

- Create `rm-session` with commands, events, jobs, and stable IDs.
- Extract `Edit` and editor operations into `rm-session`.
- Add `rm-mcp` stdio server.
- Tools: open, create, state, validate, apply edit, undo, redo, save, preview, export, inspect asset.
- Add job progress/cancellation for preview and export.
- Add loopback event bridge for the editor UI.
- Add audit log and workspace-root capability scopes.
- Add MCP conformance tests using the three example projects.

Gate: MCP client edits `fox-dialogue`, previews a frame, exports MP4, and verifies the manifest in one session.

## Phase 2 — Project v4 and multi-scene (weeks 9–16)

Goal: real videos, not one-scene demos.

- Scene container and sequence model.
- Stable UUIDs for all nodes/assets.
- Nested sequences and cross-scene transitions.
- Migration from v3 with round-trip tests.
- Scene graph groups, parenting, visibility, and locks.
- Asset references with content hashes.

Gate: a 3-scene, 60-second project renders and migrates both ways without pixel drift.

## Phase 3 — Production render quality (weeks 17–28)

Goal: output people want to publish.

- PBR materials, shadows, transparency, tone mapping, post-processing.
- Render profiles: preview, standard, film.
- Frame-parallel rendering and persistent GPU resources.
- Real-GPU benchmark suite and compatibility dashboard.
- Encoder improvements: H.264/HEVC/AV1 options, loudness normalization, chapter metadata.

Gate: 1080p render is fast enough on a real GPU, visually reviewed, and reproducible.

## Phase 4 — Editor that humans choose (weeks 29–44)

Goal: the editor is not a demo.

- Typed store shared with MCP.
- Embedded viewport or low-latency frame streaming.
- Asset browser with drag/drop, relink, hashes.
- Keyframe editor, curves, markers, regions.
- Autosave, crash recovery, recent projects.
- Keyboard-first workflow and command palette.
- Accessibility and localization.

Gate: a new user completes a 30-second video without touching RON.

## Phase 5 — Collaboration and ecosystem (months 11–18)

Goal: teams and community.

- Comments, review mode, visual diffs.
- Git-friendly project format and merge hints.
- Template registry and asset marketplace licenses.
- Wasm plugin SDK with capability grants.
- Remote worker registry, leases, retries, and job queue.
- Hosted optional service for teams.

Gate: two users review one project; one plugin and one template work without core changes.

## Phase 6 — Scale and trust (months 18–24)

Goal: production-grade platform.

- Signed releases and reproducible builds.
- SLA-style benchmarks and regression dashboards.
- Remote authenticated MCP/HTTP transport.
- Multi-tenant isolation if hosted.
- Long-run stability and recovery testing.
- Formal compatibility policy for project format and plugin ABI.

Gate: external team can depend on the API for a quarter without breaking changes.

## Team shape

- 1 engine/renderer lead.
- 1 Rust platform engineer (session, MCP, jobs).
- 1 frontend/editor engineer.
- 1 media/audio/text engineer.
- 1 test/release/DevOps engineer.
- Design and technical writing part-time.

## KPIs

- Agent task success rate.
- Median preview latency.
- Minutes rendered per minute of output.
- Number of P0/P1 defects open.
- Test coverage of command contracts.
- Crash-free sessions.
- Time to first verified MP4.

## Rule

Every phase ends with a demo, a manifest, and a written limitation list. No “done” without proof.
