# Mega write-all — RMScript pack slice (Phase A, batch 2)

Branch `mega/script` off `origin/mega-write-all` (35dd1da).
Scope: Plan 3 domain B, RM-3001..4000 (B01–B20 × D01–D50).

**Phase A law:** new disjoint files only, nothing wired into
`crates/rm-script/src/lib.rs`, no existing file edited, nothing
compiled or tested locally (workspace law: GitHub Actions CI is
the only judge; Phase B declares the modules and fixes fallout).
"Code-exists" = pure logic + in-file unit tests written. It does
**not** mean a cell is closed in the ledger.

All pack modules are std-only (no new dependencies; existing
`rm-core`/`rm-animation`/`serde`/`serde_json`/`sha2` untouched),
deterministic (no wall clock, no ambient randomness, sorted
iteration), and capability-honest (forbidden capabilities are
rejected, never silently dropped). Existing Waves 7–8 surfaces
(lexer/parser/interpreter/VM/builtins/debug/analysis/package/
repl) remain the semantic authority; these packs extend them.

## Files

| File | Contents | Tests |
| --- | --- | --- |
| `crates/rm-script/src/pack_types.rs` | B01 grammar inventory/precedence/keywords; B02 units, handles, records, optionals, interfaces, assignability, join, unit algebra, narrowing; D10 diagnostic catalog RMS001–016, did-you-mean | 11 |
| `crates/rm-script/src/pack_stdlib.rs` | B03 math/vec3, easing curves + cubic-bezier, seeded RNG + value noise/fBm, Unicode-safe strings, collections, time/timecode, color/HSL/contrast, stdlib module inventory | 9 |
| `crates/rm-script/src/pack_scene.rs` | B04 scene builder (validated typed edit records, stable IDs, digest); B05 curves/clips/events/state machines; B06 rig/pose/IK/skin-weight validation; B07 asset refs + preflight | 8 |
| `crates/rm-script/src/pack_reactive.rs` | B08 editor-extension manifest/capability gates; B09 reactive graph (cycle rejection, dependents, snapshot diff); B10 event queue/subscriptions/golden trace; B11 tick scheduler, fixed stepper, task plan | 7 |
| `crates/rm-script/src/pack_sandbox.rs` | B12 fine-grained capabilities + budget tracker; B13 semver/requirements, lockfile model/diff, signature records; B20 compatibility, deprecation, editions | 6 |
| `crates/rm-script/src/pack_compiler.rs` | B14 pure IR, constant folding/algebraic simplification/branch pruning, dead-binding elimination, CSE candidates, equivalence checker; B15 VM cost model, dispatch stats | 9 |
| `crates/rm-script/src/pack_debug.rs` | B16 breakpoints/stepping/watches/session phases; B17 source-attributed profiler + merge/report; B19 assertions, golden compare, generated cases, test runner model | 6 |
| `crates/rm-script/src/pack_lsp.rs` | B18 UTF-16 positions, completion ranking, signature help, hover, outline, rename plan, semantic tokens; formatter rules; linter rules RMS-L01–L07 + quick fixes | 7 |
| `docs/mega/script-cells.md` | this mapping | — |

Total: 8 code files, ~6,900 lines, 63 unit tests written
(unverified until Phase B CI).

## Claimed cells (code-exists only): 92 / 1000

Cell ID = workstream base + dimension number − 1
(e.g. B12 D14 = RM-3551 + 13 = RM-3564).

