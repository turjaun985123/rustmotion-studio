# RustMotion Control Contract

Implemented contract as of Wave 1 (`rm-session` + `rm-mcp`,
see `docs/MCP.md` in the repository). Items marked *target*
are program roadmap items, not yet available — do not call
them.

## Session (implemented)

- `project_open` {path} / `project_create` {path, name} /
  `project_close` {confirm_discard?}
- `project_state` {mode: summary|full} — dirty, history depth,
  validation, counts
- `project_validate` — structural + asset diagnostics
- `project_save` — atomic + read-back verified
- `project_save_as` {path, copy_assets?}
- Every tool accepts optional `session_id` (named sessions).

## Inspection (implemented)

- `scene_summary`, `timeline_summary` (overlap warnings)
- `asset_list` (existence/size/SHA-256), `asset_inspect` (GLB)
- `examples_list`
- Resources: `rustmotion://session/state`,
  `rustmotion://project/ron`, `rustmotion://project/timeline`,
  `rustmotion://project/validation` (+ `?session=<id>`)
- *target:* `scene_inspect` by stable ID, `rig_inspect`,
  `render_manifest` resource (manifest is in job results today)

## Editing (implemented)

- `edit_apply` {edit} / `edit_apply_batch` {edits} — atomic,
  validated before commit, one undo step per batch
- `undo` / `redo`, `selection_set`, `playhead_set`
- *target:* `script_eval` (RMScript does not exist yet)

## Rendering (implemented)

- `preview_frame` {frame?} — MCP image block + adapter metadata
- `preview_start` / `preview_cancel` — cancellable preview job
- `render_frames` {output, start_frame?, end_frame?} — job +
  render-manifest.json
- `export_mp4` {output, quality?, keep_frames?,
  confirm_overwrite?} — async job; poll `job_status`
- `job_status` / `job_cancel` / `job_events`; server emits
  `rustmotion/job_*` and `rustmotion/state_changed`
  notifications with monotonic sequence numbers
- `subtitles_export` {output, format}, `audio_mix` {output},
  `audio_analyze` (peak/RMS/clipping; RMS dBFS, not LUFS)

## Result and error shape (implemented)

Success: `structuredContent` data + text summary (+ image
block for previews). Export/render results include project
SHA-256, adapter identity, probe report and validation
failures — proof travels with the artifact.

Errors: `isError: true` with
`structuredContent.error = {code, message, hint?, details}`.
Stable codes include `path_outside_workspace`,
`capability_denied`, `approval_required`,
`validation_failed`, `no_project_open`, `not_found`,
`unknown_tool`, `invalid_argument`, `job_cancelled`.

## Safety (implemented)

- All paths confined to the server workspace root
  (canonicalized; symlink escapes rejected).
- Read/write/export capability scopes (`--read-only`).
- Overwrite and dirty-discard need explicit confirmation.
- Every command is audit-logged (args SHA-256 + outcome).
- No shell execution tool exists.

## Approval Gates

Require explicit approval for:

- deleting or replacing assets;
- overwriting an existing export;
- uploading project content;
- submitting paid or remote compute;
- publishing or delivering a final artifact.
