# Plan 3 Domain E — Editor & HCI pack (RM-6001..7000)

Phase A writer slice, branch `mega/editor` off `mega-write-all`.
Status: **code-exists, unverified** — no local build/test was run
(workspace law: GitHub Actions CI is the only judge). Nothing here
counts as closed in `PROGRAM_STATUS.md` until CI is green on the
merged commit and the editor is wired to these modules.

Scope honoured: new files only (`editor/src/pack*.ts`,
`editor/src/pack*.test.ts`, this doc). No `App.tsx` edits, no new
dependencies (existing `package.json` only: react, @tauri-apps/api,
vitest/typescript/vite dev). All modules are pure, DOM-free
TypeScript; clocks/IO/rendering stay with the app, so every
function is unit-testable under vitest.

## Files

| File | Lines | Tests | Covers |
| --- | ---: | ---: | --- |
| `editor/src/packViewport.ts` | 458 | 14 | E01 viewport, E02 outliner |
| `editor/src/packTimeline.ts` | 373 | 11 | E04 timeline, E05 curve editor |
| `editor/src/packCommands.ts` | 341 | 10 | E11 palette/shortcuts, E12 undo/macros |
| `editor/src/packLayout.ts` | 323 | 9 | E13 autosave/recovery, E14 layout, E18 perf, E19 plugin UI, E20 telemetry |
| `editor/src/packAccess.ts` | 324 | 9 | E15 accessibility, E16 localization, onboarding |
| `editor/src/packInspector.ts` | 476 | 8 | E03 inspector, E06 material graph, E07 rig, E08 assets, E09 diagnostics, E10 console, E17 review |
| Total | 2,295 + 758 test | 61 | |

## Workstream map (honest)

Cell = workstream × dimension (see `analysis/plan-3/00-dimensions.md`).
"Logic exists" means the pure model + unit tests are written; it
does **not** mean the panel is wired, the session/MCP surface
exists, or a human has seen it. Real-display, screen-reader and
real-device verdicts are the user's, per standing law.

