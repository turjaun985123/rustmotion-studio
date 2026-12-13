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
- `rm-mcp` — the transport: JSON-RPC 2.0 over stdio
  (newline-delimited, default) or streamable HTTP (`--http`,
  Wave 6), MCP `initialize` / `tools/list` / `tools/call` /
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
| `--http IP:PORT` | Serve streamable-HTTP MCP instead of stdio (see below) |
| `--token-env VAR` | Bearer token for `--http`, read from environment variable `VAR` |
| `--token-file PATH` | Bearer token for `--http`, read from a file (trimmed) |
| `--allow-remote` | Permit a non-loopback `--http` bind (plaintext; see below) |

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

## Streamable-HTTP transport

For MCP hosts that connect over HTTP instead of spawning a
process:

```sh
export RUSTMOTION_MCP_TOKEN="$(head -c 32 /dev/urandom | base64)"
rustmotion-mcp --workspace-root /path/to/workspace \
  --http 127.0.0.1:8765 --token-env RUSTMOTION_MCP_TOKEN
# equivalently: rustmotion mcp --workspace-root ... --http ...
```

Endpoints:

| Request | Behaviour |
| --- | --- |
| `POST /mcp` | One JSON-RPC message. Requests → `200 application/json`; notifications (no `id`) → `202` empty. Server notifications drained before a response travel with it as a JSON array, response last |
| `DELETE /mcp` | Terminate the session in `Mcp-Session-Id` → `204` (unknown id → `404`) |
| `GET /healthz` | Auth-free liveness only: `{"status":"ok"}`, no session/workspace data |
| `GET /mcp` | `405` — there is no server-push SSE stream (below) |
| anything else | `404`; wrong method on a known path `405` |

**Auth.** `/mcp` requires `Authorization: Bearer <token>`
(`401` + `WWW-Authenticate: Bearer` otherwise). The token
comes from `--token-env VAR` or `--token-file PATH`
(exactly one; minimum 16 characters, no whitespace), is
compared in constant time, and is never logged or echoed.
No token configured → the server refuses to start (fail
closed). Token flags without `--http` are also refused:
stdio is not authenticated and must not look it.

**Sessions.** `initialize` without a session header creates
an isolated session (its own session manager and state;
same workspace root, shared audit-log path) and returns a
random `Mcp-Session-Id` response header. Send it on every
later request: missing → `400`, unknown/terminated → `404`.
At most 16 concurrent sessions (`503` beyond); sessions
idle for 30 minutes are reaped. Named `session_id` tool
arguments still work inside each HTTP session.

**Bind + TLS.** Loopback only by default; a non-loopback
`--http` address needs the explicit `--allow-remote` flag
and prints a warning. The transport is plain HTTP/1.1 —
**TLS is a reverse proxy's responsibility** (terminate TLS
there, forward to the loopback port, keep the bearer token
on). A foreign browser `Origin` header is refused (`403`,
DNS-rebinding guard).

**Limits.** Request body ≤ 1 MiB (`413`), header block
≤ 16 KiB (`431`), `Content-Type: application/json` required
(`415`), unsupported `MCP-Protocol-Version` refused (`400`),
per-session rate limit 600 requests/minute (`429` +
`Retry-After`), 30 s read timeout, one request per
connection (`Connection: close`, no chunked encoding).

