# Templates & examples gallery (RM-1955, RM-1956)

Mechanics (manifest contract, instantiation semantics, authoring
your own): `docs/TEMPLATES.md`. This page is the catalog.

## Starter templates (`templates/`)

| id | Shape | Default length | Status |
| --- | --- | --- | --- |
| `explainer-short` | Rotating subject cube, title, lower-third | 150f @30fps | CI-proven (Wave 5) |
| `dialogue-scene` | Bangla + English dialogue, burned-in subtitles | 180f | CI-proven; add own character/voice assets |
| `title-sequence` | Opening title, push-in, fade-out | 120f | CI-proven |
| `product-scene` | Product turntable (sphere subject), title, lower-third | 180f | **New in this slice — pending CI validation** |
| `social-clip` | Vertical 9:16 (360x640) clip, title, lower-third | 150f | **New in this slice — pending CI validation** |
| `bangla-lesson` | Bangla lesson card, title, lower-third | 180f | **New in this slice — pending CI validation** |

RM-1955 coverage: product scenes (`product-scene`), character
dialogue (`dialogue-scene`, asset-free by design), explainers
(`explainer-short`), social clips (`social-clip`). All templates
declare `title`, `accent`, `duration_frames`; every placeholder is
declared and every variable used (validator-enforced). No template
ships asset files, so instantiation is a single `project.ron` and
licensing is MIT with nothing third-party inside.

Known integration point for the fix phase: `crates/rm-collab`
tests assert the exact built-in id list; adding these three
templates requires updating that assertion (existing-file edit,
deliberately not done in this write-all slice).

Try one:

```sh
rustmotion template list
rustmotion template validate product-scene
rustmotion template instantiate social-clip --dest projects/my-clip \
  --var title="Did You Know?"
rustmotion validate projects/my-clip
```

## Example projects (`projects/examples/`, RM-1956)

Existing examples, grouped by what they teach. Each is validated/
rendered in CI per `PROGRAM_STATUS.md`; check the ledger for the
wave that proved a given example before citing it.

| Example | Teaches |
| --- | --- |
| `spinning-cube` | Minimal lifecycle: validate -> render -> verify |
| `character-walk` | GLB character, skeletal clips, `inspect` |
| `fox-dialogue` | Dialogue, audio mix, subtitles, MP4 export |
| `animation-showcase` | Keyframe/easing surface |
| `character-showcase` | Character actions/crossfade |
| `rig-showcase` | Rigging surface |
| `material-studio` | Materials/lighting |
| `render-quality-showcase` | PBR/shadows/post profiles (Wave 3) |
| `scene-graph-showcase` | Scene graph nodes/prefabs (Wave 9) |
| `sim-showcase` | Simulation surface per ledger |
| `interchange-showcase` | glTF/OBJ/USD/SVG/Lottie subsets (Wave 18); crate/fox textures name-referenced, not embedded — grey render is a known limit |
| `three-scene-story` | Multi-scene format v4 + transitions |
| `web-showcase` | Web runtime/export (Wave 19) |

RMScript examples (`examples/scripts/`): `fox-story.rms` (3-scene
Bangla project, CI-proven), `product-scene.rms`, `character-fox.rms`,
`rig-fox.rms`, `sim-fox.rms`, `runtime-test.rms`.

## Gallery acceptance (per template/example)

1. `template validate` / project `validate` green in CI.
2. Default instantiation renders a non-blank preview frame that a
   human has looked at (contact sheet), not just exit code 0.
3. Manifest license truthful; any future asset carries attribution
   (see `product-licensing.md`).
4. Duration minimum in the manifest description matches the layer
   timings in `project.ron`.
