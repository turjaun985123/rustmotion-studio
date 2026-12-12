# RMScript — Language Reference

RMScript is RustMotion's deterministic scene-construction
language (Wave 7, Plan 2 workstream RM-1051..RM-1100). A script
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

The same engine is the MCP `script_run` tool
(`{source, dry_run}`) and the editor's Script panel.

## Determinism and limits

- No wall clock and no ambient randomness. `random(seed, index)`
  and `noise1(seed, x)` are seeded and reproducible; record
  iteration is sorted by key.
- Resource limits per run: 1,000,000 interpreter steps, call
  depth 128, 10 s deadline, 10,000 collected edits, 1,000 log
  lines. Exhaustion is a `script_error` with a source span,
  never a hang.
- Capability scoping matches plugins: a read-only MCP server
  may run query-only scripts and dry runs; applying edits
  requires the write capability (`capability_denied` otherwise).
- Applied edits land as **one atomic batch = one undo step**.
  A validation failure anywhere leaves the project untouched.
- `script_run` is audit-logged and journaled; crash recovery
  replays the same source and collects the same edits.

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

Pure builtins: `abs floor ceil round sqrt pow min max clamp
lerp smoothstep ease(name, t) sin cos tan atan2 log exp pi()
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
| `set_project` | `name, width, height, fps, duration_frames` |
| `add_scene` / `remove_scene` / `rename_scene` / `set_scene_duration` | `id, duration_frames` / `index` / `index, name` |
| `set_transition` | `after, kind` (`fade dissolve slide wipe zoom none`), `duration_frames, direction` |
| `add_object` | `id, kind` (`cube plane sphere`), `position, rotation, scale, color, scene` |
| `set_object_transform` / `set_object_color` / `set_material` | `id, position/rotation/scale` / `id, color` / `id, metallic, roughness, emissive, alpha_mode, alpha_cutoff, double_sided, cast_shadow, receive_shadow` |
| `add_character` / `set_character_transform` | `id, asset, position, rotation, scale, root_motion, scene` |
| `add_action` | `character, clip, start_frame, duration_frames, speed, blend_in_frames, loop_mode` (`once loop ping_pong`) |
| `add_dialogue` / `edit_dialogue` / `move_dialogue` | `character, text, language, emotion, start_frame, duration_frames` |
| `add_subtitle_cue` / `set_subtitle_style` | `text, language, start_frame, end_frame` / `font_size_px, bold` |
| `add_text_layer` / `add_rect_layer` / `add_image_layer` / `add_audio` | `id, text/asset/file, start_frame, duration_frames, font_size_px, bold` |
| `set_camera` | `position, look_at, fov, scene` |
| `set_lights` | `directional, direction, directional_color/intensity, cast_shadow, ambient_color/intensity, point: [{...}], spot: [{...}]` |
| `set_look` | `pbr, tone_mapping, exposure, saturation, contrast, profile, scene` |
| `keyframes` | `target, property` (`position rotation scale`), `keys: [[time, vec3, easing?], ...], loop_mode, scene` |
| `add_marker` / `add_region` | `name, frame/start_frame, end_frame, color` |
| `apply_edit` | the record is a raw typed Edit JSON (escape hatch; still host-validated) |

Read queries (host-answered, no edits): `state()`,
`scene_summary()`, `timeline_summary()`, `validate()` return
records mirroring the session summaries. Queries see the
project as it was when the run started; edits collected earlier
in the same run are not visible to later queries.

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

## Compatibility

RMScript v1 (this document) is the Wave 7 language. Scripts are
plain text (`.rms`); there is no bytecode format to migrate.
New builtins may be added; existing builtin names, record
fields, and semantics will not change silently — removals go
through the deprecation policy in
[COMPATIBILITY.md](COMPATIBILITY.md).

Not yet in the language (tracked in `analysis/plan-2/roadmap/
02-script-language-core.md`, partials in `PROGRAM_STATUS.md`):
modules/imports, enums/pattern matching, generics, typed
parameter annotations, lifecycle hooks, and state blocks.
