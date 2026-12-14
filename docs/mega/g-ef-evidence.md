# Phase G — E+F remaining + D06/D17/D30 cell-grade wiring

Branch `mega/g-ef` off main `0503e37` (2,615/10,000). Domains
E (RM-6001..7000) + F (RM-7001..8000), 40 workstreams, 2,000
cells. Ledger state for E+F before this slice: counted cells
D01/D03/D09/D10/D11/D21/D26 x40 + D02 x28 = **308**, plus
**40 joint D06/D17/D30 mounted instances** (Phase F mounted
one `resolveSurface` plan per workstream in the App Packs
tab and deliberately did not count 120 cells). Uncounted:
**1,692 cells**.

This slice, new files only, **0 newly closed here** (claimed =
pending integrator wiring + CI green; no local builds/tests
were run, CI is the judge):

1. **D06/D17/D30 cell-grade separation (120 cells claimed
   pending).** Each dimension now has its own evidence record
   per workstream with distinct proof fields and a stable
   hash (`evidence3EfCells.ts` / `evidence3_ef_cells.rs`):
   D06 = mounting component + editable + mount counts over a
   48-environment matrix (3 hosts x 4 tiers x session x XR);
   D17 = ARIA role + EN/BN labels + dir rules (bn LTR, ar/he/ur
   RTL) + keyboard contract + focus order + reduced motion;
   D30 = the same 48-env matrix as web-tier evidence + typed
   EF2_* codes + named fallback. **Double-count guard:**
   promoting these 120 cells replaces the 40 Phase F joint
   instances, so the net ledger gain is **+80, not +120**.
   Screen-reader / real-display / mobile / XR-device verdicts
   remain the user's; F02 WebGPU pixels and F16 XR hardware
   stay unclaimed. Rust catalog rows carry no BN label/keyboard
   fields, so that part of D17 proof lives in the TS mirror.
2. **Remaining-dimension tranche (320 cells claimed pending):**
   D13/D15/D16/D20/D24/D34/D36/D44 x40, where the pure logic
   in `evidence3EfRemaining.ts` / `evidence3_ef_remaining.rs`
   is itself the concrete proof (table below), driven by a
   per-workstream profile (memory budget, retention, privacy
   class, telemetry event, named low-resource loss).
3. **Still uncounted after this tranche: 1,252 cells** =
   31 dimensions x40 with named blockers (table below) +
   D02's 12 catalog-only schema names excluded in Phase E.
   Nothing here claims measured D12 performance, D23 goldens,
   hardware/device proof, release/acceptance artifacts, named
   D50 owners, or click-tested D27 tutorials.

If the integrator promotes everything claimed here, E+F goes
from 308 cells + 40 instances to 748 cells (308 + 120 + 320),
a net **+400** on the program ledger (2,615 -> 3,015) once
the 40 instances are retired. Adjudication may count less;
the per-dimension records exist so it can.

## Claimed remaining dimensions (proof = this code)

| Dim | Name | Concrete proof in this slice |
| --- | --- | --- |
| D13 | Memory budget | per-WS surface-state budget (KiB) in PROFILES + BoundedCache cap/eviction/admission logic with tests |
| D15 | Audit and provenance | hash-chained provenance records (ws/dim/actor role/input hash/refs) with tamper/reorder verification |
| D16 | Observability | deterministic agent-readable status snapshot: counts by mount/code/domain over surface plans |
| D20 | Versioning and migration | evidence schema v2->v3 migration preserving cell identity, future versions rejected, all-40 fixtures in tests |
| D24 | Fuzz and property tests | seeded property sweep over ws/host/tier/session/XR/lang asserting surface invariants, per-WS coverage counted |
| D34 | Low-resource fallback | per-WS explicit quality-loss plan under tier/battery/memory pressure; loss is named, never silent |
| D36 | Opt-in telemetry | opt-in gate + content/path stripping + duration bucketing; no event exists without opt-in |
| D44 | Data privacy | per-WS privacy class + retention days + allowlist redaction of records before they leave the surface |

## Per-workstream evidence (40 rows)

Matrix = panel/readonly/blocked over the 48 environments
(EN). Tauri mounts as panel in 16/16 environments for every
workstream. Editable surfaces go readonly in embeds
(`EF2_EMBED_READONLY`) and in browser without session
(`EF2_NO_SESSION`) before tier gates apply, so tier-`none`
blocked counts are small for editable rows — that precedence
is existing Phase F resolver behaviour, recorded here as
matrix fact, not changed by this slice. F16 is the only
surface blocked without XR (`EF2_XR_UNSUPPORTED`).

