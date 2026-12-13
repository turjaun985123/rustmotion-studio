# Phase E — E+F per-workstream evidence (40 workstreams x 8 dimensions)

Branch `mega/e-ef` off main `0487a33`. Domains E (Editor & HCI, RM-6001..7000) and F (Web/XR/runtime, RM-7001..8000), workstreams E01..E20 + F01..F20 from `analysis/plan-3/05-editor-hci.md` / `06-web-xr-runtime.md`, dimensions from `00-dimensions.md`.

Dimensions evidenced concretely per workstream: **D01** outcome/scope, **D02** model/schema, **D06** editor surface, **D17** accessibility/localization, **D26** documentation, **D27** tutorial/example, **D30** web runtime surface, **D50** ownership/runbook. That is 40 x 8 = **320 evidence cells described**.

**Claimed honest:** this document plus `editor/src/evidenceEfCatalog.ts` and `crates/rm-web/src/evidence_ef_catalog.rs` (same grid as data, audited by tests) describe the evidence. They do **not** close 320 cells by themselves: closure needs CI green on the merged commit, the named surfaces wired (several are model/panel logic today, see `editor-cells.md` / `web-cells.md`), and user verdicts for real-display, screen-reader, mobile and XR claims. D50 names an owner **role** per workstream; assigning a named person per role is remaining integrator work, so D50 is evidenced-but-not-owned until then. D27 steps run against the demo project / existing pack logic; they are not yet click-tested tutorials in the shipped UI for every workstream.

Panel context sources (the other half of this slice) are documented in `docs/mega/e-ef-cells.md` and implemented in `editor/src/evidenceEfContext.ts` + `crates/rm-web/src/evidence_ef_context.rs`.

## Domain E — Editor & HCI (RM-6001..7000)

### E01 Viewport (RM-6001..6050)

- D01 outcome: Animator orbits, picks and gizmo-edits the live scene without leaving the editor. Non-goal: No final-quality render claim from the preview tier. Target user: animator.
- D02 schema: ViewportState v1 (camera, selection, gizmo mode). Invariants: distance and pitch stay clamped; picking ray and marquee use the same NDC transform.
- D06 surface: Viewport panel: orbit/pan/dolly, named views, gizmo overlay, quality-mode selector.
- D17 accessibility/localization: Keyboard orbit/frame-selected, visible focus ring, gizmo mode announced, EN/BN labels.
- D26 documentation: `docs/VIEWPORT.md` plus this section.
- D27 tutorial: 1) Open demo project. 2) frame selection, drag X gizmo with snap on, undo.
- D30 web runtime: Browser demo is read-only preview; Tauri viewport is authoritative, WebGL2 fallback labelled.
- D50 ownership/runbook: owner role `editor-viewport` (named person to assign). If picking drifts: check NDC aspect, rerun packViewport tests in CI, escalate to render owner.

### E02 Scene outliner (RM-6051..6100)

- D01 outcome: Large hierarchies stay searchable and safe to reparent. Non-goal: No silent deletion of locked or referenced nodes. Target user: scene assembler.
- D02 schema: OutlinerNode v1 (uid, parent, kind, visible, locked). Invariants: parent graph is acyclic; filter keeps ancestors of matches.
- D06 surface: Outliner tree with search, group-by-kind, visibility/lock toggles.
- D17 accessibility/localization: Tree role with arrow/Home/End navigation, expanded state announced, Bangla node names untruncated.
- D26 documentation: `docs/EDITOR.md` plus this section.
- D27 tutorial: 1) Filter demo scene by kind. 2) hide a group, verify children cascade, clear filter.
- D30 web runtime: Web review shows same flattened order; editing disabled without session.
- D50 ownership/runbook: owner role `editor-outliner` (named person to assign). Cycle report: capture uid path, block reparent, escalate to session owner.

### E03 Inspector (RM-6101..6150)

- D01 outcome: Every model type edits through schema-validated fields, never raw JSON. Non-goal: No unvalidated free-form property writes. Target user: animator / TD.
- D02 schema: FieldSchema v1 (path, kind, range, enum, group). Invariants: values validate before dispatch; multi-select mixed values never overwrite untouched fields.
- D06 surface: Inspector panel grouped by schema with mixed-value indicator.
- D17 accessibility/localization: Each control labelled with unit and range; errors linked via aria-describedby; BN numerals accepted.
- D26 documentation: `docs/EDITOR.md` plus this section.
- D27 tutorial: 1) Select two objects. 2) change shared opacity, confirm mixed field stays mixed.
- D30 web runtime: Browser inspector is read-only unless session bridge present; values mirror session state.
- D50 ownership/runbook: owner role `editor-inspector` (named person to assign). Schema drift: compare FieldSchema against rm-core model, add fixture, escalate to model owner.

### E04 Timeline (RM-6151..6200)

