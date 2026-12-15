# Assets, DCC Interchange & Pipeline (Wave 18)

Content enters and leaves RustMotion losslessly where the
format allows, and honestly where it does not: every format
is **full**, **subset** (named limits), or
**typed-unsupported** (stable error code + converter
guidance). Nothing is faked.

## Asset model

Each inventory entry (`project.assets[]`) carries optional
Wave 18 metadata (additive; old projects serialize
byte-identically): content-addressed id (`kind-sha256prefix`),
SHA-256, byte size, revision, author, license, attribution,
source, units, orientation, handedness, dependencies,
variants (proxy/thumbnail/derivative), provenance records,
and format-specific extras. Invariants: identity is the
content hash; transformations append provenance; license
metadata is never dropped on import/replace/pack; deletion
is reported, never automatic; paths stay inside the
project; writes are temp-file + rename.

## Import pipeline

`asset import` is staged: **plan** first
(`asset import --dry-run`, session `asset_import_plan`,
editor import wizard) classifying each file as
`import | dedupe | conflict | quarantine` with warnings,
then execute atomically. Identical content dedupes by
SHA-256. Name collisions with different content are
conflicts (`--resolve-conflicts` renames `name-2.ext`).
Malformed/unsupported/oversize files are quarantined to
`.quarantine/` with a JSON report — never silently dropped
or imported. Missing/modified assets relink by exact hash,
then basename, then stem (`asset relink --apply`).

Reports: `asset deps` (dependency graph, referenced-by,
missing/modified/uninventoried), `asset preflight`
(missing/broken-reference gate), `asset usage`
(unreferenced, never auto-deleted), `asset licenses`
(credits manifest + Markdown grouped by license, with
missing-license and missing-attribution warnings).

Packing: `asset pack` writes a deterministic ustar package
with `PACKAGE-MANIFEST.json` (path/bytes/SHA-256 per file);
`asset unpack` verifies hashes before writing and rejects
absolute paths, `..` traversal, link entries, and
entry-count/total-size bombs.

Remote import: `asset remote` supports `file://` and
`http://` with checksum verification, retry, and Range
resume. `https://` is typed-unsupported in core (no TLS
client): download with your browser/curl, verify the
checksum, then `asset import`.

## Interchange matrix

| Format | Support | Mesh | Material | Skin | Morph | Animation | Camera | Light |
|---|---|---|---|---|---|---|---|---|
| glb/gltf | full | full | full | full | full | full | full | subset |
| obj+mtl | subset | full | subset | – | – | – | – | – |
| usda | subset | full | subset | – | – | subset | subset | subset |
| stl | subset | full | – | – | – | – | – | – |
| ply | subset | full | subset | – | – | – | – | – |
| svg | subset | subset | subset | – | – | – | – | – |
| lottie | subset | subset | subset | – | – | subset | – | – |
| fbx | typed-unsupported | – | – | – | – | – | – | – |
| alembic | typed-unsupported | – | – | – | – | – | – | – |
| usdz/usdc | typed-unsupported | – | – | – | – | – | – | – |
| png/jpeg/webp | full | probe + derivatives | | | | | | |
| ktx2 | subset | uncompressed RGBA8 write + header probe (no Basis) | | | | | | |
| wav | full | PCM/float decode, trim, normalize | | | | | | |
| mp3/ogg/flac | full | decode via symphonia on import | | | | | | |
| ttf/otf | subset | name/cmap coverage probe; subset plan only | | | | | | |
| mp4/mov | subset | box metadata probe; proxy via export pipeline | | | | | | |

Notes:

- **glTF**: meshes, PBR materials, skins + inverse bind
  matrices, morph targets **including animated weights
  channels** (now sampled and skinned in the renderer),
  cameras, `KHR_lights_punctual`. Draco/meshopt and unknown
  required extensions are typed errors with re-export
  guidance. External buffers must be embedded (GLB).
  Textures travel by name; image bytes are imported as
  separate assets.
- **OBJ/MTL**: groups, negative indices, polygon fan
  triangulation, vertex dedupe; diffuse material mapping.
- **USDA**: text layer subset — Mesh, UsdPreviewSurface
  materials, Xform/Scope, Cube/Sphere/Cylinder/Cone/Capsule
  (approximated), cameras, Sphere/Distant/Rect/Disk lights,
  time-sampled translate. No UsdSkel/blend shapes. Z-up and
  `metersPerUnit` are reported; normalization to metres/Y-up
  is explicit.
