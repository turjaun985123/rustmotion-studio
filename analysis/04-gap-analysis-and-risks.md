# Gap Analysis and Risk Register

## P0 — Blocks the “agent-controlled studio” vision

| Risk | Impact | Mitigation |
| --- | --- | --- |
| No MCP/live control plane | Agents can only invoke one-shot CLI commands; no session, selection, playhead, undo, or streaming | Add `rm-mcp` with session-scoped commands/events |
| No shared command bus | CLI, editor, MCP will drift and duplicate logic | Extract `rm-session`/`rm-engine` command layer |
| Preview is one-shot and blocking | Agent/UI cannot scrub, cancel, or stream frames | Add preview job API with cancellation and frame events |
| Project model is single-scene | Cannot build real long-form videos | Format v4 with scene/sequence model |
| Editor state is monolithic | Hard to add features, test, or control remotely | Typed store + command/event architecture |

## P1 — Blocks production usefulness

| Risk | Impact | Mitigation |
| --- | --- | --- |
| Diffuse-only renderer | Visual output is limited | Opt-in PBR/shadow/post profile |
| Sequential frame rendering | Slow for real projects | Frame-parallel workers and persistent GPU resources |
| No asset database | Broken relinks, duplicate assets, no provenance | Content-addressed asset store with hashes/licensing |
| No autosave/recovery | Data loss risk | Journal, autosave, crash recovery |
| No real-GPU benchmark | Performance claims are unproven | Hardware matrix, benchmark suite, regression gates |
| No integration tests | Unit tests miss cross-crate failures | Golden end-to-end project suite |
| CLI orchestration is too large | Hard to reuse and test | Move orchestration into services |

## P1 — Security and governance

| Risk | Impact | Mitigation |
| --- | --- | --- |
| Agent tools can write/export anywhere | Host compromise or accidental overwrite | Capability scopes, workspace roots, approval policy, audit log |
| Asset paths are traversal-checked but no sandbox | Symlinks, external tools, FFmpeg paths still need care | Canonicalize paths, deny symlink escapes, subprocess allowlist |
| FFmpeg subprocess inherits environment | Secrets could leak to child process | Sanitized env, explicit argv, timeout, resource limits |
| MCP has no authentication model yet | Local-only now, but remote transport would be unsafe | Local stdio first; auth/token scopes for HTTP later |
| No signed release provenance | Supply-chain trust gap | SLSA-style provenance, signed checksums, reproducible builds |

## P2 — Product and ecosystem

| Risk | Impact | Mitigation |
| --- | --- | --- |
| No plugin SDK | Community cannot extend safely | Wasm plugin ABI with capability grants |
| No collaboration/review | Teams cannot work together | Comments, review mode, diffs, branch-friendly project files |
| No template/asset marketplace | Users start from zero | Template registry, license metadata, one-click import |
| Docs are feature-first, not task-first | New users struggle | Rewrite around outcomes and recipes |
| No crash reporting/telemetry | Bugs are invisible | Opt-in diagnostics, local logs, anonymized metrics |

## Engineering debt hotspots

1. `crates/rm-core/src/lib.rs` — schema + validation + camera math in one file.
2. `crates/rm-cli/src/main.rs` — too many responsibilities.
3. `editor/src/App.tsx` — 1,416-line component with many inline handlers.
4. Full-project clone undo — simple but memory-heavy.
5. Per-frame GPU resource creation — correctness-first, not performance-first.
6. No stable node IDs — index-based edits are fragile under reordering.

## Product risk

The repo can easily become “a very good renderer with a demo editor.” The differentiator must be the **agent-operable studio**: a live, inspectable, reversible production session that an AI can drive and a human can trust. Every roadmap item should be judged against that.