- D01 outcome: Tracks, clips, keys, markers and playback share one frame-accurate timeline. Non-goal: No second hidden playhead per panel. Target user: editor / animator.
- D02 schema: TimelineView v1 (window, clips, markers, loop). Invariants: clip trim never inverts range; ripple preserves relative offsets.
- D06 surface: Timeline panel: ruler, clip drag/trim/split, marker lane, loop controls.
- D17 accessibility/localization: Playhead frame announced; keyboard nudge/trim; timecode in EN or BN digits.
- D26 documentation: `docs/EDITOR.md` plus this section.
- D27 tutorial: 1) Split a clip at playhead. 2) ripple-delete gap. 3) play loop range.
- D30 web runtime: Web player seeks same frame numbers; editing needs browser-editor session (F06).
- D50 ownership/runbook: owner role `editor-timeline` (named person to assign). Overlap after ripple: export clip list, run packTimeline tests, escalate to animation owner.

### E05 Curve editor (RM-6201..6250)

- D01 outcome: Multi-channel curves and tangents are precise and responsive. Non-goal: No baking that destroys source keys without a copy. Target user: animator.
- D02 schema: CurveChannel v1 (keys, tangents, interpolation). Invariants: key times strictly increasing; evaluation deterministic at key times.
- D06 surface: Curve canvas with channel list, tangent handles, simplify/bake actions.
- D17 accessibility/localization: Channel list keyboard-operable; selected key values editable as numbers; reduced-motion disables smoothing animation.
- D26 documentation: `docs/ANIMATION.md` plus this section.
- D27 tutorial: 1) Add three keys. 2) switch linear to auto. 3) bake a copy and compare values.
- D30 web runtime: Web shows curve values read-only; evaluation math shared with packTimeline.
- D50 ownership/runbook: owner role `editor-curves` (named person to assign). Value jump: capture channel JSON, check tangent mode, escalate to animation owner.

### E06 Material graph (RM-6251..6300)

- D01 outcome: Visual material authoring with live preview and compile errors at the node. Non-goal: No shader code injection through node parameters. Target user: look artist.
- D02 schema: MaterialGraph v1 (nodes, typed ports, edges). Invariants: graph is acyclic; each input has at most one driver; port widening only per table.
- D06 surface: Node canvas, port drag, downstream recompile highlight, error badges.
- D17 accessibility/localization: Node list alternative to canvas; ports labelled by type; errors not colour-only.
- D26 documentation: `docs/RENDERING.md` plus this section.
- D27 tutorial: 1) Wire colour into emissive. 2) force a type mismatch. 3) read the node error.
- D30 web runtime: Web preview uses WebGL2-safe subset; unsupported nodes reported, not dropped silently.
- D50 ownership/runbook: owner role `editor-materials` (named person to assign). Compile error without node id: capture graph, escalate to render owner.

### E07 Rig editor (RM-6301..6350)

- D01 outcome: Skeleton, weights, constraints and IK are inspectable before animation. Non-goal: No auto-skinning that silently drops influences. Target user: rigger.
- D02 schema: RigModel v1 (bones, parents, weights, constraints). Invariants: bone parents acyclic; weights normalise with influence cap.
- D06 surface: Rig panel: bone tree, weight table, constraint list, pose reset.
- D17 accessibility/localization: Bone tree keyboard navigable; weight values numeric; BN bone names preserved.
- D26 documentation: `docs/RIGGING.md` plus this section.
- D27 tutorial: 1) Load demo rig. 2) inspect a bone chain. 3) renormalise weights and check sum.
- D30 web runtime: Web rig view is inspection-only; pose evaluation shared, editing native-first.
- D50 ownership/runbook: owner role `editor-rig` (named person to assign). Weight sum drift: export weights, run packInspector rig tests, escalate to rig owner.

### E08 Asset browser (RM-6351..6400)

- D01 outcome: Search, preview, import and relink production assets with hash identity. Non-goal: No import that copies without recording source and hash. Target user: producer / animator.
- D02 schema: AssetItem v1 (id, kind, hash, tags, missing). Invariants: duplicate hashes group together; relink candidate scoring is deterministic.
- D06 surface: Asset grid/list, kind counts, missing filter, relink dialog.
- D17 accessibility/localization: Grid keyboard navigable; missing state text not icon-only; file sizes localised.
- D26 documentation: `docs/ASSETS.md` plus this section.
- D27 tutorial: 1) Filter missing assets. 2) relink one by best match. 3) verify hash group.
- D30 web runtime: Web delivery uses manifest hashes (F07); browser import needs File System Access or upload fallback.
- D50 ownership/runbook: owner role `editor-assets` (named person to assign). Relink mismatch: compare hashes, never force, escalate to asset-pipeline owner.

### E09 Script IDE (RM-6401..6450)

