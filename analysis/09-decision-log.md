# Decision Log

## ADR-001 — Keep the Rust core, add a session layer

Status: accepted (Wave 1: `rm-session` shipped).

Decision: do not rewrite the engine. Extract a reusable command/event session layer above the existing crates.

Rationale: the core is deterministic and tested; the missing piece is orchestration and control.

## ADR-002 — MCP is a first-class surface, not a CLI wrapper

Status: accepted (Wave 1: `rm-mcp` drives `rm-session` commands).

Decision: `rm-mcp` calls the same session commands as the editor, not subprocess CLI commands.

Rationale: agents need state, undo, selection, playhead, jobs, cancellation, and structured errors.

## ADR-003 — Project format v4 uses stable IDs and scenes

Status: proposed.

Decision: introduce UUIDs, a scene/sequence container, and migration from v3.

Rationale: index-based edits and single-scene projects block real productions and collaboration.

## ADR-004 — Local stdio MCP first, remote transport later

Status: accepted (Wave 1: stdio only).

Decision: ship stdio MCP before HTTP/WebSocket.

Rationale: local-first security is simpler; remote transport needs auth, tenancy, and rate limits.

## ADR-005 — Determinism is a contract

Status: accepted by current code; preserve it.

Decision: every new subsystem must be a pure function of project data, frame, and explicit seeds. No wall clock, no hidden RNG, no order dependence.

## ADR-006 — Render proof travels with the artifact

Status: proposed.

Decision: every render/export writes a manifest with project hash, plan hash, asset hashes, adapter, encoder, frame hashes, and validation report.

Rationale: trust is the product differentiator.

## ADR-007 — Plugin ABI waits for command stability

Status: proposed.

Decision: do not ship a public plugin SDK until the session command API has survived two release cycles.

Rationale: a premature plugin ABI is permanent debt.

## ADR-008 — Editor state must be replaceable

Status: proposed.

Decision: treat `App.tsx` as a prototype. Move to a typed store and command/event client before adding large features.

Rationale: a 1,416-line component cannot support MCP parity, collaboration, or testability.
