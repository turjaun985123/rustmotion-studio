# Final product-work wave — 21 shared-file items closed

Base: 9,688/10,000 (main `bba0963`). Gate: CI run
49406602819 success on `d8a0a1f`, all three jobs
(core/editor/web-wasm); golden unchanged. Eight fix
rounds preceded it (clippy, lockfiles, wasm fixture
section size, stale D46-zero evidence tests updated to
the shipped deprecation, command-registry parity,
RMScript test semicolons). Newly counted: **21**.
9,688 + 21 = **9,709 / 10,000**.

## Closed (the 21 zeroed-shared from remaining-plan12-wave9.md)

- RM-0054 `rustmotion build` validate→render→mix→encode
  verb with structured per-stage report (rm-cli build_cmd).
- RM-0096 `rm-sdk` crate: typed automation client over
  rm-session, 8 tests on real projects.
- RM-0177 wgpu timestamp queries (QuerySet/resolve/readback
  when TIMESTAMP_QUERY advertised) + CPU phase timings;
  unsupported device reports gpu_ms None, never estimated.
- RM-0196 shader hot-reload dev mode; production immutable
  typed refusal; failed compile keeps old pipelines.
  Advanced PBR/post shaders not hot-reloaded (documented).
- RM-0375 multi-camera shot comparison: labelled frames,
  stats, contact sheet.
- RM-0537 GPU/CPU compositor parity: all 12 blend modes +
  mask/opacity/effects, ≤2 LSB asserted in CI.
- RM-0627 encoder-backed preview proxy MP4, content-hash
  cache, ffprobe-validated before caching.
- RM-0732 per-pass timing breakdown report + overlay lines
  (FrameTimingReport::overlay_lines).
- RM-0733 device-selection overrides (index/name/backend/
  power/force-fallback env + API) and benchmark-derived
  default adapter choice; CI benchmarks llvmpipe — real-GPU
  numbers remain the user's hardware verdict.
- RM-0789 CPU vs GPU renderer comparison test within
  documented tolerance (docs/RENDERER_PARITY.md).
- RM-0819 dependency vulnerability scanning (cargo audit
  gate pre-existed in CI, verified) + response policy in
  SECURITY.md + .cargo/audit.toml.
- RM-0960 / RM-1951 / RM-1952 README rewrite: deterministic
  agent-directed 3D production, proof-carrying output,
  3D-first quick start, feature matrix, limits, non-goals.
- RM-1134 RMScript compiled into rm_web.wasm (real rm-script
  dep, no subset); cfg-gated EngineClock removes the
  wasm32 Instant trap, so run_script evaluates in-browser
  (step budget binds; deadline_ms cannot fire on wasm).
- RM-1231 HTML canvas + offscreen-canvas host layer:
  capability detection, worker-offscreen plan with named
  missing capability, honest fallback. Worker path is
  capability-gated, not browser-proven in headless CI.
- RM-1610 video import: ffprobe fps/duration/codec metadata,
  proxy + poster generation, asset registration; e2e with
  generated fixture in CI. No renderer video playback yet.
- RM-1667 browser editor mode: web/editor.html shell,
  viewport canvas, scene tree, whitelisted property edits
  reloading the runtime; node-tested logic. Whole-document
  reload per edit; RON opened as JSON.
- RM-1840 native/WASM binary size tracking script + budget
  ceilings; CI step enforces wasm in web-wasm job.
- RM-1841 WASM memory limits + startup budgets, typed
  over-budget errors, engine-enforced memory maximum test.
- RM-1909 WASM plugins default portable format: manifest
  defaults to wasm, structural validation + checksum in
  Rust, real execution in JS WebAssembly host with granted
  imports only. Native Rust does not execute plugins.
- Wave 8 shared-surface live wiring steps 2–8 completed
  (already counted in Wave 8; this makes them live product
  surfaces: 27 summary builtins + project_state, state()
  deprecations B/F, 3 session commands + MCP tools, 6 CLI
  verbs, Wave8Panel mount, preset/tier catalogs), with
  live-path integration tests. Web deprecation helper
  inlined in rustmotion.js because export-web bundles it
  verbatim single-file.

## Re-audit

A-H remaining 346 = blocked-human 304 + external 42
(D47 signing/tag 152, D23 image verdicts 88, D42 DCC
execution 38, XR/streaming, hardware measurements).
Plan 1/2 remaining 134 = blocked-human 64 + external 70.
No other genuinely CI-closable cells found. The 189-unit
instance discrepancy remains documented, unruled.

Remaining: 291 ledger units (enumerated 480 =
134 + 346, minus 189 discrepancy). All need user
decisions (v0.2.0 tag/signing, D50 owner name), hardware
verdicts (Vega 7, real display, devices), or external
services (marketplace, cloud, registry, community).