- D01 outcome: RMScript editing with diagnostics, completion and navigation in-editor. Non-goal: No script execution from the editor surface without capability check. Target user: technical artist.
- D02 schema: Diagnostic v1 (span, severity, code, message). Invariants: diagnostics sort by span then severity; stale results tagged with source version.
- D06 surface: Script panel: editor, diagnostic list, dry-run/run actions.
- D17 accessibility/localization: Diagnostic list keyboard reachable; severity text plus icon; Bangla strings in scripts preserved.
- D26 documentation: `docs/RMSCRIPT.md` plus this section.
- D27 tutorial: 1) Introduce a typo. 2) jump from diagnostic to span. 3) dry-run fixed script.
- D30 web runtime: Browser demo has no script engine and says so; WASM script surface is F01/F04 scope.
- D50 ownership/runbook: owner role `editor-script` (named person to assign). Wrong span: capture source+diagnostic, escalate to script owner.

### E10 Console and debugger (RM-6451..6500)

- D01 outcome: Script logs and inspection are bounded and safe during a run. Non-goal: No unbounded log growth or eval of arbitrary host code. Target user: technical artist.
- D02 schema: LogBuffer v1 (bounded ring, level, timestamp). Invariants: buffer never exceeds cap; filter never mutates stored entries.
- D06 surface: Console panel with level/text filter and bounded scrollback.
- D17 accessibility/localization: Log region aria-live polite for errors only; filter labelled EN/BN.
- D26 documentation: `docs/RMSCRIPT.md` plus this section.
- D27 tutorial: 1) Run script with logs. 2) filter to errors. 3) confirm oldest entries evicted at cap.
- D30 web runtime: Web console mirrors worker messages; no main-thread eval.
- D50 ownership/runbook: owner role `editor-console` (named person to assign). Log flood: lower cap, capture level counts, escalate to script owner.

### E11 Command palette (RM-6501..6550)

- D01 outcome: Every command is discoverable and keyboard-accessible with conflict-free shortcuts. Non-goal: No command reachable only by mouse. Target user: all editor users.
- D02 schema: CommandRegistry v1 (id, title, context, shortcut). Invariants: shortcut conflicts detected per context; rebind rejects clashes.
- D06 surface: Palette overlay with fuzzy ranking, recents, favorites, cheat sheet.
- D17 accessibility/localization: Palette is a labelled listbox; shortcut text readable by screen reader; BN titles searchable.
- D26 documentation: `docs/EDITOR.md` plus this section.
- D27 tutorial: 1) Open palette. 2) fuzzy-search undo. 3) rebind a shortcut and trigger a clash rejection.
- D30 web runtime: Web palette lists only commands the web session can dispatch; others shown blocked with reason.
- D50 ownership/runbook: owner role `editor-commands` (named person to assign). Missing command: check PANEL_REGISTRY coverage test, escalate to editor owner.

### E12 Undo and history (RM-6551..6600)

- D01 outcome: All mutations are reversible with readable history and checkpoints. Non-goal: No undo that restarts jobs or deliveries silently. Target user: animator.
- D02 schema: History v1 (entries, cursor, checkpoints, cap). Invariants: redo tail drops on new edit; coalescing only inside its window.
- D06 surface: History panel with jump-to-entry and checkpoint markers.
- D17 accessibility/localization: History list keyboard operable; undo/redo announced; labels EN/BN.
- D26 documentation: `docs/EDITOR.md` plus this section.
- D27 tutorial: 1) Make three edits. 2) checkpoint. 3) undo twice. 4) jump back to checkpoint.
- D30 web runtime: Web session undo mirrors pack state inverses; job control excluded from journal.
- D50 ownership/runbook: owner role `editor-history` (named person to assign). Undo mismatch: capture entry ids, escalate to session owner; never hand-edit journal.

### E13 Autosave and recovery (RM-6601..6650)

- D01 outcome: Crash-safe saves and recovery choices are visible and trustworthy. Non-goal: No recovery that overwrites a newer manual save without asking. Target user: all editor users.
- D02 schema: RecoveryCandidate v1 (path, hash, dirty, saved-at). Invariants: ranking is hash match, then dirty, then newest; decision policy bounded by interval/idle/max-dirty.
- D06 surface: Recovery dialog with candidate age and project name; autosave status line.
- D17 accessibility/localization: Dialog focus-trapped with labelled choices; timestamps localised EN/BN.
- D26 documentation: `docs/EDITOR.md` plus this section.
- D27 tutorial: 1) Edit without saving. 2) simulate recovery list. 3) choose newest candidate.
- D30 web runtime: Browser storage recovery is F08 scope; Tauri file recovery is authoritative.
- D50 ownership/runbook: owner role `editor-recovery` (named person to assign). Corrupt autosave: preserve file, offer manual save, escalate to session owner.

### E14 Workspace and layout (RM-6651..6700)

