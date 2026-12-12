# World model and 3D scene graph

Wave 9 adds a first-class scene graph beside the legacy
object/character lists. It is additive: a v1–v4 project without
node fields loads, serializes, and renders as before. Node,
prefab, and active-layer fields require format v4 when present.

The showcase is
`projects/examples/scene-graph-showcase/project.ron`. Inspect it
without rendering:

```bash
rustmotion validate projects/examples/scene-graph-showcase
rustmotion world projects/examples/scene-graph-showcase --stats
rustmotion world projects/examples/scene-graph-showcase \
  --tag hero --pick=-1.55,1.47,6,0,0,-1
rustmotion world projects/examples/scene-graph-showcase \
  --scene 1 --frame 30 --stats
```

## Coordinate conventions

- **Handedness:** right-handed.
- **Up axis:** `+Y`.
- **Forward:** cameras look along local `-Z`; a camera node's
  world position plus its `look_at` point (or local `-Z` when no
  look-at is authored) defines the view direction.
- **Units:** one world unit is the authoring unit used by legacy
  transforms. RustMotion does not impose metres/centimetres;
  imported character assets keep their authored scale (the Fox
  examples use `0.01`).
- **Rotation:** Euler degrees in `rotation_euler_deg`.
- **Matrix layout:** column-major 4×4, matching rm-render and
  WGSL `mat4x4<f32>`.
- **Transform order:** local matrix is
  `T(position) * Rz * Ry * Rx * S(scale)`. Euler X is applied
  first, then Y, then Z. With a pivot, the local matrix is
  `T(position) * Rz * Ry * Rx * S(scale) * T(-pivot)`, so the
  pivot point lands on `position`.
- **World matrix:** parent world matrix multiplied by local
  matrix, evaluated depth-first. `multiply(a, b)` applies `b`
  first.
- **View matrix:** right-handed look-at view matrix. Projection
  uses wgpu clip space (`z` in `[0, 1]`).

## Where nodes live

```text
Project
├── scenes[]                 (multi-scene v4)
│   ├── objects[]            legacy primitives
│   ├── characters[]         legacy character placements
│   ├── nodes[]              authored scene graph for this scene
│   └── active_layers[]      render-layer filter for this scene
├── nodes[]                  single-scene v4 form
├── active_layers[]          single-scene v4 form
└── prefabs[]                project-global prefab definitions
    └── nodes[]              template scene graph
```

In a multi-scene project, top-level `nodes` and `active_layers`
must be empty; each scene owns its graph. Prefabs are always
project-global. Legacy objects/characters/groups keep their
existing render path and ordering; node draw items are appended
after them, so projects without nodes keep golden output.

## Node identity and ordering

Every authored node has:

- `uid`: stable identity. Missing UIDs are assigned
  deterministically by `ensure_uids`; expanded prefab nodes use
  `instance_uid/template_uid` evaluation UIDs.
- `name`: unique within its scene (or prefab template). Parent
  references may use a UID or the unique name on load; save
  normalizes parent references to UIDs.
- `parent`: parent UID/name or `None` for a root.
- `order`: sibling order key. Siblings sort by
  `(order, name, uid)`; file order is not semantic.
- `transform` and `pivot`: local TRS plus pivot.
- independent flags: `visible`, `selectable`, `locked`, and
  `render_enabled`.
- `layers`: free-form scene-layer strings. Conventional prefixes
  are `render:`, `select:`, `interact:`, and `editor:`.
- `tags`: queryable production tags.
- `metadata`: string-to-string map for automation.
- `components`: typed behavior components, at most one per kind.
- `local_bounds`: optional authored AABB; otherwise bounds are
  computed from the node kind.

Evaluation is deterministic DFS pre-order with an explicit stack
(no recursion-depth failure for deep authored hierarchies).
Effective visibility/render/selectable state is inherited from
ancestors; effective locked state is true when the node or any
ancestor is locked. The authored flags remain independent and
are preserved in the project file.

Selection is session/editor state, not project truth. The session
selection kind `node` stores a node UID/name for the open session;
it is not serialized into `project.ron`.

## Node kinds

