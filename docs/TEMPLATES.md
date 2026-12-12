# Templates

Wave 5. Implementation: `crates/rm-collab/src/templates.rs`,
built-ins in `templates/`.

A template is a directory:

```text
templates/explainer-short/
  manifest.json   id, name, description, license, variables
  project.ron     with {{variable}} placeholders
  …               any asset files the project references
```

```json
{
  "id": "explainer-short",
  "name": "Explainer Short",
  "description": "…",
  "license": "MIT",
  "variables": [
    { "name": "title", "default": "How It Works",
      "description": "Title text (avoid double quotes)" },
    { "name": "accent", "default": "(r: 255, g: 140, b: 40)",
      "description": "Accent color as a RON SrgbColor tuple" },
    { "name": "duration_frames", "default": "150",
      "description": "Project length in frames at 30 fps" }
  ]
}
```

The template `id` must match its directory name. Every
declared variable must be used in `project.ron` and every
placeholder must be declared — validation fails otherwise, so
a template can never silently ship a dead knob or an
unresolved `{{…}}`.

## Built-ins

| id | shape |
| --- | --- |
| `explainer-short` | Rotating subject cube, title card, accent lower-third (150 frames). |
| `dialogue-scene` | Bangla + English dialogue lines with burned-in subtitles, title, lower-third (180 frames). Bangla-ready: the first line is Bangla (`language: "bn"`), the second carries a Bangla subtitle. No character/voice assets yet — add your own. |
| `title-sequence` | Opening title: monolith, accent bar, big title, fade-out (120 frames). |

All three declare `title`, `accent`, and `duration_frames`,
validate with their defaults, and render. They carry no asset
files, so instantiation is a single `project.ron`.

## Instantiation semantics

```sh
rustmotion template list [--root templates]
rustmotion template validate [id] [--root templates]
rustmotion template instantiate explainer-short \
  --dest projects/my-film --var title="How Rain Works" \
  --var duration_frames=90
```

- Substitution is textual, before RON parsing: a variable
  value is RON source. `title` lands inside a quoted string
  (a `"` in the value breaks the RON and validation says so),
  `accent` is a whole color tuple, `duration_frames` a bare
  integer. There is no expression language — that is the
  honest contract.
- Unknown override variables are errors; unknown placeholders
  are errors; nothing is left as `{{…}}` in the output.
- The destination must not already contain files.
- Assets are copied recursively (everything except
  `manifest.json`/`project.ron`) and reported as a hashed
  inventory (path, size, SHA-256).
- The result is loaded back from disk and validated,
  including the project's hashed asset inventory and
  referenced-asset existence, before success is reported. A
  failed instantiation removes everything it wrote.
- Keep `duration_frames` at or above the manifest's stated
  minimum so layers/dialogue/transitions still fit; smaller
  values fail validation with the exact timing error.

Session/MCP: `templates_list`, `template_validate`,
`template_instantiate` (root defaults to `templates/` inside
the workspace root; destination must stay inside the root).
Editor bridge: `templates_list {root?}` and
`template_instantiate {templateId, dest, variables, root?}`
(root defaults to `$RUSTMOTION_TEMPLATES_DIR` or `./templates`).

## Authoring your own

Copy a built-in directory, rename it, edit the manifest and
`project.ron`, then `rustmotion template validate <id>`.
Referenced assets must exist inside the template directory;
they are copied verbatim, so keep them small and check their
licenses — the manifest `license` field is yours to state
truthfully, it is not verified.
