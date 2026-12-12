# RustMotion Control Contract

This is the target contract for the live agent control plane. Treat it as unavailable until the `rm-mcp` server advertises these capabilities.

## Session

- `project_open` — open a project directory or file.
- `project_create` — create a project in an empty or approved directory.
- `project_state` — summarize or return the full session state.
- `project_validate` — structural, referential, asset, and render preflight checks.
- `project_save` — atomic save with read-back verification.

## Inspection

- `scene_summary` — scenes, nodes, cameras, lights, materials, rigs, clips, and assets.
- `scene_inspect` — inspect one entity by stable ID.
- `timeline_summary` — tracks, ranges, markers, transitions, and warnings.
- `asset_list` / `asset_inspect` — inventory and media metadata.
- `rig_inspect` — skeleton, bones, bind pose, weights, constraints, and animation compatibility.
- `render_manifest` — settings, versions, hashes, and frame digests.

## Editing

- `edit_apply_batch` — atomic typed edits with stable IDs.
- `script_eval` — evaluate RMScript in a sandboxed session with a capability scope.
- `undo` / `redo` — reversible command history.
- `selection_set` / `playhead_set` — synchronize human and agent context.

## Rendering

- `preview_frame` — one frame with explicit quality and camera.
- `preview_range` — short animation preview.
- `render_start` — durable render job.
- `export_mp4` — final export job with verification.
- `job_status` / `job_cancel` / `job_events` — progress, cancellation, and notifications.

## Required Result Shape

```json
{
  "ok": true,
  "data": {},
  "changed_ids": [],
  "warnings": [],
  "proof": {
    "project_hash": "sha256:...",
    "artifact_path": "...",
    "artifact_hash": "sha256:..."
  }
}
```

Errors must use stable codes and include a hint, affected entity IDs, and whether the operation is retryable.

## Approval Gates

Require explicit approval for:

- deleting or replacing assets;
- overwriting an existing export;
- uploading project content;
- submitting paid or remote compute;
- publishing or delivering a final artifact.
