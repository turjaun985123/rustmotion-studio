# rm-sdk: typed automation client (RM-0096)

`crates/rm-sdk` is the in-process Rust client for the
`rm-session` control plane — the same typed commands the MCP
server exposes to external agents, without hand-assembling
JSON or matching on stringly-typed command names.

Use it when a Rust program embeds RustMotion: batch
automation, pipeline tooling, tests that drive real session
commands, or an agent harness that prefers a library call to
a subprocess. Use MCP (`docs/MCP.md`) when the driver is an
external agent process, and the CLI when the driver is a
shell or CI step.

## Quick start

```rust
use std::path::PathBuf;
use std::time::Duration;
use rm_sdk::{Client, Edit, ExportOptions, SdkConfig};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Every file operation must stay inside the workspace root.
    let mut client = Client::connect(SdkConfig::new(PathBuf::from(".")))?;

    let state = client.open_project("projects/examples/fox-dialogue")?;
    println!("{}: {} frames @ {} fps",
        state.project_name, state.duration_frames, state.fps);
    assert!(client.validate()?.valid);

    // Typed edits, one undo step, atomic batches available.
    client.apply_edit(Edit::MoveDialogue { index: 0, start_frame: 30 })?;
    client.undo()?;

    // Async export job, polled to completion.
    let job = client.export_mp4(
        ExportOptions::new("output/fox-dialogue.mp4"))?;
    let done = client.wait_job(&job.job_id, Duration::from_secs(600))?;
    println!("export result: {:?}", done.result);
    Ok(())
}
```

## Surface

- **Lifecycle**: `open_project`, `create_project`,
  `close_project`, `project_state`, `validate`, `save`
  (atomic, read-back verified by the session), `save_as`.
- **Inspection**: `scene_summary`, `timeline_summary`,
  `asset_list`, `examples_list` — typed response structs,
  not `serde_json::Value` spelunking.
- **Editing**: `apply_edit` / `apply_batch` over the typed
  `Edit` contract (re-exported from `rm-editor-bridge`),
  `undo` / `redo`, `set_selection`, `set_playhead`.
- **Render/export helpers**: `preview_frame` (synchronous
  PNG + adapter identity), `render_frames` and `export_mp4`
  (async jobs returning `JobRef`), `job_status`,
  `job_cancel`, `wait_job` (polls to completion; failure and
  cancellation are typed `SdkError::JobFailed` carrying the
  session error code), `subtitles_export`, `audio_mix`.
- **Typed commands**: every method is a thin wrapper over a
  `Command` enum variant (`Command::OpenProject { .. }`,
  `Command::ExportMp4 { .. }`, ...). Constructing commands
  directly is useful for logging or approving an automation
  plan before executing it; `Command::name()` is the
  session/MCP command name.
- **Escape hatch**: `dispatch(command, args)` reaches any
  session command the typed surface does not wrap yet,
  through the same capability gate and audit log.

## Safety model (inherited, not re-implemented)

- **Workspace root**: paths are resolved inside the
  configured root; escapes are rejected with
  `path_outside_workspace`.
- **Capabilities**: `SdkConfig::new` grants read/write/export;
  `SdkConfig::read_only` denies edits, saves, and exports at
  the session gate (`SdkError::is_capability_denied()`).
- **Approval gates**: overwriting an existing export or
  discarding unsaved changes requires explicit confirmation
  flags; otherwise the session returns `approval_required`.
- **Audit/journal**: `with_audit_log` enables the append-only
  JSON-lines audit log (command + argument SHA-256 + outcome).
- **Errors**: `SdkError::code()` is the stable
  machine-readable code (`docs/ERROR_CODES.md`); match on
  codes, not message prose.

## Limits

- One `Client` drives one named session in-process; it is
  not a network client. For multi-process or remote control
  use the MCP server.
- Render/export jobs run on session worker threads; the SDK
  polls rather than streaming progress callbacks.
  `take_notifications()` drains the same event stream the
  MCP transport forwards.
- Preview/render adapter identity is reported, not chosen:
  `with_force_fallback_adapter(true)` forces the software
  adapter (CI proof mode); real-GPU behaviour remains the
  host machine's verdict.