- D01 outcome: Dockable saved layouts fit animator, rigger and reviewer roles. Non-goal: No layout that hides the only path to a destructive confirm. Target user: all editor users.
- D02 schema: DockTree v1 (tabs, splits, sizes, active). Invariants: serialised layout validates shape before apply; removing a panel keeps tree valid.
- D06 surface: Dock areas, tab strips, layout preset menu, responsive panel hiding.
- D17 accessibility/localization: Tab strips use roving tabindex; layout changes announced; RTL mirrors dock order.
- D26 documentation: `docs/EDITOR.md` plus this section.
- D27 tutorial: 1) Switch to review preset. 2) resize a split. 3) reload and confirm layout persists.
- D30 web runtime: Web layout is single-column fallback below breakpoint; state shape shared.
- D50 ownership/runbook: owner role `editor-layout` (named person to assign). Layout fails to load: fall back to default preset, keep bad file for diagnosis.

### E15 Accessibility (RM-6701..6750)

- D01 outcome: Keyboard, focus, labels, contrast and reduced motion are usable end-to-end. Non-goal: No colour-only or hover-only essential information. Target user: keyboard / screen-reader users.
- D02 schema: A11yAudit v1 (contrast pairs, focus order, labels). Invariants: contrast ratios computed per WCAG; focus order is total and wraps.
- D06 surface: Settings: font scale, reduced motion; focus-visible styling everywhere.
- D17 accessibility/localization: This workstream is the a11y contract: labels, focus, contrast, BN/RTL checks in packAccess.
- D26 documentation: `docs/EDITOR.md` plus this section.
- D27 tutorial: 1) Tab through panels. 2) run label audit. 3) enable reduced motion and re-check durations.
- D30 web runtime: Web controls follow F11 audit; same contrast pairs as native.
- D50 ownership/runbook: owner role `editor-accessibility` (named person to assign). Audit failure: record pair/control id, block release claim, escalate to editor owner.

### E16 Localization (RM-6751..6800)

- D01 outcome: UI, timeline, subtitles and mixed-script text stay correct in Bangla and RTL. Non-goal: No hard-coded English in panel chrome. Target user: Bangla-first creators.
- D02 schema: Dictionary v1 (key, en, bn, plural forms). Invariants: missing keys tracked, never blank; plural category per language rules.
- D06 surface: Language toggle EN/BN across panels; subtitle preview with shaping.
- D17 accessibility/localization: Bidi isolation for mixed names; BN digits optional; RTL logical alignment.
- D26 documentation: `docs/SUBTITLES.md` plus this section.
- D27 tutorial: 1) Switch UI to Bangla. 2) check timeline digits. 3) preview mixed-script subtitle.
- D30 web runtime: Web player captions carry lang/dir attributes (F17).
- D50 ownership/runbook: owner role `editor-localization` (named person to assign). Missing key: dictionaryCoverage report, add BN string, never ship key name as text.

### E17 Collaboration and review (RM-6801..6850)

- D01 outcome: Comments, approvals, diffs and presence work inside the editor. Non-goal: No approval recorded without an identifiable reviewer. Target user: reviewer / director.
- D02 schema: ReviewThread v1 (anchor frame/entity, comments, resolved). Invariants: orphaned anchors detected when entity disappears; resolved state explicit.
- D06 surface: Review panel: threads at frame, resolve/reopen, diff summary.
- D17 accessibility/localization: Threads keyboard navigable; anchor frame announced; BN comments preserved.
- D26 documentation: `docs/COLLABORATION.md` plus this section.
- D27 tutorial: 1) Comment at a frame. 2) resolve it. 3) check open/resolved counts.
- D30 web runtime: Web review comments use pack_api ReviewThread shape; presence needs live transport.
- D50 ownership/runbook: owner role `editor-collab` (named person to assign). Orphaned anchor: keep thread visible with warning, escalate to collab owner.

### E18 Performance and UX (RM-6851..6900)

- D01 outcome: Editor stays responsive during playback, render and large scenes. Non-goal: No quality reduction applied silently to hit frame budget. Target user: animator on modest hardware.
- D02 schema: FrameStats v1 (mean, p50, p95, max, over-budget). Invariants: percentiles from bounded samples; quality suggestion never auto-applies.
- D06 surface: Perf panel: frame stats, quality tier suggestion, cache size.
- D17 accessibility/localization: Stats as text table, not chart-only; BN numerals optional.
- D26 documentation: `docs/VIEWPORT.md` plus this section.
- D27 tutorial: 1) Play demo scene. 2) read p95. 3) accept or reject suggested tier explicitly.
- D30 web runtime: Web tiers from pack_capability; mobile ceilings F10.
- D50 ownership/runbook: owner role `editor-perf` (named person to assign). p95 regression: capture scene+stats, compare CI bench, escalate to render owner.

### E19 Plugin UI (RM-6901..6950)

- D01 outcome: Extensions add panels and commands without breaking core UI or trust. Non-goal: No plugin panel with undeclared capabilities. Target user: plugin authors / TD.
- D02 schema: PluginPanelRegistration v1 (kebab id, api version, capabilities). Invariants: duplicate ids rejected; capability allowlist enforced at registration.
- D06 surface: Plugin panel list with enable/disable dispatch and lifecycle state.
- D17 accessibility/localization: Plugin panels must declare labels; enable state announced; BN plugin names preserved.
- D26 documentation: `docs/PLUGINS.md` plus this section.
- D27 tutorial: 1) Register example panel. 2) try duplicate id. 3) disable and re-enable via lifecycle.
- D30 web runtime: Web plugins are declarative only; subprocess plugins native-only, stated in UI.
- D50 ownership/runbook: owner role `editor-plugins` (named person to assign). Lifecycle mismatch: read pack_state plugins map, never infer from enabled boolean, escalate to plugin owner.

