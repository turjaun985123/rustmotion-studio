# Phase E writer 3 — E+F evidence + panel context sources

Branch `mega/e-ef` off main `0487a33`. New files only; no
local builds/tests (workspace law: GitHub Actions CI is the
judge). Status: **code-exists, unverified** until CI green
on the merged commit.

## Files

| File | Covers |
| --- | --- |
| `docs/mega/e-ef-evidence.md` | 40 workstreams (E01..E20, F01..F20) x D01/D02/D06/D17/D26/D27/D30/D50, concrete per workstream |
| `editor/src/evidenceEfCatalog.ts` + test | Same 40x8 grid as typed data; cell math, structural audit, markdown renderer |
| `crates/rm-web/src/evidence_ef_catalog.rs` | Rust mirror of the grid + audit (integrator adds `pub mod`) |
| `editor/src/evidenceEfContext.ts` + test | Panel context sources: job specs + plugin lifecycle from session state shape |
| `crates/rm-web/src/evidence_ef_context.rs` | Rust mirror of the extractors (integrator adds `pub mod`) |
| `docs/mega/e-ef-cells.md` | This map |

## Evidence grid (320 cells described, 0 newly closed here)

- Dimensions: D01 outcome/scope, D02 model/schema, D06
  editor surface, D17 accessibility/localization, D26
  documentation, D27 tutorial/example, D30 web runtime,
  D50 ownership/runbook — for every E and F workstream.
- Cell math: E01 D01 = RM-6001, E20 D50 = RM-7000,
  F01 D01 = RM-7001, F20 D50 = RM-8000; audited in both
  catalogs' tests.
- Honest limits: D50 names an owner **role** per
  workstream, not a named person — assignment is remaining
  integrator work, so D50 is not fully owned yet. D26
  points at existing `docs/*.md` plus the evidence section;
  per-workstream reference pages are not claimed. D27 steps
  run against the demo project / existing pack logic, not
  yet click-tested in the shipped UI for all 40. D06/D30
  describe the surface contract; wiring state per
  workstream is in `editor-cells.md` / `web-cells.md`
  (model logic exists, several surfaces unwired). Real-
  display, screen-reader, mobile-thermal and XR verdicts
  remain the user's; F02 WebGPU pixels and F16 XR device
  are explicitly unclaimed in the evidence text.

## Panel context sources

Problem (Phase D): `panelDispatch.translatePanelAction`
needs `context.pipelineJobs[jobId]` (original spec, for
retry) and `context.pluginLifecycle[pluginId]` (current
state, for enable/disable), but `App.tsx` supplies only
project name/duration/fps — so retry and plugin toggles
block with `missing_context`. The plugin list's `enabled`
boolean cannot distinguish installed/disabled/quarantined/
revoked, and the pipeline panel carries only job ids.

Source found in session state shape (no new backend):

- rm-session `PackState` serializes
  `jobs: PackJobState[]` (`job_id`, `kind`, `start_frame`,
  `end_frame`, `priority`, `tenant`, `project`, `status`)
  and `plugins: {id: {lifecycle: string|null, grants}}`.
- It reaches the editor as `pack_state` on pack_command
  outcomes after a mutating apply actuates (inspect and
  dry-run outcomes omit it), and inside session
  `state_json` next to `project_name` / `fps` /
  `duration_frames`.

Logic written (`evidenceEfContext.ts`, Rust mirror):

- `packStateFrom` locates PackState in an outcome, a
  state_json value, or a bare PackState; absent shape
  (inspect outcome) yields no context, never a guess.
- `pipelineJobSpecsFromPackState` replays exactly the
  `pipeline_job_apply` argument fields; dedupe_key /
  priority_points / status are bookkeeping, not replayed.
  Malformed entries (bad kind/status/frame range/duplicate
  id) are rejected with reasons.
- `pluginLifecycleFromPackState` takes only known
  lifecycle strings; `lifecycle: null` (grant-first record)
  stays unknown so dispatch keeps blocking honestly.
  `pluginLifecycleFromPluginInfo` proves the enabled
  boolean is not a source: it returns no states.
- `buildPanelDispatchContext` assembles the full
  `PanelDispatchContext`, with project facts falling back
  to state_json fields and shell-supplied values winning.
- Tests prove the built context unblocks retry
  (`pipeline_job_apply` with original spec) and plugin
  disable (`plugin_lifecycle_apply` from `enabled`), while
  grant-first plugins and missing state still block.

Remaining wiring (integrator, outside new-files scope):
cache the last pack_command outcome's `pack_state` in
`App.tsx` and pass `buildPanelDispatchContext(...)` into
`translatePanelAction`; declare the two Rust modules in
`crates/rm-web/src/lib.rs`. Also owed by a worker host:
`PackJobState.status` has no `failed` yet, so panel retry
becomes reachable only when a host reports failure — the
spec extraction is ready for that state shape.

## Remaining to close

1. CI green on merged commit (editor typecheck + vitest;
   Rust tests once modules are declared in lib.rs).
2. App.tsx context wiring above; named D50 owners.
3. Surface wiring + user verdicts per workstream as listed
   in `editor-cells.md` / `web-cells.md`.
4. Only then promote cells in `PROGRAM_STATUS.md`, per
   dimension, with evidence links. Until then: 320
   evidence cells described, 0 newly closed by this slice.
