# Plugins

Wave 5. Implementation: `crates/rm-collab/src/plugins.rs`,
example in `plugins/subtitle-lint/`.

A plugin is a directory with `plugin.json`:

```json
{
  "id": "subtitle-lint",
  "name": "Subtitle Lint",
  "version": "0.1.0",
  "api_version": 1,
  "capabilities": ["read"],
  "entry": ["python3", "subtitle_lint.py"],
  "description": "Reports cues that are too long or too fast."
}
```

`entry` is a command array spawned directly (no shell) with
the plugin directory as working directory. Manifests with a
different `api_version` are listed with a warning and refused
at run time. Broken manifests land in a `warnings` list; one
bad plugin never hides the rest.

## Discovery and registry

Roots, in priority order (first root wins on duplicate ids, so
project plugins shadow shared ones):

1. `<project>/plugins/`
2. workspace `plugins/` (session/MCP/CLI default), or
   `$RUSTMOTION_PLUGINS_DIR` / `./plugins` in the editor.

Enable/disable state persists in a registry JSON file
(`<workspace>/.rustmotion/plugin-registry.json` for
session/CLI, `<project>/.rustmotion/plugin-registry.json` in
the editor; CLI `--registry` overrides). Plugins are enabled
by default; the registry records disabled ids. A disabled
plugin is refused before spawn.

```sh
rustmotion plugin list [--project <dir>]
rustmotion plugin run subtitle-lint --project <dir> \
  --args-json '{"try_write": true}'
rustmotion plugin enable|disable <id>
```

Session/MCP: `plugins_list`, `plugin_enable`,
`plugin_disable`, `plugin_run`. Editor bridge: `plugins_list`,
`plugin_run {pluginId, args, timeoutSeconds?}`.

Running a plugin executes code, so the session server itself
must hold the `write` capability scope even for a read-only
plugin; a read-only server denies `plugin_run` outright.

## Protocol

Newline-delimited JSON-RPC over the child's stdio. The host
sends one request:

```json
{"jsonrpc":"2.0","id":1,"method":"run",
 "params":{"project_dir":"…","args":{…}}}
```

While running, the plugin may call back:

```json
{"jsonrpc":"2.0","id":2,"method":"session_command",
 "params":{"command":"subtitles_list","args":{}}}
```

The host answers `{"id":2,"result":…}` or
`{"id":2,"error":{"code":…,"message":…}}`. The plugin
finishes by answering request `1` with a result or error.
Stdout lines are capped at 1 MiB; stderr is drained (capped)
and its tail attached to host errors. A timeout (default
30 s) kills the process; a plugin that lingers after
answering is killed after a 2 s grace period.

## Capability gate

Every `session_command` is checked against the plugin's
declared capabilities **before** it reaches the session:

| capability | commands |
| --- | --- |
| `read` | `state`/`project_state`, `validate`/`project_validate`, `scene_summary`, `timeline_summary`, `asset_list`, `subtitles_list`, `comments_list`, `review_report`, `approvals_list`, `diff`/`project_diff`, `templates_list`, `template_validate`, `plugins_list`, `job_status`, `audio_analyze` |
| `write` | `edit`/`edit_apply`, `edit_apply_batch`, `undo`, `redo`, `comment_add`, `comment_reply`, `comment_resolve`, `comment_reopen`, `comment_assign`, `approval_set`, `project_save`, `project_save_as`, `template_instantiate` |
| `export` | `export`/`export_mp4`, `render`/`render_frames`, `preview_frame`, `preview_start`, `subtitles_export`, `audio_mix` |

Anything else — including `plugin_run` itself (no nested
plugins) and `project_open` (no switching projects) — is
denied. A denial answers a structured `capability_denied`
error to the plugin (which may then finish normally; a denial
is not a host failure), is recorded in the run outcome's
`denied_calls`, and is audit-logged as it happens
(`plugin:<id>:session_command`, outcome
`error:capability_denied`) in the shared JSON-lines audit log.
Allowed callbacks and the run itself are audit-logged by the
session dispatch. Plugins act on the caller's session only; a
`session_id` in plugin args is overridden, never honoured.

In the editor bridge, callbacks dispatch to the open editor
session directly. Commands with no bridge equivalent
(`render_frames`, `subtitles_export`, `audio_mix`,
`job_status`, …) answer `unsupported_in_editor_bridge`; run
those plugins through the session/MCP host.

## Isolation honesty

This is a subprocess plus a capability gate on the **session
API**, not an OS sandbox. A plugin runs with the user's full
filesystem and network access if it chooses to ignore the
protocol. The gate protects the project model from undeclared
writes through RustMotion and leaves an audit trail; it does
not make untrusted code safe. Only run plugins you trust, and
treat the capability list as a contract, not a jail.

## Example: subtitle-lint

`plugins/subtitle-lint/` declares only `read`, fetches cues
via `subtitles_list`, and reports cues over 42 chars, over
20 chars/sec, or under 0.8 s on screen (thresholds overridable
via plugin args `max_chars`, `max_chars_per_second`). Passing
`{"try_write": true}` makes it attempt a `comment_add` so
tests and CI can prove the denial path end to end.
