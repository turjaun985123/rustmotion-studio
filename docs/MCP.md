# MCP Live Control

RustMotion Studio ships a real Model Context Protocol server so
an MCP-capable agent (IDE assistant, coding agent) can direct a
live editing session: open a project, inspect it, apply typed
edits, preview frames, export MP4, undo — with structured
errors and proof-carrying results, not shell scraping.

Wave 1 of the 10,000-item program (`PROGRAM_STATUS.md`) built
this on two crates:

- `rm-session` — the control plane: named sessions, typed
  commands, asynchronous jobs with progress/cancellation,
  workspace-root capability scope, read/write/export scopes,
  append-only audit log, structured errors.
- `rm-mcp` — the transport: newline-delimited JSON-RPC 2.0
  over stdio, MCP `initialize` / `tools/list` / `tools/call` /
  `resources/*`, server notifications for state changes and job
  progress. Protocol revisions 2025-06-18, 2025-03-26 and
  2024-11-05 are negotiated honestly (client version echoed
  when supported).

## Run it

```sh
# Standalone binary (also in the release tarball)
rustmotion-mcp --workspace-root /path/to/workspace

# Or through the CLI
rustmotion mcp --workspace-root /path/to/workspace
```

Flags:

| Flag | Meaning |
| --- | --- |
| `--workspace-root PATH` | Every file operation must stay inside this root (default: cwd) |
| `--audit-log PATH` | Audit JSON-lines file (default `<root>/.rustmotion/audit.jsonl`) |
| `--no-audit` | Disable the audit log (tests only; not recommended) |
| `--read-only` | Grant only the read capability (no edits, saves or exports) |
| `--force-fallback-adapter` | Force the software GPU adapter (CI / llvmpipe) |

## Client configuration

For MCP hosts that take a JSON server config:

```json
{
  "mcpServers": {
    "rustmotion-studio": {
      "command": "rustmotion-mcp",
      "args": ["--workspace-root", "/path/to/workspace"]
    }
  }
}
```

## Tools

All tools accept an optional `session_id` (default `"default"`)
so one process can hold several named sessions. Results carry
`structuredContent` plus a text summary; `preview_frame` also
returns an MCP image block. Errors are tool errors
(`isError: true`) with a stable machine-readable code:

```json
{"error": {"code": "path_outside_workspace", "message": "...", "hint": "...", "details": {}}}
```

| Tool | Purpose |
| --- | --- |
| `project_open` / `project_create` / `project_close` | Session lifecycle; close of a dirty session needs `confirm_discard` |
| `project_state` | Summary or full model, dirty flag, history depth, validation |
| `project_validate` | Structural + asset diagnostics |
| `project_save` | Atomic save with read-back verification |
| `project_save_as` | Save elsewhere; `copy_assets` copies referenced asset files |
| `scene_summary` / `timeline_summary` | Objects/characters/camera (with uids); v4 scenes with global start frames, sequence transitions, hashed asset inventory; per-scene timeline entries at global frames; overlap warnings |
| `asset_list` / `asset_inspect` / `examples_list` | Referenced assets with SHA-256; GLB manifest; example discovery |
| `edit_apply` / `edit_apply_batch` | Typed edits (below); batch is atomic, one undo step |

Format v4 edits: `addScene` / `removeScene` / `reorderScene` /
`duplicateScene` / `renameScene` / `setSceneDuration` /
`setSequenceTransition` manage the sequence; entity edits inside
a scene are wrapped in `inScene` (scene-local addressing) or
`byUid` (stable entity ID, inner index rewritten). Preview,
render and export frames are **global** sequence frames,
including transition overlaps. `selection_set` also accepts
`scene` and `uid` kinds.
| `undo` / `redo` | History navigation |
| `selection_set` / `playhead_set` | Shared human/agent context |
| `preview_frame` | Render one exact frame (image block + adapter metadata) |
| `preview_start` / `preview_cancel` | Cancellable async preview job |
| `render_frames` | Async frame-range render job + `render-manifest.json` |
| `export_mp4` | Async export job: audio mix, frames, FFmpeg, ffprobe validation |
| `job_status` / `job_cancel` / `job_events` | Progress, cooperative cancellation, event log |
| `subtitles_export` | SRT / VTT / JSON |
| `audio_mix` / `audio_analyze` | Deterministic WAV mix; peak/RMS/clipping analysis |

Async jobs return `{job_id, status: "running"}`; poll
`job_status` until `completed` / `failed` / `cancelled`. The
completed export result contains the ffprobe report, validation
failures (empty on success), adapter identity, project SHA-256
and audio stats — the manifest travels with the artifact.
Cancellation is cooperative: jobs stop at the next frame
boundary. Overwriting an existing export/subtitle/mix output
requires `confirm_overwrite: true` (approval gate).

### Edit JSON

Edits are the existing typed `Edit` contract, tagged by `type`
(camelCase), e.g.:

```json
{"type": "moveDialogue", "index": 0, "start_frame": 30}
{"type": "trimAction", "index": 3, "start_frame": 280, "duration_frames": 70}
{"type": "editDialogue", "index": 1, "text": "ক্ষমা করো", "language": "bn", "emotion": null}
```

Every edit is applied to a clone and committed only if the
result passes full project validation; a rejected edit (or any
edit in a failed batch) leaves the session untouched.

## Resources

Read-only context without tool calls:

- `rustmotion://session/state`
- `rustmotion://project/ron`
- `rustmotion://project/timeline`
- `rustmotion://project/validation`

Append `?session=<id>` for a named session
(`resources/templates/list` advertises the templates).

## Notifications

The server emits `rustmotion/state_changed`,
`rustmotion/selection_changed`, `rustmotion/job_started`,
`rustmotion/job_progress`, `rustmotion/job_completed`,
`rustmotion/job_failed` and `rustmotion/job_cancelled`
notifications with monotonic sequence numbers. Because stdio
is request/response, notifications are drained before each
response; `job_events` returns the same log on demand.

## Security model

- **Workspace root allowlist.** Every path argument is
  canonicalized (nearest existing ancestor, so symlink escapes
  are caught) and rejected with `path_outside_workspace` if it
  leaves the root.
- **Capability scopes.** `--read-only` grants inspection only;
  edits/saves need write, renders/exports need export.
- **Approval gates.** Overwriting outputs and discarding a
  dirty session require explicit confirmation arguments.
- **No shell tool.** FFmpeg is invoked by the engine with fixed
  argv templates, never from agent-supplied command strings.
- **Audit log.** Every command appends one JSON line:
  timestamp, session, command, SHA-256 of arguments, outcome
  (`ok` or `error:<code>`). The log is opened at startup; if it
  is not writable the server refuses to start (fail closed).
- **Local stdio only.** Remote HTTP/WebSocket transport is a
  later program item and will need authentication first.

## Conformance proof

`crates/rm-mcp/tests/conformance.rs` spawns the real binary in
CI and drives the full loop on llvmpipe: malformed JSON-RPC,
initialize, tools/list, unknown tool, scope escape, open
fox-dialogue, summaries, atomic batch failure, edit, preview
image block, async preview job with non-blank proof, undo/redo,
save, resources, MP4 export job with probe assertions,
overwrite approval, the other two examples in named sessions,
cancellation, audit log contents, clean EOF shutdown.
