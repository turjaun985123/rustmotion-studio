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

## Wave 4: editor that humans choose

- **Typed command/event store.** Every mutation flows through a
  typed command dispatch (edit / undo / redo / select / seek /
  play …) with a session-activity log of human-readable edit
  summaries. The same `Edit` contract is what rm-session and the
  MCP server apply, so UI and agent edits share semantics.
- **Command palette** (Ctrl/Cmd+K, fuzzy) over all major actions;
  `?` opens the shortcuts overlay. Keys: space play/pause,
  arrows step, ctrl+z / ctrl+shift+z / ctrl+y, ctrl+s, M add
  marker, I/O in/out points, L loop region, [ ] prev/next marker.
- **Viewport.** Rendered-frame preview with an LRU frame cache
  (keyed by frame + profile + project revision), neighbour
  prefetch, request coalescing (stale responses dropped),
  measured fps + dropped-frame counter during play, preview
  profile selector (Preview/Standard/Film, Wave 3 profiles),
  safe-frame/guides overlay, zoom/pan/reset, and a stale badge
  when the project changed since the shown frame rendered. This
  is frame streaming through the final render path, not an
  embedded GPU viewport — preview latency on a real GPU remains
  the user's to judge on their PC.
- **Asset browser.** Type/size/SHA-256/status per asset
  (ok / missing / modified / unhashed), search + kind filter,
  import (always copies into `assets/`, collision-suffixed,
  identical content reused, hashed inventory updated), relink
  for missing/modified assets (rewrites every reference), drag
  an asset onto the timeline to place a character / audio clip /
  image layer at the drop frame, OS file drop imports in the
  Tauri app. Save-as now copies asset files to the new directory.
- **Keyframe curve editor.** Per-object Position/Rotation/Scale
  tracks as x/y/z SVG curves sampled with the same easing math
  as the engine (Linear/Step/Smoothstep/Cubic/Bezier with numeric
  handles); drag keys (commit on release), double-click adds,
  Delete removes, loop mode selectable. Edits are `setTrackKeys`
  commands — undoable and MCP-visible.
- **Markers and regions.** Project-level markers (global frames;
  they also become export chapters) and regions on the ruler;
  add at playhead, rename, delete, click to jump, loop-region
  playback.
- **Inspector completeness.** PBR material, lights (directional
  incl. shadow controls, ambient, hemisphere, point/spot
  add/remove), fog, tone mapping/grading/bloom/vignette, render
  profile, scene transitions — every Wave 2/3 model type is
  editable, validated before commit, with a structured error
  panel for rejections.
- **Reliability.** Autosave every 30 s while dirty (atomic,
  `.rustmotion-autosave.ron` beside the project) with an honest
  Saved / Autosaved HH:MM:SS / Unsaved indicator, crash-recovery
  banner on open (restore/discard), recent projects list.
- **Language.** English / বাংলা UI toggle for the main panels
  (persisted); aria labels and focus-visible states on controls.

## Wave 9: scene-graph hierarchy and node inspector

The hierarchy panel shows the selected scene's authored node
tree above the legacy objects/characters: nested indentation,
kind labels, tag/name/kind filter, active-layer readout, and
text visibility/lock toggles. Demo data includes a tagged set
group, mesh/character/camera/light nodes, a hidden node, a
locked plinth, and a prefab instance so the CI screenshot shows
the tree.

Selecting a node opens the node inspector: rename, kind payload,
local transform and pivot, evaluated world transform/position,
effective flags, independent visible/selectable/render/locked
toggles, tags, layers, active layers, parent selector, sibling
order, components with removal, metadata, duplicate-subtree, and
ungroup for group nodes. Duplicate/delete selection commands also
work for nodes. Reparenting uses the parent selector dropdown;
drag-reparent is not implemented. Prefab instances appear as
authored instance nodes, not expanded template children, in the
editor tree. Demo mode mirrors the Rust node/prefab edits
in-memory; Tauri mode sends the same typed edits to Rust for
validation. See [WORLD_MODEL.md](WORLD_MODEL.md).

## Wave 17: production cockpit

The **Cockpit** bottom tab (default) gathers the workflow
layer over the same typed command store — no UI-only mutation
path: every action dispatches a command or a validated edit.

