# @rustmotion/web

Browser runtime and embeddable player for RustMotion Studio. No dependencies.
The Rust core runs as WebAssembly (ABI v2, JSON commands over linear memory);
JavaScript owns fetching, caching, input, and drawing the evaluated draw list.

Rendering tiers, best first, with honest fallback (the tier actually used is
reported by `capabilities()`, the `tier` event, and `snapshot().tier`):

1. **WebGPU** — real pipeline, MVP uniform, depth texture.
2. **WebGL2** — real shaders, depth test.
3. **Canvas2D** — software projection, painter-sorted triangles (no
   near-plane clipping; triangles crossing the camera plane are dropped).

Text/rect overlays and subtitles are drawn on a 2D overlay canvas above the
GPU canvas (on the main canvas in the Canvas2D tier). Overlay coordinates are
normalized to 0..1 of the canvas; text `size` is a fraction of canvas height.

## Quick start

```html
<canvas id="stage" width="960" height="540"></canvas>
<script type="module">
  import { createRuntime } from "@rustmotion/web";

  const runtime = await createRuntime({
    canvas: document.getElementById("stage"),
    wasmUrl: "./rm_web.wasm",      // or wasmBytes: ArrayBuffer
    captions: true,
    deepLink: true,                // honour #frame=120&scene=intro
  });
  await runtime.loadProject("./project.ron"); // URL, RON text, JSON text, or object
  runtime.play();
</script>
```

`loadProject` renders at least one frame (the deep-link frame, else frame 0)
before resolving, so a static first frame shows without pressing play.

### Player UI

```js
import { createPlayer } from "@rustmotion/web/player";

const player = createPlayer(document.getElementById("host"), {
  wasmUrl: "rm_web.wasm",
  projectUrl: "project.ron",
  captions: true,
  debug: true,        // window.__rustmotion = runtime
  deepLink: true,
  quality: "auto",    // auto | low | medium | high (devicePixelRatio cap)
  allowedOrigins: ["https://parent.example"], // postMessage control
});
await player.ready;   // Promise<runtime>
player.seek(30);
const snap = await player.snapshot(); // { dataUrl, stats, hash, tier, subtitle }
```

`createPlayer` returns synchronously:
`{ ready, runtime(), play(), pause(), seek(frame), setParameter(name, value), snapshot(), dispose(), element }`.
The player builds canvas + play/pause, seek slider, time display, captions
toggle with a DOM caption overlay, quality select, and fullscreen button, all
with ARIA labels and keyboard shortcuts (space/k, arrows, f, c). The canvas
itself supports drag-to-orbit (touch included), double-click to reset orbit,
space/arrows when focused, DPR-aware resizing via `ResizeObserver`, and
auto-pause while the document is hidden.

## Runtime API

| Method | Notes |
| --- | --- |
| `loadProject(urlOrRonOrObject)` | Fetches per fetch policy; preloads + hash-verifies manifest assets into the cache |
| `play()` / `pause()` | rAF playback at project fps; `loop` option; `ended` event |
| `seek(frame)` / `seekSeconds(s)` | Clamped to the project; returns the frame data |
| `evaluate(frame)` | Raw draw-list response from the core (also draws it) |
| `setParameter(name, value)` | `camera.fov_degrees`, `object.<id>.visible`, `object.<id>.color` `[r,g,b]`, `captions.enabled`, `quality` |
| `on(event, cb)` | Returns an unsubscribe function. Events: `tier`, `fallback`, `loaded`, `frame`, `play`, `pause`, `seek`, `ended`, `parameter`, `asset`, `hot-reload`, `error`, `dispose` |
| `snapshot()` | `Promise<{ dataUrl, stats, hash, frame, tier, subtitle }>` |
| `getState()` / `state()` | Core state merged with `playing`, `tier`, `orbit`, `captions`, `quality` |
| `capabilities()` | Core capabilities with the actual tier |
| `convertThreeScene(sceneJson)` | Three.js scene JSON subset → `{ ron, report }` |
| `hashBytes(bytes, sha256)` | Verify bytes via the core |
| `dispose()` | Stops playback, listeners, observers, GPU resources; tells the core to dispose |

Worker rendering: `createWorkerRuntime(opts)` renders in a module worker via
`OffscreenCanvas` (Blob worker importing this module, or `opts.workerUrl`
pointing at `src/worker.js`). Where unsupported it falls back to a
main-thread runtime and emits a `fallback` event — it never pretends.
Note: a canvas whose control was transferred cannot later be used on the
main thread, so decide before first use.

Dev niceties: `opts.hotReload` polls the project URL's ETag/Last-Modified
and reloads in place preserving frame/play state; `opts.debug` exposes
`window.__rustmotion`.