### E20 Editor testing and telemetry (RM-6951..7000)

- D01 outcome: Critical workflows are testable and observable without content leakage. Non-goal: No telemetry containing scene, script or user content. Target user: maintainers.
- D02 schema: TelemetryEvent v1 (name, bucketed duration, opt-in). Invariants: sanitizer strips content keys and paths; opt-in gate defaults off.
- D06 surface: Onboarding tour, telemetry opt-in setting, test-status surface.
- D17 accessibility/localization: Tour keyboard operable and skippable; consent text EN/BN plain language.
- D26 documentation: `docs/CONTRIBUTING.md` plus this section.
- D27 tutorial: 1) Start tour. 2) skip a step. 3) resume and check progress.
- D30 web runtime: Web telemetry redaction mirrors pack_embed; no transport claimed here.
- D50 ownership/runbook: owner role `editor-testing` (named person to assign). Leak suspected: disable telemetry, capture event shape only, escalate to trust owner.

## Domain F — Web, XR & real-time runtime (RM-7001..8000)

### F01 WASM core (RM-7001..7050)

- D01 outcome: Engine, script runtime, scene model and math compile to a bounded WASM core. Non-goal: No native-only API leaking into the core crate. Target user: web integrators.
- D02 schema: WasmMemoryBudget v1 + ABI v2 (rm_alloc/rm_free/rm_call). Invariants: ABI negotiation picks highest common version; memory budget caps linear memory.
- D06 surface: Browser editor status shows ABI version and memory budget.
- D17 accessibility/localization: Load failure announced as text with fallback instructions EN/BN.
- D26 documentation: `docs/WEB.md` plus this section.
- D27 tutorial: 1) Load web demo. 2) check ABI version. 3) evaluate a frame via rm_call.
- D30 web runtime: This is the web runtime: zero-import raw ABI, JS host presents draw lists.
- D50 ownership/runbook: owner role `web-core` (named person to assign). ABI mismatch: capture host/core versions, escalate to web owner; never force-load.

### F02 WebGPU runtime (RM-7051..7100)

- D01 outcome: Production rendering in modern browsers with capability-aware features. Non-goal: No WebGPU pixel claim without browser proof. Target user: web viewers.
- D02 schema: CapabilityProbe v1 + TierDecision (webgpu/webgl2/canvas). Invariants: tier selection deterministic from probe; downgrade chain explicit.
- D06 surface: Player quality menu reflects detected tier and features.
- D17 accessibility/localization: Tier and fallback announced; controls identical across tiers.
- D26 documentation: `docs/WEB.md` plus this section.
- D27 tutorial: 1) Open player in WebGPU browser. 2) read tier. 3) force downgrade and compare.
- D30 web runtime: WebGPU first, WebGL2 fallback, Canvas2D last; golden matrix still owed.
- D50 ownership/runbook: owner role `web-render` (named person to assign). Black canvas: capture probe+tier, fall back a tier, escalate to render owner.

### F03 WebGL2 fallback (RM-7101..7150)

- D01 outcome: Lower-tier renderer preserves core scenes on older browsers. Non-goal: No silent feature loss versus WebGPU tier. Target user: viewers on older hardware.
- D02 schema: FallbackReport v1 (tier, dropped features, quality). Invariants: downgrade path terminates at a supported tier or typed refusal; dropped features are listed, never omitted.
- D06 surface: Player badge shows WebGL2 tier and reduced features list.
- D17 accessibility/localization: Reduced-feature list is text; captions and controls unaffected.
- D26 documentation: `docs/WEB.md` plus this section.
- D27 tutorial: 1) Disable WebGPU. 2) reload player. 3) read fallback feature list.
- D30 web runtime: WebGL2/SwiftShader is the CI-proven tier today; real-browser matrix owed.
- D50 ownership/runbook: owner role `web-render` (named person to assign). Feature missing without report entry: file against matrix, escalate to web owner.

### F04 JS/TS API (RM-7151..7200)

- D01 outcome: Small stable API loads and controls scenes without exposing internals. Non-goal: No unstable internal types in public exports. Target user: web developers.
- D02 schema: ApiInventory v1 (name, stability, since, removal). Invariants: removal only after deprecation window and major bump; parameters validated.
- D06 surface: Embed console example plus typed reference surface.
- D17 accessibility/localization: API errors are structured text; examples keyboard-runnable.
- D26 documentation: `docs/WEB.md` plus this section.
- D27 tutorial: 1) Load scene via API. 2) seek frame. 3) read structured error for bad parameter.
- D30 web runtime: ES module surface over WASM ABI; TS mirrors in web/src pack-*.ts.
- D50 ownership/runbook: owner role `web-api-team` (named person to assign). Breaking change request: check ApiStability, escalate to web owner before merge.