**Honest limits.** No SSE server-push stream: job progress
and state-change notifications are returned with the next
response (or via `job_events`), never pushed. No OAuth —
one static bearer token for the whole server; rotate it by
restarting. No keep-alive. Sessions do not survive a
restart.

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
`scene`, `uid`, and Wave 9 `node` kinds (node selection is
session-scoped, not persisted project truth). Scene-graph
semantics and honest limits are in
[WORLD_MODEL.md](WORLD_MODEL.md).
| `script_run` | Run RMScript source (deterministic, capability-scoped, no filesystem access); scene builtins collect typed edits applied atomically as one undo step; `dry_run` collects only; read-only servers may run query-only scripts. See [RMSCRIPT.md](RMSCRIPT.md) |
| `script_reload` | Hot-reload RMScript: atomically replace the last script batch (undo + re-run + apply as one undo step); a failing script restores the previous batch; a project touched since the batch returns a `conflict` unless `reset: true`. Journaled |
| `command_registry` | The shared 180-command registry: name, category, mutating, journaled, capability, approval class (destructive / expensive / final-delivery), confirm argument. Optional `category` / `mutating_only` filters |
| `undo` / `redo` | History navigation |
| `selection_set` / `playhead_set` | Shared human/agent context |
| `preview_frame` | Render one exact frame (image block + adapter metadata) |
| `preview_start` / `preview_cancel` | Cancellable async preview job |
| `render_frames` | Async frame-range render job + `render-manifest.json` |
| `export_mp4` | Async export job: audio mix, frames, FFmpeg, ffprobe validation |
| `job_status` / `job_cancel` / `job_events` | Progress, cooperative cancellation, event log |
| `subtitles_export` | SRT / VTT / JSON |
| `audio_mix` / `audio_analyze` | Deterministic WAV mix; peak/RMS/clipping analysis |
| `node_create` / `node_delete` / `node_duplicate` / `node_move` / `node_reparent` | Scene-graph node mutations by UID/name; optional `scene` index; delete can cascade or reparent children; cycles return `world_cycle` |
| `node_group` / `node_ungroup` / `node_tag` / `node_set_flags` / `node_set_layers` / `node_set_metadata` / `node_rename` | Grouping, tags, independent visible/selectable/locked/render flags, layers, metadata, rename |
| `node_component_set` / `node_component_remove` | Typed renderable/animatable/physics/audio/script components |
| `prefab_create` / `prefab_delete` / `prefab_instantiate` / `scene_ref_create` / `active_layers_set` | Project-global prefabs, instances with overrides, scene-reference nodes, active render layers |
| `scene_nodes` / `node_query` / `node_get` | Evaluated scene graph and queries by tag/kind/name/layer/parent/subtree/proximity |
| `node_world_transform` / `node_bounds` / `node_pick` | Local/world transforms and matrices, AABB/sphere bounds, bounds ray picking with stable UIDs/distance/point/normal |
| `scene_stats` / `scene_snapshot` / `node_debug` | Authored/evaluated counts and estimates, deterministic snapshot hash, debug bounds/light/camera data |
| `prefab_list` / `prefab_diagnostics` | Prefab definitions plus unused/undeclared-dependency diagnostics |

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
notifications with monotonic sequence numbers. Because both
transports are request/response (no SSE push stream),
notifications are drained before each response — over HTTP
they arrive as a JSON array with the response last;
`job_events` returns the same log on demand.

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
- **HTTP is authenticated, loopback-first.** The
  streamable-HTTP transport requires a bearer token, binds
  loopback unless `--allow-remote` is explicit, caps
  sessions/body/rate, and leaves TLS to a reverse proxy.
  Stdio remains unauthenticated local IPC — whoever can
  spawn the binary already has the workspace.

## Conformance proof

`crates/rm-mcp/tests/conformance.rs` spawns the real binary in
CI and drives the full loop on llvmpipe: malformed JSON-RPC,
initialize, tools/list, unknown tool, scope escape, open
fox-dialogue, summaries, atomic batch failure, edit, preview
image block, async preview job with non-blank proof, undo/redo,
save, resources, MP4 export job with probe assertions,
overwrite approval, the other two examples in named sessions,
cancellation, audit log contents, clean EOF shutdown.
`crates/rm-mcp/tests/http_conformance.rs` does the same for
the HTTP transport with raw `TcpStream` requests: health
probe, 401 without/with wrong token, session creation,
tools/list, examples_list + project_open, scope escape,
session isolation, unknown session `404`, DELETE then `404`,
oversized body `413`, wrong content type `415`, and
fail-closed startup (no token, short token, non-loopback
bind).

Wave 13 adds rig tools mirroring the session commands:
`rig_state`, `rig_inspect`, `rig_validate`, `rig_set`,
`rig_delete`, `rig_template`, `rig_pose_set`, `rig_ik_set`,
`rig_evaluate`, `rig_retarget`, `rig_build`, `rig_auto`,
`rig_export`, `rig_import`, `rig_diff`, `rig_weights`.
Mutations are typed, journaled bridge edits. See
[RIGGING.md](RIGGING.md).

Wave 15 adds simulation tools mirroring the session commands:
`sim_state`, `sim_inspect`, `sim_validate`, `sim_evaluate`,
`sim_set`, `sim_body_set`, `sim_body_delete`, `sim_joint_set`,
`sim_emitter_set`, `sim_bake`, `sim_replay`, `sim_metrics`,
`sim_explain`, `sim_ground`, `sim_export`, `sim_import`,
`sim_health`. Evaluation is deterministic and frame-exact;
mutations are typed bridge edits. See
[SIMULATION.md](SIMULATION.md).

Wave 18 asset tools: `asset_probe`, `asset_matrix`,
`asset_import_plan`, `asset_import`, `asset_relink`,
`asset_replace` (confirm_replace), `asset_deps`,
`asset_credits`, `asset_preflight`, `asset_usage`,
`asset_export_scene`, `asset_import_scene`, `asset_pack`,
`asset_unpack` (confirm_unpack). Registry-classified with
capability + approval classes. See [ASSETS.md](ASSETS.md).

Wave 20 finishing tools: `finish_profiles`, `finish_caption_qa`,
`finish_audio_qa`, `finish_preflight`, `finish_plan`,
`finish_verify`, `finish_export` (job; preset + range/scene/shot
+ camera, confirm_overwrite). Registry 197 → 204 commands, 82
journaled. See [FINISHING.md](FINISHING.md).
