# RMScript — Language Reference

RMScript is RustMotion's deterministic scene-construction
language (Wave 7 language core, RM-1051..RM-1100; Wave 8
runtime/debugger/tooling, RM-1101..RM-1150). A script
builds or edits a project by collecting typed edits; the host
(CLI, MCP session, or editor) applies them through the same
validated, atomic, undoable, audit-logged path as every other
edit. Scripts have **no filesystem, network, process, or
environment access** — the only effects are scene builtins and
read queries against the open project.

```bash
rustmotion new target/scripted-scene
cp projects/examples/character-walk/assets/Fox.glb target/scripted-scene/assets/
rustmotion script run examples/scripts/fox-story.rms \
  --project target/scripted-scene --save
rustmotion script check examples/scripts/fox-story.rms
rustmotion script lint  examples/scripts/fox-story.rms
rustmotion script fmt   examples/scripts/fox-story.rms --write
```

The same engine is the MCP `script_run` tool and the editor's
Script panel. Wave 8 tooling:

```bash
rustmotion script debug  examples/scripts/fox-story.rms --break 30
rustmotion script profile examples/scripts/fox-story.rms
rustmotion script repl --registry examples/registry
rustmotion script lsp                     # language server (stdio)
rustmotion script package check   examples/packages/fox-story-app
rustmotion script package resolve examples/packages/fox-story-app \
  --registry examples/registry
rustmotion script run --package examples/packages/fox-story-app \
  --registry examples/registry --project target/scripted-scene --save
rustmotion script test examples/scripts/runtime-test.rms
rustmotion script doc  examples/scripts/fox-story.rms
```

## Determinism and limits

- No wall clock and no ambient randomness. `random(seed, index)`
  and `noise1(seed, x)` are seeded and reproducible; record
  iteration is sorted by key.
- Resource limits per run: 1,000,000 instructions, call
  depth 64, 10 s deadline, 10,000 collected edits, 1,000 log
  lines, 8,192 operand-stack values, 64 MiB estimated heap
  allocation. Exhaustion is a `script_error` with a source
  span and call trace, never a hang. Hosts may tighten limits
  per run (`max_steps`, `deadline_ms`, `max_heap_bytes`,
  `max_stack`); scripts may only narrow them further with a
  header directive (below).
- Capability grants are explicit (RM-1107): `read` gates
  `import`, `query` gates host read queries, `write` gates
  scene-construction builtins, `export` is reserved. Pure
  computation needs no grant. A read-only MCP server may run
  query-only scripts and dry runs; applying edits requires
  the server write capability (`capability_denied` otherwise).
- Header directives declare what a script needs; they can
  only narrow host grants/limits, never widen them:

  ```rmscript
  // @capabilities: read, write
  // @limits: steps=100000 deadline_ms=2000 memory=1048576
  ```
- Applied edits land as **one atomic batch = one undo step**.
  A validation failure anywhere leaves the project untouched.
- `script_run` is audit-logged and journaled; crash recovery
  replays the same source and collects the same edits.
- `script_reload` (Wave 17) hot-reloads: it undoes the last
  tracked script batch, runs the new source against the
  pre-script project, and applies it as one atomic batch,
  preserving playhead/selection. If the new script fails, the
  previous batch is redone before the error returns — never
  half-reloaded. If the project changed since the batch,
  reload refuses with a `conflict`; `reset: true` is the
  clear reset behavior (run fresh, track the new batch).

## Syntax

```rmscript
// Comments: // line, /* block */, /// doc (attaches to fn).
let name = "শিয়াল";              // Bangla identifiers work too
let নাম = name;
let frames_total = frames(3s, 30); // duration literal -> 90
let tilt = 45deg;                  // angle literal

fn greet(who, punct) {
    return "আমি ${who}${punct}";  // string interpolation
}

let total = 0;
for i in range(5) { total += i; }
while total > 100 { total -= 10; }
if total == 10 { log(greet(name, "!")); } else { log("other"); }

let add = fn(x) { return x + total; };   // closures capture by value
let squares = map([1, 2, 3], fn(x) { return x * x; });
let rec = {b: 2, a: 1};                  // keys iterate sorted
let maybe = null;
let fallback = maybe?.x ?? "default";     // optional chain + coalesce
```