### F05 Embed/player (RM-7201..7250)

- D01 outcome: Production player with playback, captions, fullscreen and safe embedding. Non-goal: No embed that escapes its origin sandbox. Target user: publishers / viewers.
- D02 schema: EmbedMessage v1 (origin, nonce, version, command). Invariants: origin and nonce checked before any command; version negotiated.
- D06 surface: Player controls: play, seek, captions, fullscreen, quality.
- D17 accessibility/localization: Full keyboard map, ARIA labels, caption toggle, reduced-motion autoplay off.
- D26 documentation: `docs/WEB.md` plus this section.
- D27 tutorial: 1) Embed demo in a page. 2) play with captions. 3) send a bad-origin message and see refusal.
- D30 web runtime: iframe embed with sandbox/allow attributes from pack_embed.
- D50 ownership/runbook: owner role `web-player` (named person to assign). Embed refusal: capture origin/version, never widen allowlist silently.

### F06 Browser editor (RM-7251..7300)

- D01 outcome: Browser editor supports viewport, scene tree, basic editing and review. Non-goal: No claim of native-editor parity. Target user: reviewers / light editors.
- D02 schema: WebEditorSession v1 (selection, undo stack, dirty). Invariants: undo/redo symmetric; selection ids stable across edits.
- D06 surface: Browser panels: viewport, outliner, inspector-lite, review.
- D17 accessibility/localization: Same keyboard/focus contract as E15; BN UI strings shared.
- D26 documentation: `docs/WEB.md` plus this section.
- D27 tutorial: 1) Open scene in browser. 2) select node. 3) edit, undo, redo.
- D30 web runtime: Runs on WASM core; heavy editing routes to native editor, stated in UI.
- D50 ownership/runbook: owner role `web-editor` (named person to assign). Session divergence: export session JSON, escalate to editor+web owners.

### F07 Asset delivery (RM-7301..7350)

- D01 outcome: glTF, textures, audio, fonts and manifests load reliably over HTTP. Non-goal: No asset accepted without manifest hash check. Target user: web viewers / publishers.
- D02 schema: AssetManifest v1 (entries, hashes, sizes) + range plan. Invariants: manifest delta is exact; range plan covers total bytes once.
- D06 surface: Loading progress with per-asset state and retry action.
- D17 accessibility/localization: Progress announced politely; failure names the asset in text.
- D26 documentation: `docs/WEB.md` plus this section.
- D27 tutorial: 1) Load scene with manifest. 2) throttle network. 3) watch range resume.
- D30 web runtime: HTTP range streaming with bounded retry/backoff from pack_assets.
- D50 ownership/runbook: owner role `web-assets` (named person to assign). Hash mismatch: quarantine asset, refetch manifest, escalate to asset owner.

### F08 Storage and caching (RM-7351..7400)

- D01 outcome: OPFS/IndexedDB caching is versioned, bounded and invalidated correctly. Non-goal: No unbounded cache growth on user devices. Target user: web viewers.
- D02 schema: CacheIndex v1 (version, entries, bytes, LRU order). Invariants: eviction respects byte cap; version bump invalidates old entries.
- D06 surface: Storage panel: usage, quota, clear-cache action.
- D17 accessibility/localization: Usage as text; clear action confirmed and announced.
- D26 documentation: `docs/WEB.md` plus this section.
- D27 tutorial: 1) Load scene twice. 2) check cache hit. 3) clear cache and reload.
- D30 web runtime: OPFS preferred, IndexedDB fallback, memory last; quota reserve enforced.
- D50 ownership/runbook: owner role `web-storage` (named person to assign). Quota error: evict LRU, surface storage choice, escalate to web owner.

### F09 Web workers (RM-7401..7450)

- D01 outcome: Parsing, simulation and rendering prep run off the main thread. Non-goal: No worker that can block UI indefinitely without a timeout. Target user: web developers.
- D02 schema: WorkerPlan v1 (pool size, queue, transfer rule). Invariants: queue bounded with priority; transferables moved not copied where allowed.
- D06 surface: Diagnostics panel: worker count, queue depth, failures.
- D17 accessibility/localization: Worker failure surfaced as text status, not frozen UI.
- D26 documentation: `docs/WEB.md` plus this section.
- D27 tutorial: 1) Load large scene. 2) watch worker queue drain. 3) kill a worker and see recovery.
- D30 web runtime: Worker pool sized from hardware concurrency probe; main-thread fallback stated.
- D50 ownership/runbook: owner role `web-workers` (named person to assign). Worker hang: capture queue state, restart pool, escalate to web owner.

### F10 Mobile performance (RM-7451..7500)