| WS | Range | Claimed dimensions | Evidence | Remaining / blocked |
| --- | --- | --- | --- | --- |
| B01 Grammar | RM-3001–3050 | D01 D02 D10 D21 D26 (5) | `pack_types::grammar_productions`, `operator_precedence`, `is_valid_identifier` | Parser conformance suite vs inventory; teachable grammar doc page |
| B02 Types | RM-3051–3100 | D02 D03 D09 D10 D21 (5) | `Type`, `Unit`, `Handle`, `is_assignable`, `binary_result`, `join`, narrowing | Wire checker into parser/VM; annotation syntax in grammar; diagnostics at spans |
| B03 Stdlib | RM-3101–3150 | D02 D05 D11 D21 D26 (5) | `pack_stdlib` whole file, `stdlib_modules` inventory | Expose as builtins/modules behind capability table; property tests in CI; reference doc |
| B04 Scene API | RM-3151–3200 | D03 D04 D05 D09 D21 (5) | `SceneBuilder`, `EditRecord`, `validate_id`, digest | Serialize to real Edit JSON via host; acceptance fixtures vs session |
| B05 Animation API | RM-3201–3250 | D02 D05 D11 D21 D23 (5) | `Curve`, `ClipSpec`, `EventTrack`, `StateMachine` | Bind to rm-animation tracks/clips; conformance suite |
| B06 Rigging API | RM-3251–3300 | D02 D05 D09 D21 (4) | `RigBuilder`, `Pose`, `two_bone_ik`, `validate_skin_weights` | Bind to rig engine; pose-hash fixtures on real rigs |
| B07 Asset API | RM-3301–3350 | D03 D09 D14 D21 D43 (5) | `AssetRef`, `asset_preflight` | Host asset store integration; load/package through capabilities |
| B08 Editor API | RM-3351–3400 | D05 D06 D14 D21 D38 D41 (6) | `ExtensionManifest::validate/effective/can_run` | Editor panel/command wiring; sandbox test in editor |
| B09 Reactive | RM-3401–3450 | D02 D11 D19 D21 (4) | `ReactiveGraph`, `snapshot_diff` | Bind cells to scene/editor state; propagation in session |
| B10 Events | RM-3451–3500 | D02 D11 D15 D21 D23 (5) | `EventQueue`, `Subscriptions`, `trace_events` | Wire input/timeline/production emitters; golden traces from real runs |
| B11 Scheduler | RM-3501–3550 | D02 D11 D12 D21 (4) | `Scheduler`, `FixedStepper`, `TaskPlan` | Host tick integration; replay determinism test end-to-end |
| B12 Sandbox | RM-3551–3600 | D09 D12 D13 D14 D21 D37 (6) | `GrantSet` (forbidden = network/fs/process/env), `BudgetTracker` | Map onto existing `Capabilities`/`Limits`; capability-escape suite vs VM |
| B13 Packages | RM-3601–3650 | D03 D14 D15 D20 D21 D43 (6) | `SemVer`, `VersionReq`, `LockModel`, `diff_locks`, `SignatureRecord` | Registry IO + real signature verification (host crypto); merge with existing `package.rs` |
| B14 Compiler opt | RM-3651–3700 | D11 D12 D21 D24 (4) | `optimize_fully`, `check_equivalence`, dead-binding/CSE | Apply passes to real bytecode compiler; differential VM-vs-interpreter gate |
| B15 VM perf | RM-3701–3750 | D12 D16 D21 (3) | `CostModel`, `estimate_cost`, `DispatchStats` | **No measured numbers claimed** — calibration needs CI + user Vega 7 PC profiles |
| B16 Debugger | RM-3751–3800 | D04 D06 D16 D21 (4) | `BreakpointSet`, `StepState`, `WatchList`, `DebugSessionModel` | Wire to VM/interpreter pause points; native+web acceptance scenarios |
| B17 Profiler | RM-3801–3850 | D12 D16 D21 D49 (4) | `Profiler` self/total, hot lines/functions, `report`, `merge` | Instruction charging hooks in VM; profile report from real script |
| B18 LSP | RM-3851–3900 | D06 D10 D17 D21 D26 (5) | `pack_lsp` whole file (UTF-16/Bangla-safe positions) | LSP transport wiring; editor/IDE conformance tests |
| B19 Testing | RM-3901–3950 | D21 D23 D24 (3) | assertions, `compare_golden`, `generated_cases`, `run_cases` | Script-level test builtins + self-testing package; CI gate step |
| B20 Evolution | RM-3951–4000 | D20 D21 D45 D46 (4) | `script_runs_on`, `Deprecation`, `validate_change`, `edition_features` | Multi-version fixture matrix; migration tooling |

## Honest unclaimed / blocked (908 cells)

- **Phase B integration (blocks everything):** declare
  `pub mod pack_*;` in `lib.rs`, run CI, fix compile/clippy
  fallout, wire call sites listed per workstream above.
- **Not claimed anywhere in this slice:** D06 editor panels
  (except B08/B16/B18 contracts), D07 agent/MCP tools,
  D08 import/export formats, D18 undo/recovery, D22 integration
  tests, D25 CI gate, D27 tutorial, D28 templates, D29 CLI
  surface, D30 web runtime, D31 native runtime, D32 distributed
  workers, D33 cache/streaming, D34 low-resource fallback,
  D35 quality tiers, D36 telemetry, D39 backup, D40 concurrency,
  D42 DCC interop, D44 data privacy, D47 release gate,
  D48 acceptance demo, D50 ownership/runbook — except where a
  row above explicitly lists the dimension.
- **Blocked on user hardware:** B15 measured VM budgets and any
  real-GPU/render-adjacent numbers (Vega 7 PC is the production
  renderer; CI llvmpipe is correctness proof only).
- **Blocked on host decisions:** B13 signature verification
  scheme, B20 edition-2 feature set, pre-release semver policy
  (currently rejected in `SemVer::parse`, pinned by test).

## Verification status

Unverified by design in Phase A: no local build/test/lint was
run (workspace law), `rustfmt` unavailable on this VM. Proof
arrives with Phase B integration + GitHub Actions CI on the
merged tree.
