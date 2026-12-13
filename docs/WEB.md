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

`rustmotion web three-convert scene.json --output project.ron`
(or `runtime.convertThreeScene(scene)` in the browser, see
`web/examples/three-migration.html`) converts a documented
subset: Scene/Group/Object3D traversal, Mesh with
Box/Sphere/Plane geometry, material color, position/rotation/
scale, PerspectiveCamera, Directional/Ambient lights.
Unsupported nodes are reported in `skipped`, never faked; the
generated RON is validated by parsing it back.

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