- D01 outcome: Mobile quality tiers, memory limits and thermal behaviour are explicit. Non-goal: No desktop quality forced onto phones. Target user: mobile viewers.
- D02 schema: QualityBudget v1 (tier, pixels, memory, thermal ceiling). Invariants: adaptive controller only moves one tier per step; ceilings hard-cap quality.
- D06 surface: Quality menu with Auto plus tier names and reasons.
- D17 accessibility/localization: Tier changes announced; touch targets sized; BN labels fit small screens.
- D26 documentation: `docs/WEB.md` plus this section.
- D27 tutorial: 1) Open player on phone viewport. 2) watch adaptive tier settle. 3) read reason.
- D30 web runtime: Initial quality from probe; thermal/battery/network ceilings in pack_quality.
- D50 ownership/runbook: owner role `web-mobile` (named person to assign). Thermal throttle report: capture tier trace, escalate to web owner; device matrix owed.

### F11 Web accessibility (RM-7501..7550)

- D01 outcome: Player/editor controls are keyboard and screen-reader accessible. Non-goal: No canvas-only interaction without a DOM alternative. Target user: keyboard / screen-reader users.
- D02 schema: AriaSnapshot v1 (roles, labels, focus order). Invariants: contrast meets WCAG for control text; autoplay respects reduced motion.
- D06 surface: DOM controls over canvas; caption and transcript affordances.
- D17 accessibility/localization: This is the web a11y contract: keyboard map, ARIA, contrast, BN/RTL.
- D26 documentation: `docs/WEB.md` plus this section.
- D27 tutorial: 1) Tab through player. 2) operate seek by keyboard. 3) toggle captions.
- D30 web runtime: DOM-first controls; canvas is presentation, not the interface.
- D50 ownership/runbook: owner role `web-accessibility` (named person to assign). Screen-reader failure: record control+label, block a11y claim, escalate to web owner.

### F12 Security and CSP (RM-7551..7600)

- D01 outcome: Untrusted scenes, assets, scripts and embeds have explicit trust boundaries. Non-goal: No eval or inline script in served player pages. Target user: publishers / security reviewers.
- D02 schema: CspPolicy v1 + SceneCapabilities by trust level. Invariants: capabilities derive from trust level only; CSP audit flags unsafe directives.
- D06 surface: Trust badge in player; blocked-capability notice.
- D17 accessibility/localization: Security notices are plain text EN/BN, not icon-only.
- D26 documentation: `docs/WEB.md` plus this section.
- D27 tutorial: 1) Load untrusted scene. 2) attempt blocked capability. 3) read refusal.
- D30 web runtime: CSP baseline plus sandbox tokens from pack_embed; enforcement in served pages owed.
- D50 ownership/runbook: owner role `web-security` (named person to assign). CSP violation report: capture directive+origin, escalate to security owner.

### F13 Three.js migration (RM-7601..7650)

- D01 outcome: Common Three.js scenes map to RMScript with explicit unsupported reports. Non-goal: No silent dropping of unsupported Three.js features. Target user: Three.js developers.
- D02 schema: MigrationReport v1 (mapped, approximated, blockers). Invariants: every source feature classified; blockers listed before conversion.
- D06 surface: Migration panel: report table and converted script preview.
- D17 accessibility/localization: Report is a text table; blocker reasons readable EN/BN.
- D26 documentation: `docs/WEB.md` plus this section.
- D27 tutorial: 1) Convert sample Three.js scene. 2) read blocker list. 3) run converted script.
- D30 web runtime: Converter output targets WASM player; comparison renders owed.
- D50 ownership/runbook: owner role `web-migration` (named person to assign). Unclassified feature: add mapping or blocker entry, escalate to web owner.

### F14 React/Vue/Svelte adapters (RM-7651..7700)

- D01 outcome: Framework wrappers own scene lifecycle without leaks. Non-goal: No adapter that leaks canvases or listeners on unmount. Target user: frontend developers.
- D02 schema: AdapterLifecycle v1 (mount, update, teardown, leak guard). Invariants: teardown idempotent; double-mount in dev mode safe.
- D06 surface: Adapter demo pages per framework with mount/unmount toggle.
- D17 accessibility/localization: Adapter forwards player ARIA props; focus restored on unmount.
- D26 documentation: `docs/WEB.md` plus this section.
- D27 tutorial: 1) Mount adapter. 2) unmount. 3) remount and confirm single canvas.
- D30 web runtime: Thin wrappers over F04 API; framework code stays outside WASM core.
- D50 ownership/runbook: owner role `web-adapters` (named person to assign). Leak report: count canvases/listeners after unmount, escalate to web owner.

### F15 Real-time interaction (RM-7701..7750)

- D01 outcome: Picking, input, events and script behaviour run at interactive rates. Non-goal: No input path that allocates per pointer event unboundedly. Target user: interactive viewers.
- D02 schema: InteractionEvent v1 (pick, pointer coalesced, input edges). Invariants: pointer events coalesced per frame; picking uses scene bounds.
- D06 surface: Interactive demo scene with hover/selection readout.
- D17 accessibility/localization: Keyboard picking alternative; selection announced; reduced-motion respected.
- D26 documentation: `docs/WEB.md` plus this section.
- D27 tutorial: 1) Hover and click objects. 2) read pick result. 3) drive selection by keyboard.
- D30 web runtime: Main-thread input, worker-assisted picking for large scenes.
- D50 ownership/runbook: owner role `web-interaction` (named person to assign). Pick miss: capture ray+scene bounds, escalate to render owner.