| WS | Cells | D06 panel (editable) | D17 role / BN label / keyboard | D30 matrix P/R/B + fallback | D13 KiB | D44 class/retention | D36 event | D34 low-resource loss |
| --- | --- | --- | --- | --- | ---: | --- | --- | --- |
| E01 Viewport | RM-6001..6050 | `editor/src/viewportPanel.tsx` (true) | region / ভিউপোর্ট / arrows orbit, F frame-selected | 22/24/2 — readonly WebGL2 preview | 8192 | project/0d | viewport-frame | frame-stream preview at half rate, gizmo math unchanged |
| E02 Scene outliner | RM-6051..6100 | `editor/src/panels.tsx` (true) | tree / দৃশ্য তালিকা / arrows/Home/End in tree | 22/24/2 — readonly flattened tree | 2048 | project/0d | outliner-filter | flattened readonly tree, no drag-reparent |
| E03 Inspector | RM-6101..6150 | `editor/src/fields.tsx` (true) | form / পরিদর্শক / Tab fields, Enter commits | 22/24/2 — readonly values without session | 1024 | project/0d | inspector-commit | readonly values, commits disabled without session |
| E04 Timeline | RM-6151..6200 | `editor/src/panels.tsx` (true) | region / টাইমলাইন / arrows nudge, I/O loop range | 22/24/2 — seek-only player timeline | 4096 | project/0d | timeline-scrub | seek-only timeline, waveform lane dropped |
| E05 Curve editor | RM-6201..6250 | `editor/src/panels.tsx` (true) | region / কার্ভ সম্পাদক / Tab channels, arrows move key | 22/24/2 — readonly curve values | 2048 | project/0d | curve-edit | readonly curve values, tangent handles hidden |
| E06 Material graph | RM-6251..6300 | `editor/src/panelRender.tsx` (true) | region / ম্যাটেরিয়াল গ্রাফ / Tab node list alternative | 22/24/2 — WebGL2-safe subset, drops reported | 4096 | project/0d | material-graph-validate | WebGL2-safe subset only, dropped nodes reported |
| E07 Rig editor | RM-6301..6350 | `editor/src/panelRig.tsx` (true) | tree / রিগ সম্পাদক / arrows in bone tree | 22/24/2 — inspection-only rig view | 2048 | project/0d | rig-validate | inspection-only bone tree, weight paint disabled |
| E08 Asset browser | RM-6351..6400 | `editor/src/assetsPanel.tsx` (true) | grid / সম্পদ ব্রাউজার / arrows in grid, Enter relink | 22/24/2 — manifest-hash delivery (F07) | 8192 | project/30d | asset-query | manifest-hash list, thumbnails dropped |
| E09 Script IDE | RM-6401..6450 | `editor/src/panelScript.tsx` (true) | region / স্ক্রিপ্ট সম্পাদক / F8 next diagnostic | 22/24/2 — no script engine, stated in UI | 4096 | user-content/0d | script-diagnostic | diagnostics list only, no script engine |
| E10 Console and debugger | RM-6451..6500 | `editor/src/panelScript.tsx` (false) | log / কনসোল / Tab filter, errors aria-live | 40/0/8 — worker-message mirror, no eval | 1024 | operational/7d | console-filter | bounded ring shrinks, oldest logs evicted first |
| E11 Command palette | RM-6501..6550 | `editor/src/panels.tsx` (false) | listbox / কমান্ড প্যালেট / arrows/Enter/Escape | 40/0/8 — only dispatchable commands listed | 512 | operational/30d | palette-open | only dispatchable commands listed |
| E12 Undo and history | RM-6551..6600 | `editor/src/panels.tsx` (true) | list / ইতিহাস / Ctrl+Z / Ctrl+Shift+Z | 22/24/2 — session inverse mirror, jobs excluded | 4096 | project/0d | history-jump | session inverse mirror, job history excluded |
| E13 Autosave and recovery | RM-6601..6650 | `editor/src/panels.tsx` (false) | dialog / পুনরুদ্ধার / focus-trapped dialog choices | 40/0/8 — browser storage is F08 scope | 1024 | project/14d | recovery-prompt | recovery candidates capped, hash match still wins |
| E14 Workspace and layout | RM-6651..6700 | `editor/src/panels.tsx` (true) | region / ওয়ার্কস্পেস / roving tabindex tab strips | 22/24/2 — single-column below breakpoint | 512 | operational/90d | layout-preset | single-column layout below breakpoint |
| E15 Accessibility | RM-6701..6750 | `editor/src/panels.tsx` (false) | region / অ্যাক্সেসিবিলিটি / full Tab order, visible focus | 40/0/8 — F11 audit, same contrast pairs | 512 | none/0d | a11y-audit | contrast/label audit stays, live preview dropped |
| E16 Localization | RM-6751..6800 | `editor/src/panels.tsx` (false) | region / স্থানীয়করণ / language toggle keyboard reachable | 40/0/8 — caption lang/dir (F17) | 1024 | operational/90d | locale-switch | EN fallback for missing keys, key names never shown |
| E17 Collaboration and review | RM-6801..6850 | `editor/src/panels.tsx` (true) | list / পর্যালোচনা / Tab threads, Enter resolve | 22/24/2 — pack_api thread shape, presence needs transport | 2048 | user-content/180d | review-thread | thread list readonly, presence dropped |
| E18 Performance and UX | RM-6851..6900 | `editor/src/panelPerf.tsx` (false) | table / পারফরম্যান্স / stats as text table | 40/0/8 — pack_capability tiers (F10 ceilings) | 512 | operational/7d | perf-stats | stats as text table, charts dropped |
| E19 Plugin UI | RM-6901..6950 | `editor/src/panelPlugin.tsx` (true) | list / প্লাগইন / Tab enable/disable toggles | 22/24/2 — declarative only, subprocess native-only | 1024 | operational/30d | plugin-toggle | declarative panels only, subprocess native-only |
| E20 Editor testing and telemetry | RM-6951..7000 | `editor/src/panels.tsx` (false) | region / পরীক্ষা ও টেলিমেট্রি / tour keyboard operable/skippable | 40/0/8 — redaction mirror, no transport claimed | 512 | none/0d | onboarding-step | tour text-only, telemetry stays opt-in |
| F01 WASM core | RM-7001..7050 | `editor/src/panelWeb.tsx` (false) | status / WASM কোর / status text, fallback instructions | 32/8/8 — zero-import raw ABI v2 host | 16384 | operational/0d | wasm-load | zero-import raw ABI host, memory budget hard-capped |
| F02 WebGPU runtime | RM-7051..7100 | `editor/src/panelWeb.tsx` (false) | region / WebGPU রানটাইম / quality menu keyboard operable | 32/8/8 — WebGPU>WebGL2>Canvas2D, pixels unproven | 8192 | operational/0d | tier-select | WebGPU>WebGL2>Canvas2D chain, pixels unproven |
| F03 WebGL2 fallback | RM-7101..7150 | `editor/src/panelWeb.tsx` (false) | status / WebGL2 ফলব্যাক / reduced-feature list as text | 32/8/8 — CI-proven SwiftShader tier, matrix owed | 4096 | operational/0d | webgl2-fallback | reduced feature set listed as text |
| F04 JS/TS API | RM-7151..7200 | `editor/src/panelWeb.tsx` (false) | region / JS/TS এপিআই / examples keyboard-runnable | 32/8/8 — ES module over WASM ABI | 1024 | operational/0d | api-call | ES module over WASM ABI, examples still runnable |
| F05 Embed/player | RM-7201..7250 | `editor/src/panelWeb.tsx` (false) | region / প্লেয়ার / full keyboard map, caption toggle | 32/8/8 — sandboxed iframe embed | 4096 | project/0d | player-seek | sandboxed embed, captions and keyboard stay |
| F06 Browser editor | RM-7251..7300 | `editor/src/panelWeb.tsx` (true) | region / ব্রাউজার সম্পাদক / E15 keyboard/focus contract | 20/26/2 — WASM core, heavy editing routes native | 8192 | project/0d | browser-edit | heavy editing routes native, selection stays |
| F07 Asset delivery | RM-7301..7350 | `editor/src/panelWeb.tsx` (false) | progressbar / সম্পদ সরবরাহ / progress announced, retry reachable | 32/8/8 — HTTP range + bounded retry | 8192 | operational/7d | asset-delivery | range streaming with bounded retry, progress announced |
| F08 Storage and caching | RM-7351..7400 | `editor/src/panelWeb.tsx` (true) | region / স্টোরেজ ও ক্যাশ / usage text, clear confirmed | 20/26/2 — OPFS>IndexedDB>memory | 16384 | project/30d | cache-evict | OPFS>IndexedDB>memory, LRU eviction by bytes |
| F09 Web workers | RM-7401..7450 | `editor/src/panelWeb.tsx` (false) | status / ওয়েব ওয়ার্কার / failure as text status | 32/8/8 — pool from concurrency probe, main-thread fallback | 4096 | operational/0d | worker-task | main-thread fallback, queue stays bounded |
| F10 Mobile performance | RM-7451..7500 | `editor/src/panelWeb.tsx` (false) | region / মোবাইল পারফরম্যান্স / tier changes announced | 32/8/8 — probe initial tier, ceilings hard-cap | 2048 | operational/0d | quality-adapt | thermal/battery ceilings hard-cap the tier |
| F11 Web accessibility | RM-7501..7550 | `editor/src/panelWeb.tsx` (false) | region / ওয়েব অ্যাক্সেসিবিলিটি / Tab order, seek by keyboard | 32/8/8 — DOM-first controls over canvas | 512 | none/0d | web-a11y-audit | DOM-first controls over canvas, autoplay off |
| F12 Security and CSP | RM-7551..7600 | `editor/src/panelSecurity.tsx` (false) | status / নিরাপত্তা ও CSP / notices plain text EN/BN | 32/8/8 — CSP baseline + sandbox tokens, enforcement owed | 512 | operational/30d | csp-notice | CSP baseline + sandbox tokens, notices plain text |
| F13 Three.js migration | RM-7601..7650 | `editor/src/panelWeb.tsx` (false) | table / Three.js মাইগ্রেশন / report text table | 32/8/8 — converter targets WASM player | 2048 | project/0d | migration-report | report table only, converter targets WASM player |
| F14 Framework adapters | RM-7651..7700 | `editor/src/panelWeb.tsx` (false) | region / ফ্রেমওয়ার্ক অ্যাডাপ্টার / focus restored on unmount | 32/8/8 — thin wrappers over F04 API | 1024 | operational/0d | adapter-mount | thin wrappers over F04 API, focus restored |
| F15 Real-time interaction | RM-7701..7750 | `editor/src/panelWeb.tsx` (true) | region / রিয়েল-টাইম মিথস্ক্রিয়া / keyboard picking alternative | 20/26/2 — main-thread input, worker picking large scenes | 2048 | project/0d | pick | main-thread input, keyboard picking alternative |
| F16 XR and WebXR | RM-7751..7800 | `editor/src/panelWeb.tsx` (false) | region / XR ও WebXR / non-XR fallback identical content | 24/4/20 — optional tier, no device claim | 8192 | operational/0d | xr-session | non-XR player with identical content, no device claim |
| F17 Web audio/video | RM-7801..7850 | `editor/src/panelWeb.tsx` (false) | region / ওয়েব অডিও/ভিডিও / volume/captions keyboard control | 32/8/8 — WebAudio clock master, codec matrix owed | 4096 | project/0d | caption-toggle | WebAudio clock master, codec matrix owed |
| F18 Live streaming | RM-7851..7900 | `editor/src/panelWeb.tsx` (false) | status / লাইভ স্ট্রিমিং / latency/status as text | 32/8/8 — transport prototype owed | 4096 | operational/0d | stream-health | bitrate ladder drops first, latency shown as text |
| F19 Web testing and matrix | RM-7901..7950 | `editor/src/panelProof.tsx` (false) | table / ওয়েব পরীক্ষা / report table, not colour-only | 32/8/8 — headless Chrome WebGL2 CI, device matrix owed | 1024 | operational/30d | matrix-run | headless WebGL2 matrix, device matrix owed |
| F20 Web deployment and observability | RM-7951..8000 | `editor/src/panelWeb.tsx` (false) | status / ওয়েব ডিপ্লয়মেন্ট / error pages plain text EN/BN | 32/8/8 — static hosting + CDN, offline plan | 1024 | operational/30d | deploy-check | static hosting + CDN, offline plan, plain-text errors |

