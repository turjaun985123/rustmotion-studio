# Mega Phase A — Web / XR / Real-time pack (Plan 3 domain F, RM-7001..8000)

Branch `mega/web`. **Code-exists only**: no cell is closed in
the ledger. New files only; nothing is wired into
`crates/rm-web/src/lib.rs`, `web/package.json`, CI, session/MCP,
or the existing JS host — coordinator integrates in Phase B.
Pure logic throughout (injected probes/time/bytes; no DOM, no
network, no device access). Tests are written but
**unverified** (no local builds; CI is judge).

**Explicitly unproven:** WebGPU pixels (prior CI browser proof
was WebGL2/SwiftShader), any real XR device/headset/controller,
real mobile/thermal behaviour, real OPFS/IndexedDB/service
worker behaviour, live-stream transport. Models below decide;
hosts/devices must still prove.

## Files

| File | Lines | Tests | Covers |
| --- | ---: | ---: | --- |
| `crates/rm-web/src/pack_capability.rs` | 527 | 9 | capability probe, tier selection/fallback, quality budgets, WASM memory budget, drawing buffer, worker plan, browser matrix model |
| `crates/rm-web/src/pack_assets.rs` | 525 | 9 | asset manifest/delta, range streaming plan, retry policy, versioned bounded LRU cache index, storage/quota choice |
| `crates/rm-web/src/pack_player.rs` | 747 | 10 | player state machine, captions, A/V sync, keyboard/ARIA/contrast/autoplay, editor session+undo, adapter lifecycle, picking, pointer coalescing |
| `crates/rm-web/src/pack_embed.rs` | 540 | 8 | embed protocol (origin/nonce/version), sandbox/allow attrs, CSP baseline+audit, trust capabilities, Three.js migration report, cache headers, telemetry redaction, error taxonomy |
| `crates/rm-web/src/pack_xr.rs` | 597 | 7 | Vec3/Quat, pose lerp/velocity/prediction, XR session decision, eye params, controller input, bounds, worker queue, live-stream health/bitrate/access |
| `crates/rm-web/src/pack_quality.rs` | 469 | 9 | adaptive quality controller, thermal/battery/network ceilings, cache strategies, SW update lifecycle, PWA criteria, offline/precache plans |
| `crates/rm-web/src/pack_api.rs` | 433 | 8 | ABI negotiation, command gate, ID rules, deep links, parameter validation, review comments, fixture hash, public API inventory |
| `web/src/pack-capability.ts` | 202 | — | TS mirror: tiers, adaptive quality, offline/PWA |
| `web/src/pack-player.ts` | 233 | — | TS mirror: player, embed validation, streaming/cache plans |
| `web/src/pack-xr.ts` | 199 | — | TS mirror: pose math, XR decision, input, stream health |
| `web/test/pack-web.test.mjs` | 161 | 8 | node:test over the TS mirrors (type-stripping; CI runs only `web.test.mjs` explicitly today) |

Totals: 11 new files, 4,633 lines, 60 Rust unit tests + 8 TS
tests, all unverified.

Wiring note: `pack_quality.rs` uses
`crate::pack_capability::QualityTier`; declare all seven
`pack_*` modules together in `lib.rs` in Phase B.

## Cell map by workstream (RM-7001..8000)

Each workstream spans 50 dimension cells (D01..D50 per
`analysis/plan-3/00-dimensions.md`). "Model" = pure logic +
unit tests exist in this pack; it is **not** a closed cell.
Dimensions not listed remain open (notably D22 integration,
D23 golden fixtures, D25 CI gate, D26/D27 docs/tutorial,
D47 release gate, D48 acceptance demo, D49 proof artifact,
D50 ownership — for every workstream).

