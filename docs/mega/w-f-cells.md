# Write-all writer F — Web/XR remaining cells (RM-7001..8000)

Branch `mega/w-f` off `origin/main` `84f89c2` (Phase G
ledger, 2,917/10,000). **Write-only**: new files only, no
wiring, no local builds/tests, no CI, **no cell counting**
— the integrator wires, runs CI, and adjudicates counting
domain by domain later. Everything here is code-exists,
unverified.

## Remaining-cell accounting

Counted for domain F through Phase G (PROGRAM_STATUS.md):
D01, D03, D06, D09, D10, D11, D17, D21, D24, D26, D30, D34
(12 dims), D02 partially (catalog-only schemas excluded in
Phase E). Remaining: **38 dims × 20 workstreams = 760
cells** — D02 (partial), D04, D05, D07, D08, D12, D13,
D14, D15, D16, D18, D19, D20, D22, D23, D25, D27, D28,
D29, D31, D32, D33, D35, D36, D37, D38, D39, D40, D41,
D42, D43, D44, D45, D46, D47, D48, D49, D50. The catalog
(`write_f_cells.rs` / `write-f-cells.ts`) audits this
accounting (12 + 38 = 50, disjoint), maps every remaining
cell to concrete symbols below, and names the host proof
still owed per dimension (`dim_host_proof`). Phase G
audited generic seeded envelopes to zero, so each
workstream below has its own concrete logic, not a seeded
template; the catalog is only the index.

## Files

| File | Covers |
| --- | --- |
| `crates/rm-web/src/write_f_core.rs` | F01 ABI plan/memory/batch/bundle/migration/journal; F02 limits/pipeline key/bind groups/submit fence/device-lost/feature fallback; F03 extension plan/transpile losses/format fallback/context restore/draw merge; F04 semver/events/cancel/options/result/tutorial/presets |
| `crates/rm-web/src/write_f_player.rs` | F05 embed handshake/playlist/caption selection/presentation/resume; F06 transactions/diff/conflicts/selection/snap/clipboard remap/autosave; F07 cache validators/range resume/delivery order/prefetch/signed URL/encoding; F08 eviction classes/migration/WAL/quarantine/backup |
| `crates/rm-web/src/write_f_runtime.rs` | F09 worker pool/transfer ledger/restart; F10 device class/start plan/thermal governor/gestures/safe area; F11 focus trap/announcer/shortcut audit/motion policy/scene summary/contrast; F12 origin allowlist/CSP violations/grant ledger/sandbox audit/rate limiter |
| `crates/rm-web/src/write_f_interact.rs` | F13 Three.js node/material/track mappings/migration summary/coordinate conversion; F14 adapter lifecycle/prop diff/hydration/error boundary; F15 latency budget/AABB picking/drag machine/frame pacer/keyboard picking; F16 reference-space chain/hand validation/comfort/boundary/frame plan/input profiles/fallback gaps |
| `crates/rm-web/src/write_f_media.rs` | F17 codec choice/audio buses/caption offset/camera capture/media session; F18 latency budget/jitter/ABR/token scopes/reconnect/health alerts; F19 matrix coverage/visual diff/flake/fixture registry/perf judge; F20 cache headers/precache diff/SLO/rollout/observability schema/deployment proof |
| `crates/rm-web/src/write_f_cells.rs` | Remaining-cell catalog: 20 workstreams × 38 dims, per-WS command/script/agent/tutorial/preset/CLI/native/distributed/plugin/privacy/owner-role/runbook surfaces, audit, redaction, status |
| `web/src/write-f-core.ts` | TS mirror of F01–F04 logic |
| `web/src/write-f-player.ts` | TS mirror of F05–F08 logic |
| `web/src/write-f-runtime.ts` | TS mirror of F09–F12 logic |
| `web/src/write-f-interact.ts` | TS mirror of F13–F16 logic |
| `web/src/write-f-media.ts` | TS mirror of F17–F20 logic |
| `web/src/write-f-cells.ts` | TS mirror of the remaining-cell index |
| `docs/mega/w-f-cells.md` | This map |

