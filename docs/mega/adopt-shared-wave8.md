# Adoption Wave 8 — shared-product surfaces (149 of the 180 (a') cells)

Base: counted 8,041/10,000 (Wave 7 doc). The (a')
pool in `remaining-pool-wave7.md` is 180 cells
closable only after a shared-file product change.
This wave implements the named dimensions as
new-module surfaces, each executed in tests via the
new module directly on the workstream's distinct
real subject; the coordinator wiring below makes
them live in the shipped product. Nothing counts
until that wiring is applied and CI is green on the
exact commit; no local build/test was run (CI-only
law), `cargo fmt` the new Rust file before push.
If promoted in full: 8,041 + 149 = **8,190/10,000**.

Not in this task, still zero (31 of the 180): D20
migration x19, H D09 validation x6, H D21 unit
tests x6. F16/F18 (XR/streaming) stay zero in every
dimension here (16 cells, class (b) in the pool
doc): RM-7754/7854, RM-7755/7855, RM-7757/7857,
RM-7778/7878, RM-7779/7879, RM-7785/7885,
RM-7795/7895, RM-7796/7896.

## Files (new only)

- `crates/rm-session/src/adopt_shared_wave8.rs` —
  scope tables, surface executors, live adapters,
  tests. Subjects: Wave 6 `subject` producers
  (A/B/C/E/F/G/H) + the Wave 7 seeded D fixture
  mirrored in tests.
- `editor/src/panelWave8.tsx` — D06 panel sections.
- `editor/src/adoptWave8.test.tsx` — D06 SSR EN/BN
  + D46/D45 web source checks.
- `web/src/deprecation-wave8.js` — D46 F warn-once
  helper + D45 pin names.
- This doc, with the exact shared wiring.

## Counted: 149

- **D05 RMScript builtins x27** — RM-3705, 3805,
  4505, 4555, 4605, 5905, 6505, 6555, 6605, 7055,
  7105, 7405, 7455, 7605, 7655, 8205, 8255, 8305,
  8355, 8455, 8505, 8655, 9305, 9405, 9805, 9855,
  9955. One `<label>_summary` host-query builtin per
  workstream, executed on its subject (digest-bound
  summary; generic builtins are not relabelled).
- **D04 commands x3 + D07 MCP tools x3** — D04
  RM-7604, 9904, 9954; D07 RM-7607, 9907, 9957.
  `web_three_convert` (F13, real rm-web
  `three_convert` on a Three.js scene),
  `adoption_metrics` (H19, measured, no telemetry),
  `research_scan` (H20, injection-signal scan;
  clean and hostile text both executed). MCP tools
  map 1:1 to the commands (ADR-002).
- **D06 editor panels x22** — RM-4156, 4206, 4456,
  4656, 4706, 4806, 5156, 5856, 5906, 5956, 8306,
  8456, 8506, 8656, 9056, 9156, 9506, 9656, 9706,
  9856, 9906, 9956. One labelled EN/BN section per
  workstream in `panelWave8.tsx`, SSR-rendered in
  the editor test; Rust `panel_record` mirrors it.
  Screen-reader verdict stays the user's.
- **D28 presets x28** — RM-2728, 3428, 3478, 3528,
  3828, 4128, 4228, 4478, 4778, 6078, 6478, 6528,
  6578, 6628, 7378, 8178, 8278, 8528, 8628, 8678,
  9078, 9178, 9428, 9478, 9678, 9828, 9878, 9978.
  `wave8-<label>-preset` content per workstream
  (budget measured from the subject), loaded and
  applied; foreign/tampered presets refused.
- **D29 CLI verbs x6** — RM-2329 (`scene-inspect`,
  A07), RM-3779 (`script debug-report`, B16),
  RM-5179 (`autorig-fit`, D04), RM-9479
  (`support-validate`, H10), RM-9929
  (`adoption-metrics`, H19), RM-9979
  (`research-scan`, H20). Verb bodies executed on
  subjects; clap wiring below.
- **D35 quality tiers x23** — RM-7185, 7285, 7535,
  7585, 7635, 7835, 7985, 9035, 9085, 9185, 9285,
  9335, 9385, 9435, 9485, 9535, 9685, 9735, 9785,
  9835, 9885, 9935, 9985. Low/medium/high tier plan
  per workstream, budgets measured from subject
  units, monotonic, over-tier refused. Tiered
  output surface only; no hardware claim.
- **D45 JS API pin x3** — RM-7645 (`convertThreeScene`,
  F13), RM-7845 (`captions`, F17), RM-7945
  (`hashBytes`, F19): shipped JS + `.d.ts`
  signatures pinned verbatim, bound to subject
  digests. Source pin; no wasm-execution claim
  (F13 conversion executes under D04).
- **D46 deprecation x34** — B x16: RM-3046, 3146,
  3196, 3246, 3296, 3346, 3396, 3446, 3496, 3546,
  3596, 3696, 3746, 3796, 3846, 3946 (the pool
  doc's enumerated set, not Wave 6's swapped list).
  RMScript `state()` — the alias whose host query
  is `project_state` — deprecated for a new
  `project_state()` builtin; warning on call +
  RMS-L06 lint default. F x18: RM-7046, 7096, 7146,
  7196, 7246, 7296, 7346, 7396, 7446, 7496, 7546,
  7596, 7646, 7696, 7746, 7846, 7946, 7996. JS
  `state()` deprecated for `getState()`, warn-once
  helper shipped. **Both deprecations are product
  decisions flagged for adjudication** — if either
  is rejected, that leg (B 16 / F 18) returns to
  zero and the other 115/131 stand. Replacement
  calls are executed unwarned as the control.

## Wiring (coordinator, exact)

1. **Module** — `crates/rm-session/src/lib.rs`, with
   the other `adopt_*` modules (after
   `pub mod adopt_h_wave4;`):
   `pub mod adopt_shared_wave8;`
   No Cargo change (serde_json, rm-core, rm-web and
   sibling adopt modules only; all already wired).

2. **D05 builtins + D46 B deprecation** —
   `crates/rm-script/src/builtins.rs`:
   - In `builtin_names()`, after `"visual_validate",`
     add `"project_state",` and the 27 names:
     `"b15_summary", "b17_summary", "c11_summary",
     "c12_summary", "c13_summary", "d19_summary",
     "e11_summary", "e12_summary", "e13_summary",
     "f02_summary", "f03_summary", "f09_summary",
     "f10_summary", "f13_summary", "f14_summary",
     "g05_summary", "g06_summary", "g07_summary",
     "g08_summary", "g10_summary", "g11_summary",
     "g14_summary", "h07_summary", "h09_summary",
     "h17_summary", "h18_summary", "h20_summary",`
   - In `builtin_capability()`, add `"project_state"`
     and the same 27 names to the `Some("query")` arm.
   - In `call_builtin()`, next to the
     `"state" | "scene_summary" | ...` arm, add a
     `"project_state"` arm identical to that arm with
     `query = "project_state"`, and one arm listing
     the 27 names with `|` separators (exact list:
     `adopt_shared_wave8::builtin_names()`), arity 0,
     body `ctx.host_query(name)` mapped like the
     `visual_validate` arm. In the `"state"` branch,
     before the host query, add
     `ctx.push_log("state() is deprecated; use project_state()".to_string());`
     (exact text: `B_DEPRECATION_WARNING`).
   - `crates/rm-script/src/analysis.rs`
     `builtin_doc()`: add one arm listing the 27
     names `=> "workstream subject summary (Wave 8; needs query capability)"`
     and `"project_state" => "project_state() — session/project state summary (replaces deprecated state())"`.
     (`builtin_doc_covers_every_builtin` enforces this.)
   - `crates/rm-script/src/pack_lsp.rs`
     `LintConfig::default()`: seed
     `deprecated: [("state".to_string(), "project_state".to_string())].into_iter().collect()`
     instead of `BTreeMap::new()` (RMS-L06 then warns
     on `state()` in lint).
   - Host answer — `crates/rm-editor-bridge/src/lib.rs`
     `BridgeScriptHost::query()`: add one arm listing
     the 27 names returning
     `json!({"workstream": <label from name>, "kind": "project", "units": project.scenes.len() + project.objects.len() + project.characters.len(), "project_name": project.name})`
     where `<label from name>` is the name minus the
     `_summary` suffix, uppercased. Limit, stated:
     live, the builtin summarises the open project
     under the workstream label; the adoption test
     binds it to the workstream subject digest.

3. **D04 commands** — `crates/rm-session/src/lib.rs`
   `dispatch_command()` match, add three arms:
   `"web_three_convert" | "adoption_metrics" | "research_scan" => crate::adopt_shared_wave8::command_by_name(command, args).map_err(invalid),`
   (split into three one-name arms if the registry
   source parser requires it — it accepts `|` aliases,
   but the registry needs one row per name either way).
   `crates/rm-session/src/registry.rs`
   `COMMAND_REGISTRY`, add three rows (read-only,
   `CapabilityClass::Read`, `ApprovalClass::None`,
   `Some(JournalExclusion::ReadOnly)`, mutating and
   journaled `false`): `web_three_convert` category
   `"web"`, `adoption_metrics` / `research_scan`
   category `"trust"`, descriptions naming F13/H19/H20.
   The registry/dispatch drift test enforces both sides.

4. **D07 MCP tools** — `crates/rm-mcp/src/lib.rs`
   `existing_tool_definitions()`: add three `tool(...)`
   rows named `web_three_convert` (properties
   `{"scene": {"type": "object"}}`, required `[]`,
   read-only `true`), `adoption_metrics` (`json!({})`,
   `&[]`, `true`), `research_scan`
   (`{"text": s("Untrusted research text to scan")}`,
   `&[]`, `true`). Tool call already dispatches 1:1
   to the session command of the same name.

5. **D29 CLI verbs** — `crates/rm-cli/src/main.rs`:
   add `Command` variants `SceneInspect`,
   `AutorigFit`, `SupportValidate`,
   `AdoptionMetrics`, `ResearchScan { #[arg(long)] text: Option<String> }`
   (clap kebab-cases them to the verb names above),
   dispatch arms calling a shared
   `cmd_wave8_verb(domain, ws, kind, args)` helper
   that builds `rm_session::adopt_shared_wave8::live_subject(domain, ws, kind, args.to_string())`,
   runs `cli_verb_execute`, `log_event`s the result
   JSON and maps errors to `CliError::validation`.
   Kinds: A07 `"scene-inspection"`, D04
   `"autorig-fit"`, H10 `"project-validation"`,
   H19 `"core-feature-inventory"`, H20
   `"untrusted-content-scan"` (args `{"text": text}`).
   B16: `crates/rm-cli/src/script_cmd.rs` add a
   `DebugReport { file: PathBuf }` variant to
   `ScriptCommand` (verb `script debug-report`) whose
   arm reads the file and runs the same helper with
   `('B', 16, "debugger", json!({"file": file}))`,
   canonical payload = file text.

6. **D06 panels** — `editor/src/App.tsx`: import
   `{ Wave8Panel }` from `"./panelWave8"` with the
   other pack-panel imports, and mount
   `<Wave8Panel lang={lang} onDispatch={tauri ? packDispatch : undefined} />`
   inside the `pack-panels` dock after
   `<EfSurfacePanel ... />`.

7. **D28 presets + D35 tiers** —
   `crates/rm-session/src/wave20.rs`
   `cmd_finish_profiles()`: add two fields to the
   returned JSON:
   `"wave8_presets": crate::adopt_shared_wave8::preset_catalog(),`
   `"wave8_tiers": crate::adopt_shared_wave8::tier_catalog(),`
   Apply/select stay in the module
   (`apply_preset` / `select_tier`) for handlers
   that hold a subject; the catalogs are the shipped
   preset/tier content surface.

8. **D46 F deprecation + D45 pin** —
   `web/src/rustmotion.js`: add
   `import { warnDeprecatedState } from "./deprecation-wave8.js";`
   at the top (after the header comment) and change
   the alias to:
   ```js
   /** Alias of getState(). @deprecated Use getState() instead. */
   state() {
     warnDeprecatedState();
     return runtime.getState();
   },
   ```
   `web/src/rustmotion.d.ts`: above `state(): RuntimeState;`
   add `/** @deprecated Use getState() instead. */`.
   Do not rename the pinned D45 signatures
   (`convertThreeScene`, `captions`, `hashBytes`)
   without updating `JS_PINS` in the same commit.
   Note: `export-web` bundles `rustmotion.js` via
   `include_str!` in `crates/rm-cli/src/wave19.rs`;
   if the bundle must stay single-file, inline the
   helper there instead of importing — coordinator's
   call, warning text must stay exact either way.

9. **CI** — `cargo fmt --all --check`,
   `cargo clippy --workspace --all-targets --locked
   -- -D warnings`, `cargo test --workspace --locked`,
   editor `vitest run` (new `adoptWave8.test.tsx`
   is discovered by glob), web `node --test` list
   unchanged (no new web test file; the helper is
   covered by the editor + Rust source checks).
   New Rust tests: `partition_exact_and_no_recount`,
   `d05_d28_d35_execute_on_real_subjects`,
   `d04_d07_d29_execute_on_real_subjects`,
   `d06_panels_execute_and_editor_mirrors`,
   `d46_d45_execute_on_real_subjects`. Subjects are
   cached per workstream across the module's tests;
   expect roughly a Wave 6 subject sweep.

## Honest limits

- Surfaces execute in tests via the new module on
  real subjects; they are live product surfaces only
  after the wiring above. Pre-wiring, the tests pass
  standalone by design (task shape), so CI green
  alone does not prove the wiring landed — the
  checklist above is the gate, and
  `wiring_needles()` lists every exact string it
  must introduce.
- D05 live answers summarise the open project under
  the workstream label (step 2 limit); D28/D35
  catalogs ship as content, apply/select are module
  functions, not yet a dedicated session command.
- D45 is a verbatim source pin, not wasm execution.
- D46 legs stand or fall with the two deprecation
  decisions, flagged above.
- Unverified until CI green on the wired commit; no
  local build/test was run.