| Kind | Payload | Current runtime |
| --- | --- | --- |
| `Group` | none | hierarchy, bounds union, flags/layers |
| `Mesh` | geometry, material, optional skin, morph weights | renders primitive geometry/material; skin/morph are validated data, not rendered deformation |
| `Camera` | fov, near, far, exposure, active, look-at, shot | active camera drives base render camera; camera track can override; exposure is stored/validated but does not yet drive grading |
| `Light` | directional/point/spot/area/ambient, color, intensity, range, direction, cones, shadow flag, area size | merges into effective lights; area is approximated as point; renderer caps apply |
| `Rig` | skeleton asset, character link, IK targets | validated/queryable link data; no rig solver |
| `Character` | GLB/glTF asset, optional clip | renders asset, clip looped from frame 0 or rest pose |
| `Particle` | seed, count, lifetime, spread | deterministic position helper and bounds; no particle render pass |
| `Audio` | clip, gain, spatial flag, range | validated/queryable spatial cue data; not mixed |
| `Overlay` | optional overlay layer id | anchor/link data; overlay rendering remains legacy layers |
| `Text` | text, font size, color | bounds/query data; no 3D text render |
| `Sprite` | asset, billboard flag | bounds/query data; no textured billboard render |
| `Curve` | points, closed flag | length/sample helpers; no camera-rail playback or curve render |
| `Environment` | sky color, fog density, wind | validated/queryable context; does not drive sky/fog/wind rendering |
| `Terrain` | size, material | renders a material plane with the authored footprint; no heightfield or foot contact |
| `Physics` | body kind, mass, collider | validated placeholder; no simulation, joints, or ownership runtime |
| `SceneRef` | target scene id/UID, time offset frames | validated/queryable reference with transform/time rules; referenced scene is not flattened or rendered through the node |
| `PrefabInstance` | prefab id/UID, overrides | expands template nodes during evaluation/render/query/pick |

Kind names in session/MCP/RMScript/CLI queries are snake_case:
`group`, `mesh`, `camera`, `light`, `rig`, `character`,
`particle`, `audio`, `overlay`, `text`, `sprite`, `curve`,
`environment`, `terrain`, `physics`, `scene_ref`, and
`prefab_instance`.

## Components

Components are typed and validated; unknown component kinds are
rejected by serde, duplicates by validation.

| Component | Meaning |
| --- | --- |
| `Renderable { geometry, material }` | renders a primitive on a non-mesh node |
| `Animatable { clip, speed }` | animation binding data; node transform tracks are the current motion path |
| `Physics { body, mass, collider, friction, restitution }` | validated physics placeholder |
| `Audio { clip, gain_db, spatial, range }` | spatial audio cue data |
| `Script { script, entry }` | RMScript path or inline script name; validated reference, not a per-node runtime lifecycle yet |

Animation tracks may target an authored node by name when no
legacy object matches. Track values replace the node's local
position/rotation/scale component for evaluation/rendering.
Name-keyed track overrides do not leak into every prefab
expansion sharing a template name.

## Layers and render filtering

`active_layers` is the scene's render-layer filter:

- empty `active_layers`: every renderable node may render;
- node with no layers: always eligible;
- node with layers: eligible only when at least one layer is in
  `active_layers`;
- hidden or render-disabled effective state always skips draw.

The same layer strings are available to queries and editor
organization. Selection/interaction layer conventions are data
and query surfaces today; there is no separate interaction
runtime.

## Prefabs

A prefab definition has a stable UID, unique `id`, display name,
template `nodes`, declared `dependencies`, and description.
Dependencies may name other prefabs or asset paths. Validation
rejects duplicate prefab ids/UIDs, empty templates, broken
dependencies, and dependency cycles, including cycles formed by
nested prefab instances.

A prefab instance expands as children of the instance node.
Nested prefab instances expand recursively up to the prefab depth
limit. Authored children of an instance are evaluated after the
template expansion. Overrides address template nodes by name or
UID and may replace:

- local transform;
- visibility;
- render-enabled state;
- mesh/renderable base color;
- added tags.

`prefab_diagnostics` reports unused prefabs, implicit nested
prefab dependencies that were not declared, template asset
dependencies that were not declared, and an instance/definition
summary. Deleting a prefab is refused while instances remain in
any scene or another prefab.

## Scene references

A `SceneRef` node names a target scene by id or UID and carries
its own node transform plus `time_offset_frames`. Rules:

- the target must exist in a multi-scene project;
- in a single-scene project only the self-reference `scene-1`
  is accepted;
- the reference is not flattened into the containing scene;
- the referenced scene keeps its own timeline, camera, lights,
  and node graph;
- transform/time-offset values are queryable override data for
  preview/agent tooling.

The current renderer does not composite the referenced scene
through the node. That is a stated partial, not silent behavior.

## Bounds, picking, and spatial queries

Each evaluated node has local bounds, world AABB, and a world
bounding sphere. Group, prefab-instance, and scene-reference
bounds union their evaluated children. Bounds are recomputed on
every evaluation; there is no bounds cache to invalidate, so
edits and animation tracks are reflected immediately. Deformation
bounds are not simulated.

Picking is bounds picking:

- ray versus world AABB/sphere;
- nearest hit plus all hits, sorted by distance;
- stable evaluated UID, authored source UID, template UID for
  prefab expansions, name, kind, distance, point, and normal;
- selectable-only and include-hidden options;
- group, prefab-instance, and scene-reference containers are
  excluded so their union bounds do not shadow child hits
  (select containers through the tree or queries);
- mesh-triangle picking is not implemented.

Queries support tag, kind, name substring, layer, parent,
subtree, proximity radius, visible-only, and renderable-only.
The uniform-grid spatial index supports exact AABB queries,
radius queries, and ray-candidate traversal; tests compare it
against brute force.