Subject/refs per workstream are in the Phase F catalog
(`editor/src/evidence2EfCatalog.ts` `WORKSTREAM_ROWS`, refs
verified in-tree at Phase F) and are carried into the D06
proof records; D15 provenance records chain ws/dim/actor
role/input hash/refs, D16 snapshots count mounts/codes/
domains over plans, D20 migrates v2 evidence records to v3
preserving cell identity for all 40 workstreams, and D24's
seeded sweep (mulberry32 in TS, xorshift64* in Rust) asserts
surface invariants over random host/tier/session/XR/lang
with per-workstream coverage counted.

## Still uncounted: named blockers (31 dims x40 + D02 x12)

| Dim | Name | Blocker (concrete proof still owed) |
| --- | --- | --- |
| D02 | Domain model and schema (12 of 40) | catalog-only schema names excluded in Phase E; count only when they are real code symbols |
| D04 | Command and session API | per-WS command coverage not audited against the live session registry for E+F |
| D05 | RMScript API | no per-WS RMScript binding proven; several workstreams correctly have none |
| D07 | Agent and MCP tool | tool schema + approval gate per workstream not proven |
| D08 | Import and export | round-trip fixtures with loss reporting not run per workstream |
| D12 | Performance budget | model-not-measured; frame/load numbers belong to user hardware and real browsers |
| D14 | Security and capability | capability enforcement in the served/host surface not proven per workstream |
| D18 | Undo and recovery | crash-safe restoration not exercised per workstream |
| D19 | Collaboration and diff | concurrent-edit transport and merge not proven per workstream |
| D22 | Integration tests | real session/renderer/browser path per workstream not run in this slice |
| D23 | Golden fixtures | goldens not produced and judged per workstream (image/frame goldens need human/hardware verdict) |
| D25 | CI gate | this branch is unverified until integrator declares Rust mods and CI is green |
| D27 | Tutorial and example | steps described in Phase E, not click-tested in the shipped UI for all 40 |
| D28 | Template and preset | shipped preset/template per workstream not proven |
| D29 | CLI surface | machine-readable CLI per workstream not proven |
| D31 | Native runtime surface | real-display Tauri verdict is the user's |
| D32 | Distributed worker surface | worker-host execution (leases/retries/artifacts) not proven per workstream |
| D33 | Cache and streaming | real cache/CDN invalidation behaviour not proven (D13 bounds the local cache only) |
| D35 | Quality tiers | preview/review/final tier pixels not judged per workstream |
| D37 | Cost controls | estimate/budget/approval-threshold enforcement not proven |
| D38 | Approval gates | destructive/expensive/external gate not exercised end to end per workstream |
| D39 | Backup and recovery | snapshot/restore drill not run per workstream |
| D40 | Concurrency | concurrent execution and stale-state rejection not proven per workstream |
| D41 | Plugin and extension boundary | example plugin hosting proof owed (E19/F14 are the boundary owners) |
| D42 | Interoperability and DCC | converter fixtures and comparison renders owed |
| D43 | Asset pipeline | identity/hash/relink/license pipeline execution not proven per workstream |
| D45 | API compatibility | versioned-contract compatibility test suite per workstream owed |
| D46 | Deprecation | no deprecated E+F surface exercised through a migration window |
| D47 | Release gate | no release cut from this slice; gate checklist not run |
| D48 | Acceptance demo | end-to-end demo not executed/click-tested per workstream |
| D49 | Proof artifact | signed evidence bundle not produced |
| D50 | Ownership and runbook | owner is a named role, not a named person; assignment is the human's decision |

## Integrator wiring

1. `crates/rm-web/src/lib.rs`: `pub mod evidence3_ef_cells;
   pub mod evidence3_ef_remaining;` (remaining depends on
   cells for `evidence_hash`; both depend on the Phase F
   `evidence2_ef_*` modules already declared).
2. Editor: the TS modules are pure logic over the Phase F
   catalog/resolver; optionally surface `allCellEvidence()`
   / `statusSnapshot()` in the Packs tab next to
   `EfSurfacePanel` so the cell-grade records are visible in
   the shipped UI (not required for the logic proof, required
   before claiming a mounted D06/D17/D30 *cell* surface beyond
   the Phase F panel).
3. CI green (vitest + Rust), then ledger promotion per
   dimension only for cells actually wired, retiring the 40
   joint instances if D06/D17/D30 cells are promoted.

