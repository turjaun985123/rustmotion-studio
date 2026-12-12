# Error codes and crash-recovery journal

Wave 6. Roadmap: **RM-0111** (validation reports with stable
codes) and **RM-0576** (structured error panels with stable
codes, suggested actions, copyable diagnostics). This document
is the human-readable half of both: every structured error the
session layer returns carries one of the stable codes below,
plus a human `message`, an optional `hint` (the smallest safe
fix), and machine-readable `details`.

The source of truth is the `ERROR_CODES` registry in
`crates/rm-session/src/error_codes.rs`. This table mirrors it
exactly — same codes, same order, same meanings, same
retryable flags — and
`crates/rm-session/tests/error_registry.rs` fails if the two
drift. When adding a code, add it to the registry and this
table in the same change. Codes are never renamed or reused;
a code that stops being emitted stays documented as retired
rather than being recycled with a new meaning.

`retryable: yes` means retrying the *same* request unchanged
may succeed once transient or session state changes (a project
is opened, a job is re-run, a disk or ffmpeg hiccup clears).
`retryable: no` means the request, the project data, or the
server configuration must change first; the error's `hint`
says what.

## Registry

| Code | Meaning | Retryable |
| --- | --- | --- |
| `approval_required` | The operation would discard unsaved changes or overwrite an existing output; retry with the confirm flag named in the hint. | no |
| `asset_error` | A referenced asset (model, image, font, audio) could not be loaded or decoded. | yes |
| `audit_log_unwritable` | The configured audit log cannot be created or opened for appending; startup fails closed. | no |
| `capability_denied` | The server was not granted the capability scope (read, write or export) this command needs. | no |
| `collab_error` | A collaboration operation failed in the editor bridge; the message carries the underlying detail. | no |
| `conflict` | The collaboration sidecar state conflicts with the request (for example a duplicate or stale review record). | yes |
| `export_failed` | Rendering to an artifact, encoding, subtitle export or audio mixing failed. | yes |
| `invalid_argument` | A command argument is missing, has the wrong type, or does not parse as the expected shape. | no |
| `io_error` | A filesystem operation failed (read, write, copy, create directory). | yes |
| `job_already_finished` | The named job already completed, failed or was cancelled, so it cannot be cancelled. | no |
| `job_cancelled` | The job was cancelled cooperatively before it finished. | yes |
| `journal_corrupt` | A crash-recovery journal line does not parse, or its sequence number is not strictly increasing; replay stops at that line. | no |
| `journal_log_unwritable` | The configured crash-recovery journal cannot be created or appended to; startup fails closed, and a mid-run append failure reports mutation_applied in details. | no |
| `journal_unreadable` | The crash-recovery journal cannot be read (missing, unreadable, or not valid UTF-8). | no |
| `no_project_open` | The session has no open project; call project_open or project_create first. | yes |
| `not_found` | The named session, job, entity, plugin or resource does not exist. | no |
| `parse_error` | A collaboration sidecar, template or plugin manifest file does not parse. | no |
| `path_outside_workspace` | The supplied path resolves outside the approved workspace root and was rejected. | no |
| `plugin_error` | A plugin failed to start, crashed, or returned an invalid result. | yes |
| `project_error` | The project file cannot be loaded, parsed, migrated or validated. | no |
| `render_failed` | A preview or render frame could not be produced (adapter, compositor or PNG encode failure). | yes |
| `render_graph_cycle` | The render graph has a cyclic or forward pass dependency. | no |
| `render_graph_draw_bound_exceeded` | A render pass encoded more draw calls than its declared bound. | no |
| `render_graph_duplicate_pass` | The render graph declares two passes with the same name. | no |
| `render_graph_duplicate_resource` | The render graph declares two resources with the same name. | no |
| `render_graph_feedback` | A render pass both reads and writes the same resource. | no |
| `render_graph_unbounded_pass` | A render pass declares no draw-call bound. | no |
| `render_graph_unknown_dependency` | A render pass depends on a pass that does not exist. | no |
| `render_graph_unknown_pass` | A draw-bound check named a pass that does not exist. | no |
| `render_graph_unknown_resource` | A render pass references a resource that does not exist. | no |
| `renderer_duplicate_post_effect` | The renderer contract lists a post effect twice. | no |
| `renderer_invalid_cascades` | Shadow cascade count is outside 1..=4. | no |
| `renderer_invalid_msaa` | MSAA sample count is not 1, 2, 4, or 8. | no |
| `renderer_invalid_resolution` | Render resolution is outside the supported range. | no |
| `renderer_unsupported_combination` | The requested renderer combination is not supported on the selected backend tier; the message names the fix. | no |
| `script_error` | An RMScript program failed to lex, parse, or run; the message carries the line/column span and source snippet. | no |
| `serialize_failed` | A response value could not be serialized to JSON or RON; this indicates a bug, not bad input. | no |
| `timeout` | A plugin or other bounded operation exceeded its time limit. | yes |
| `unknown_tool` | The command name is not part of the session command set. | no |
| `validation_failed` | The edit or value was understood but rejected by project validation or a range check; the session is unchanged. | no |
| `workspace_root_invalid` | The configured workspace root cannot be resolved to an existing directory. | no |
| `world_broken_reference` | A scene-graph reference does not resolve: unknown parent, prefab, scene, or override target. | no |
| `world_cycle` | The scene graph contains a parent cycle or a prefab dependency cycle. | no |
| `world_duplicate_uid` | Two scene-graph nodes or prefabs share a stable UID, or node names collide within a scene. | no |
| `world_invalid_transform` | A node transform is not finite, has a zero or out-of-range scale, or a matrix cannot decompose within tolerance. | no |
| `world_invalid_value` | A scene-graph value is out of range: kind payload, component, layer, tag, bounds, or picking ray. | no |
| `world_orphan` | A node parent reference points at a node that does not exist in the same scene or prefab template. | no |