### F16 XR and WebXR (RM-7751..7800)

- D01 outcome: Optional XR hooks with device capability checks and clear quality tiers. Non-goal: No XR claim without headset proof. Target user: XR experimenters.
- D02 schema: XrSessionDecision v1 (supported, tier, eye params, bounds). Invariants: pose lerp/prediction bounded; session refused with reason when unsupported.
- D06 surface: XR entry button only when capability probe passes; limitations text.
- D17 accessibility/localization: Non-XR fallback identical content; motion comfort settings exposed.
- D26 documentation: `docs/WEB.md` plus this section.
- D27 tutorial: 1) Open on non-XR browser. 2) read refusal reason. 3) check fallback player.
- D30 web runtime: WebXR optional tier; no device claim in this evidence.
- D50 ownership/runbook: owner role `web-xr-team` (named person to assign). Device issue: capture probe+decision, escalate to web owner; hardware verdict is user's.

### F17 Web audio/video (RM-7801..7850)

- D01 outcome: Audio, captions, camera video and synchronised playback in browser. Non-goal: No autoplay audio without user gesture. Target user: viewers / creators.
- D02 schema: CaptionCue v1 + AvSyncAdvice (drift, correction). Invariants: caption cues validated non-overlapping; drift correction bounded.
- D06 surface: Player caption track, audio controls, sync status.
- D17 accessibility/localization: Captions with lang/dir, BN shaping; transcript available; volume keyboard control.
- D26 documentation: `docs/AUDIO.md` plus this section.
- D27 tutorial: 1) Play captioned scene. 2) toggle BN captions. 3) check drift readout.
- D30 web runtime: WebAudio clock master; codec matrix proof owed.
- D50 ownership/runbook: owner role `web-av-team` (named person to assign). Sync drift: capture drift trace+codec, escalate to audio owner.

### F18 Live streaming (RM-7851..7900)

- D01 outcome: Live preview/review streaming with bounded latency and authenticated access. Non-goal: No unauthenticated public stream of a private project. Target user: reviewers / directors.
- D02 schema: StreamHealth v1 (latency budget, bitrate, access). Invariants: bitrate adaptation bounded; access token required before frames flow.
- D06 surface: Stream panel: latency, bitrate, viewer access state.
- D17 accessibility/localization: Latency/status as text; captions carried in stream where present.
- D26 documentation: `docs/WEB.md` plus this section.
- D27 tutorial: 1) Start review stream locally. 2) read latency budget. 3) revoke access and confirm stop.
- D30 web runtime: Transport prototype owed; health/bitrate/access model in pack_xr.
- D50 ownership/runbook: owner role `web-streaming` (named person to assign). Latency breach: capture health trace, drop bitrate tier, escalate to production owner.

### F19 Web testing and matrix (RM-7901..7950)

- D01 outcome: Browser, device and fallback behaviour tested systematically. Non-goal: No matrix cell claimed from a model alone. Target user: maintainers.
- D02 schema: MatrixCell v1 (browser, tier, status) + fixture hash. Invariants: fixture verdict from hash equality; matrix gaps computed exactly.
- D06 surface: Matrix report surface with gaps highlighted as text.
- D17 accessibility/localization: Report readable as table; status not colour-only.
- D26 documentation: `docs/WEB.md` plus this section.
- D27 tutorial: 1) Run fixture check. 2) read matrix gaps. 3) pick a gap to close.
- D30 web runtime: Headless Chrome WebGL2 in CI today; device matrix owed.
- D50 ownership/runbook: owner role `web-testing` (named person to assign). Matrix regression: capture cell+browser version, escalate to web owner.

### F20 Web deployment and observability (RM-7951..8000)

- D01 outcome: Static hosting, CDN, manifests, errors and performance are observable. Non-goal: No telemetry with scene or user content. Target user: publishers / maintainers.
- D02 schema: DeploymentManifest v1 (cache headers, SW lifecycle, error taxonomy). Invariants: fingerprinted assets immutable-cached; SW update never strands old page.
- D06 surface: Deployment status: version, cache policy, error counts.
- D17 accessibility/localization: Error pages plain text EN/BN with recovery action.
- D26 documentation: `docs/WEB.md` plus this section.
- D27 tutorial: 1) Deploy static bundle. 2) check cache headers. 3) trigger SW update flow.
- D30 web runtime: Static hosting plus CDN; PWA criteria and offline plan in pack_quality.
- D50 ownership/runbook: owner role `web-deployment` (named person to assign). Bad deploy: roll back manifest version, purge HTML cache only, escalate to release owner.