- **Command registry everywhere.** Palette (Ctrl/Cmd+K) ranks
  favorites, then recents, then context suggestions for the
  current selection/tab; stars toggle favorites; recents are
  recorded on run and persisted. Context menus (hierarchy,
  timeline, cockpit) are generated from the same registry.
  The session exposes the full 180-command registry as the
  `command_registry` MCP tool (category, mutating, journaled,
  capability, approval class), so agents and humans share one
  command vocabulary.
- **Dockable layout model.** 18 panels across
  left/right/bottom/center zones with Edit / Animate / Review /
  Render presets, panel move controls, persistence, and
  workspace reset. Honest limit: presets switch the bottom tab
  and the zone model; side panels do not yet physically
  re-dock in the shell.
- **Undo history** list with jump-to-state (repeated
  undo/redo dispatch), **render queue** (export enqueues a
  job; Tauri progress events feed log/percent; demo jobs are
  honestly `blocked`, never fake progress), **agent activity
  feed** from store session events, and **approval prompts**:
  destructive actions request approval first; approve executes,
  reject/expire does nothing, the decision is logged.
- **Project-wide search** across scenes, objects, characters,
  nodes, dialogue, cues, actions, markers, and comments with
  ranked results (click switches scene, selects, seeks), kind
  filters, and saved smart collections. **Batch dry-run**
  summaries over the current selection (apply descriptor is
  pure; UI apply is not wired yet).
- **Health view** aggregating validation, asset status,
  simulation validation, and rig diagnostics; **structured
  error panel** with codes, hints, and copyable diagnostics.
- **Themes** dark / light / high-contrast with validated
  contrast tokens, font scaling, reduced-motion kill switch,
  and RTL layout toggle; English / বাংলা cockpit strings.
- **Shortcut cheat sheet** with rebind UI and conflict
  rejection. Honest limit: rebinds update labels and persist,
  but the built-in keyboard handler still follows its
  hardcoded map.
- **Plugin panels** are declarative descriptors validated
  against capabilities — no plugin code executes in the
  editor; the example panel is labeled as such.
- **Crash recovery completed:** the session journal now
  records viewport transforms/bookmarks and simulation
  mutations (80 journaled commands; every one of the 180
  dispatch commands is classified journaled or
  excluded-with-reason, test-enforced). RMScript hot reload
  (`script_reload`) replaces the last script batch atomically
  and restores it if the new script fails.

## Planned (marked in the UI)

- Live embedded 3D viewport — rendered-frame preview first, by
  design (see ROADMAP).
- Camera preset (orbit/dolly/follow) drag editing; static camera
  fields edit today.
- Dialogue split.
- Drag-reparent in the scene-graph tree (parent selector ships
  in Wave 9); expanded prefab-template editing in the hierarchy.
- Physical re-docking of side panels; shortcut rebinds remapping
  the live keyboard handler; batch-apply from the cockpit.

## Layout

| Path | What |
| --- | --- |
| `crates/rm-editor-bridge` | Editor backend (open/edit/save/preview/export), unit-tested |
| `editor/src-tauri` | Tauri shell, own Cargo workspace (WebKitGTK deps stay out of the headless core build) |
| `editor/src` | React + TypeScript frontend; `timeline.ts`/`edits.ts` are pure and vitest-tested |
| `editor/public/fonts` | Bundled OFL Noto Sans + Noto Sans Bengali webfonts |

Wave 18: the **Assets** bottom tab is the import wizard —
staged import plan (import/dedupe/conflict/quarantine),
interchange fidelity matrix, credits summary, and relink
suggestions (`editor/src/assets.ts` + `assetsPanel.tsx`,
vitest-tested pure logic). Execution goes through the
session `asset_import` command / Tauri import flow.

Wave 20: the **Finishing** bottom tab is the export panel —
delivery presets with aspect/size/codec/container/loudness,
range input, exact CLI export/batch commands, loudness target
list, and a caption reading-speed check (Bangla-aware)
(`editor/src/finishing.ts` + `finishingPanel.tsx`,
vitest-tested). Encoding runs through the CLI / MCP
`finish_export` job / Tauri export, not in demo mode.