Statements end with `;`. Blocks use `{ }`. Operators:
`+ - * / %`, `== != < <= > >=`, `&& || !`, `??`, assignment
`= += -= *= /=`, field `a.b`, optional field `a?.b`, index
`a[i]`, path assignment `rec.field = v;` / `list[i] = v;`.
Multiline strings use `"""..."""` (interpolation still works).

## Values

| Type | Literals / constructors | Notes |
| --- | --- | --- |
| null, bool, number, string | `null`, `true`, `1.5`, `"..."` | numbers are f64 |
| vec3 | `vec3(x, y, z)`, fields `.x .y .z` | `+ - *scalar /scalar`, `dot cross normalize length distance lerp` |
| quat | `quat(x, y, z, w)` (normalized) | `slerp(a, b, t)` shortest-path |
| color | `color("#ff8000")`, `color(r, g, b[, a])` | `.r .g .b .a`, `mix_color`, `lerp` |
| duration | `2s`, `500ms`, `duration(seconds)` | `frames(d, fps)`, `seconds_of(f, fps)`, `.seconds` |
| angle | `45deg`, `angle(degrees)` | `radians(a)`, `degrees(r)`, `.degrees` |
| list | `[1, 2, 3]` | `len push map filter fold sort reverse range`, index, `for` |
| record | `{id: "fox", scene: 1}` | sorted keys, `keys values has get`, `for` over keys |
| function | `fn(x) { ... }`, `fn name(...) { ... }` | closures, recursion (depth-limited) |

Pure builtins: `material_presets() kelvin_rgb(k)` (Wave 11) plus `abs floor ceil round sqrt pow min max clamp
lerp smoothstep ease(name, t) sin cos tan atan2 ln exp pi()
tau() random noise1 str num len upper lower trim split join
contains replace starts_with ends_with format_number to_json
parse_json log assert type_of at(frame) over(start, duration)`.

## Scene builtins

Each takes one record and collects one typed edit (two for
`add_character` with a transform). The optional `scene` field
targets a scene index in multi-scene projects; omit it for
single-scene projects and project-global edits.

| Builtin | Record fields (defaults in code) |
| --- | --- |
| `set_project` | `name, width, height, fps, duration_frames, background` (color) |
| `add_scene` / `remove_scene` / `rename_scene` / `set_scene_duration` | `id, duration_frames` / `index` / `index, name` |
| `set_transition` | `after, kind` (`fade dissolve slide wipe zoom none`), `duration_frames, direction` |
| `add_object` | `id, kind` (`cube plane sphere`), `position, rotation, scale, color, scene` |
| `set_object_transform` / `set_object_color` / `set_material` | `id, position/rotation/scale` / `id, color` / `id, metallic, roughness, emissive, alpha_mode, alpha_cutoff, double_sided, cast_shadow, receive_shadow` |
| `add_character` / `set_character_transform` | `id, asset, position, rotation, scale, root_motion, scene` |
| `add_action` | `character, clip, start_frame, duration_frames, speed, blend_in_frames, loop_mode` (`once loop ping_pong`) |
| `add_dialogue` / `edit_dialogue` / `move_dialogue` | `character, text, language, emotion, start_frame, duration_frames` |
| `add_subtitle_cue` / `set_subtitle_style` | `text, language, start_frame, end_frame` / `font_size_px, bold` |
| `add_text_layer` / `add_rect_layer` / `add_image_layer` / `add_audio` | `id, text/asset/file, start_frame, duration_frames, font_size_px, bold` |
| `set_camera` | `position, look_at, fov, near, far, projection, ortho_half_height, scene` |
| `set_lights` | `directional, direction, directional_color/intensity, cast_shadow, temperature_kelvin, units` (`legacy physical`), `ambient_color/intensity, hemisphere: {sky_color, ground_color, intensity}, point: [{...}], spot: [{...}], area: [{id, position, direction, width, height, color, intensity, range, temperature_kelvin}]` |
| `set_look` | `pbr, tone_mapping, exposure, saturation, contrast, profile, fog: {mode, color, near, far, density}, scene` |
| `set_material_preset` / `set_material_instance` | `id, preset, scene` / `id, instance, scene` (Wave 11) |
| `set_material_library` | `textures, materials, instances` — project-global (Wave 11) |
| `apply_lighting_preset` | `preset` (`three-point-studio golden-hour overcast night-neon product-softbox`), `scene` (Wave 11) |
| `set_environment` | `preset` (`studio daylight night product stylized`), `intensity, rotation_degrees, show_background, irradiance_strength, scene` — whole-look edit, same semantics as `set_look` (Wave 11) |
| `set_post` | look fields plus `temperature, tint, white_point, highlight_rolloff, debug_view, post_stack: [names]` — whole-look edit (Wave 11) |
| `keyframes` | `target, property` (`position rotation scale`), `keys: [[time, vec3, easing?], ...], loop_mode, scene` |
| `add_marker` / `add_region` | `name, frame/start_frame, end_frame, color` |
| `apply_edit` | the record is a raw typed Edit JSON (escape hatch; still host-validated) |
| `add_node` | `name, kind, parent, position, rotation, scale, pivot, tags, layers, flags, metadata, components, scene` plus kind fields (`geometry, color, material: {...full PBR record...}, mesh_data: {positions, normals, uvs, colors, indices} for kind custom_mesh, skin, morph_weights, asset, clip, prefab, target_scene, light, intensity, active, look_at, shot, text, ...`) |
| `move_node` / `tag_node` / `set_node_flags` / `reparent_node` / `delete_node` | `uid` (or unique name), transform/tag/flag/parent fields, optional `scene`; delete accepts `cascade` |
| `group_nodes` | `uids, name, scene` — group existing nodes under a new group |
| `instantiate_prefab` | `prefab, name, parent, position, overrides, scene` |
| `add_scene_ref` | `name, target_scene, parent, position, time_offset_frames, scene` |
| `add_prefab` | `id, name, nodes, dependencies, description` — project-global, never scene-wrapped |

