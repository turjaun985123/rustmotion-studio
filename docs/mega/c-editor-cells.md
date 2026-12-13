# Phase C — Editor panels for packs (D06 surfaces)

Branch `mega/c-editor` off main `8d75bbe` (1294/10000).
Status: **code-exists, unverified** — no local build/test was run
(workspace law: GitHub Actions CI is the only judge). Nothing here
counts as closed in `PROGRAM_STATUS.md` until CI is green on the
merged commit, the integrator mounts the panels in `App.tsx`, and
the dispatch commands are cross-checked against the live session
registry (surfaces-guide promotion recipe: `model_only` → `wired`
→ `ci_verified` → `closed`).

Scope honoured: new files only (`editor/src/panel*.tsx`,
`editor/src/panelPanels.test.tsx`, this doc). No `App.tsx` edits,
no new dependencies. Panels reuse existing pack logic
(`packCommands`, `packInspector`, `packLayout`, `packAccess`,
`finishing`, `script`, `web`, `collab` types) instead of
reimplementing it.

## Panel contract (all 12)

- Props: `{ lang: "en" | "bn", onDispatch?, ...data }`. Data is
  injected; panels do no IO, probing, clocks or execution.
- **No UI-only mutations** (surfaces-guide D06 / RM-1600): every
  mutating button carries `data-command="<slug>_apply"` and calls
  `onDispatch(command, args)`; the integrator wires that to the
  typed session command so journal/undo/approval rules apply.
  Floor names follow the guide (`<slug>_inspect`/`<slug>_apply`);
  real session commands with better names win at wiring time.
- **Undo honesty**: each mutation shows an undo hint, or
  "not undoable — confirmation required" for cancel/export/
  retention changes. Without `onDispatch`, buttons are disabled
  and labelled read-only preview — a preview never fakes an edit.
- **EN/Bangla chrome**: per-panel dictionaries through
  `packAccess.makeTranslator` (English fallback); coverage test
  asserts 100% Bangla keys for every panel. Project content is
  never translated.
- **Aria**: labelled `<section aria-labelledby>`, real
  buttons/inputs/selects/textareas with labels, `role="status"` /
  `role="alert"` for empty/issue states, `role="progressbar"`
  with values in the pipeline panel, table row headers in web.
  Screen-reader and real-display verdicts remain the user's.

## Files

| File | Panel | Logic reused |
| --- | --- | --- |
| `panelShared.tsx` | shell, dispatch button, metrics, issue list, progress, registry | `packAccess` translator/coverage |
| `panelAgent.tsx` | Agent studio | `packCommands` rank/audit/macro-validate |
| `panelPipeline.tsx` | Pipeline jobs | `packInspector.LogBuffer` |
| `panelPerf.tsx` | Performance | `packLayout.frameStats`/`suggestQualityTier` |
| `panelSecurity.tsx` | Security & capabilities | `packAccess.auditLabels`, `packLayout` telemetry sanitize/opt-in |
| `panelPlugin.tsx` | Plugins | `packLayout.validatePluginPanel`, `collab.PluginInfo` |
| `panelTrust.tsx` | Trust & privacy | `packInspector.threadCounts`, `packAccess.dictionaryCoverage` |
| `panelProof.tsx` | Proof gates | `packInspector` diagnostic sort/counts |
| `panelProduction.tsx` | Production & delivery | `finishing` presets/caption CPS/commands |
| `panelScript.tsx` | RMScript | `script` sample/output/demo honesty, diagnostics |
| `panelRender.tsx` | Render graph | `packInspector` graph validate/topo/downstream |
| `panelRig.tsx` | Rig | `packInspector` rig validate/depth/weights |
| `panelWeb.tsx` | Web runtime | `web` tier/bundle/embed/deep-link |
| `panelPanels.test.tsx` | SSR tests (14) | `react-dom/server`; no jsdom in `package.json` |

## D06 cell mapping

D06 = Editor surface. Cell for workstream *n* of a domain is
`domainBase + (n-1)*50 + 5`. A panel is the D06 surface for its
domain's 20 workstreams collectively; it does **not** by itself
close 20 cells — per-workstream closure still needs the wired
session command, CI evidence and ledger entry per cell.

| Panel | Domain | D06 cells surfaced (20) | Notes |
| --- | --- | --- | --- |
| agent | A Agentic Studio (RM-2001..3000) | RM-2006, 2056, …, 2956 | approval dispatch = A12 surface |
| script | B Script Runtime (RM-3001..4000) | RM-3006, 3056, …, 3956 | run/dry-run dispatch |
| render | C 3D/Render (RM-4001..5000) | RM-4006, 4056, …, 4956 | graph validation surface |
| perf | C/F performance (D12 at D06) | subset of C/F D06 above | samples caller-supplied; no hardware claim |
| rig | D Rig/Anim/Sim (RM-5001..6000) | RM-5006, 5056, …, 5956 | complements existing `RigPanel` in `panels.tsx` |
| web | F Web/XR (RM-7001..8000) | RM-7006, 7056, …, 7956 | caps injected; no WebGPU proof claimed |
| pipeline | G Production/Cloud (RM-8001..9000) | RM-8006, 8056, …, 8956 | shared with production; integrator splits WS |
| production | G Production/Cloud | same G D06 set | delivery/finishing surface |
| security | H Trust/Ecosystem (RM-9001..10000) | RM-9006, 9056, …, 9956 | capability + telemetry consent |
| trust | H Trust/Ecosystem | same H D06 set | privacy/retention surface |
| plugin | H + E19 plugin UI (RM-6901..6950) | H D06 set + RM-6906 | registration validation |
| proof | cross-domain D21–D25/D47–D49 at D06 | no own D06 range | reports gate evidence; CI remains judge |

Domain E (editor, RM-6001..7000) D06 cells are the pre-existing
panels plus this pack's shell; `editor-cells.md` already maps
E01–E20 logic. This slice adds the missing pack-domain surfaces,
not a second editor.

## Integrator checklist (remaining)

1. Mount panels in `App.tsx` dock layout (ids in
   `PANEL_REGISTRY`); feed real session data as props.
2. Wire `onDispatch` to typed session commands; replace floor
   `<slug>_apply` names where real commands exist, and record the
   cross-check as `wired` evidence per surfaces-guide.
3. CI green on merged commit (typecheck + vitest incl.
   `panelPanels.test.tsx`) → `ci_verified`.
4. User verdicts: real-display layout, screen reader, Bangla
   shaping on screen. Only then promote D06 cells in the ledger,
   per workstream, with evidence links.