Totals: 13 new files, ~6,850 lines of Rust+TS, 32 Rust
unit tests written (unrun). No existing file edited.

## Workstream map (all remaining dims per row)

Every row addresses the same 38 remaining dims; the
concrete evidence differs per workstream (symbols in the
catalog). Headline host proof still owed:

| WS | Range | Module | Host proof headline |
| --- | --- | --- | --- |
| F01 WASM core | 7001–7050 | write_f_core | wasm build + size report + browser load proof |
| F02 WebGPU runtime | 7051–7100 | write_f_core | WebGPU pixels on a real adapter (unproven in CI) |
| F03 WebGL2 fallback | 7101–7150 | write_f_core | fallback comparison report on real browsers |
| F04 JS/TS API | 7151–7200 | write_f_core | typed reference generation + package exports wiring |
| F05 Embed/player | 7201–7250 | write_f_player | embeddable demo in a real host page |
| F06 Browser editor | 7251–7300 | write_f_player | browser editor acceptance flow |
| F07 Asset delivery | 7301–7350 | write_f_player | HTTP integration suite + real CDN behaviour |
| F08 Storage/caching | 7351–7400 | write_f_player | OPFS/IndexedDB lifecycle tests in browser |
| F09 Web workers | 7401–7450 | write_f_runtime | worker host wiring + benchmark + failure tests |
| F10 Mobile performance | 7451–7500 | write_f_runtime | real device matrix + thermal (user hardware) |
| F11 Web accessibility | 7501–7550 | write_f_runtime | screen-reader audit in real DOM (user verdict) |
| F12 Security/CSP | 7551–7600 | write_f_runtime | CSP enforced in served pages + capability suite |
| F13 Three.js migration | 7601–7650 | write_f_interact | converter fixtures + comparison renders |
| F14 Framework adapters | 7651–7700 | write_f_interact | React/Vue/Svelte test apps + teardown checks |
| F15 Real-time interaction | 7701–7750 | write_f_interact | interaction acceptance scene at interactive rates |
| F16 XR/WebXR | 7751–7800 | write_f_interact | WebXR prototype on hardware (no device claim here) |
| F17 Web audio/video | 7801–7850 | write_f_media | codec matrix + camera + sync proof in browser |
| F18 Live streaming | 7851–7900 | write_f_media | streaming transport prototype + latency report |
| F19 Web testing/matrix | 7901–7950 | write_f_media | browser/device matrix execution + fuzz runs |
| F20 Deployment/observability | 7951–8000 | write_f_media | deployment runbook + dashboard + real SW registration |

Per-dimension host proof (D04 live dispatch, D12 measured
samples, D23 judged goldens, D25 CI green, D27 executed
tutorial, D36 telemetry transport, D47 release gate, D48
acceptance demo, D49 proof bundle, D50 named person, …)
is enumerated in `write_f_cells::dim_host_proof`.

## Honest limits

- **0 cells closed, 0 counted.** Models decide; hosts,
  browsers, devices, and the user still prove. In
  particular: no WebGPU pixels, no XR device, no mobile/
  thermal, no OPFS/IndexedDB/service-worker, no live
  transport, no screen-reader verdict is claimed.
- D50 owners are roles + runbooks, not named people.
- D12 numbers are budgets/models, never measurements.
- D05 is explicitly "none" with reason for F14/F19/F20
  (framework/test/deployment surfaces, not RMScript).

## Integrator wiring (later phase, not this branch)

1. `crates/rm-web/src/lib.rs`: declare `pub mod
   write_f_core; pub mod write_f_player; pub mod
   write_f_runtime; pub mod write_f_interact; pub mod
   write_f_media; pub mod write_f_cells;` (they depend only
   on existing `pack_*` modules + std).
2. `web/package.json`: export the `write-f-*.ts` mirrors
   if the package surface should carry them; add node tests
   beside `web/test/pack-web.test.mjs`.
3. CI fix rounds (fmt/clippy/tests), then host exercises
   per workstream, then conservative counting against
   `dim_host_proof` — never from the catalog alone.
