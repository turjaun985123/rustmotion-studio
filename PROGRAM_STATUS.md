# 10,000-Item Upgrade Program — Status Ledger

The program lives in `analysis/` (Plan 1: RM-0001..1000,
Plan 2: RM-1001..2000, Plan 3: RM-2001..10000). Execution
order follows `analysis/08-execution-plan.md`. Waves roll
automatically under the user's standing order; each wave ends
with a CI gate, a manifest/proof, and an honest limitation
list. An item counts as done only when it is implemented and
tested in CI — this ledger never inflates.

**Total: 41 / 10,000 items closed.**

## Wave log

| Wave | Scope | Gate | Verdict |
| --- | --- | --- | --- |
| 1 | Phase 0 baseline + Phase 1 agent-controlled studio MVP: `rm-session` control plane + `rm-mcp` stdio server | CI green both jobs + MCP conformance test green | **GREEN** — CI run 49003924426 on `c4479e0`, both jobs; 98 core Rust tests (6 rm-session + 3 rm-mcp + 1 conformance new) + 17 vitest; MCP smoke step pass. Two fix rounds preceded it (borrow errors, clippy needless-?) |

## Wave 1 — items closed (41)

Workstream 01 (live agent control & MCP), evidence:
`crates/rm-session`, `crates/rm-mcp`,
`crates/rm-mcp/tests/conformance.rs`, `docs/MCP.md`.

- RM-0001 `rm-mcp` crate + `rustmotion-mcp` binary (also `rustmotion mcp`)
- RM-0002 stdio JSON-RPC, newline-delimited
- RM-0003 `initialize` handshake + capabilities, honest version negotiation
- RM-0004 `tools/list` with versioned input schemas (`x-schema-version`)
- RM-0005 `tools/call` structured success/error results
- RM-0006 MCP resources (state / RON / timeline / validation)
- RM-0007 session model (project, dirty, undo/redo, playhead, selection)
- RM-0008 `project_open` (directory or `.ron`)
- RM-0009 `project_create` with non-empty-directory refusal
- RM-0010 `project_state` summary + full modes
- RM-0011 `project_validate` structural + asset diagnostics
- RM-0012 `edit_apply` on the typed `Edit` contract
- RM-0013 `edit_apply_batch` atomic, one undo step
- RM-0014 `undo` with history depth exposed
- RM-0015 `redo`, cleared on new edits
- RM-0016 `project_save` atomic write + read-back verification
- RM-0017 `project_save_as` with explicit `copy_assets` policy
- RM-0018 `preview_frame` MCP image block + metadata
- RM-0019 cancellable async preview job (`preview_start`)
- RM-0020 `preview_cancel` / `job_cancel` cooperative semantics
- RM-0021 `render_frames` job with manifest
- RM-0022 `export_mp4` async job (quality, keep-frames)
- RM-0023 `job_status` stage/frame/total/elapsed
- RM-0024 `rustmotion/job_*` notifications, monotonic sequence
- RM-0025 structured error codes, hints, details
- RM-0026 workspace-root allowlist on every file operation
- RM-0027 append-only audit log (args SHA-256 + outcome)
- RM-0028 read/write/export capability scopes
- RM-0029 `selection_set` with existence validation
- RM-0030 `playhead_set` validated frame seeking
- RM-0031 `scene_summary`
- RM-0032 `timeline_summary` with overlap warnings
- RM-0033 `asset_list` type/existence/size/SHA-256
- RM-0034 `asset_inspect` GLB manifest
- RM-0035 `examples_list`
- RM-0036 `subtitles_export` SRT/VTT/JSON
- RM-0037 `audio_mix` deterministic WAV
- RM-0041 MCP conformance client driving all three examples
- RM-0042 MCP conformance + smoke job in CI
- RM-0044 resource templates (`resources/templates/list`)
- RM-0046 multiple named sessions in one process

Partially advanced, **not** counted: RM-0038 audio analysis
(peak/RMS/clipping + RMS dBFS shipped; true BS.1770 loudness
not yet), RM-0039/RM-0040 loopback editor bridge (session
layer is the prerequisite; transport not built), RM-0043
schema versioning (version field shipped; deprecation metadata
not yet), RM-0045 lifecycle (clean EOF shutdown + close;
stale-session cleanup not yet), RM-0047 session journals
(audit log shipped; crash-recovery replay not yet), RM-0048
approval gates (overwrite/discard confirmation shipped;
destructive/external actions beyond that not yet).

Phase 0 baseline: this ledger, ADR-001/002/004 accepted in
`analysis/09-decision-log.md`, limitations inventoried in
README + DEVELOPMENT_STATUS. Real-GPU / real-display hardware
matrix remains the user's verdict to record.

## Next wave

**Wave 2 — project format v4 + multi-scene** (execution-plan
Phase 2, workstream 03): stable entity IDs, scene/sequence
container with v3 compatibility adapter, stepwise migration
with round-trip tests, cross-scene transitions, asset
references with content hashes. Gate: a 3-scene project renders
and migrates v3→v4 without pixel drift (golden statistics),
editor + MCP keep working on both formats. First items:
RM-0101, RM-0102, RM-0105, RM-0106, RM-0113, RM-0115.
