# Web Runtime, WASM & Embedding (Wave 19, RM-1651..1700)

RustMotion scenes run in the browser: the same deterministic
Rust evaluation core, compiled to WebAssembly, presented by a
dependency-free JS host through WebGPU, WebGL2, or Canvas2D —
whichever the browser actually supports. The tier is detected
and reported, never assumed.

## Architecture

```
project.ron ──► rm-web WASM core (ABI v2, JSON command bridge)
                  │  load_project / evaluate(frame) / set_parameter
                  │  deterministic flat-shaded draw list + hash
                  ▼
              web/src/rustmotion.js  (host: tiers, assets, cache)
                  ├─ WebGPU canvas renderer
                  ├─ WebGL2 canvas renderer
                  └─ Canvas2D software projection
              web/src/player.js      (controls, captions, embed)
```

- One evaluation core for native and web: animation tracks,
  scene graph, simulation primitives, subtitles and overlays
  evaluate identically; every frame carries a SHA-256 hash of
  its quantized draw list, so web/native determinism is
  checkable, not claimed.
- Tiers differ only in presentation, never scene semantics.
- Raw WASM ABI (`rm_alloc`/`rm_free`/`rm_call`, JSON in/out) —
  no wasm-bindgen glue to drift.

## Quick start

```sh
cargo build -p rm-web --target wasm32-unknown-unknown --release
cargo run -p rm-cli -- export-web projects/examples/web-showcase \
  --output dist-web \
  --wasm target/wasm32-unknown-unknown/release/rm_web.wasm
python3 -m http.server --directory dist-web   # any static host works
```

Bundle: `index.html`, `rustmotion.js`, `player.js`,
`worker.js`, `rustmotion.d.ts`, `rm_web.wasm`, `project.ron`,
project assets, `manifest.json` (per-file SHA-256 + sizes),
`_headers`, `embed.html`, `README-DEPLOY.md`. The CLI prints a
size report (`web_exported` JSON event).

## JS/TS API

```js
import { createRuntime } from "./rustmotion.js";
const runtime = await createRuntime({ canvas, wasmUrl: "rm_web.wasm" });
await runtime.loadProject("project.ron");   // renders frame 0 / deep link
runtime.play(); runtime.pause(); runtime.seek(30); runtime.seekSeconds(1.5);
runtime.setParameter("camera.fov_degrees", 60);
runtime.setParameter("object.hero.visible", false);
runtime.setParameter("object.hero.color", [0.1, 0.8, 0.2]);
runtime.setParameter("captions.enabled", false);
runtime.setParameter("quality", "low");     // auto|low|medium|high
runtime.on("frame", ({ frame, data }) => { /* data.subtitle, data.hash */ });
const snap = await runtime.snapshot();      // {dataUrl, stats, hash, tier, subtitle}
runtime.evaluate(30);                        // raw draw-list response
runtime.state(); runtime.capabilities(); runtime.dispose();
```

TypeScript declarations ship in `web/src/rustmotion.d.ts`
(`@rustmotion/web`, `@rustmotion/web/player`). Examples:
plain HTML, product viewer, character scene, captioned
explainer, iframe embed, Three.js migration, and lifecycle-safe
React/Vue/Svelte wrappers under `web/examples/`.

Player: `createPlayer(container, { wasmUrl, projectUrl,
captions, deepLink, allowedOrigins })` → `{ ready, runtime(),
play, pause, seek, setParameter, snapshot, dispose, element }`
with play/pause, seek slider, time, CC toggle + caption
overlay, quality select, fullscreen, keyboard shortcuts
(space/k, arrows, f, c), ARIA labels, touch orbit (drag),
double-click reset, DPR/resize handling, visibility
auto-pause.

## Embedding

- **Script/module**: import `createRuntime`/`createPlayer`.
- **Iframe**: `rustmotion web embed-code <url>` or
  `embedCode(url)` — sandboxed iframe; control via
  postMessage `{type:"rustmotion:control", action:
  "play"|"pause"|"seek"|"setParameter"|"getState"}`; events
  return as `{type:"rustmotion:event", event, data}`.
  Origin allowlist defaults to same-origin; set
  `allowedOrigins` explicitly for cross-origin embeds.
- **Deep links**: `#frame=30&captions=1` (also `?frame=`).
- **React/Vue/Svelte**: wrappers create on mount, dispose on
  unmount (`web/examples/`).

## Assets, fetch policy, cache

- Project assets listed in the load manifest are fetched
  host-side, SHA-256-verified through the WASM core
  (`hash_bytes`), and cached in IndexedDB (memory fallback)
  with versioned keys, a 64 MiB cap and LRU eviction.
- Fetch policy: same-origin by default; cross-origin requires
  explicit allowlist + CORS. Diagnostics distinguish
  `FETCH_BLOCKED_ORIGIN`, `FETCH_CORS_OR_NETWORK`,
  `FETCH_HTTP_<status>`.