| WS | Range | Logic written here | Still remaining (not claimed) |
| --- | --- | --- | --- |
| E01 Viewport | RM-6001–6050 | Orbit camera + clamp, pan/dolly/named views, frame-bounds/fit distance, NDC rays, ray-AABB picking, ground plane, gizmo axis-drag/angle/scale math, snapping (hard+soft), marquee | Live 3D navigation in app, GPU viewport, overlay rendering, quality modes, interaction test suite on real display |
| E02 Outliner | RM-6051–6100 | Flatten with expansion, visibility/lock cascade, filter-keeps-ancestors, path/subtree cycle guard, group-by-kind | Drag-reparent UI, virtualized large hierarchies, rename/multi-edit wiring |
| E03 Inspector | RM-6101–6150 | Field schema validation (number/int/bool/string/enum/color/vec3), numeric input parse, grouping, mixed multi-select values, dotted-path get/set, changed-field diff | Schema generation per model type, rendered controls, session edit dispatch |
| E04 Timeline | RM-6151–6200 | Frame/time/timecode, view window zoom/pan/fit, nice ruler ticks, clip move/trim/split/ripple insert+delete, overlap detection, markers, snap, playback loop/stop model | Track/clip rendering, drag interactions, audio waveforms, shot lane UI |
| E05 Curve editor | RM-6201–6250 | Key upsert/move/scale/delete, step/linear/flat/auto (Catmull-Rom hermite)/cubic-bezier evaluation, value range, greedy key simplification, bake, active channels | Curve canvas, tangent handle dragging, multi-channel selection UI, golden states |
| E06 Material graph | RM-6251–6300 | Port types + widening rules, graph validation (unknown node/port, type mismatch, double-fed input, cycle), topo sort, downstream recompile set | Node canvas, live preview, shader compile errors surfacing |
| E07 Rig editor | RM-6301–6350 | Bone children/depth, rig validation (dup/missing parent/self/cycle/negative length), skin-weight normalization with influence cap | Skeleton viewport, weight painting, IK/constraint inspectors, pose tools |
| E08 Asset browser | RM-6351–6400 | Query (text/kind/tag/missing) + sort, kind counts, byte formatting, relink scoring/best-match, hash duplicate groups | Thumbnails/preview, import wizard wiring, drag-drop, file IO |
| E09 Script IDE | RM-6401–6450 | Diagnostic sort + severity counts | Editor component, completion, go-to-definition, LSP wiring in UI |
| E10 Console/debugger | RM-6451–6500 | Bounded log ring buffer + level/text filter | Breakpoints, stepping, variable inspection, safe eval UI |
| E11 Command palette | RM-6501–6550 | Fuzzy subsequence scoring, palette ranking (favorites/recents/usage/context), recents/favorites, discoverability audit, shortcut parse/normalize/aliases, per-context conflict detection, rebind with clash rejection, two-key chords, cheat sheet | Palette UI, global key handling, registry coverage report vs session commands |
| E12 Undo/history | RM-6551–6600 | History push/undo/redo, redo-tail drop, coalescing window, cap eviction, jump plan, checkpoints, macro validate/compress | Binding to real edit journal, history panel UI, persistence |
| E13 Autosave/recovery | RM-6601–6650 | Autosave decision policy (interval/idle/max-dirty), recovery candidate ranking (hash>dirty>newest), prompt text | Actual file writes, crash simulation, recovery dialog |
| E14 Workspace/layout | RM-6651–6700 | Dock tree (tabs/split), activate/remove/move/resize, validation, serialize/deserialize with shape checks, preset diff, breakpoints + panel hiding | Drag docking UI, saved-layout persistence, role presets in app |
| E15 Accessibility | RM-6701–6750 | WCAG contrast ratio/levels, theme pair audit, focus order, next-focus wrap, roving tabindex, arrow/Home/End navigation, label audit, reduced-motion durations, font-scale clamp | Screen-reader pass, real focus-visible styling, audit on rendered UI (user verdict) |
| E16 Localization | RM-6751–6800 | RTL language direction, logical alignment, text-direction detection (incl. Bengali block), bidi isolation, plural rules (en/bn/ar/ru/uk/ja/zh/ko), Bengali digit conversion, translator fallback+interpolation+plural keys+missing tracking, dictionary coverage | Full EN/BN string extraction, RTL layout fixtures on screen, subtitle shaping checks |
| E17 Collaboration/review | RM-6801–6850 | Open/resolved thread counts, comments at frame, orphaned-anchor detection, resolve | Presence, approvals, diff UI, sync transport |
| E18 Performance/UX | RM-6851–6900 | Frame stats (mean/p50/p95/max/over-budget), percentile, quality-tier suggestion, bounded LRU cache | Measured editor frame-time benchmark, playback/render responsiveness proof |
| E19 Plugin UI | RM-6901–6950 | Plugin panel registration validation (kebab ids, duplicate, api version, capability allowlist) | Sandboxed panel hosting, example plugin, lifecycle |
| E20 Testing/telemetry | RM-6951–7000 | Telemetry sanitizer (content-key/path stripping, opt-in gate), onboarding tour model (advance/back/skip/progress/resume) | UI test suite, telemetry transport, opt-in consent UI |

## Dimensions touched vs not

- Touched by this slice (logic + unit tests): D02 model/schema,
  D09 validation, D11 determinism (no clocks/randomness inside),
  D13 bounded caches/buffers, D17 accessibility/localization
  helpers, D18 undo/recovery models, D21 unit tests, D26 this doc.
- Not touched / not claimed: D04 session API, D05 RMScript API,
  D06 rendered editor surface, D07 MCP tools, D08 import/export,
  D12 measured performance, D14 sandbox enforcement, D22
  integration tests, D23 golden fixtures, D24 fuzz, D25 CI gate
  (pending merge), D27–D50 enable/harden/govern/prove/own.

## Remaining to close Domain E

1. CI green on merged `mega-write-all` (typecheck + vitest).
2. Wire modules into panels/App (separate slice; App.tsx was
   out of scope here) and session/MCP surfaces where the plan
   requires them.
3. Interaction/golden/a11y fixtures on a real display — user's
   verdict, not claimed here.
4. Only then promote cells in `PROGRAM_STATUS.md`, per dimension,
   with evidence links. Until then: 0 of RM-6001..7000 newly
   closed by this slice; logic code-exists for all 20 workstreams.