- **FBX/Alembic/USDZ/Blend**: typed-unsupported. Convert in
  Blender (File ▸ Export ▸ glTF 2.0) or FBX2glTF, then
  import the GLB.
- **SVG**: rect/circle/ellipse/line/polygon/polyline/path
  (curves flattened) as shape layers; gradients/filters/
  masks are reported, not imported.
- **Lottie**: layers, shapes, keyframed transforms reported;
  expressions are not evaluated.

Scene conversion: `asset import-scene scene.obj --output
proj/` builds a renderable project (scene exported to
`assets/scene.glb`, referenced as a character, camera framed
on bounds, Bangla dialogue subtitle). `asset export`
writes the project scene to glb/obj/usda and **verifies by
reimporting** (node/mesh/material/camera/light/skin/
animation/vertex/triangle/morph counts). Characters export
as external references with a warning — geometry is not
silently embedded.

## Texture / audio / font / video pipelines

- **Texture**: PNG/JPEG/WebP/GIF/BMP probe (dimensions,
  alpha, color-space tagging), derivative policies
  (native ≤8192 KTX2 + mips, web ≤2048 WebP, low-resource
  ≤512 KTX2 + mips), box-filter mip chains, normal-map
  from height (Sobel), uncompressed RGBA8 KTX2 writer with
  full mip chain. `asset proxy` and `asset thumbnail`.
- **Audio**: WAV PCM8/16/24/32 + float32 decode; MP3/OGG/
  FLAC decode proven through symphonia on import/inspect.
  Import processing: silence trim, peak normalize to a
  dBFS target, RMS loudness report (BS.1770 loudnorm stays
  the export path).
- **Font**: TTF/OTF table directory, name table
  (family/style/license/designer), cmap format 4/12
  coverage incl. the Bangla block (U+0980–U+09FF) and
  virama check for shaping readiness. `asset font-subset`
  emits a subset **plan** (codepoints + ratio); binary
  subsetting is not faked — ship the full OFL font or
  subset with fonttools. WOFF2 coverage is unverified.
- **Video**: MP4/MOV box probe (timescale/duration/
  dimensions); proxy recommendation recorded, encoding via
  the export pipeline.

## Blender quick-start

1. In Blender: File ▸ Export ▸ glTF 2.0 (`.glb`), enable
   animations, skins, and shape keys if present. Units:
   metres, Y-up (glTF default).
2. `rustmotion asset inspect model.glb` — probe + stats.
3. `rustmotion asset import-scene model.glb --output proj/
   --license CC-BY-4.0` — renderable project.
4. Or `rustmotion asset import proj/ model.glb --license
   CC-BY-4.0 --author "You"` into an existing project.
5. Export back: `rustmotion asset export proj/ --output
   scene.glb`, or use `scripts/blender_bridge.py` inside
   Blender with a bridge manifest (`RUSTMOTION_MANIFEST`).
   CI executes the bridge headlessly with pinned Blender
   4.2.23 (D42 job: manifest round-trip + GLB export), and
   the manifest contract is also tested in Rust.

Other DCC tools (Maya, Houdini, Cinema 4D, Substance):
export glTF/GLB or USDA text and use the same commands;
FBX/Alembic must be converted first (see matrix).

## Surfaces

- CLI: `rustmotion asset inspect|validate|import|convert|
  export|import-scene|deps|licenses|preflight|usage|relink|
  replace|pack|unpack|thumbnail|proxy|remote|matrix|
  font-subset` (JSON-per-line, exit 2 validation).
- Session/MCP: `asset_probe`, `asset_matrix`,
  `asset_import_plan`, `asset_import`, `asset_relink`,
  `asset_replace` (confirm), `asset_deps`, `asset_credits`,
  `asset_preflight`, `asset_usage`, `asset_export_scene`,
  `asset_import_scene`, `asset_pack`, `asset_unpack`
  (confirm) — registry-classified with capability and
  approval classes.
- RMScript: `asset_matrix()` (pure), `asset_report()`
  (host query: deps/preflight/credits).
- Editor: import wizard bottom tab (staged plan, fidelity
  matrix, credits, relink suggestions).

## Compatibility

Asset metadata is additive and versioned (v2; v1 migrates
with a provenance record). Project format stays v4.
Derivative caches and packages are regenerable artifacts,
never source of truth.