- Honest limit: ABI v2 does not stream asset bytes into the
  core; meshes/textures from assets are verified and cached
  host-side but not yet consumed by the draw list (see
  native-vs-web matrix).

## Capability tiers & performance

| Tier | Presentation | Notes |
| --- | --- | --- |
| WebGPU | GPU pipeline, depth texture | Preferred; needs HTTPS/localhost |
| WebGL2 | GL shaders + depth | Wide support; SwiftShader in CI |
| Canvas2D | Software projection, painter sort | Always available; slowest |

`capabilities` reports tier, features (workers, storage,
fullscreen, touch) and limits. Quality scales canvas
resolution/DPR and sphere tessellation; low-power/mobile use
`quality:"low"`. Worker rendering via OffscreenCanvas is
available (`createWorkerRuntime`) with an honest main-thread
fallback event when unsupported. CI proves the runtime in
headless Chrome (self-test assertions + screenshot frame-stats)
and reports the tier actually used.

## Deployment

Any static host / object storage / CDN. Requirements:

- `.wasm` as `application/wasm` (streaming compile; loader
  falls back to ArrayBuffer instantiation).
- HTTPS (or localhost) for WebGPU, workers, IndexedDB.
- **No COOP/COEP needed** — no SharedArrayBuffer.
- Cache: `rm_web.wasm` + JS immutable (content-versioned via
  manifest hash); `index.html`/`manifest.json`/`project.ron`
  revalidate. `_headers` in the bundle encodes this for
  Netlify-style hosts; translate for nginx/Apache.
- Compression: enable gzip/brotli at the host/CDN; the bundle
  ships uncompressed and reports raw sizes.

## Security

- Treat scene/project files as untrusted input: the core has
  no filesystem/network/process access; evaluation is bounded
  and deterministic.
- CSP (in `_headers`): `default-src 'self'; script-src 'self'
  'wasm-unsafe-eval'; … frame-ancestors *` — tighten
  `frame-ancestors` if third-party embedding is unwanted.
- Authenticated review builds: pass `authToken` to the
  runtime; it is sent only to asset/project fetches on
  allowed origins. Never bake secrets into a public bundle.
- Telemetry is opt-in and carries no scene content (tier,
  frame timings, error codes only).

## Three.js migration

One shared converter (`rm-core::three`) serves the native CLI,
the web CLI, and the browser runtime, so all three produce the
same dual output: a RON project **and** a readable `.rms`
RMScript that rebuilds the same scene through scene builtins
(reused materials/geometries become variables, each node keeps
a comment naming its source node, animation becomes tracks).

```sh
# Scene JSON (hand-written subset or Object3D.toJSON())
rustmotion renderer three-convert scene.json \
  --output my-project/ --rms my-project/scene.rms \
  --report report.json --verify

# JS/TS source (documented subset below)
rustmotion renderer three-convert scene.js \
  --output my-project/ --rms my-project/scene.rms --verify

# Web surface: --output is a .ron file (or project directory)
rustmotion web three-convert scene.json --output project.ron \
  --rms scene.rms --report report.json --verify
```

`--output` back-compat: `renderer three-convert` takes a
project directory (writes `project.ron` inside) or a `.ron`
file; `web three-convert` takes a `.ron` file (or a directory).
`--rms` is an alias of `--rmscript` on the renderer command.
In the browser: `runtime.convertThreeScene(scene)` /
`runtime.convertThreeSource(source)` return
`{ron, rmscript, report}` (see
`web/examples/three-migration.html`).

`--verify` is the cross-check proof: the generated RMScript
runs through a session on a blank project and the resulting
project hash (UIDs stripped, parents by name) plus scene
stats must match the RON leg exactly; a mismatch fails with
the first differing RON lines named. CI runs it on the
fixtures in `examples/three/` (product, animated,
instanced+points+fog, skinned/morph, JS source) and uploads
preview stills, RMS, and reports as artifacts.

### Report semantics

Every source element lands in exactly one bucket — nothing is
silently dropped or faked:

- **converted** — mapped to the model (approximation notes are
  attached here, e.g. torus tube ratio, Points as instanced
  spheres, Phong shininess → roughness).
- **skipped** — recognized but not carried (second
  directional light/camera, bump/env/light maps, flatShading,
  LOD levels, unknown node types — children are kept).
- **manual** — needs a human port (ShaderMaterial /
  RawShaderMaterial / onBeforeCompile, TextGeometry glyph
  extrusion, Line strokes, morph-weight tracks, procedural
  animation loops, data-URI textures). Manual meshes become
  placeholder groups tagged `three_manual` in metadata.

### Scene-JSON subset

Hand-written subset and `Object3D.toJSON()` output (uuid
registries for geometries/materials/textures/images, matrix
decomposition, quaternion nodes) are both accepted.

