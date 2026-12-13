# Editor viewport & direct manipulation (Wave 16)

The viewport is a **frame-streaming preview with a manipulation
overlay** — it is not an embedded GPU viewport, and this document
does not claim otherwise. Rendered frames come from the same
rm-render + rm-compositor path as export (preview pixels ==
export pixels); the overlay (node boxes, gizmos, grid, marquee,
measurement, HUD) is projected with the viewport camera math in
`editor/src/viewport.ts`, and every manipulation that changes the
project goes through the typed Edit contract (validated,
undoable, audited) or the session `viewport_*` commands. The
viewport never forks the scene model: it consumes session/editor
state and emits edits.

## Coordinate conventions

Right-handed, Y-up, metres-ish world units (see
`docs/WORLD_MODEL.md`). The viewport camera orbits a target:
`yaw`/`pitch` in degrees, `distance` in world units, vertical
`fov`. NDC x/y are in [-1, 1] with y up; pointer mapping accounts
for devicePixelRatio so picking is high-DPI correct.

## Camera

Orbit (drag), pan (shift-drag / two-finger), zoom (wheel),
dolly, and zoom-to-cursor keep the world point under the cursor
stable. Perspective and orthographic projections switch with a
smooth blend. Presets: perspective, front, side, top.
Frame-selected / frame-all fit world bounds; bookmarks store
named cameras (optionally per shot) and restore them exactly.
Pivot modes: median of selection, active object, world origin,
3D cursor.

## Gizmos and transforms

Translate / rotate / scale gizmos with axis and plane handles in
world, local, or parent space. Dragging computes deltas from
ray–handle intersection (unit-tested math); snapping covers grid,
angle, ground plane, surface placement, and frame steps. Numeric
entry and copy/paste of transform values are exact. Multi-object
transforms pivot correctly, locked nodes are rejected, and the
whole gesture is one undo step through session commands
(`viewport_transform`) or bridge edits in the editor.

## Selection

Click picking returns stable node UIDs (ray from the viewport
camera through session picking), shift-click toggles, marquee
selects by projected bounds, and filtered selection narrows by
kind/tag/layer. Isolate / hide / show / lock / solo are pure
visibility operations; selection highlighting uses an outline
that stays readable over transparency and occlusion (occluded
alpha). Agent-presence indicators flash entities an MCP agent
just edited.

## Modes, overlays, helpers

Wireframe / shaded / material / rendered modes and debug views
(normals, UV, tangent, material channels, bone/IK/skin-weight,
collider/contact/constraint/particle, light/shadow/probe, depth,
alpha, object-ID, motion) map to the Wave 11 pass outputs.
Safe-area and aspect overlays (16:9, 9:16, 1:1, 4:5), grid,
origin, axes, and measurement (distance, angle, bounds) helpers
are overlay geometry, tested as pure functions. Preview-quality
presets (blocking / animation / lighting / final) trade profile
and overlays; snapshots carry metadata and A/B comparison splits
against a reference. Region-of-interest preview crops rendering
to a clamped rect. Unsupported renderer features produce a typed
error state with a fallback mode — never a blank viewport.

## State and persistence

Viewport state (camera, mode, overlays, pivot, gizmo, snap,
quality, bookmarks, layout) persists in a sidecar
`.rustmotion-viewport.json` beside the project — never inside
project RON data. Session commands: `viewport_state`,
`viewport_bookmark`, `viewport_frame`, `viewport_pick`,
`viewport_marquee`, `viewport_transform`, `viewport_measure`,
`viewport_stats`, `viewport_placement`, `viewport_snapshot`,
`viewport_agent_presence`, `viewport_invariants` (mirrored as MCP
tools). Invariants and performance budgets are constants in both
the Rust session module and `editor/src/viewport.ts`.

## First-run tour

1. Orbit with drag; scroll to zoom; shift-drag to pan.
2. Click a node — its stable UID is selected everywhere.
3. Press W/E/R for translate/rotate/scale; drag an axis handle.
4. Toggle snap; type exact values in the numeric fields.
5. Frame selected (F), save a bookmark, isolate the selection.
6. Switch to a debug view to inspect bones, colliders, passes.

## Honest limits

Preview latency is frame-streaming latency; manipulation is
overlay-accurate, not a live GPU scene. Real-display Tauri
interaction and Vega 7 real-GPU rendering remain the user's
verdict on their PC. Pen/touch support is gesture classification
(pinch zoom, two-finger pan, pressure) without degrading desktop
precision.