Read queries (host-answered, no edits): `state()`,
`scene_summary()`, `timeline_summary()`, `validate()` return
records mirroring the session summaries. Wave 9 adds
capability-`query` scene-graph reads:
`scene_nodes({scene, frame})`,
`node_query({tag, kind, name, layer, scene})`, and
`scene_stats({scene, frame})`, and `visual_validate()` (Wave 11 material/look/light validation). Node write builtins require the
`write` capability and collect the same typed edits as the
editor/session. Queries see the project as it was when the run
started; edits collected earlier in the same run are not visible
to later queries. See [WORLD_MODEL.md](WORLD_MODEL.md) for node
kinds, prefab overrides, and limits.

## Errors

Every error carries kind, message, 1-based line/column (columns
count Unicode scalars, so Bangla before the error does not skew
them), the source line, and a caret. Unknown names suggest the
closest known name:

```text
script error: 3:1: unknown name 'add_scnee' (did you mean 'add_scene'?)
  add_scnee({});
  ^
```

Over MCP this surfaces as structured error code `script_error`
(see [ERROR_CODES.md](ERROR_CODES.md)).

## Runtime: bytecode VM (Wave 8)

Scripts compile to a typed intermediate representation — a
flat bytecode instruction list per function with a parallel
source-span map — and execute on a deterministic stack VM
with bounded operand stack, heap accounting, and instruction
budget. The tree-walking interpreter remains the semantic
reference (`--engine interpreter`); a differential test
corpus (hand-written programs, generated programs, error
cases, and the fox-story example) proves identical output,
logs, edits, and error kinds/messages/spans on both engines.

There is no wall-clock or ambient-random builtin: time is
explicit (`frames`, `seconds_of`, seeded `random`/`noise1`),
so a script cannot read nondeterministic time by default
(RM-1141). Errors carry a call-stack trace connecting the
fault to function names and call-site spans (RM-1142).

Usage is reported per run (`instructions`, `peak_stack`,
`heap_bytes`) and audit-logged through the session; the
profiler adds per-function/per-line instruction counts and
builtin call counts:

```bash
rustmotion script profile examples/scripts/fox-story.rms        # markdown
rustmotion script profile examples/scripts/fox-story.rms --json
```