- **Geometries**: Box, Sphere (partial → tessellated), Plane,
  Cylinder (tapered/open → tessellated), Cone, Torus,
  Capsule, Circle, Ring, Tube (polyline path), Lathe, Extrude
  / Shape (ear-clipped polygon), TorusKnot, Tetra/Octa/Icosa/
  Dodecahedron, BufferGeometry raw attributes
  (position/normal/uv/color + index). TextGeometry → Text
  node + manual entry.
- **Materials**: MeshStandard/Physical full PBR (roughness,
  metalness, emissive + intensity, opacity/transparent,
  clearcoat, sheen, anisotropy, transmission/ior/thickness/
  attenuation, iridescence, normal scale, AO intensity);
  Phong/Basic/Toon/Normal/Points/Line/Sprite approximated and
  noted. Maps by reference: map, normalMap, aoMap,
  emissiveMap, roughnessMap/metalnessMap (shared packed slot —
  repack note when both are given). Textures register in the
  project texture registry; URL/absolute/`..` references keep
  the basename and are flagged manual-copy; repeat/offset/
  rotation become UV transforms.
- **Lights**: Directional (shadow camera extent/bias), Point,
  Spot (penumbra → inner cone), Hemisphere, Ambient,
  RectArea (native area light).
- **Scene**: fog (linear + FogExp2), background color
  (texture background = manual), environment = manual,
  shadow flags, hierarchy/names/userData → metadata, layers,
  renderOrder, visible.
- **Nodes**: Mesh, InstancedMesh (instance transforms),
  Points (instanced-sphere approximation), Sprite, Line
  (Curve node, stroke manual), SkinnedMesh (character node
  when an `asset` reference is present, else bind-pose mesh
  with skin/morph references + manual), LOD (group + skipped
  note), Perspective + Orthographic cameras.
- **Animation**: AnimationClip position/scale/quaternion/
  rotation tracks → RustMotion tracks (quaternion keys
  decomposed to Euler, noted); morph-weight and other
  properties = manual; unknown targets = skipped.

### JS/TS source subset

`new THREE.Scene/Group/Mesh/InstancedMesh/Points/Line/Sprite`,
geometry and material constructors with positional/object
arguments, `PerspectiveCamera`/`OrthographicCamera`, all
light constructors, `Fog`/`FogExp2`, `Color`,
`TextureLoader().load(path)`, `position.set/rotation.set/
scale.set` (+ `.x =` components, `rotateX/Y/Z`,
`translateX/Y/Z`), `name/castShadow/receiveShadow/visible`
assignments, `scene.add`/`group.add`, `camera.lookAt`,
`scene.background/fog`, dummy-Object3D `setMatrixAt`
instances, arithmetic + `Math.*` expressions, and simple
counted `for (let i = 0; i < N; i++)` loops. A loop that
creates named meshes (`name = \`pillar-${i}\``) with
position expressions is **preserved as an RMScript `for`
loop** instead of being unrolled; richer loops unroll
exactly. Imports and renderer/host setup are skipped;
functions, arrow functions, `if`/`while`, for-of, event
handlers, and procedural animation (`requestAnimationFrame`,
`setAnimationLoop`) are manual — author that motion as
animation tracks. TypeScript type annotations on
declarations are tolerated. See
`examples/three/source-scene.js`.

## Native vs web — exact differences

| Area | Native | Web tier |
| --- | --- | --- |
| Renderer | wgpu PBR, shadows, IBL, post (bloom/DOF/…) | Flat-shaded draw list; directional + ambient only |
| Characters | Skinned GLB, morphs, facial | Placement proxy cube (honest, labeled) |
| Textures/materials | Full material schema | Vertex color only |
| Subtitles | Burned-in, harfrust shaping, bundled fonts | DOM/overlay text; browser shaping (Bangla conjuncts render via platform fonts) |
| Simulation | Full solver, cache bake/replay | Per-frame primitive snapshot |
| Audio | Mixed, loudness-normalized into MP4 | Not played in web v1 |
| Assets | Loaded into renderer | Fetched + hash-verified + cached host-side; not yet consumed by draw list |
| Determinism | Frame-exact | Same core; draw-list hash per frame |
| Editor | Tauri app, frame-streaming preview | Web panel: tier probe, bundle plan, iframe preview of deployed bundle (no in-editor wasm session yet) |

## Session/MCP/CLI surfaces

- CLI: `export-web`, `web capabilities`, `web embed-code`,
  `web three-convert`.
- Session/MCP (read-only): `web_capabilities`,
  `web_bundle_plan`, `web_embed_code` (registry 194 → 197).
- Editor: Web bottom panel (tier, plan, embed, preview).

## Tests

- Rust: rm-web runtime tests (determinism, parameters,
  capabilities, hash verify, Three.js conversion).
- JS: `node --test web/test/` (fetch policy, eviction, embed,
  deep links, origin validation, tier selection).
- Browser: CI headless Chrome self-test (`?selftest=1`:
  load/seek/parameter-hash-change/captions-off/Bangla
  subtitle) + screenshot frame-stats gate; artifacts uploaded
  as `web-runtime-proof`.
