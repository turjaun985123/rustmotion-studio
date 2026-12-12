# Visual editor (Phase 4)

The editor is a Tauri 2 + React desktop app over
`crates/rm-editor-bridge`, a pure-Rust editor backend with no GUI
dependency. The bridge owns everything: open a project into an
editable model, apply typed edits with undo/redo, save atomically
back to RON, render preview frames through the same
rm-render + rm-compositor path as the CLI (preview pixels ==
export pixels), inspect GLB assets, and export MP4 with progress.
The Tauri shell (`editor/src-tauri`) is thin command wrappers; the
React frontend (`editor/src`) talks to it through `invoke()`.

## Run it

Prerequisites (Linux): Rust (pinned toolchain), Node 24, FFmpeg
(for export), a Vulkan driver (real GPU or Mesa lavapipe), and the
Tauri system libraries:

```sh
sudo apt install libwebkit2gtk-4.1-dev libgtk-3-dev \
  libayatana-appindicator3-dev librsvg2-dev libxdo-dev libssl-dev
```

```sh
cd editor
npm ci
npm run tauri dev      # desktop app with hot-reload frontend
npm run tauri build    # packaged app (.deb / AppImage on Linux)
```

In the app, type a project directory path (for example
`projects/examples/fox-dialogue`, relative to where you launched
it, or an absolute path) and press **Open**. **New** creates a
scaffold project at the typed path. Save writes `project.ron`
atomically (temp file + rename).

## Demo mode (browser)

`npm run dev` in a plain browser runs the same UI with bundled
fox-dialogue data, clearly labeled DEMO MODE. Timeline dragging,
trimming, split/duplicate/delete, inspector edits, and undo/redo
all work in-memory through a TypeScript mirror of the bridge edit
operations. Open/save-to-RON, real preview rendering, and MP4
export need the Tauri app; demo Save downloads the project as
JSON instead. The demo viewport is a labeled schematic — the
Tauri viewport shows real rendered frames.

CI builds the demo bundle and screenshots it headlessly on every
push, so layout regressions are caught without a display.

## What is real

- Open/create/save/save-as projects (RON, atomic write,
  roundtrip-tested in the bridge).
- Timeline: character actions, camera, audio, dialogue/subtitle
  cues, overlay layers, transitions. Drag to move, drag edges to
  trim, snapping (playhead / clip edges / 1-second grid, toggle),
  zoom, ruler scrub, track lock/hide, split at playhead
  (action/audio/layer), duplicate, delete.
- Inspector: action clip/speed/blend/loop, dialogue text
  (Bangla included, bundled Noto Sans Bengali webfont) and timing,
  audio gain/fades, layer opacity/position, object/character
  transform + material color, camera position/look-at/fov,
  subtitle style, project settings. Every edit is validated by
  `Project::validate` in Rust before it commits; invalid edits
  (for example overlapping actions beyond their blend) are
  rejected with the validator's message and leave the model
  untouched.
- Undo/redo (history in Rust), keyboard: space play/pause,
  arrows step frames, ctrl+z / ctrl+shift+z / ctrl+y, ctrl+s.
- Preview: rendered frame at the playhead, adapter name shown.
  Play steps the playhead and re-renders in Tauri mode.
- Export MP4 with stage/frame progress events, ffprobe-validated
  before success is reported.
- Asset inspect for GLB files (joints, clips, meshes) in the
  sidebar.

## Multi-scene projects (format v4)

The Scenes panel lists the sequence with each scene's duration
and global start frame; add / duplicate / delete / reorder act
on the sequence, and the scene inspector renames and resizes.
The timeline shows scene name bands, boundary markers and
hatched transition-overlap shading; clips sit at global frames
and drag/trim clamp inside their scene. Hierarchy, inspector
and tracks show the selected scene; the viewport renders the
playhead's global frame (including cross-scene blends). Entity
edits are addressed by stable uid where available, otherwise
scene-locally. Undo/redo cover scene edits like any other edit.

## Planned (marked in the UI)

- Live embedded 3D viewport — Phase 4 is rendered-frame preview
  first, by design (see ROADMAP). Preview latency on a real GPU
  is the user's to judge on their PC.
- Camera preset (orbit/dolly/follow) drag editing; static camera
  fields edit today.
- Dialogue split; physics/particles.
- Save-as does not copy asset files to the new directory yet —
  the validation report flags missing assets there.

## Layout

| Path | What |
| --- | --- |
| `crates/rm-editor-bridge` | Editor backend (open/edit/save/preview/export), unit-tested |
| `editor/src-tauri` | Tauri shell, own Cargo workspace (WebKitGTK deps stay out of the headless core build) |
| `editor/src` | React + TypeScript frontend; `timeline.ts`/`edits.ts` are pure and vitest-tested |
| `editor/public/fonts` | Bundled OFL Noto Sans + Noto Sans Bengali webfonts |