## Debugger

`rustmotion script debug <file> [--project <dir>] [--break N]`
pauses before the first instruction and reads commands from
stdin: `continue`, `step` (into), `over`, `out`,
`watch <expr>`, `locals`, `stack`, `break <line>`, `state`,
`quit`. Each command prints one JSON state object (status,
line, call stack with spans, locals, logs, edits collected).
Watch expressions evaluate read-only — the write capability
is revoked during evaluation, so inspection cannot collect
edits. With `--project --apply`, edits collected by a
finished run land as one atomic batch.

The same sessions are MCP tools: `script_debug_start`,
`script_debug_step`, `script_debug_state`,
`script_debug_watch`, `script_debug_stop`, plus
`script_diagnostics` (stable-coded diagnostics + symbols)
and `script_compile` (bytecode disassembly) for agents.

## REPL

`rustmotion script repl [--capabilities read,query]
[--registry <dir>]` keeps bindings across inputs, accepts
bare trailing expressions, continues multi-line input until
braces balance, and supports `:help`, `:quit`, `:bindings`,
`:complete <prefix>`. It runs inside the same capability
scope as any script; registry packages are importable.

## Language server

`rustmotion script lsp` speaks LSP over stdio: diagnostics
with stable codes (`rmscript.parse`, `rmscript.lex`,
`rmscript.unknown-function`, `rmscript.duplicate-function`),
completion (keywords, builtins with docs, local definitions),
hover, go-to-definition, references, and document symbols.
Positions convert between LSP UTF-16 and RMScript
Unicode-scalar columns, so Bangla identifiers line up.

## Packages

A package is a directory with `rmscript-package.json`
(name, semver version, entry `.rms` file, declared
capabilities, dependencies with exact/caret version
requirements, engine requirement) plus its entry script.
A local registry is `<registry>/<name>/<version>/` package
directories. Resolution picks the highest satisfying
version, rejects dependency cycles and incompatible engine
versions, checks that every package's declared capabilities
fit the granted set, and produces a lockfile with SHA-256
checksums of entry sources:

```bash
rustmotion script package check   examples/packages/fox-story-app
rustmotion script package resolve examples/packages/fox-story-app \
  --registry examples/registry
rustmotion script package lock    examples/packages/fox-story-app \
  --registry examples/registry   # writes rmscript.lock.json
rustmotion script run --package examples/packages/fox-story-app \
  --registry examples/registry --project target/scripted-scene --save
```

Inside a script, `import("fox-helpers")` returns the
module's top-level bindings as a record. Modules execute
once per run (cached), cycles are rejected with the cycle
path, and a module whose declared capabilities exceed the
grants is denied. Scripts still have no filesystem access:
only host-provided modules can be imported.

## Tests and docs

`rustmotion script test <files...>` runs assert-based test
files in isolation (`examples/scripts/runtime-test.rms`).
`rustmotion script doc [file]` generates markdown from doc
comments plus the builtin reference with capability notes.
See [RMSCRIPT_COOKBOOK.md](RMSCRIPT_COOKBOOK.md) for worked
examples.

## Compatibility

Language, stdlib, and bytecode version independently
(RM-1132): language 1.0, stdlib 1.0, bytecode v1. Bytecode
is never persisted across versions — chunks always recompile
from source, and the chunk header carries its version.
New builtins may be added; existing builtin names, record
fields, and semantics will not change silently — removals go
through the deprecation policy in
[COMPATIBILITY.md](COMPATIBILITY.md).

Wave 18 asset builtins: `asset_matrix()` (pure interchange
matrix) and `asset_report()` (host query: deps/preflight/
credits). See [ASSETS.md](ASSETS.md).

Not yet in the language (partials in `PROGRAM_STATUS.md`):
enums/pattern matching, generics, typed parameter
annotations, lifecycle hooks, state blocks, hot reload,
cooperative tasks, and WASM compilation.

Wave 20 finishing builtins (pure): `delivery_presets()`,
`loudness_targets()`, `caption_cps(text, seconds)` (visible-
cluster counting; Bangla conjuncts count once). See
[FINISHING.md](FINISHING.md).
