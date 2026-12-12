# Architecture Map

## High-level flow

```text
project.ron + assets
        |
        v
   rm-core load/validate
        |
        +---- rm-character (GLB/glTF, skeleton, CPU skinning)
        +---- rm-animation (keyframe sampling)
        +---- rm-audio (decode, mix)
        +---- rm-compositor (text, layers, subtitles, transitions)
        |
        v
   rm-render (wgpu offscreen)
        |
        v
   compositor.apply (RGBA frame)
        |
        +---- PNG sequence / preview
        |
        v
   rm-encoding (FFmpeg) -> ffprobe validation -> MP4
```

The editor uses the same path through `rm-editor-bridge`, so preview intent is “preview pixels equal export pixels.”

## Boundary strengths

- `rm-core` has no renderer or GUI dependency. This keeps the schema portable and testable.
- `rm-animation` is a pure function of time/frame. No wall clock, no hidden state. This is the foundation of deterministic distributed rendering.
- `rm-render` reports the actual adapter; it does not silently substitute a different rendering path.
- `rm-encoding` treats FFmpeg as an external tool and validates the result with ffprobe.
- `rm-distributed` is manifest-driven and paranoid: plan hash, project hash, frame hashes, duplicate/missing chunk rejection.
- The Tauri shell is intentionally thin; editor logic is testable in a normal Rust process.
- The project format is versioned and backward compatible for v1/v2/v3.

## Boundary weaknesses

- `rm-core` is a 2,205-line “god model” file. Validation, camera evaluation, schema, and helpers are tightly packed. It will become hard to evolve at v4+.
- The renderer is one forward-only pipeline with a single uniform layout and a diffuse shader. Adding PBR, shadows, transparency, or post-processing will require a real render-graph design, not more branches.
- The editor bridge copies whole `Project` values for undo/redo. This is simple and safe now, but will not scale to large scenes or collaborative editing.
- `rm-cli` owns too much orchestration: render, composite, audio, encoding, distributed plan/assemble, verification, and governance resolution. It should become a thin shell over reusable service APIs.
- `App.tsx` is a 1,416-line monolith with local state. It cannot be the foundation for a serious editor or for MCP/UI parity.
- There is no command/event bus shared by CLI, editor, MCP, and automation. Every new surface risks duplicating behavior.
- The distributed pipeline is file- and subprocess-centric. It lacks a persistent job model, retries, leases, cancellation, and progress streaming.

## Data model characteristics

- Versioned RON, human-readable and agent-friendly.
- Single `Project` with objects, characters, actions, camera track, audio clips, dialogue, subtitle cues, layers, and transitions.
- Arrays are ordered and indices are used by editor edits.
- IDs are strings with uniqueness checks in some namespaces.
- Asset paths must be project-relative and traversal-safe.
- No stable UUIDs, node graph, scene container, or asset references with content hashes.

## Render path characteristics

- One frame in flight.
- One offscreen render target and one depth target per call.
- Uniform buffer and vertex/index buffers are created per draw item in the current path.
- Assets are loaded on the CPU and uploaded to GPU textures on demand.
- Compositing happens on the CPU after GPU readback.
- PNG is the interchange format to FFmpeg.

This is correct but not fast. The next performance tier needs persistent GPU resources, a frame graph, and a different handoff between renderer and encoder.

## Editor path characteristics

- Open project into `EditorSession`.
- Apply typed `Edit` values.
- Validate the entire project after each edit.
- Push the previous full project onto an undo stack.
- Invalidate assets/compositor caches.
- Preview by rendering one frame and returning base64 PNG.
- Export by rendering all frames and calling FFmpeg.

This design is easy to reason about. It is not yet a real-time editor.

## Recommended architecture direction

```text
            +------------------+
            |  rm-core model   |
            +---------+--------+
                      |
        +-------------+-------------+
        |             |             |
   rm-engine      rm-session     rm-assetdb
   (render,       (commands,     (hash, cache,
    audio,        events,        relink,
    encode)       undo, jobs)    licenses)
        |             |             |
        +------+------+------+------+
               |             |
            rm-mcp        rm-editor
          (stdio/http)    (Tauri UI)
```

The central new layer should be a **session/command bus**. CLI, editor, MCP, and future web clients should all call the same commands and receive the same events. This is the single most important structural upgrade.