Scene statistics report authored nodes, evaluated/expanded node
count, roots, max depth, matrix composes, bounds computed,
visible/renderable counts, draw-call and triangle estimates, and
by-kind counts. These are performance counters/estimates, not
GPU timing, bone counts, or memory accounting.

Debug visualization data includes node bounds/origins, light
gizmos, and camera frustum corners. It is data for editor/agent
surfaces; there is no debug-overlay render pass yet. Bones and
colliders are not included in debug data.

A deterministic scene snapshot records evaluated node identity,
kind, parent, world position/bounds, flags, and tags, plus a
SHA-256 hash for regression comparison.

## Mutations and agent surfaces

All world mutations go through typed editor-bridge edits, so
session undo/redo, audit, journaling, and validation-before-commit
apply uniformly:

- add/delete/duplicate node;
- set transform/pivot;
- reparent with sibling order;
- group/ungroup;
- set flags, tags, layers, metadata;
- rename (tracks and parent-by-name references follow);
- set/remove component;
- instantiate prefab;
- add scene-reference node;
- add/delete prefab;
- set active layers.

Locked nodes refuse mutation except unlocking through the flags
edit. Grouping refuses ancestor+descendant selections. Delete
without cascade reparents children to the deleted node's parent;
delete with cascade removes the subtree.

Session commands and MCP tools expose the same mutations plus
queries: `scene_nodes`, `node_query`, `node_get`,
`node_world_transform`, `node_bounds`, `node_pick`,
`scene_stats`, `scene_snapshot`, `node_debug`, `prefab_list`,
and `prefab_diagnostics`. RMScript exposes capability-scoped
`scene_nodes`, `node_query`, and `scene_stats` queries plus
`add_node`, `move_node`, `tag_node`, `set_node_flags`,
`reparent_node`, `delete_node`, `group_nodes`,
`instantiate_prefab`, `add_scene_ref`, and `add_prefab` edits.

The editor hierarchy shows the authored node tree with kind
labels, nesting, tag/name/kind filtering, and visibility/lock
toggles. Selecting a node shows local/world transform, flags,
tags, layers, parent selector, components, and metadata.
Reparenting in the editor uses the parent selector dropdown;
drag-reparent is not implemented. Prefab instances are shown as
authored instance nodes in the editor tree, not expanded template
children.

Semantic diff treats scene nodes and prefabs as entities. Node
added/removed/changed and reparented states are reported;
component/material/hierarchy field changes appear as field-level
changes on the node entity.

## Validation invariants

Every world mutation must preserve these invariants; validation
runs before commit in the session/editor path:

1. Node names are unique per scene/template; non-empty UIDs are
   unique across the project, including prefab templates.
2. Every parent reference resolves inside the same scene/template.
3. The parent graph is acyclic and within the depth limit.
4. Transforms are finite; scale components are non-zero and
   within the documented magnitude limit.
5. Kind/component payload ranges are valid; colors and materials
   are in range; asset paths are project-relative and contained.
6. Tags, layers, metadata keys, and component kinds are unique
   where required.
7. Prefab references and dependencies resolve; prefab dependency
   graph is acyclic.
8. Scene-reference targets resolve under the scene-ref rules.
9. Node/prefab/active-layer fields appear only in format v4;
   multi-scene top-level node fields stay empty.
10. Serialization is deterministic: canonical node order, parent
    names normalized to UIDs, prefabs sorted by id, and empty
    world fields omitted so legacy RON stays unchanged.
11. Downgrading to v3 refuses when nodes, prefabs, or active
    layers would be dropped.
12. A rejected mutation leaves the previous project untouched.

Stable world error codes are registered in
[ERROR_CODES.md](ERROR_CODES.md): `world_broken_reference`,
`world_cycle`, `world_duplicate_uid`, `world_invalid_transform`,
`world_invalid_value`, and `world_orphan`.

## Migration

World fields are additive within format v4. Migrating a
single-scene project to v4 moves nodes/active layers into the
wrapped scene; prefabs remain project-global. Downgrading to v3
is refused when world data exists rather than silently dropping
it. There is no separate scene-schema version beyond the project
format version yet.

## Honest limits

- Shots are camera-node metadata, not first-class shot documents.
- Scene references are not rendered/flattened.
- Area lights are approximated as point lights; camera exposure
  does not drive grading.
- Mesh skin/morph fields are validated but do not deform renders.
- Curve, text, sprite, audio, rig, particle, physics,
  environment, and overlay nodes are primarily data/query/bounds
  surfaces; their full runtimes are later workstreams.
- Terrain is a footprint plane, not a heightfield.
- No scene streaming/activation ranges or scene inheritance.
- Picking is bounds-based, not triangle-based.
- Statistics are estimates/counters, not GPU/bone/memory proof.
- Editor reparenting is a selector, not drag-and-drop.
- Real-GPU Vega 7 and real-display editor behavior remain the
  user's hardware verdict; CI proof is lavapipe/headless Chrome.
