# Live MCP Control Specification

## Goal

Give an MCP-capable agent real control of a running RustMotion Studio session: open a project, inspect it, edit it, preview it, export it, undo it, and observe progress — without shelling out to unrelated one-shot commands.

## Recommended shape

```text
MCP client (Codex/Claude/IDE)
        |
        | stdio JSON-RPC (local)
        v
   rustmotion-mcp
        |
        +---- rm-session (commands, events, undo, jobs)
        |       |
        |       +---- rm-engine (render/audio/encode)
        |       +---- rm-assetdb
        |
        +---- optional loopback HTTP/WebSocket for editor UI
```

Start with **local stdio** only. Add remote HTTP/WebSocket later with authentication, origin checks, and capability scopes.

## Session model

One MCP process owns one or more named sessions. A session contains:

- project path and project directory,
- current `Project` model,
- dirty flag and undo/redo stacks,
- playhead frame, selection, and viewport settings,
- active jobs (preview, render, export, mix),
- asset cache and validation report,
- capability grants for this session.

This state must be accessible by both MCP and the editor UI. A loopback event stream can keep them in sync.

## MCP initialization

Advertise:

- protocol version compatible with the client,
- `tools` capability,
- optional `resources` capability,
- optional `logging` capability.

Server name: `rustmotion-studio`.

## Tools (minimum viable)

### Session and project

- `project_open` — `{ path }` -> session state.
- `project_create` — `{ path, name }` -> session state.
- `project_close` — `{}` -> closed state.
- `project_state` — `{}` -> full or summarized state.
- `project_validate` — `{}` -> validation report.
- `project_save` — `{}` -> saved state.
- `project_save_as` — `{ path }` -> saved state.

### Model inspection

- `scene_summary` — objects, characters, actions, audio, cues, layers, scenes.
- `timeline_summary` — tracks, clips, ranges, overlap warnings.
- `asset_inspect` — `{ path }` -> glTF inspection report.
- `asset_list` — project assets with existence, hash, size, type.
- `examples_list` — `{ root }` -> example projects.

### Editing

- `edit_apply` — `{ edit }` where `edit` is the existing typed `Edit` JSON.
- `edit_apply_batch` — `{ edits: [...] }` atomically.
- `undo` — `{}`.
- `redo` — `{}`.
- `selection_set` — `{ kind, id }`.
- `playhead_set` — `{ frame }`.

The existing `rm-editor-bridge::Edit` enum is a good starting contract. It should move to a stable `rm-session` crate so MCP and UI share it.

### Rendering and export

- `preview_frame` — `{ frame, width?, height?, force_fallback_adapter? }` -> image content or saved PNG path.
- `preview_start` — start a scrubbable preview job.
- `preview_cancel` — cancel a job.
- `render_frames` — `{ frames, output, width?, height? }` -> job ID.
- `export_mp4` — `{ output, quality, keep_frames? }` -> job ID.
- `job_status` — `{ job_id }`.
- `job_cancel` — `{ job_id }`.
- `job_events` — streamed notifications, not polling where possible.

### Subtitles and audio

- `subtitles_export` — `{ format, output }`.
- `audio_mix` — `{ output }`.
- `audio_analyze` — peaks, RMS, clipping, loudness.

## Resources

Expose read-only resources:

- `rustmotion://session/state`
- `rustmotion://project/ron`
- `rustmotion://project/timeline`
- `rustmotion://project/validation`
- `rustmotion://asset/{id}/inspect`
- `rustmotion://render/{job}/manifest`

Resources are useful for IDE context without forcing the agent to call a tool.

## Notifications

Emit:

- `notifications/message` for structured logs,
- `rustmotion/state_changed`,
- `rustmotion/job_progress`,
- `rustmotion/job_completed`,
- `rustmotion/job_failed`,
- `rustmotion/validation_changed`.

Every event should include `session_id`, `job_id` when relevant, and a monotonically increasing `sequence`.

## Security model

- Workspace root allowlist.
- Path canonicalization and symlink-escape denial.
- Explicit read/write/export capability scopes.
- No arbitrary shell execution tool.
- FFmpeg invocation uses fixed argv templates and sanitized environment.
- Confirmation required for destructive operations: overwrite export, delete asset, close dirty session.
- Audit log of every tool call with timestamp, session, arguments digest, and result.

## Error contract

Return structured errors, not prose only:

```json
{
  "code": "validation_failed",
  "message": "action starts outside project",
  "hint": "raise duration_frames or move the action",
  "details": { "index": 2, "start_frame": 400, "duration_frames": 360 }
}
```

## Implementation plan

1. Create `rm-session` with `Command`, `Event`, `Session`, `Job`, and stable IDs.
2. Move `Edit` from `rm-editor-bridge` into `rm-session` behind re-exports.
3. Create `rm-mcp` with stdio JSON-RPC, `initialize`, `tools/list`, `tools/call`.
4. Implement session/project/edit/preview/export tools first.
5. Add a loopback HTTP/WebSocket event bridge for the editor UI.
6. Add job cancellation and progress notifications.
7. Add resources and audit logging.
8. Add a conformance test client that drives a real project through MCP.

## First demo that would feel “unbelievable”

An agent opens `fox-dialogue`, moves a dialogue line, changes the camera, renders frame 90, sees the image, notices a subtitle collision, moves the lower-third, re-renders, exports MP4, and returns the manifest — all in one live MCP session, with the human watching the same state in the editor.