| WS | Range | Model evidence in this pack (dimensions) | Still blocked / owed |
| --- | --- | --- | --- |
| F01 WASM core | 7001–7050 | memory budget + ABI negotiation + command gate (D02,D04,D10,D13,D20) | wasm build/size report, browser load proof for new code |
| F02 WebGPU runtime | 7051–7100 | tier/feature model, fallback chain (D02,D30,D34,D35) | **WebGPU pixels unproven**; golden-frame matrix owed |
| F03 WebGL2 fallback | 7101–7150 | tier decision + downgrade path (D30,D34) | fallback comparison report on real browsers |
| F04 JS/TS API | 7151–7200 | API inventory, parameter/command validation, TS mirrors (D04,D05,D09,D45,D46) | typed reference generation, integration tests, package exports wiring |
| F05 Embed/player | 7201–7250 | player state machine, embed protocol, deep links, captions (D02,D04,D17,D30) | embeddable demo, fullscreen/host integration proof |
| F06 Browser editor | 7251–7300 | editor session, selection, undo/redo, review comments (D06 model,D18,D19) | actual browser editor UI + acceptance flow |
| F07 Asset delivery | 7301–7350 | manifest validation/delta, range streaming, retry (D08,D09,D10,D33,D43) | HTTP integration suite, real CDN behaviour |
| F08 Storage/caching | 7351–7400 | versioned bounded LRU index, quota, storage choice (D13,D20,D33,D39,D44) | OPFS/IndexedDB implementation + lifecycle tests in browser |
| F09 Web workers | 7401–7450 | worker plan, bounded priority queue, transfer rule (D12,D32,D40) | worker host wiring, benchmark + failure tests |
| F10 Mobile performance | 7451–7500 | initial quality, adaptive controller, thermal/battery ceilings (D12,D13,D34,D35) | **real device matrix**; thermal behaviour unproven |
| F11 Web accessibility | 7501–7550 | keyboard map, ARIA snapshot, WCAG contrast, reduced-motion/autoplay (D17) | screen-reader audit, focus management in real DOM |
| F12 Security/CSP | 7551–7600 | CSP baseline+audit, sandbox rules, trust capabilities, origin/nonce gates (D14,D38) | CSP enforced in served pages; capability test suite in browser |
| F13 Three.js migration | 7601–7650 | migration report model + known mappings, blockers (D08,D42) | converter fixtures + comparison renders for new mappings |
| F14 Framework adapters | 7651–7700 | adapter lifecycle/leak guard (D18,D40,D45) | React/Vue/Svelte wrapper updates + teardown checks in apps |
| F15 Real-time interaction | 7701–7750 | sphere picking, pointer coalescing, input edges (D12,D30) | interaction acceptance scene at interactive rates |
| F16 XR/WebXR | 7751–7800 | pose/input/session-decision/eye/bounds models (D02,D30,D35) | **no device claim**; WebXR prototype + limitations report on hardware |
| F17 Web audio/video | 7801–7850 | caption cues/validation, A/V drift advice (D09,D17) | codec matrix, camera capture, sync proof in browser |
| F18 Live streaming | 7851–7900 | latency budget/health, bitrate adaptation, access model (D14,D37) | streaming transport prototype + latency report |
| F19 Web testing/matrix | 7901–7950 | matrix summary/gaps, fixture hash/verdict (D11,D21,D23 model,D24 partial) | browser/device matrix execution; fuzz/property runs |
| F20 Deployment/observability | 7951–8000 | cache headers, SW lifecycle, PWA criteria, telemetry redaction, error taxonomy (D10,D16,D33,D36,D44) | deployment runbook, dashboard, real SW registration proof |

## Honest counts

- Workstreams with new model code: 20/20 (F01–F20).
- Cells closed: **0/1000**. This pack is Phase A write-all;
  closure needs Phase B wiring, CI green, and the proof
  artifacts named in `06-web-xr-runtime.md`.
- Dimensions with model-level evidence somewhere in the pack:
  D02, D04, D05, D06, D08, D09, D10, D11, D12, D13, D14, D16,
  D17, D18, D19, D20, D21, D30, D32, D33, D34, D35, D36, D37,
  D38, D39, D40, D42, D43, D44, D45, D46 (32/50, model only).
- Blocked on hardware/browser proof: F02 WebGPU pixels, F10
  device matrix, F16 XR device, F17 codecs/camera, F18
  transport. Blocked on Phase B wiring: everything else.