## Embedding

`embedCode({ src, width, height, title })` (from `@rustmotion/web/player`)
returns an iframe snippet. The embedded player accepts control messages only
from `allowedOrigins` (default: same-origin only):

```js
iframe.contentWindow.postMessage(
  { type: "rustmotion:control", action: "seek", frame: 60 },
  "https://player.example" // exact target origin, never "*"
);
// replies: { type: "rustmotion:event", event, data }
```

Actions: `play`, `pause`, `seek` (`frame` or `seconds`), `setParameter`
(`name`, `value`), `getState`. Events are posted to `opts.parentOrigin`, else
the first non-`*` allowed origin, else `*` — set `parentOrigin` explicitly
for cross-origin embeds so state never leaks to an arbitrary embedder.

## Fetch policy, auth, assets

Default policy is **same-origin only**. Cross-origin project/asset/wasm
fetches require an explicit allowlist of exact origins:

```js
fetchPolicy: { mode: "allowlist", origins: ["https://cdn.example.com"], credentials: "omit" }
```

Blocked fetches fail with `FETCH_BLOCKED_ORIGIN`; CORS/network failures with
`FETCH_CORS_OR_NETWORK` plus a diagnostic message. `opts.authToken` is sent
as `Authorization: Bearer …` **only** to origins the policy approved.

Manifest assets are cached in IndexedDB (memory fallback) under versioned
keys, with a size cap (default 64 MiB, `cacheCapBytes`) and LRU eviction.
When the manifest carries `sha256`, bytes are verified through the core's
`hash_bytes` before caching; a mismatch is an `ASSET_HASH_MISMATCH` error
(fatal only with `strictAssets: true`). The core does not consume asset bytes
over ABI v2; caching warms future loads and verifies integrity up front.

## Security: untrusted scenes

Project files are data for the WASM core, not code: there is no `eval`, no
script execution, and no DOM injection from scene content (caption/overlay
text is drawn as canvas text or set via `textContent`). Still, treat
untrusted scenes as untrusted input:

- Keep the fetch policy same-origin or tightly allowlisted; a scene that can
  name arbitrary asset URLs must not be able to make the page fetch them.
  Asset paths are resolved against `assetBaseUrl` and still pass the policy.
- Serve the player page with a CSP (below) and, for third-party embeds, in a
  cross-origin iframe so a hostile scene cannot reach the host page.
- The core enforces its own limits (`capabilities().limits`); the JS layer
  additionally caps cache size and DPR.

Suggested CSP for a player page (adjust origins to your deployment):

```
Content-Security-Policy:
  default-src 'self';
  script-src 'self' 'wasm-unsafe-eval';
  worker-src 'self' blob:;
  connect-src 'self' https://cdn.example.com;
  img-src 'self' data: blob:;
  style-src 'self' 'unsafe-inline';
  frame-ancestors https://parent.example;
```

`'wasm-unsafe-eval'` is required to instantiate WebAssembly under CSP in
Chromium. `blob:` in `worker-src` is only needed for the Blob worker;
serving `src/worker.js` and passing `workerUrl` avoids it.

## Deployment & cache headers

- Serve `.wasm` as `application/wasm`. The runtime fetches bytes and uses
  `WebAssembly.instantiate`, so streaming compilation is not required.
- Fingerprint the wasm and JS (`rm_web.<hash>.wasm`) and serve them with
  `Cache-Control: public, max-age=31536000, immutable`.
- Serve project `.ron`/`.json` with an `ETag` or `Last-Modified` and a short
  `max-age` (or `no-cache`): hot reload and revalidation depend on it.
- Assets with `sha256` in the manifest are integrity-checked, so they can be
  cached aggressively on a CDN; the in-page IndexedDB cache is versioned
  (`rm-web-cache-v1:` keys) and self-evicts.

## Telemetry privacy

Telemetry is **off by default**. When `telemetry: { enabled: true, endpoint }`
is set, only `tier`, `loaded`, `error`, and `ended` events are sent, carrying
just `{ event, tier, ts }` — never project content, names, asset URLs,
parameters, or the auth token. Delivery uses `navigator.sendBeacon` where
available and never blocks playback.

## Examples

`examples/` contains plain, product-viewer, character-scene,
captioned-explainer, iframe-embed, and three-migration pages plus React, Vue,
and Svelte wrappers (create on mount, dispose on unmount). The HTML examples
expect `rm_web.wasm` and the named `.ron` project served next to them.

## Tests

`node --test test/` covers the pure helpers: fetch-policy decisions, cache
eviction, embed code, deep-link parsing, postMessage origin validation, tier
selection, and matrix/base64 utilities. Browser behaviour is verified in CI
against the exported bundle.
