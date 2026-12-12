# Plan 3 — 50 Mandatory Delivery Dimensions

Every workstream is evaluated against these 50 dimensions. The dimension ID is used with the workstream range to form the plan cell.

| ID | Phase | Priority | Dimension | Required proof |
| --- | --- | --- | --- | --- |
| D01 | Define | P0 | User outcome and scope | One-paragraph outcome, non-goals, and target user. |
| D02 | Define | P0 | Domain model and schema | Versioned model or schema with invariants. |
| D03 | Define | P0 | Stable identity and references | ID rules, reference validation, and migration impact. |
| D04 | Define | P0 | Command and session API | Typed commands, results, events, and undo behavior. |
| D05 | Define | P0 | RMScript API | Typed script surface with examples and capability checks. |
| D06 | Define | P0 | Editor surface | Panel, inspector, overlay, or interaction contract. |
| D07 | Define | P0 | Agent and MCP tool | Tool schema, preconditions, result shape, and approval gates. |
| D08 | Define | P0 | Import and export | Supported formats, loss reporting, and round-trip behavior. |
| D09 | Define | P0 | Validation and preflight | Structural, semantic, and production checks. |
| D10 | Define | P0 | Error taxonomy | Stable codes, hints, retryability, and ownership. |
| D11 | Implement | P1 | Determinism | Seeded, ordered, reproducible behavior and hashes. |
| D12 | Implement | P1 | Performance budget | Target frame, load, script, or job budget with measurement. |
| D13 | Implement | P1 | Memory budget | Bounded allocation, cache limits, and eviction behavior. |
| D14 | Implement | P1 | Security and capability | Permissions, sandboxing, and trust boundaries. |
| D15 | Implement | P1 | Audit and provenance | What changed, who changed it, and which inputs were used. |
| D16 | Implement | P1 | Observability | Logs, metrics, traces, and agent-readable status. |
| D17 | Implement | P1 | Accessibility and localization | Labels, focus, contrast, RTL, Bangla, and complex scripts where relevant. |
| D18 | Implement | P1 | Undo and recovery | Reversible mutations and crash-safe restoration. |
| D19 | Implement | P1 | Collaboration and diff | Concurrent edits, semantic diff, and merge behavior. |
| D20 | Implement | P1 | Versioning and migration | Forward/backward compatibility and migration fixtures. |
| D21 | Verify | P1 | Unit tests | Focused tests for math, parsing, state, and edge cases. |
| D22 | Verify | P1 | Integration tests | Real session, renderer, editor, or runtime paths. |
| D23 | Verify | P1 | Golden fixtures | Deterministic scenes, hashes, images, audio, or manifests. |
| D24 | Verify | P1 | Fuzz and property tests | Malformed input, invariants, and resource limits. |
| D25 | Verify | P1 | CI gate | Reproducible check that blocks regressions. |
| D26 | Enable | P1 | Documentation | Reference, task guide, limitations, and examples. |
| D27 | Enable | P1 | Tutorial and example | Small end-to-end use case a new user can run. |
| D28 | Enable | P1 | Template and preset | Reusable project, scene, rig, material, or workflow starting point. |
| D29 | Enable | P1 | CLI surface | Scriptable command with machine-readable output. |
| D30 | Enable | P1 | Web runtime surface | Browser behavior, feature tier, and fallbacks. |
| D31 | Harden | P2 | Native runtime surface | Desktop/headless behavior and hardware assumptions. |
| D32 | Harden | P2 | Distributed worker surface | Chunking, leases, retries, and artifact verification. |
| D33 | Harden | P2 | Cache and streaming | Invalidation, eviction, and bounded streaming. |
| D34 | Harden | P2 | Low-resource fallback | Software/CPU/mobile behavior with explicit quality losses. |
| D35 | Harden | P2 | Quality tiers | Preview, review, final, and archival settings. |
| D36 | Harden | P2 | Opt-in telemetry | Feature/health events without scene or user content. |
| D37 | Harden | P2 | Cost controls | Estimates, budgets, caps, and approval thresholds. |
| D38 | Harden | P2 | Approval gates | Destructive, expensive, external, and publish actions. |
| D39 | Harden | P2 | Backup and recovery | Snapshots, restores, and corruption handling. |
| D40 | Harden | P2 | Concurrency | Locking, ordering, stale-state rejection, and conflict resolution. |
| D41 | Extend | P2 | Plugin and extension boundary | Capability-scoped hook with compatibility policy. |
| D42 | Extend | P2 | Interoperability and DCC | glTF, USD, Blender, web, or other external exchange. |
| D43 | Extend | P2 | Asset pipeline | Identity, hash, relink, derivatives, and license metadata. |
| D44 | Extend | P2 | Data privacy | Minimization, redaction, retention, and deletion. |
| D45 | Extend | P2 | API compatibility | Versioned public contract and compatibility policy. |
| D46 | Govern | P3 | Deprecation | Warning, migration window, and removal policy. |
| D47 | Govern | P3 | Release gate | Tests, security, docs, migration, and rollback evidence. |
| D48 | Prove | P3 | Acceptance demo | End-to-end scenario that demonstrates the workstream. |
| D49 | Prove | P3 | Proof artifact | Manifest, hash, benchmark report, or signed evidence bundle. |
| D50 | Own | P3 | Ownership and runbook | Named owner, support path, escalation, and operational notes. |