Coverage notes:

- The registry covers every code `rm-session` emits: codes
  constructed in `lib.rs`/`collab.rs`, the `From<EditorError>`
  mapping (`project_error`, `validation_failed`,
  `no_project_open`, `io_error`, `render_failed`,
  `export_failed`, `asset_error`, `collab_error`,
  `script_error`), and the
  codes forwarded from `rm_collab::CollabError::code()`
  (`invalid_argument`, `not_found`, `conflict`,
  `capability_denied`, `io_error`, `parse_error`,
  `plugin_error`, `timeout`).
- Validation failures inside a project file surface as
  `project_error` (load/parse/validate) or `validation_failed`
  (a rejected edit or out-of-range value, session unchanged).
  Per-entity validation detail still travels in the validation
  report (`project_validate`), not in error codes; splitting
  RM-0111's structural/referential/semantic findings into
  their own stable sub-codes remains future work.

## Crash-recovery journal

The audit log stores only a SHA-256 of each command's
arguments, so it can prove what ran but cannot rebuild state.
The journal is the replayable counterpart, opt-in via
`SessionConfig.journal_log` (`None` by default; wiring it into
`rm-mcp` is a separate slice).

When enabled, every **successful** command on the allowlist
below is appended as one JSON line:

```json
{"seq": 2, "timestamp": 1765584000, "session_id": "default", "command": "edit_apply", "args": {"edit": {"type": "moveDialogue", "index": 0, "start_frame": 30}}}
```

`seq` strictly increases across the whole file, including
across restarts (startup scans the existing file and continues
past the maximum). `timestamp` is Unix seconds for humans;
replay order is file/`seq` order only.

> **The journal contains project content.** Arguments are
> stored verbatim — dialogue text, comment bodies, file paths.
> Treat the journal file like the project files themselves:
> same permissions, same backup and sharing rules. That is why
> it is off unless explicitly configured.

Allowlisted (journaled) commands, in documented order
(`JOURNAL_COMMANDS` in `crates/rm-session/src/journal.rs`):
`project_open`, `project_create`, `project_close`,
`project_save`, `project_save_as`, `edit_apply`,
`edit_apply_batch`, `undo`, `redo`, `selection_set`,
`playhead_set`, `comment_add`, `comment_reply`,
`comment_resolve`, `comment_reopen`, `comment_assign`,
`approval_set`, `template_instantiate`, `plugin_enable`,
`plugin_disable`.

`project_close` is journaled even though it only changes
session state: without it, replay could leave a project open
that the original session had closed, and a later edit could
land on the wrong project. Mutating commands a plugin makes
through its session-command callback are journaled
individually (journaling sits below both `dispatch` and the
plugin callback).

Never journaled: reads (`project_state`, summaries, lists,
diff, reports), preview/render/export jobs and job control,
`subtitles_export`, `audio_mix`, and `plugin_run` (it executes
code; recovery must not silently re-run plugins or regenerate
artifacts). Failed commands are never journaled.

### Recovery

`rm_session::recover_from_journal(config, journal_path)`
replays the journal in order into a fresh manager and returns
`(SessionManager, RecoveryReport { replayed, skipped, errors })`.

- Journaling is disabled during replay, so entries are never
  duplicated; replayed commands are not audit-logged, but one
  `journal_recover` audit marker records the attempt and its
  outcome. After replay, if `config.journal_log` is set,
  journaling resumes on the recovered manager with continuing
  sequence numbers. If re-enabling fails, the failure is
  reported in the report (line 0) and the recovered manager is
  returned with journaling disabled rather than losing the
  recovered state.
- Replay stops at the first failure — a corrupt line
  (`journal_corrupt`), a non-increasing `seq`, or a command
  that no longer applies — and reports it with its 1-based
  line number. Entries after the failure are counted in
  `skipped`, never applied out of order. Blank lines are
  ignored. Non-allowlisted commands found in the file are
  skipped and counted, never executed: a journal must not
  become a way to smuggle preview/export/plugin execution into
  recovery.
- `recover_from_journal` itself returns `Err` only when
  recovery cannot start: invalid config, or the journal cannot
  be read (`journal_unreadable`).
- Startup fails closed like the audit log: if the configured
  journal cannot be created/opened for append, the manager
  refuses to start (`journal_log_unwritable`) instead of
  discovering it after a mutation. A torn final line (crash
  mid-append) is terminated at startup so the next entry is
  not merged into it; recovery still stops at that line and
  reports it.
- A mid-run append failure (disk full, path removed) returns
  `journal_log_unwritable` with `details.mutation_applied:
  true`: the mutation is live in the session but will not
  survive a crash, and the command must not be blindly
  retried.

Honest limits: the entry is appended *after* the command
succeeds, so a crash between mutation and append loses that
one command — this is recovery, not a write-ahead log.
`project_create` and `template_instantiate` refuse a
non-empty destination, so replaying them where the destination
already exists stops recovery at that entry; recover into the
workspace as it was, or remove the destination first.
One writer per journal file is assumed: two managers
appending to the same journal can interleave sequence
numbers, which recovery then reports as `journal_corrupt`.
