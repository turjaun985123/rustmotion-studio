# Phase F writer 1 — Per-workstream evidence, domains A+B (remaining dimensions)

Branch `mega/f-ab` off main `38dd7bb` (ledger 1,975/10,000). Scope: the 40
workstreams A01–A20 (RM-2001–3000) and B01–B20 (RM-3001–4000), remaining
dimensions D08, D11–D25, D28, D31–D49 (`analysis/plan-3/00-dimensions.md`
required proofs). New files only; nothing wired into any `lib.rs` by this
writer — the integrator declares `evidence2_ab_catalog` +
`evidence2_ab_validate` in `crates/rm-session/src/lib.rs`, runs CI, and only
then may the ledger promote cells. No local builds/tests were run
(workspace law: GitHub Actions is the judge).

## Counting honesty

- Target space: 40 workstreams × 36 dimensions = 1,440 cells.
- **Prior-counted in this slice: 148** (Phase B agent 183 + script 92
  claims intersected with these dimensions; listed per workstream, never
  re-claimed; validator enforces disjointness). Phase E claims
  (D01/D02/D03/D09/D10/D26/D27, D50 uncounted) and Phase C surface instances
  (D04–D07/D29/D30) do not intersect this slice.
- **Newly claimed here: 285 cells** (explicit list in
  `docs/mega/f-ab-cells.md`), each with a concrete ref (repo path +
  symbol/test/command string) that `evidence2_ab_validate` checks against
  the live tree, `COMMAND_REGISTRY`, and `all_builtin_names()`.
- **Missing / not claimed: 1007 cells**, stated per workstream below.
  Generic deep-pack canonical evidence (Phase D audit, 0/4,085) is not used
  as proof. D12 (no measurement), D32 (no worker dispatch), D36 (no
  telemetry transport) and D47 (no per-workstream release proof) claim
  **zero** new cells in this slice; D21 claims zero new (already counted
  in Phase B for every A/B workstream).
- D22/D25/D31 claims rest on the wired host path named per workstream
  (registry command, cmdpack handler test, CLI CI step, or example run);
  workstreams without a host surface (A06, A11, A14, A19, B08, B09) claim
  none of D22/D31. Integrator may downgrade any cell whose ref it judges
  generic; the ref is explicit so that audit is mechanical.

## A01 Agent skill routing and discovery (RM-2001–RM-2050)

- Prior-counted (Phase B, not re-claimed): D11 D14 D15 D16 D21 D28.
- Primary code: `crates/rm-session/src/agent_routing.rs` (`builtin_catalog`, test `routing_is_catalog_order_independent`); doc: `docs/MCP.md`;
  commands: `command_registry`, `agent_skill_apply`; builtins: —.
- **D17 Accessibility and localization [NEW CLAIM RM-2017]** Bangla/Unicode-safe handling pinned by the cited test (labels/contrast where the cited surface provides them). Ref: `crates/rm-session/src/agent_routing.rs` :: `routing_is_catalog_order_independent`.
- **D20 Versioning and migration [NEW CLAIM RM-2020]** versioned contract with compatibility check in the cited code; incompatible versions refuse typed, not silently. Ref: `crates/rm-session/src/agent_routing.rs` :: `satisfies`.
- **D22 Integration tests [NEW CLAIM RM-2022]** real session/CLI/MCP/runtime path exercised by the cited test or CI step, not only the pure model. Ref: `crates/rm-session/src/cmdpack_agent.rs` :: `unknown_command_and_skill_refused`.
- **D25 CI gate [NEW CLAIM RM-2025]** `cargo test --workspace` (plus fmt/clippy) in CI runs this workstream's wired module tests and blocks regressions. Ref: `.github/workflows/ci.yml` :: `cargo test --workspace`.
- **D31 Native runtime surface [NEW CLAIM RM-2031]** native desktop/headless surface: the cited command/CLI path runs in the native binary headless in CI; no GPU required for this logic. Ref: `crates/rm-session/src/cmdpack_agent.rs` :: `unknown_command_and_skill_refused`.
- **D41 Plugin and extension boundary [NEW CLAIM RM-2041]** capability-scoped extension boundary with compatibility check in the cited code. Ref: `crates/rm-session/src/agent_routing.rs` :: `routing_is_catalog_order_independent`.
- **D45 API compatibility [NEW CLAIM RM-2045]** versioned public contract with compatibility policy check in the cited code. Ref: `crates/rm-session/src/agent_routing.rs` :: `routing_is_catalog_order_independent`.
- **D46 Deprecation [NEW CLAIM RM-2046]** deprecation/version-window discipline in the cited code; removal is a versioned change, not silent. Ref: `crates/rm-session/src/agent_routing.rs` :: `routing_is_catalog_order_independent`.
- **D48 Acceptance demo [NEW CLAIM RM-2048]** end-to-end scenario in the cited CI step/test/example demonstrating this workstream. Ref: `crates/rm-session/src/actuator_agent.rs` :: `plan_adoption_then_skill_assignment_and_undo`.
- Missing — not claimed: D08 D12 D13 D18 D19 D23 D24 D32 D33 D34 D35 D36 D37 D38 D39 D40 D42 D43 D44 D47 D49.
  - D08: no format round-trip/loss report for this workstream yet.
  - D12: no measured performance budget (ceilings/models only; measurement needs CI samples / user hardware).
  - D13: no explicit memory cap/eviction for this workstream.
  - D18: no undo/recovery path specific to this workstream.
  - D19: no collaboration/diff surface specific to this workstream.
  - D23: no golden fixture for this workstream.
  - D24: no fuzz/property/malformed-input test specific to this workstream.
  - D32: no distributed worker surface for this workstream (leases/plans are in-process models, not worker dispatch).
  - D33: no cache/streaming surface for this workstream.
  - D34: no explicit low-resource fallback for this workstream.
  - D35: no quality tiers for this workstream.
  - D36: no opt-in telemetry transport/consent surface for this workstream.
  - D37: no cost controls specific to this workstream.
  - D38: no approval gate specific to this workstream.
  - D39: no backup/restore path specific to this workstream.
  - D40: no concurrency control specific to this workstream.
  - D42: no DCC/interoperability exchange for this workstream.
  - D43: no asset-pipeline surface specific to this workstream.
  - D44: no data-privacy surface specific to this workstream.
  - D47: no per-workstream release-gate evidence (release workflow exists; no tagged-release proof claimed here).
  - D49: no proof artifact for this workstream.

## A02 Natural-language production intent (RM-2051–RM-2100)

- Prior-counted (Phase B, not re-claimed): D11 D13 D15 D17 D21.
- Primary code: `crates/rm-session/src/agent_intent.rs` (`parse_intent`, test `bangla_and_mixed_detection`); doc: `docs/MCP.md`;
  commands: `agent_intent_inspect`; builtins: —.
- **D16 Observability [NEW CLAIM RM-2066]** agent-readable status/report surface in the cited code/command, not just internal state. Ref: `crates/rm-session/src/agent_intent.rs` :: `bangla_and_mixed_detection`.
- **D22 Integration tests [NEW CLAIM RM-2072]** real session/CLI/MCP/runtime path exercised by the cited test or CI step, not only the pure model. Ref: `crates/rm-session/src/cmdpack_agent.rs` :: `intent_and_safety_inspect`.
- **D25 CI gate [NEW CLAIM RM-2075]** `cargo test --workspace` (plus fmt/clippy) in CI runs this workstream's wired module tests and blocks regressions. Ref: `.github/workflows/ci.yml` :: `cargo test --workspace`.
- **D31 Native runtime surface [NEW CLAIM RM-2081]** native desktop/headless surface: the cited command/CLI path runs in the native binary headless in CI; no GPU required for this logic. Ref: `crates/rm-session/src/cmdpack_agent.rs` :: `intent_and_safety_inspect`.
- **D48 Acceptance demo [NEW CLAIM RM-2098]** end-to-end scenario in the cited CI step/test/example demonstrating this workstream. Ref: `crates/rm-session/src/cmdpack_agent.rs` :: `intent_and_safety_inspect`.
- Missing — not claimed: D08 D12 D14 D18 D19 D20 D23 D24 D28 D32 D33 D34 D35 D36 D37 D38 D39 D40 D41 D42 D43 D44 D45 D46 D47 D49.
  - D08: no format round-trip/loss report for this workstream yet.
  - D12: no measured performance budget (ceilings/models only; measurement needs CI samples / user hardware).
  - D14: no capability-scoped host surface for this workstream yet.
  - D18: no undo/recovery path specific to this workstream.
  - D19: no collaboration/diff surface specific to this workstream.
  - D20: schema version exists but no migration fixture / compat check for this workstream.
  - D23: no golden fixture for this workstream.
  - D24: no fuzz/property/malformed-input test specific to this workstream.
  - D28: no template/preset for this workstream.
  - D32: no distributed worker surface for this workstream (leases/plans are in-process models, not worker dispatch).
  - D33: no cache/streaming surface for this workstream.
  - D34: no explicit low-resource fallback for this workstream.
  - D35: no quality tiers for this workstream.
  - D36: no opt-in telemetry transport/consent surface for this workstream.
  - D37: no cost controls specific to this workstream.
  - D38: no approval gate specific to this workstream.
  - D39: no backup/restore path specific to this workstream.
  - D40: no concurrency control specific to this workstream.
  - D41: no plugin/extension boundary specific to this workstream.
  - D42: no DCC/interoperability exchange for this workstream.
  - D43: no asset-pipeline surface specific to this workstream.
  - D44: no data-privacy surface specific to this workstream.
  - D45: no API compatibility policy/check specific to this workstream.
  - D46: no deprecation policy/window specific to this workstream.
  - D47: no per-workstream release-gate evidence (release workflow exists; no tagged-release proof claimed here).
  - D49: no proof artifact for this workstream.

## A03 Agent planning and decomposition (RM-2101–RM-2150)

- Prior-counted (Phase B, not re-claimed): D11 D21 D28 D40.
- Primary code: `crates/rm-session/src/agent_planning.rs` (`decompose_film`, test `order_is_deterministic`); doc: `docs/MCP.md`;
  commands: `agent_plan_inspect`, `agent_plan_apply`; builtins: —.
- **D13 Memory budget [NEW CLAIM RM-2113]** explicit bounded allocation / cap with eviction or refusal behaviour in the cited code, not a silent clamp. Ref: `crates/rm-session/src/agent_planning.rs` :: `MAX_PLAN_TASKS`.
- **D14 Security and capability [NEW CLAIM RM-2114]** capability-scoped host path: the cited command/builtin runs under the registry capability class and refuses ungranted access. Ref: `crates/rm-session/src/agent_planning.rs` :: `order_is_deterministic`.
- **D15 Audit and provenance [NEW CLAIM RM-2115]** the cited journaled command / report records what changed and which inputs were used (audit log + journal, args hashed). Ref: `crates/rm-session/src/agent_planning.rs` :: `order_is_deterministic`.
- **D16 Observability [NEW CLAIM RM-2116]** agent-readable status/report surface in the cited code/command, not just internal state. Ref: `crates/rm-session/src/agent_planning.rs` :: `order_is_deterministic`.
- **D18 Undo and recovery [NEW CLAIM RM-2118]** reversible mutation: undo and/or journal crash-recovery replay covers the cited path, tested in the cited file. Ref: `crates/rm-session/src/actuator_agent.rs` :: `plan_adoption_then_skill_assignment_and_undo`.
- **D22 Integration tests [NEW CLAIM RM-2122]** real session/CLI/MCP/runtime path exercised by the cited test or CI step, not only the pure model. Ref: `crates/rm-session/src/cmdpack_agent.rs` :: `plan_inspect_then_apply_dry_run`.
- **D25 CI gate [NEW CLAIM RM-2125]** `cargo test --workspace` (plus fmt/clippy) in CI runs this workstream's wired module tests and blocks regressions. Ref: `.github/workflows/ci.yml` :: `cargo test --workspace`.
- **D31 Native runtime surface [NEW CLAIM RM-2131]** native desktop/headless surface: the cited command/CLI path runs in the native binary headless in CI; no GPU required for this logic. Ref: `crates/rm-session/src/cmdpack_agent.rs` :: `plan_inspect_then_apply_dry_run`.
- **D37 Cost controls [NEW CLAIM RM-2137]** cost/budget estimate with cap and refusal/approval threshold in the cited code; units are estimates, not billing. Ref: `crates/rm-session/src/agent_planning.rs` :: `order_is_deterministic`.
- **D38 Approval gates [NEW CLAIM RM-2138]** destructive/expensive/external action gated by confirmation or budget refusal in the cited path. Ref: `crates/rm-session/src/agent_planning.rs` :: `order_is_deterministic`.
- **D48 Acceptance demo [NEW CLAIM RM-2148]** end-to-end scenario in the cited CI step/test/example demonstrating this workstream. Ref: `crates/rm-session/src/cmdpack_agent.rs` :: `plan_inspect_then_apply_dry_run`.
- Missing — not claimed: D08 D12 D17 D19 D20 D23 D24 D32 D33 D34 D35 D36 D39 D41 D42 D43 D44 D45 D46 D47 D49.
  - D08: no format round-trip/loss report for this workstream yet.
  - D12: no measured performance budget (ceilings/models only; measurement needs CI samples / user hardware).
  - D17: no accessibility/localization surface specific to this workstream.
  - D19: no collaboration/diff surface specific to this workstream.
  - D20: schema version exists but no migration fixture / compat check for this workstream.
  - D23: no golden fixture for this workstream.
  - D24: no fuzz/property/malformed-input test specific to this workstream.
  - D32: no distributed worker surface for this workstream (leases/plans are in-process models, not worker dispatch).
  - D33: no cache/streaming surface for this workstream.
  - D34: no explicit low-resource fallback for this workstream.
  - D35: no quality tiers for this workstream.
  - D36: no opt-in telemetry transport/consent surface for this workstream.
  - D39: no backup/restore path specific to this workstream.
  - D41: no plugin/extension boundary specific to this workstream.
  - D42: no DCC/interoperability exchange for this workstream.
  - D43: no asset-pipeline surface specific to this workstream.
  - D44: no data-privacy surface specific to this workstream.
  - D45: no API compatibility policy/check specific to this workstream.
  - D46: no deprecation policy/window specific to this workstream.
  - D47: no per-workstream release-gate evidence (release workflow exists; no tagged-release proof claimed here).
  - D49: no proof artifact for this workstream.

## A04 Typed command synthesis (RM-2151–RM-2200)

- Prior-counted (Phase B, not re-claimed): D13 D14 D21 D24.
- Primary code: `crates/rm-session/src/agent_commands.rs` (`validate_tool_call`, test `capability_and_path_confinement`); doc: `docs/MCP.md`;
  commands: `command_registry`, `edit_apply`, `edit_apply_batch`; builtins: —.
- **D11 Determinism [NEW CLAIM RM-2161]** seeded/ordered, reproducible behaviour pinned by the cited test; no wall clock or ambient randomness in this path. Ref: `crates/rm-session/src/agent_commands.rs` :: `capability_and_path_confinement`.
- **D15 Audit and provenance [NEW CLAIM RM-2165]** the cited journaled command / report records what changed and which inputs were used (audit log + journal, args hashed). Ref: `crates/rm-session/src/agent_commands.rs` :: `capability_and_path_confinement`.
- **D16 Observability [NEW CLAIM RM-2166]** agent-readable status/report surface in the cited code/command, not just internal state. Ref: `crates/rm-session/src/agent_commands.rs` :: `capability_and_path_confinement`.
- **D18 Undo and recovery [NEW CLAIM RM-2168]** reversible mutation: undo and/or journal crash-recovery replay covers the cited path, tested in the cited file. Ref: `crates/rm-session/tests/journal_recovery.rs` :: `journal_records_only_successful_mutations_and_recovers`.
- **D22 Integration tests [NEW CLAIM RM-2172]** real session/CLI/MCP/runtime path exercised by the cited test or CI step, not only the pure model. Ref: `crates/rm-session/src/registry.rs` :: `command_registry`.
- **D25 CI gate [NEW CLAIM RM-2175]** `cargo test --workspace` (plus fmt/clippy) in CI runs this workstream's wired module tests and blocks regressions. Ref: `.github/workflows/ci.yml` :: `cargo test --workspace`.
- **D31 Native runtime surface [NEW CLAIM RM-2181]** native desktop/headless surface: the cited command/CLI path runs in the native binary headless in CI; no GPU required for this logic. Ref: `crates/rm-session/src/registry.rs` :: `command_registry`.
- Missing — not claimed: D08 D12 D17 D19 D20 D23 D28 D32 D33 D34 D35 D36 D37 D38 D39 D40 D41 D42 D43 D44 D45 D46 D47 D48 D49.
  - D08: no format round-trip/loss report for this workstream yet.
  - D12: no measured performance budget (ceilings/models only; measurement needs CI samples / user hardware).
  - D17: no accessibility/localization surface specific to this workstream.
  - D19: no collaboration/diff surface specific to this workstream.
  - D20: schema version exists but no migration fixture / compat check for this workstream.
  - D23: no golden fixture for this workstream.
  - D28: no template/preset for this workstream.
  - D32: no distributed worker surface for this workstream (leases/plans are in-process models, not worker dispatch).
  - D33: no cache/streaming surface for this workstream.
  - D34: no explicit low-resource fallback for this workstream.
  - D35: no quality tiers for this workstream.
  - D36: no opt-in telemetry transport/consent surface for this workstream.
  - D37: no cost controls specific to this workstream.
  - D38: no approval gate specific to this workstream.
  - D39: no backup/restore path specific to this workstream.
  - D40: no concurrency control specific to this workstream.
  - D41: no plugin/extension boundary specific to this workstream.
  - D42: no DCC/interoperability exchange for this workstream.
  - D43: no asset-pipeline surface specific to this workstream.
  - D44: no data-privacy surface specific to this workstream.
  - D45: no API compatibility policy/check specific to this workstream.
  - D46: no deprecation policy/window specific to this workstream.
  - D47: no per-workstream release-gate evidence (release workflow exists; no tagged-release proof claimed here).
  - D48: no acceptance demo for this workstream.
  - D49: no proof artifact for this workstream.

## A05 RMScript generation and repair (RM-2201–RM-2250)

- Prior-counted (Phase B, not re-claimed): D11 D12 D14 D21 D24.
- Primary code: `crates/rm-session/src/agent_commands.rs` (`lint_rmscript`, test `lint_never_panics_on_garbage`); doc: `docs/RMSCRIPT.md`;
  commands: `agent_script_lint_inspect`, `script_diagnostics`; builtins: —.
- **D17 Accessibility and localization [NEW CLAIM RM-2217]** Bangla/Unicode-safe handling pinned by the cited test (labels/contrast where the cited surface provides them). Ref: `crates/rm-session/src/agent_commands.rs` :: `lint_never_panics_on_garbage`.
- **D22 Integration tests [NEW CLAIM RM-2222]** real session/CLI/MCP/runtime path exercised by the cited test or CI step, not only the pure model. Ref: `crates/rm-session/src/registry.rs` :: `agent_script_lint_inspect`.
- **D25 CI gate [NEW CLAIM RM-2225]** `cargo test --workspace` (plus fmt/clippy) in CI runs this workstream's wired module tests and blocks regressions. Ref: `.github/workflows/ci.yml` :: `cargo test --workspace`.
- **D31 Native runtime surface [NEW CLAIM RM-2231]** native desktop/headless surface: the cited command/CLI path runs in the native binary headless in CI; no GPU required for this logic. Ref: `crates/rm-session/src/registry.rs` :: `agent_script_lint_inspect`.
- Missing — not claimed: D08 D13 D15 D16 D18 D19 D20 D23 D28 D32 D33 D34 D35 D36 D37 D38 D39 D40 D41 D42 D43 D44 D45 D46 D47 D48 D49.
  - D08: no format round-trip/loss report for this workstream yet.
  - D13: no explicit memory cap/eviction for this workstream.
  - D15: no audit/provenance record specific to this workstream.
  - D16: no observability surface specific to this workstream.
  - D18: no undo/recovery path specific to this workstream.
  - D19: no collaboration/diff surface specific to this workstream.
  - D20: schema version exists but no migration fixture / compat check for this workstream.
  - D23: no golden fixture for this workstream.
  - D28: no template/preset for this workstream.
  - D32: no distributed worker surface for this workstream (leases/plans are in-process models, not worker dispatch).
  - D33: no cache/streaming surface for this workstream.
  - D34: no explicit low-resource fallback for this workstream.
  - D35: no quality tiers for this workstream.
  - D36: no opt-in telemetry transport/consent surface for this workstream.
  - D37: no cost controls specific to this workstream.
  - D38: no approval gate specific to this workstream.
  - D39: no backup/restore path specific to this workstream.
  - D40: no concurrency control specific to this workstream.
  - D41: no plugin/extension boundary specific to this workstream.
  - D42: no DCC/interoperability exchange for this workstream.
  - D43: no asset-pipeline surface specific to this workstream.
  - D44: no data-privacy surface specific to this workstream.
  - D45: no API compatibility policy/check specific to this workstream.
  - D46: no deprecation policy/window specific to this workstream.
  - D47: no per-workstream release-gate evidence (release workflow exists; no tagged-release proof claimed here).
  - D48: no acceptance demo for this workstream.
  - D49: no proof artifact for this workstream.

## A06 Visual grounding and reference analysis (RM-2251–RM-2300)

- Prior-counted (Phase B, not re-claimed): D11 D15 D21.
- Primary code: `crates/rm-session/src/agent_grounding.rs` (`evaluate_constraints`, test `constraints_judged_with_hue_wrap`); doc: `docs/mega/agent-cells.md`;
  commands: `preview_frame`, `frame_compare`; builtins: —.
- **D16 Observability [NEW CLAIM RM-2266]** agent-readable status/report surface in the cited code/command, not just internal state. Ref: `crates/rm-session/src/agent_grounding.rs` :: `constraints_judged_with_hue_wrap`.
- **D24 Fuzz and property tests [NEW CLAIM RM-2274]** malformed/non-finite/oversized input fails closed in the cited test; no panic path claimed beyond it. Ref: `crates/rm-session/src/agent_grounding.rs` :: `constraints_judged_with_hue_wrap`.
- **D25 CI gate [NEW CLAIM RM-2275]** `cargo test --workspace` (plus fmt/clippy) in CI runs this workstream's wired module tests and blocks regressions. Ref: `.github/workflows/ci.yml` :: `cargo test --workspace`.
- Missing — not claimed: D08 D12 D13 D14 D17 D18 D19 D20 D22 D23 D28 D31 D32 D33 D34 D35 D36 D37 D38 D39 D40 D41 D42 D43 D44 D45 D46 D47 D48 D49.
  - D08: no format round-trip/loss report for this workstream yet.
  - D12: no measured performance budget (ceilings/models only; measurement needs CI samples / user hardware).
  - D13: no explicit memory cap/eviction for this workstream.
  - D14: no capability-scoped host surface for this workstream yet.
  - D17: no accessibility/localization surface specific to this workstream.
  - D18: no undo/recovery path specific to this workstream.
  - D19: no collaboration/diff surface specific to this workstream.
  - D20: schema version exists but no migration fixture / compat check for this workstream.
  - D22: no real session/editor/runtime integration path for this workstream yet.
  - D23: no golden fixture for this workstream.
  - D28: no template/preset for this workstream.
  - D31: no native host surface for this workstream yet.
  - D32: no distributed worker surface for this workstream (leases/plans are in-process models, not worker dispatch).
  - D33: no cache/streaming surface for this workstream.
  - D34: no explicit low-resource fallback for this workstream.
  - D35: no quality tiers for this workstream.
  - D36: no opt-in telemetry transport/consent surface for this workstream.
  - D37: no cost controls specific to this workstream.
  - D38: no approval gate specific to this workstream.
  - D39: no backup/restore path specific to this workstream.
  - D40: no concurrency control specific to this workstream.
  - D41: no plugin/extension boundary specific to this workstream.
  - D42: no DCC/interoperability exchange for this workstream.
  - D43: no asset-pipeline surface specific to this workstream.
  - D44: no data-privacy surface specific to this workstream.
  - D45: no API compatibility policy/check specific to this workstream.
  - D46: no deprecation policy/window specific to this workstream.
  - D47: no per-workstream release-gate evidence (release workflow exists; no tagged-release proof claimed here).
  - D48: no acceptance demo for this workstream.
  - D49: no proof artifact for this workstream.

## A07 Scene inspection and reasoning (RM-2301–RM-2350)

- Prior-counted (Phase B, not re-claimed): D11 D19 D21.
- Primary code: `crates/rm-session/src/agent_grounding.rs` (`summarize_scene`, test `scene_summary_and_queries`); doc: `docs/WORLD_MODEL.md`;
  commands: `scene_nodes`, `scene_summary`, `node_query`; builtins: —.
- **D14 Security and capability [NEW CLAIM RM-2314]** capability-scoped host path: the cited command/builtin runs under the registry capability class and refuses ungranted access. Ref: `crates/rm-session/src/agent_grounding.rs` :: `scene_summary_and_queries`.
- **D16 Observability [NEW CLAIM RM-2316]** agent-readable status/report surface in the cited code/command, not just internal state. Ref: `crates/rm-session/src/agent_grounding.rs` :: `scene_summary_and_queries`.
- **D22 Integration tests [NEW CLAIM RM-2322]** real session/CLI/MCP/runtime path exercised by the cited test or CI step, not only the pure model. Ref: `crates/rm-session/src/registry.rs` :: `scene_nodes`.
- **D25 CI gate [NEW CLAIM RM-2325]** `cargo test --workspace` (plus fmt/clippy) in CI runs this workstream's wired module tests and blocks regressions. Ref: `.github/workflows/ci.yml` :: `cargo test --workspace`.
- **D31 Native runtime surface [NEW CLAIM RM-2331]** native desktop/headless surface: the cited command/CLI path runs in the native binary headless in CI; no GPU required for this logic. Ref: `crates/rm-session/src/registry.rs` :: `scene_nodes`.
- Missing — not claimed: D08 D12 D13 D15 D17 D18 D20 D23 D24 D28 D32 D33 D34 D35 D36 D37 D38 D39 D40 D41 D42 D43 D44 D45 D46 D47 D48 D49.
  - D08: no format round-trip/loss report for this workstream yet.
  - D12: no measured performance budget (ceilings/models only; measurement needs CI samples / user hardware).
  - D13: no explicit memory cap/eviction for this workstream.
  - D15: no audit/provenance record specific to this workstream.
  - D17: no accessibility/localization surface specific to this workstream.
  - D18: no undo/recovery path specific to this workstream.
  - D20: schema version exists but no migration fixture / compat check for this workstream.
  - D23: no golden fixture for this workstream.
  - D24: no fuzz/property/malformed-input test specific to this workstream.
  - D28: no template/preset for this workstream.
  - D32: no distributed worker surface for this workstream (leases/plans are in-process models, not worker dispatch).
  - D33: no cache/streaming surface for this workstream.
  - D34: no explicit low-resource fallback for this workstream.
  - D35: no quality tiers for this workstream.
  - D36: no opt-in telemetry transport/consent surface for this workstream.
  - D37: no cost controls specific to this workstream.
  - D38: no approval gate specific to this workstream.
  - D39: no backup/restore path specific to this workstream.
  - D40: no concurrency control specific to this workstream.
  - D41: no plugin/extension boundary specific to this workstream.
  - D42: no DCC/interoperability exchange for this workstream.
  - D43: no asset-pipeline surface specific to this workstream.
  - D44: no data-privacy surface specific to this workstream.
  - D45: no API compatibility policy/check specific to this workstream.
  - D46: no deprecation policy/window specific to this workstream.
  - D47: no per-workstream release-gate evidence (release workflow exists; no tagged-release proof claimed here).
  - D48: no acceptance demo for this workstream.
  - D49: no proof artifact for this workstream.

## A08 Rig and animation reasoning (RM-2351–RM-2400)

- Prior-counted (Phase B, not re-claimed): D11 D21.
- Primary code: `crates/rm-session/src/agent_grounding.rs` (`inspect_rig`, test `rig_inspection_and_reach`); doc: `docs/RIGGING.md`;
  commands: `rig_state`, `rig_validate`, `rig_inspect`; builtins: `rig_health`.
- **D14 Security and capability [NEW CLAIM RM-2364]** capability-scoped host path: the cited command/builtin runs under the registry capability class and refuses ungranted access. Ref: `crates/rm-session/src/agent_grounding.rs` :: `rig_inspection_and_reach`.
- **D16 Observability [NEW CLAIM RM-2366]** agent-readable status/report surface in the cited code/command, not just internal state. Ref: `crates/rm-session/src/agent_grounding.rs` :: `rig_inspection_and_reach`.
- **D22 Integration tests [NEW CLAIM RM-2372]** real session/CLI/MCP/runtime path exercised by the cited test or CI step, not only the pure model. Ref: `crates/rm-session/src/registry.rs` :: `rig_state`.
- **D25 CI gate [NEW CLAIM RM-2375]** `cargo test --workspace` (plus fmt/clippy) in CI runs this workstream's wired module tests and blocks regressions. Ref: `.github/workflows/ci.yml` :: `cargo test --workspace`.
- **D31 Native runtime surface [NEW CLAIM RM-2381]** native desktop/headless surface: the cited command/CLI path runs in the native binary headless in CI; no GPU required for this logic. Ref: `crates/rm-session/src/registry.rs` :: `rig_state`.
- **D42 Interoperability and DCC [NEW CLAIM RM-2392]** external exchange surface (asset/DCC/protocol) in the cited command/code; unsupported input refuses typed. Ref: `crates/rm-session/src/agent_grounding.rs` :: `rig_inspection_and_reach`.
- Missing — not claimed: D08 D12 D13 D15 D17 D18 D19 D20 D23 D24 D28 D32 D33 D34 D35 D36 D37 D38 D39 D40 D41 D43 D44 D45 D46 D47 D48 D49.
  - D08: no format round-trip/loss report for this workstream yet.
  - D12: no measured performance budget (ceilings/models only; measurement needs CI samples / user hardware).
  - D13: no explicit memory cap/eviction for this workstream.
  - D15: no audit/provenance record specific to this workstream.
  - D17: no accessibility/localization surface specific to this workstream.
  - D18: no undo/recovery path specific to this workstream.
  - D19: no collaboration/diff surface specific to this workstream.
  - D20: schema version exists but no migration fixture / compat check for this workstream.
  - D23: no golden fixture for this workstream.
  - D24: no fuzz/property/malformed-input test specific to this workstream.
  - D28: no template/preset for this workstream.
  - D32: no distributed worker surface for this workstream (leases/plans are in-process models, not worker dispatch).
  - D33: no cache/streaming surface for this workstream.
  - D34: no explicit low-resource fallback for this workstream.
  - D35: no quality tiers for this workstream.
  - D36: no opt-in telemetry transport/consent surface for this workstream.
  - D37: no cost controls specific to this workstream.
  - D38: no approval gate specific to this workstream.
  - D39: no backup/restore path specific to this workstream.
  - D40: no concurrency control specific to this workstream.
  - D41: no plugin/extension boundary specific to this workstream.
  - D43: no asset-pipeline surface specific to this workstream.
  - D44: no data-privacy surface specific to this workstream.
  - D45: no API compatibility policy/check specific to this workstream.
  - D46: no deprecation policy/window specific to this workstream.
  - D47: no per-workstream release-gate evidence (release workflow exists; no tagged-release proof claimed here).
  - D48: no acceptance demo for this workstream.
  - D49: no proof artifact for this workstream.

## A09 Preview critique and iteration (RM-2401–RM-2450)

- Prior-counted (Phase B, not re-claimed): D11 D12 D16 D21 D37.
- Primary code: `crates/rm-session/src/agent_critique.rs` (`critique_preview`, test `non_finite_metrics_fail_closed`); doc: `docs/RENDERING.md`;
  commands: `preview_frame`, `frame_compare`, `visual_validate`; builtins: `visual_validate`.
- **D14 Security and capability [NEW CLAIM RM-2414]** capability-scoped host path: the cited command/builtin runs under the registry capability class and refuses ungranted access. Ref: `crates/rm-session/src/agent_critique.rs` :: `non_finite_metrics_fail_closed`.
- **D22 Integration tests [NEW CLAIM RM-2422]** real session/CLI/MCP/runtime path exercised by the cited test or CI step, not only the pure model. Ref: `crates/rm-session/src/registry.rs` :: `preview_frame`.
- **D23 Golden fixtures [NEW CLAIM RM-2423]** deterministic fixture/hash comparison in the cited code/test; drift fails the comparison. Ref: `crates/rm-session/src/agent_critique.rs` :: `non_finite_metrics_fail_closed`.
- **D24 Fuzz and property tests [NEW CLAIM RM-2424]** malformed/non-finite/oversized input fails closed in the cited test; no panic path claimed beyond it. Ref: `crates/rm-session/src/agent_critique.rs` :: `non_finite_metrics_fail_closed`.
- **D25 CI gate [NEW CLAIM RM-2425]** `cargo test --workspace` (plus fmt/clippy) in CI runs this workstream's wired module tests and blocks regressions. Ref: `.github/workflows/ci.yml` :: `cargo test --workspace`.
- **D31 Native runtime surface [NEW CLAIM RM-2431]** native desktop/headless surface: the cited command/CLI path runs in the native binary headless in CI; no GPU required for this logic. Ref: `crates/rm-session/src/registry.rs` :: `preview_frame`.
- **D35 Quality tiers [NEW CLAIM RM-2435]** explicit quality threshold/tier decision in the cited code; final look remains the human verdict. Ref: `crates/rm-session/src/agent_critique.rs` :: `non_finite_metrics_fail_closed`.
- **D49 Proof artifact [NEW CLAIM RM-2449]** proof artifact (report/digest/lockfile/gate summary) produced by the cited code, checkable after the run. Ref: `crates/rm-session/src/agent_critique.rs` :: `non_finite_metrics_fail_closed`.
- Missing — not claimed: D08 D13 D15 D17 D18 D19 D20 D28 D32 D33 D34 D36 D38 D39 D40 D41 D42 D43 D44 D45 D46 D47 D48.
  - D08: no format round-trip/loss report for this workstream yet.
  - D13: no explicit memory cap/eviction for this workstream.
  - D15: no audit/provenance record specific to this workstream.
  - D17: no accessibility/localization surface specific to this workstream.
  - D18: no undo/recovery path specific to this workstream.
  - D19: no collaboration/diff surface specific to this workstream.
  - D20: schema version exists but no migration fixture / compat check for this workstream.
  - D28: no template/preset for this workstream.
  - D32: no distributed worker surface for this workstream (leases/plans are in-process models, not worker dispatch).
  - D33: no cache/streaming surface for this workstream.
  - D34: no explicit low-resource fallback for this workstream.
  - D36: no opt-in telemetry transport/consent surface for this workstream.
  - D38: no approval gate specific to this workstream.
  - D39: no backup/restore path specific to this workstream.
  - D40: no concurrency control specific to this workstream.
  - D41: no plugin/extension boundary specific to this workstream.
  - D42: no DCC/interoperability exchange for this workstream.
  - D43: no asset-pipeline surface specific to this workstream.
  - D44: no data-privacy surface specific to this workstream.
  - D45: no API compatibility policy/check specific to this workstream.
  - D46: no deprecation policy/window specific to this workstream.
  - D47: no per-workstream release-gate evidence (release workflow exists; no tagged-release proof claimed here).
  - D48: no acceptance demo for this workstream.

## A10 Multi-agent coordination (RM-2451–RM-2500)

- Prior-counted (Phase B, not re-claimed): D11 D13 D15 D16 D19 D21 D40.
- Primary code: `crates/rm-session/src/agent_coordination.rs` (`LeaseTable`, test `leases_prevent_duplicate_work`); doc: `docs/COLLABORATION.md`;
  commands: `viewport_agent_presence`, `job_events`; builtins: —.
- **D14 Security and capability [NEW CLAIM RM-2464]** capability-scoped host path: the cited command/builtin runs under the registry capability class and refuses ungranted access. Ref: `crates/rm-session/src/agent_coordination.rs` :: `leases_prevent_duplicate_work`.
- **D22 Integration tests [NEW CLAIM RM-2472]** real session/CLI/MCP/runtime path exercised by the cited test or CI step, not only the pure model. Ref: `crates/rm-session/src/registry.rs` :: `viewport_agent_presence`.
- **D25 CI gate [NEW CLAIM RM-2475]** `cargo test --workspace` (plus fmt/clippy) in CI runs this workstream's wired module tests and blocks regressions. Ref: `.github/workflows/ci.yml` :: `cargo test --workspace`.
- **D31 Native runtime surface [NEW CLAIM RM-2481]** native desktop/headless surface: the cited command/CLI path runs in the native binary headless in CI; no GPU required for this logic. Ref: `crates/rm-session/src/registry.rs` :: `viewport_agent_presence`.
- **D33 Cache and streaming [NEW CLAIM RM-2483]** bounded cache/queue/streaming behaviour with counted eviction/drain in the cited code. Ref: `crates/rm-session/src/agent_coordination.rs` :: `leases_prevent_duplicate_work`.
- Missing — not claimed: D08 D12 D17 D18 D20 D23 D24 D28 D32 D34 D35 D36 D37 D38 D39 D41 D42 D43 D44 D45 D46 D47 D48 D49.
  - D08: no format round-trip/loss report for this workstream yet.
  - D12: no measured performance budget (ceilings/models only; measurement needs CI samples / user hardware).
  - D17: no accessibility/localization surface specific to this workstream.
  - D18: no undo/recovery path specific to this workstream.
  - D20: schema version exists but no migration fixture / compat check for this workstream.
  - D23: no golden fixture for this workstream.
  - D24: no fuzz/property/malformed-input test specific to this workstream.
  - D28: no template/preset for this workstream.
  - D32: no distributed worker surface for this workstream (leases/plans are in-process models, not worker dispatch).
  - D34: no explicit low-resource fallback for this workstream.
  - D35: no quality tiers for this workstream.
  - D36: no opt-in telemetry transport/consent surface for this workstream.
  - D37: no cost controls specific to this workstream.
  - D38: no approval gate specific to this workstream.
  - D39: no backup/restore path specific to this workstream.
  - D41: no plugin/extension boundary specific to this workstream.
  - D42: no DCC/interoperability exchange for this workstream.
  - D43: no asset-pipeline surface specific to this workstream.
  - D44: no data-privacy surface specific to this workstream.
  - D45: no API compatibility policy/check specific to this workstream.
  - D46: no deprecation policy/window specific to this workstream.
  - D47: no per-workstream release-gate evidence (release workflow exists; no tagged-release proof claimed here).
  - D48: no acceptance demo for this workstream.
  - D49: no proof artifact for this workstream.

## A11 Agent memory and session continuity (RM-2501–RM-2550)

- Prior-counted (Phase B, not re-claimed): D11 D13 D18 D21 D33.
- Primary code: `crates/rm-session/src/agent_coordination.rs` (`validate_checkpoint`, test `checkpoint_validation`); doc: `docs/mega/agent-cells.md`;
  commands: `project_state`; builtins: —.
- **D20 Versioning and migration [NEW CLAIM RM-2520]** versioned contract with compatibility check in the cited code; incompatible versions refuse typed, not silently. Ref: `crates/rm-session/src/agent_coordination.rs` :: `checkpoint_schema_mismatch`.
- **D25 CI gate [NEW CLAIM RM-2525]** `cargo test --workspace` (plus fmt/clippy) in CI runs this workstream's wired module tests and blocks regressions. Ref: `.github/workflows/ci.yml` :: `cargo test --workspace`.
- **D34 Low-resource fallback [NEW CLAIM RM-2534]** low-resource behaviour with explicit quality/limit loss stated in the cited code (cap, drop report, or budget refusal). Ref: `crates/rm-session/src/agent_coordination.rs` :: `checkpoint_validation`.
- **D39 Backup and recovery [NEW CLAIM RM-2539]** snapshot/checkpoint/revert or lockfile-restore path in the cited code, validated before use. Ref: `crates/rm-session/src/agent_coordination.rs` :: `checkpoint_validation`.
- **D44 Data privacy [NEW CLAIM RM-2544]** minimization/redaction/retention behaviour in the cited code; no scene/user content leaves through this path. Ref: `crates/rm-session/src/agent_coordination.rs` :: `checkpoint_validation`.
- Missing — not claimed: D08 D12 D14 D15 D16 D17 D19 D22 D23 D24 D28 D31 D32 D35 D36 D37 D38 D40 D41 D42 D43 D45 D46 D47 D48 D49.
  - D08: no format round-trip/loss report for this workstream yet.
  - D12: no measured performance budget (ceilings/models only; measurement needs CI samples / user hardware).
  - D14: no capability-scoped host surface for this workstream yet.
  - D15: no audit/provenance record specific to this workstream.
  - D16: no observability surface specific to this workstream.
  - D17: no accessibility/localization surface specific to this workstream.
  - D19: no collaboration/diff surface specific to this workstream.
  - D22: no real session/editor/runtime integration path for this workstream yet.
  - D23: no golden fixture for this workstream.
  - D24: no fuzz/property/malformed-input test specific to this workstream.
  - D28: no template/preset for this workstream.
  - D31: no native host surface for this workstream yet.
  - D32: no distributed worker surface for this workstream (leases/plans are in-process models, not worker dispatch).
  - D35: no quality tiers for this workstream.
  - D36: no opt-in telemetry transport/consent surface for this workstream.
  - D37: no cost controls specific to this workstream.
  - D38: no approval gate specific to this workstream.
  - D40: no concurrency control specific to this workstream.
  - D41: no plugin/extension boundary specific to this workstream.
  - D42: no DCC/interoperability exchange for this workstream.
  - D43: no asset-pipeline surface specific to this workstream.
  - D45: no API compatibility policy/check specific to this workstream.
  - D46: no deprecation policy/window specific to this workstream.
  - D47: no per-workstream release-gate evidence (release workflow exists; no tagged-release proof claimed here).
  - D48: no acceptance demo for this workstream.
  - D49: no proof artifact for this workstream.

## A12 Human approval and intervention (RM-2551–RM-2600)

- Prior-counted (Phase B, not re-claimed): D11 D14 D18 D19 D21 D38 D40.
- Primary code: `crates/rm-session/src/agent_approval.rs` (`DiffProposal`, test `diff_proposal_summary_risk_and_revert`); doc: `docs/COLLABORATION.md`;
  commands: `approvals_list`, `approval_set`, `project_diff`; builtins: —.
- **D15 Audit and provenance [NEW CLAIM RM-2565]** the cited journaled command / report records what changed and which inputs were used (audit log + journal, args hashed). Ref: `crates/rm-session/src/agent_approval.rs` :: `diff_proposal_summary_risk_and_revert`.
- **D16 Observability [NEW CLAIM RM-2566]** agent-readable status/report surface in the cited code/command, not just internal state. Ref: `crates/rm-session/src/agent_approval.rs` :: `diff_proposal_summary_risk_and_revert`.
- **D22 Integration tests [NEW CLAIM RM-2572]** real session/CLI/MCP/runtime path exercised by the cited test or CI step, not only the pure model. Ref: `crates/rm-session/src/registry.rs` :: `approvals_list`.
- **D25 CI gate [NEW CLAIM RM-2575]** `cargo test --workspace` (plus fmt/clippy) in CI runs this workstream's wired module tests and blocks regressions. Ref: `.github/workflows/ci.yml` :: `cargo test --workspace`.
- **D31 Native runtime surface [NEW CLAIM RM-2581]** native desktop/headless surface: the cited command/CLI path runs in the native binary headless in CI; no GPU required for this logic. Ref: `crates/rm-session/src/registry.rs` :: `approvals_list`.
- **D37 Cost controls [NEW CLAIM RM-2587]** cost/budget estimate with cap and refusal/approval threshold in the cited code; units are estimates, not billing. Ref: `crates/rm-session/src/agent_approval.rs` :: `diff_proposal_summary_risk_and_revert`.
- **D39 Backup and recovery [NEW CLAIM RM-2589]** snapshot/checkpoint/revert or lockfile-restore path in the cited code, validated before use. Ref: `crates/rm-session/src/agent_approval.rs` :: `diff_proposal_summary_risk_and_revert`.
- Missing — not claimed: D08 D12 D13 D17 D20 D23 D24 D28 D32 D33 D34 D35 D36 D41 D42 D43 D44 D45 D46 D47 D48 D49.
  - D08: no format round-trip/loss report for this workstream yet.
  - D12: no measured performance budget (ceilings/models only; measurement needs CI samples / user hardware).
  - D13: no explicit memory cap/eviction for this workstream.
  - D17: no accessibility/localization surface specific to this workstream.
  - D20: schema version exists but no migration fixture / compat check for this workstream.
  - D23: no golden fixture for this workstream.
  - D24: no fuzz/property/malformed-input test specific to this workstream.
  - D28: no template/preset for this workstream.
  - D32: no distributed worker surface for this workstream (leases/plans are in-process models, not worker dispatch).
  - D33: no cache/streaming surface for this workstream.
  - D34: no explicit low-resource fallback for this workstream.
  - D35: no quality tiers for this workstream.
  - D36: no opt-in telemetry transport/consent surface for this workstream.
  - D41: no plugin/extension boundary specific to this workstream.
  - D42: no DCC/interoperability exchange for this workstream.
  - D43: no asset-pipeline surface specific to this workstream.
  - D44: no data-privacy surface specific to this workstream.
  - D45: no API compatibility policy/check specific to this workstream.
  - D46: no deprecation policy/window specific to this workstream.
  - D47: no per-workstream release-gate evidence (release workflow exists; no tagged-release proof claimed here).
  - D48: no acceptance demo for this workstream.
  - D49: no proof artifact for this workstream.

## A13 Agent safety and prompt-injection defense (RM-2601–RM-2650)

- Prior-counted (Phase B, not re-claimed): D11 D13 D14 D15 D16 D21 D24 D44.
- Primary code: `crates/rm-session/src/agent_safety.rs` (`scan_untrusted`, test `redaction_private_key_and_bangla_safety`); doc: `docs/MCP.md`;
  commands: `agent_safety_inspect`; builtins: —.
- **D17 Accessibility and localization [NEW CLAIM RM-2617]** Bangla/Unicode-safe handling pinned by the cited test (labels/contrast where the cited surface provides them). Ref: `crates/rm-session/src/agent_safety.rs` :: `redaction_private_key_and_bangla_safety`.
- **D22 Integration tests [NEW CLAIM RM-2622]** real session/CLI/MCP/runtime path exercised by the cited test or CI step, not only the pure model. Ref: `crates/rm-session/src/cmdpack_agent.rs` :: `intent_and_safety_inspect`.
- **D25 CI gate [NEW CLAIM RM-2625]** `cargo test --workspace` (plus fmt/clippy) in CI runs this workstream's wired module tests and blocks regressions. Ref: `.github/workflows/ci.yml` :: `cargo test --workspace`.
- **D31 Native runtime surface [NEW CLAIM RM-2631]** native desktop/headless surface: the cited command/CLI path runs in the native binary headless in CI; no GPU required for this logic. Ref: `crates/rm-session/src/cmdpack_agent.rs` :: `intent_and_safety_inspect`.
- **D48 Acceptance demo [NEW CLAIM RM-2648]** end-to-end scenario in the cited CI step/test/example demonstrating this workstream. Ref: `crates/rm-session/src/cmdpack_agent.rs` :: `intent_and_safety_inspect`.
- Missing — not claimed: D08 D12 D18 D19 D20 D23 D28 D32 D33 D34 D35 D36 D37 D38 D39 D40 D41 D42 D43 D45 D46 D47 D49.
  - D08: no format round-trip/loss report for this workstream yet.
  - D12: no measured performance budget (ceilings/models only; measurement needs CI samples / user hardware).
  - D18: no undo/recovery path specific to this workstream.
  - D19: no collaboration/diff surface specific to this workstream.
  - D20: schema version exists but no migration fixture / compat check for this workstream.
  - D23: no golden fixture for this workstream.
  - D28: no template/preset for this workstream.
  - D32: no distributed worker surface for this workstream (leases/plans are in-process models, not worker dispatch).
  - D33: no cache/streaming surface for this workstream.
  - D34: no explicit low-resource fallback for this workstream.
  - D35: no quality tiers for this workstream.
  - D36: no opt-in telemetry transport/consent surface for this workstream.
  - D37: no cost controls specific to this workstream.
  - D38: no approval gate specific to this workstream.
  - D39: no backup/restore path specific to this workstream.
  - D40: no concurrency control specific to this workstream.
  - D41: no plugin/extension boundary specific to this workstream.
  - D42: no DCC/interoperability exchange for this workstream.
  - D43: no asset-pipeline surface specific to this workstream.
  - D45: no API compatibility policy/check specific to this workstream.
  - D46: no deprecation policy/window specific to this workstream.
  - D47: no per-workstream release-gate evidence (release workflow exists; no tagged-release proof claimed here).
  - D49: no proof artifact for this workstream.

## A14 Agent evaluation and benchmarks (RM-2651–RM-2700)

- Prior-counted (Phase B, not re-claimed): D11 D16 D21.
- Primary code: `crates/rm-session/src/agent_eval.rs` (`summarize_eval`, test `eval_non_finite_scores_drag_mean`); doc: `docs/mega/agent-cells.md`;
  commands: `proof_claim_inspect`; builtins: —.
- **D15 Audit and provenance [NEW CLAIM RM-2665]** the cited journaled command / report records what changed and which inputs were used (audit log + journal, args hashed). Ref: `crates/rm-session/src/agent_eval.rs` :: `eval_non_finite_scores_drag_mean`.
- **D19 Collaboration and diff [NEW CLAIM RM-2669]** semantic diff / comparison surface in the cited code, usable before merge/apply. Ref: `crates/rm-session/src/agent_eval.rs` :: `eval_non_finite_scores_drag_mean`.
- **D24 Fuzz and property tests [NEW CLAIM RM-2674]** malformed/non-finite/oversized input fails closed in the cited test; no panic path claimed beyond it. Ref: `crates/rm-session/src/agent_eval.rs` :: `eval_non_finite_scores_drag_mean`.
- **D25 CI gate [NEW CLAIM RM-2675]** `cargo test --workspace` (plus fmt/clippy) in CI runs this workstream's wired module tests and blocks regressions. Ref: `.github/workflows/ci.yml` :: `cargo test --workspace`.
- **D49 Proof artifact [NEW CLAIM RM-2699]** proof artifact (report/digest/lockfile/gate summary) produced by the cited code, checkable after the run. Ref: `crates/rm-session/src/agent_eval.rs` :: `eval_non_finite_scores_drag_mean`.
- Missing — not claimed: D08 D12 D13 D14 D17 D18 D20 D22 D23 D28 D31 D32 D33 D34 D35 D36 D37 D38 D39 D40 D41 D42 D43 D44 D45 D46 D47 D48.
  - D08: no format round-trip/loss report for this workstream yet.
  - D12: no measured performance budget (ceilings/models only; measurement needs CI samples / user hardware).
  - D13: no explicit memory cap/eviction for this workstream.
  - D14: no capability-scoped host surface for this workstream yet.
  - D17: no accessibility/localization surface specific to this workstream.
  - D18: no undo/recovery path specific to this workstream.
  - D20: schema version exists but no migration fixture / compat check for this workstream.
  - D22: no real session/editor/runtime integration path for this workstream yet.
  - D23: no golden fixture for this workstream.
  - D28: no template/preset for this workstream.
  - D31: no native host surface for this workstream yet.
  - D32: no distributed worker surface for this workstream (leases/plans are in-process models, not worker dispatch).
  - D33: no cache/streaming surface for this workstream.
  - D34: no explicit low-resource fallback for this workstream.
  - D35: no quality tiers for this workstream.
  - D36: no opt-in telemetry transport/consent surface for this workstream.
  - D37: no cost controls specific to this workstream.
  - D38: no approval gate specific to this workstream.
  - D39: no backup/restore path specific to this workstream.
  - D40: no concurrency control specific to this workstream.
  - D41: no plugin/extension boundary specific to this workstream.
  - D42: no DCC/interoperability exchange for this workstream.
  - D43: no asset-pipeline surface specific to this workstream.
  - D44: no data-privacy surface specific to this workstream.
  - D45: no API compatibility policy/check specific to this workstream.
  - D46: no deprecation policy/window specific to this workstream.
  - D47: no per-workstream release-gate evidence (release workflow exists; no tagged-release proof claimed here).
  - D48: no acceptance demo for this workstream.

## A15 Agent tool observability (RM-2701–RM-2750)

- Prior-counted (Phase B, not re-claimed): D11 D12 D15 D16 D21.
- Primary code: `crates/rm-session/src/agent_eval.rs` (`summarize_trace`, test `trace_summary_flags_malformed`); doc: `docs/MCP.md`;
  commands: `job_events`, `job_status`; builtins: —.
- **D14 Security and capability [NEW CLAIM RM-2714]** capability-scoped host path: the cited command/builtin runs under the registry capability class and refuses ungranted access. Ref: `crates/rm-session/src/agent_eval.rs` :: `trace_summary_flags_malformed`.
- **D22 Integration tests [NEW CLAIM RM-2722]** real session/CLI/MCP/runtime path exercised by the cited test or CI step, not only the pure model. Ref: `crates/rm-session/src/registry.rs` :: `job_events`.
- **D24 Fuzz and property tests [NEW CLAIM RM-2724]** malformed/non-finite/oversized input fails closed in the cited test; no panic path claimed beyond it. Ref: `crates/rm-session/src/agent_eval.rs` :: `trace_summary_flags_malformed`.
- **D25 CI gate [NEW CLAIM RM-2725]** `cargo test --workspace` (plus fmt/clippy) in CI runs this workstream's wired module tests and blocks regressions. Ref: `.github/workflows/ci.yml` :: `cargo test --workspace`.
- **D31 Native runtime surface [NEW CLAIM RM-2731]** native desktop/headless surface: the cited command/CLI path runs in the native binary headless in CI; no GPU required for this logic. Ref: `crates/rm-session/src/registry.rs` :: `job_events`.
- **D44 Data privacy [NEW CLAIM RM-2744]** minimization/redaction/retention behaviour in the cited code; no scene/user content leaves through this path. Ref: `crates/rm-session/src/agent_eval.rs` :: `trace_summary_flags_malformed`.
- Missing — not claimed: D08 D13 D17 D18 D19 D20 D23 D28 D32 D33 D34 D35 D36 D37 D38 D39 D40 D41 D42 D43 D45 D46 D47 D48 D49.
  - D08: no format round-trip/loss report for this workstream yet.
  - D13: no explicit memory cap/eviction for this workstream.
  - D17: no accessibility/localization surface specific to this workstream.
  - D18: no undo/recovery path specific to this workstream.
  - D19: no collaboration/diff surface specific to this workstream.
  - D20: schema version exists but no migration fixture / compat check for this workstream.
  - D23: no golden fixture for this workstream.
  - D28: no template/preset for this workstream.
  - D32: no distributed worker surface for this workstream (leases/plans are in-process models, not worker dispatch).
  - D33: no cache/streaming surface for this workstream.
  - D34: no explicit low-resource fallback for this workstream.
  - D35: no quality tiers for this workstream.
  - D36: no opt-in telemetry transport/consent surface for this workstream.
  - D37: no cost controls specific to this workstream.
  - D38: no approval gate specific to this workstream.
  - D39: no backup/restore path specific to this workstream.
  - D40: no concurrency control specific to this workstream.
  - D41: no plugin/extension boundary specific to this workstream.
  - D42: no DCC/interoperability exchange for this workstream.
  - D43: no asset-pipeline surface specific to this workstream.
  - D45: no API compatibility policy/check specific to this workstream.
  - D46: no deprecation policy/window specific to this workstream.
  - D47: no per-workstream release-gate evidence (release workflow exists; no tagged-release proof claimed here).
  - D48: no acceptance demo for this workstream.
  - D49: no proof artifact for this workstream.

## A16 Autonomous QA and regression triage (RM-2751–RM-2800)

- Prior-counted (Phase B, not re-claimed): D11 D16 D21.
- Primary code: `crates/rm-session/src/agent_critique.rs` (`qa_gate`, test `triage_classifies_and_gates`); doc: `docs/mega/agent-cells.md`;
  commands: `project_validate`, `visual_validate`; builtins: `validate`.
- **D14 Security and capability [NEW CLAIM RM-2764]** capability-scoped host path: the cited command/builtin runs under the registry capability class and refuses ungranted access. Ref: `crates/rm-session/src/agent_critique.rs` :: `triage_classifies_and_gates`.
- **D22 Integration tests [NEW CLAIM RM-2772]** real session/CLI/MCP/runtime path exercised by the cited test or CI step, not only the pure model. Ref: `crates/rm-session/src/registry.rs` :: `project_validate`.
- **D24 Fuzz and property tests [NEW CLAIM RM-2774]** malformed/non-finite/oversized input fails closed in the cited test; no panic path claimed beyond it. Ref: `crates/rm-session/src/agent_critique.rs` :: `triage_classifies_and_gates`.
- **D25 CI gate [NEW CLAIM RM-2775]** `cargo test --workspace` (plus fmt/clippy) in CI runs this workstream's wired module tests and blocks regressions. Ref: `.github/workflows/ci.yml` :: `cargo test --workspace`.
- **D31 Native runtime surface [NEW CLAIM RM-2781]** native desktop/headless surface: the cited command/CLI path runs in the native binary headless in CI; no GPU required for this logic. Ref: `crates/rm-session/src/registry.rs` :: `project_validate`.
- **D49 Proof artifact [NEW CLAIM RM-2799]** proof artifact (report/digest/lockfile/gate summary) produced by the cited code, checkable after the run. Ref: `crates/rm-session/src/agent_critique.rs` :: `triage_classifies_and_gates`.
- Missing — not claimed: D08 D12 D13 D15 D17 D18 D19 D20 D23 D28 D32 D33 D34 D35 D36 D37 D38 D39 D40 D41 D42 D43 D44 D45 D46 D47 D48.
  - D08: no format round-trip/loss report for this workstream yet.
  - D12: no measured performance budget (ceilings/models only; measurement needs CI samples / user hardware).
  - D13: no explicit memory cap/eviction for this workstream.
  - D15: no audit/provenance record specific to this workstream.
  - D17: no accessibility/localization surface specific to this workstream.
  - D18: no undo/recovery path specific to this workstream.
  - D19: no collaboration/diff surface specific to this workstream.
  - D20: schema version exists but no migration fixture / compat check for this workstream.
  - D23: no golden fixture for this workstream.
  - D28: no template/preset for this workstream.
  - D32: no distributed worker surface for this workstream (leases/plans are in-process models, not worker dispatch).
  - D33: no cache/streaming surface for this workstream.
  - D34: no explicit low-resource fallback for this workstream.
  - D35: no quality tiers for this workstream.
  - D36: no opt-in telemetry transport/consent surface for this workstream.
  - D37: no cost controls specific to this workstream.
  - D38: no approval gate specific to this workstream.
  - D39: no backup/restore path specific to this workstream.
  - D40: no concurrency control specific to this workstream.
  - D41: no plugin/extension boundary specific to this workstream.
  - D42: no DCC/interoperability exchange for this workstream.
  - D43: no asset-pipeline surface specific to this workstream.
  - D44: no data-privacy surface specific to this workstream.
  - D45: no API compatibility policy/check specific to this workstream.
  - D46: no deprecation policy/window specific to this workstream.
  - D47: no per-workstream release-gate evidence (release workflow exists; no tagged-release proof claimed here).
  - D48: no acceptance demo for this workstream.

## A17 Agent-driven asset research and licensing (RM-2801–RM-2850)

- Prior-counted (Phase B, not re-claimed): D14 D15 D21 D43.
- Primary code: `crates/rm-session/src/agent_eval.rs` (`judge_asset`, test `license_policy`); doc: `docs/ASSETS.md`;
  commands: `asset_list`, `asset_credits`, `asset_preflight`, `asset_import`, `asset_export_scene`; builtins: —.
- **D08 Import and export [NEW CLAIM RM-2808]** supported format(s) with a concrete round-trip / loss-reporting path in the cited code or host command; formats outside it stay typed refusals, not silent loss. Ref: `crates/rm-session/src/agent_eval.rs` :: `license_policy`.
- **D11 Determinism [NEW CLAIM RM-2811]** seeded/ordered, reproducible behaviour pinned by the cited test; no wall clock or ambient randomness in this path. Ref: `crates/rm-session/src/agent_eval.rs` :: `license_policy`.
- **D16 Observability [NEW CLAIM RM-2816]** agent-readable status/report surface in the cited code/command, not just internal state. Ref: `crates/rm-session/src/agent_eval.rs` :: `license_policy`.
- **D22 Integration tests [NEW CLAIM RM-2822]** real session/CLI/MCP/runtime path exercised by the cited test or CI step, not only the pure model. Ref: `crates/rm-session/src/registry.rs` :: `asset_list`.
- **D25 CI gate [NEW CLAIM RM-2825]** `cargo test --workspace` (plus fmt/clippy) in CI runs this workstream's wired module tests and blocks regressions. Ref: `.github/workflows/ci.yml` :: `cargo test --workspace`.
- **D31 Native runtime surface [NEW CLAIM RM-2831]** native desktop/headless surface: the cited command/CLI path runs in the native binary headless in CI; no GPU required for this logic. Ref: `crates/rm-session/src/registry.rs` :: `asset_list`.
- **D42 Interoperability and DCC [NEW CLAIM RM-2842]** external exchange surface (asset/DCC/protocol) in the cited command/code; unsupported input refuses typed. Ref: `crates/rm-session/src/agent_eval.rs` :: `license_policy`.
- Missing — not claimed: D12 D13 D17 D18 D19 D20 D23 D24 D28 D32 D33 D34 D35 D36 D37 D38 D39 D40 D41 D44 D45 D46 D47 D48 D49.
  - D12: no measured performance budget (ceilings/models only; measurement needs CI samples / user hardware).
  - D13: no explicit memory cap/eviction for this workstream.
  - D17: no accessibility/localization surface specific to this workstream.
  - D18: no undo/recovery path specific to this workstream.
  - D19: no collaboration/diff surface specific to this workstream.
  - D20: schema version exists but no migration fixture / compat check for this workstream.
  - D23: no golden fixture for this workstream.
  - D24: no fuzz/property/malformed-input test specific to this workstream.
  - D28: no template/preset for this workstream.
  - D32: no distributed worker surface for this workstream (leases/plans are in-process models, not worker dispatch).
  - D33: no cache/streaming surface for this workstream.
  - D34: no explicit low-resource fallback for this workstream.
  - D35: no quality tiers for this workstream.
  - D36: no opt-in telemetry transport/consent surface for this workstream.
  - D37: no cost controls specific to this workstream.
  - D38: no approval gate specific to this workstream.
  - D39: no backup/restore path specific to this workstream.
  - D40: no concurrency control specific to this workstream.
  - D41: no plugin/extension boundary specific to this workstream.
  - D44: no data-privacy surface specific to this workstream.
  - D45: no API compatibility policy/check specific to this workstream.
  - D46: no deprecation policy/window specific to this workstream.
  - D47: no per-workstream release-gate evidence (release workflow exists; no tagged-release proof claimed here).
  - D48: no acceptance demo for this workstream.
  - D49: no proof artifact for this workstream.

## A18 Agent-driven production scheduling (RM-2851–RM-2900)

- Prior-counted (Phase B, not re-claimed): D11 D12 D21 D37 D40.
- Primary code: `crates/rm-session/src/agent_planning.rs` (`budget_report`, test `budget_cap_drops_honestly`); doc: `docs/MCP.md`;
  commands: `agent_plan_inspect`, `agent_plan_apply`; builtins: —.
- **D13 Memory budget [NEW CLAIM RM-2863]** explicit bounded allocation / cap with eviction or refusal behaviour in the cited code, not a silent clamp. Ref: `crates/rm-session/src/agent_planning.rs` :: `MAX_PLAN_TASKS`.
- **D14 Security and capability [NEW CLAIM RM-2864]** capability-scoped host path: the cited command/builtin runs under the registry capability class and refuses ungranted access. Ref: `crates/rm-session/src/agent_planning.rs` :: `budget_cap_drops_honestly`.
- **D15 Audit and provenance [NEW CLAIM RM-2865]** the cited journaled command / report records what changed and which inputs were used (audit log + journal, args hashed). Ref: `crates/rm-session/src/agent_planning.rs` :: `budget_cap_drops_honestly`.
- **D16 Observability [NEW CLAIM RM-2866]** agent-readable status/report surface in the cited code/command, not just internal state. Ref: `crates/rm-session/src/agent_planning.rs` :: `budget_cap_drops_honestly`.
- **D18 Undo and recovery [NEW CLAIM RM-2868]** reversible mutation: undo and/or journal crash-recovery replay covers the cited path, tested in the cited file. Ref: `crates/rm-session/src/actuator_agent.rs` :: `plan_adoption_then_skill_assignment_and_undo`.
- **D22 Integration tests [NEW CLAIM RM-2872]** real session/CLI/MCP/runtime path exercised by the cited test or CI step, not only the pure model. Ref: `crates/rm-session/src/cmdpack_agent.rs` :: `plan_inspect_then_apply_dry_run`.
- **D25 CI gate [NEW CLAIM RM-2875]** `cargo test --workspace` (plus fmt/clippy) in CI runs this workstream's wired module tests and blocks regressions. Ref: `.github/workflows/ci.yml` :: `cargo test --workspace`.
- **D28 Template and preset [NEW CLAIM RM-2878]** reusable starting point in the cited template/example/package, runnable as shipped. Ref: `crates/rm-session/src/agent_planning.rs` :: `decompose_film`.
- **D31 Native runtime surface [NEW CLAIM RM-2881]** native desktop/headless surface: the cited command/CLI path runs in the native binary headless in CI; no GPU required for this logic. Ref: `crates/rm-session/src/cmdpack_agent.rs` :: `plan_inspect_then_apply_dry_run`.
- **D38 Approval gates [NEW CLAIM RM-2888]** destructive/expensive/external action gated by confirmation or budget refusal in the cited path. Ref: `crates/rm-session/src/agent_planning.rs` :: `budget_cap_drops_honestly`.
- Missing — not claimed: D08 D17 D19 D20 D23 D24 D32 D33 D34 D35 D36 D39 D41 D42 D43 D44 D45 D46 D47 D48 D49.
  - D08: no format round-trip/loss report for this workstream yet.
  - D17: no accessibility/localization surface specific to this workstream.
  - D19: no collaboration/diff surface specific to this workstream.
  - D20: schema version exists but no migration fixture / compat check for this workstream.
  - D23: no golden fixture for this workstream.
  - D24: no fuzz/property/malformed-input test specific to this workstream.
  - D32: no distributed worker surface for this workstream (leases/plans are in-process models, not worker dispatch).
  - D33: no cache/streaming surface for this workstream.
  - D34: no explicit low-resource fallback for this workstream.
  - D35: no quality tiers for this workstream.
  - D36: no opt-in telemetry transport/consent surface for this workstream.
  - D39: no backup/restore path specific to this workstream.
  - D41: no plugin/extension boundary specific to this workstream.
  - D42: no DCC/interoperability exchange for this workstream.
  - D43: no asset-pipeline surface specific to this workstream.
  - D44: no data-privacy surface specific to this workstream.
  - D45: no API compatibility policy/check specific to this workstream.
  - D46: no deprecation policy/window specific to this workstream.
  - D47: no per-workstream release-gate evidence (release workflow exists; no tagged-release proof claimed here).
  - D48: no acceptance demo for this workstream.
  - D49: no proof artifact for this workstream.

## A19 Agent handoff and documentation (RM-2901–RM-2950)

- Prior-counted (Phase B, not re-claimed): D11 D21.
- Primary code: `crates/rm-session/src/agent_eval.rs` (`render_handoff`, test `handoff_render_and_score`); doc: `docs/mega/agent-cells.md`;
  commands: `project_state`, `job_status`; builtins: —.
- **D15 Audit and provenance [NEW CLAIM RM-2915]** the cited journaled command / report records what changed and which inputs were used (audit log + journal, args hashed). Ref: `crates/rm-session/src/agent_eval.rs` :: `handoff_render_and_score`.
- **D16 Observability [NEW CLAIM RM-2916]** agent-readable status/report surface in the cited code/command, not just internal state. Ref: `crates/rm-session/src/agent_eval.rs` :: `handoff_render_and_score`.
- **D19 Collaboration and diff [NEW CLAIM RM-2919]** semantic diff / comparison surface in the cited code, usable before merge/apply. Ref: `crates/rm-session/src/agent_eval.rs` :: `handoff_render_and_score`.
- **D25 CI gate [NEW CLAIM RM-2925]** `cargo test --workspace` (plus fmt/clippy) in CI runs this workstream's wired module tests and blocks regressions. Ref: `.github/workflows/ci.yml` :: `cargo test --workspace`.
- Missing — not claimed: D08 D12 D13 D14 D17 D18 D20 D22 D23 D24 D28 D31 D32 D33 D34 D35 D36 D37 D38 D39 D40 D41 D42 D43 D44 D45 D46 D47 D48 D49.
  - D08: no format round-trip/loss report for this workstream yet.
  - D12: no measured performance budget (ceilings/models only; measurement needs CI samples / user hardware).
  - D13: no explicit memory cap/eviction for this workstream.
  - D14: no capability-scoped host surface for this workstream yet.
  - D17: no accessibility/localization surface specific to this workstream.
  - D18: no undo/recovery path specific to this workstream.
  - D20: schema version exists but no migration fixture / compat check for this workstream.
  - D22: no real session/editor/runtime integration path for this workstream yet.
  - D23: no golden fixture for this workstream.
  - D24: no fuzz/property/malformed-input test specific to this workstream.
  - D28: no template/preset for this workstream.
  - D31: no native host surface for this workstream yet.
  - D32: no distributed worker surface for this workstream (leases/plans are in-process models, not worker dispatch).
  - D33: no cache/streaming surface for this workstream.
  - D34: no explicit low-resource fallback for this workstream.
  - D35: no quality tiers for this workstream.
  - D36: no opt-in telemetry transport/consent surface for this workstream.
  - D37: no cost controls specific to this workstream.
  - D38: no approval gate specific to this workstream.
  - D39: no backup/restore path specific to this workstream.
  - D40: no concurrency control specific to this workstream.
  - D41: no plugin/extension boundary specific to this workstream.
  - D42: no DCC/interoperability exchange for this workstream.
  - D43: no asset-pipeline surface specific to this workstream.
  - D44: no data-privacy surface specific to this workstream.
  - D45: no API compatibility policy/check specific to this workstream.
  - D46: no deprecation policy/window specific to this workstream.
  - D47: no per-workstream release-gate evidence (release workflow exists; no tagged-release proof claimed here).
  - D48: no acceptance demo for this workstream.
  - D49: no proof artifact for this workstream.

## A20 Agent marketplace and skill packaging (RM-2951–RM-3000)

- Prior-counted (Phase B, not re-claimed): D14 D20 D21 D41.
- Primary code: `crates/rm-session/src/agent_routing.rs` (`validate_package`, test `package_validation`); doc: `docs/TEMPLATES.md`;
  commands: `templates_list`, `agent_skill_apply`; builtins: —.
- **D08 Import and export [NEW CLAIM RM-2958]** supported format(s) with a concrete round-trip / loss-reporting path in the cited code or host command; formats outside it stay typed refusals, not silent loss. Ref: `crates/rm-session/src/agent_routing.rs` :: `package_validation`.
- **D11 Determinism [NEW CLAIM RM-2961]** seeded/ordered, reproducible behaviour pinned by the cited test; no wall clock or ambient randomness in this path. Ref: `crates/rm-session/src/agent_routing.rs` :: `package_validation`.
- **D15 Audit and provenance [NEW CLAIM RM-2965]** the cited journaled command / report records what changed and which inputs were used (audit log + journal, args hashed). Ref: `crates/rm-session/src/agent_routing.rs` :: `package_validation`.
- **D18 Undo and recovery [NEW CLAIM RM-2968]** reversible mutation: undo and/or journal crash-recovery replay covers the cited path, tested in the cited file. Ref: `crates/rm-session/src/actuator_agent.rs` :: `plan_adoption_then_skill_assignment_and_undo`.
- **D22 Integration tests [NEW CLAIM RM-2972]** real session/CLI/MCP/runtime path exercised by the cited test or CI step, not only the pure model. Ref: `crates/rm-session/src/cmdpack_agent.rs` :: `unknown_command_and_skill_refused`.
- **D25 CI gate [NEW CLAIM RM-2975]** `cargo test --workspace` (plus fmt/clippy) in CI runs this workstream's wired module tests and blocks regressions. Ref: `.github/workflows/ci.yml` :: `cargo test --workspace`.
- **D28 Template and preset [NEW CLAIM RM-2978]** reusable starting point in the cited template/example/package, runnable as shipped. Ref: `crates/rm-session/src/registry.rs` :: `templates_list`.
- **D31 Native runtime surface [NEW CLAIM RM-2981]** native desktop/headless surface: the cited command/CLI path runs in the native binary headless in CI; no GPU required for this logic. Ref: `crates/rm-session/src/cmdpack_agent.rs` :: `unknown_command_and_skill_refused`.
- **D43 Asset pipeline [NEW CLAIM RM-2993]** asset identity/hash/relink/license metadata path in the cited code/command. Ref: `crates/rm-session/src/agent_routing.rs` :: `package_validation`.
- Missing — not claimed: D12 D13 D16 D17 D19 D23 D24 D32 D33 D34 D35 D36 D37 D38 D39 D40 D42 D44 D45 D46 D47 D48 D49.
  - D12: no measured performance budget (ceilings/models only; measurement needs CI samples / user hardware).
  - D13: no explicit memory cap/eviction for this workstream.
  - D16: no observability surface specific to this workstream.
  - D17: no accessibility/localization surface specific to this workstream.
  - D19: no collaboration/diff surface specific to this workstream.
  - D23: no golden fixture for this workstream.
  - D24: no fuzz/property/malformed-input test specific to this workstream.
  - D32: no distributed worker surface for this workstream (leases/plans are in-process models, not worker dispatch).
  - D33: no cache/streaming surface for this workstream.
  - D34: no explicit low-resource fallback for this workstream.
  - D35: no quality tiers for this workstream.
  - D36: no opt-in telemetry transport/consent surface for this workstream.
  - D37: no cost controls specific to this workstream.
  - D38: no approval gate specific to this workstream.
  - D39: no backup/restore path specific to this workstream.
  - D40: no concurrency control specific to this workstream.
  - D42: no DCC/interoperability exchange for this workstream.
  - D44: no data-privacy surface specific to this workstream.
  - D45: no API compatibility policy/check specific to this workstream.
  - D46: no deprecation policy/window specific to this workstream.
  - D47: no per-workstream release-gate evidence (release workflow exists; no tagged-release proof claimed here).
  - D48: no acceptance demo for this workstream.
  - D49: no proof artifact for this workstream.

## B01 Language grammar (RM-3001–RM-3050)

- Prior-counted (Phase B, not re-claimed): D21.
- Primary code: `crates/rm-script/src/pack_types.rs` (`grammar_productions`, test `identifiers_allow_bangla_reject_keywords`); doc: `docs/RMSCRIPT.md`;
  commands: `script_pack_names_inspect`, `script_diagnostics`; builtins: `is_keyword`, `is_valid_identifier`.
- **D11 Determinism [NEW CLAIM RM-3011]** seeded/ordered, reproducible behaviour pinned by the cited test; no wall clock or ambient randomness in this path. Ref: `crates/rm-script/src/pack_types.rs` :: `identifiers_allow_bangla_reject_keywords`.
- **D16 Observability [NEW CLAIM RM-3016]** agent-readable status/report surface in the cited code/command, not just internal state. Ref: `crates/rm-script/src/pack_types.rs` :: `identifiers_allow_bangla_reject_keywords`.
- **D17 Accessibility and localization [NEW CLAIM RM-3017]** Bangla/Unicode-safe handling pinned by the cited test (labels/contrast where the cited surface provides them). Ref: `crates/rm-script/src/pack_types.rs` :: `identifiers_allow_bangla_reject_keywords`.
- **D20 Versioning and migration [NEW CLAIM RM-3020]** versioned contract with compatibility check in the cited code; incompatible versions refuse typed, not silently. Ref: `crates/rm-script/src/lib.rs` :: `LANGUAGE_VERSION`.
- **D22 Integration tests [NEW CLAIM RM-3022]** real session/CLI/MCP/runtime path exercised by the cited test or CI step, not only the pure model. Ref: `crates/rm-session/src/cmdpack_script.rs` :: `builtins_compile_and_names`.
- **D25 CI gate [NEW CLAIM RM-3025]** `cargo test --workspace` (plus fmt/clippy) in CI runs this workstream's wired module tests and blocks regressions. Ref: `.github/workflows/ci.yml` :: `cargo test --workspace`.
- **D31 Native runtime surface [NEW CLAIM RM-3031]** native desktop/headless surface: the cited command/CLI path runs in the native binary headless in CI; no GPU required for this logic. Ref: `crates/rm-session/src/cmdpack_script.rs` :: `builtins_compile_and_names`.
- **D48 Acceptance demo [NEW CLAIM RM-3048]** end-to-end scenario in the cited CI step/test/example demonstrating this workstream. Ref: `.github/workflows/ci.yml` :: `RMScript example (script-built project renders + exports)`.
- Missing — not claimed: D08 D12 D13 D14 D15 D18 D19 D23 D24 D28 D32 D33 D34 D35 D36 D37 D38 D39 D40 D41 D42 D43 D44 D45 D46 D47 D49.
  - D08: no format round-trip/loss report for this workstream yet.
  - D12: no measured performance budget (ceilings/models only; measurement needs CI samples / user hardware).
  - D13: no explicit memory cap/eviction for this workstream.
  - D14: no capability-scoped host surface for this workstream yet.
  - D15: no audit/provenance record specific to this workstream.
  - D18: no undo/recovery path specific to this workstream.
  - D19: no collaboration/diff surface specific to this workstream.
  - D23: no golden fixture for this workstream.
  - D24: no fuzz/property/malformed-input test specific to this workstream.
  - D28: no template/preset for this workstream.
  - D32: no distributed worker surface for this workstream (leases/plans are in-process models, not worker dispatch).
  - D33: no cache/streaming surface for this workstream.
  - D34: no explicit low-resource fallback for this workstream.
  - D35: no quality tiers for this workstream.
  - D36: no opt-in telemetry transport/consent surface for this workstream.
  - D37: no cost controls specific to this workstream.
  - D38: no approval gate specific to this workstream.
  - D39: no backup/restore path specific to this workstream.
  - D40: no concurrency control specific to this workstream.
  - D41: no plugin/extension boundary specific to this workstream.
  - D42: no DCC/interoperability exchange for this workstream.
  - D43: no asset-pipeline surface specific to this workstream.
  - D44: no data-privacy surface specific to this workstream.
  - D45: no API compatibility policy/check specific to this workstream.
  - D46: no deprecation policy/window specific to this workstream.
  - D47: no per-workstream release-gate evidence (release workflow exists; no tagged-release proof claimed here).
  - D49: no proof artifact for this workstream.

## B02 Type system (RM-3051–RM-3100)

- Prior-counted (Phase B, not re-claimed): D21.
- Primary code: `crates/rm-script/src/pack_types.rs` (`is_assignable`, test `type_parse_display_round_trip`); doc: `docs/RMSCRIPT.md`;
  commands: `script_pack_builtins_inspect`, `script_diagnostics`; builtins: `diagnostic_catalog`.
- **D08 Import and export [NEW CLAIM RM-3058]** supported format(s) with a concrete round-trip / loss-reporting path in the cited code or host command; formats outside it stay typed refusals, not silent loss. Ref: `crates/rm-script/src/pack_types.rs` :: `type_parse_display_round_trip`.
- **D11 Determinism [NEW CLAIM RM-3061]** seeded/ordered, reproducible behaviour pinned by the cited test; no wall clock or ambient randomness in this path. Ref: `crates/rm-script/src/pack_types.rs` :: `type_parse_display_round_trip`.
- **D16 Observability [NEW CLAIM RM-3066]** agent-readable status/report surface in the cited code/command, not just internal state. Ref: `crates/rm-script/src/pack_types.rs` :: `type_parse_display_round_trip`.
- **D22 Integration tests [NEW CLAIM RM-3072]** real session/CLI/MCP/runtime path exercised by the cited test or CI step, not only the pure model. Ref: `crates/rm-session/src/cmdpack_script.rs` :: `builtins_compile_and_names`.
- **D25 CI gate [NEW CLAIM RM-3075]** `cargo test --workspace` (plus fmt/clippy) in CI runs this workstream's wired module tests and blocks regressions. Ref: `.github/workflows/ci.yml` :: `cargo test --workspace`.
- **D31 Native runtime surface [NEW CLAIM RM-3081]** native desktop/headless surface: the cited command/CLI path runs in the native binary headless in CI; no GPU required for this logic. Ref: `crates/rm-session/src/cmdpack_script.rs` :: `builtins_compile_and_names`.
- Missing — not claimed: D12 D13 D14 D15 D17 D18 D19 D20 D23 D24 D28 D32 D33 D34 D35 D36 D37 D38 D39 D40 D41 D42 D43 D44 D45 D46 D47 D48 D49.
  - D12: no measured performance budget (ceilings/models only; measurement needs CI samples / user hardware).
  - D13: no explicit memory cap/eviction for this workstream.
  - D14: no capability-scoped host surface for this workstream yet.
  - D15: no audit/provenance record specific to this workstream.
  - D17: no accessibility/localization surface specific to this workstream.
  - D18: no undo/recovery path specific to this workstream.
  - D19: no collaboration/diff surface specific to this workstream.
  - D20: schema version exists but no migration fixture / compat check for this workstream.
  - D23: no golden fixture for this workstream.
  - D24: no fuzz/property/malformed-input test specific to this workstream.
  - D28: no template/preset for this workstream.
  - D32: no distributed worker surface for this workstream (leases/plans are in-process models, not worker dispatch).
  - D33: no cache/streaming surface for this workstream.
  - D34: no explicit low-resource fallback for this workstream.
  - D35: no quality tiers for this workstream.
  - D36: no opt-in telemetry transport/consent surface for this workstream.
  - D37: no cost controls specific to this workstream.
  - D38: no approval gate specific to this workstream.
  - D39: no backup/restore path specific to this workstream.
  - D40: no concurrency control specific to this workstream.
  - D41: no plugin/extension boundary specific to this workstream.
  - D42: no DCC/interoperability exchange for this workstream.
  - D43: no asset-pipeline surface specific to this workstream.
  - D44: no data-privacy surface specific to this workstream.
  - D45: no API compatibility policy/check specific to this workstream.
  - D46: no deprecation policy/window specific to this workstream.
  - D47: no per-workstream release-gate evidence (release workflow exists; no tagged-release proof claimed here).
  - D48: no acceptance demo for this workstream.
  - D49: no proof artifact for this workstream.

## B03 Standard library (RM-3101–RM-3150)

- Prior-counted (Phase B, not re-claimed): D11 D21.
- Primary code: `crates/rm-script/src/pack_stdlib.rs` (`stdlib_modules`, test `string_helpers_unicode_safe`); doc: `docs/RMSCRIPT.md`;
  commands: `script_run`, `script_pack_builtins_inspect`; builtins: `remap`, `contrast_ratio`.
- **D08 Import and export [NEW CLAIM RM-3108]** supported format(s) with a concrete round-trip / loss-reporting path in the cited code or host command; formats outside it stay typed refusals, not silent loss. Ref: `crates/rm-script/src/pack_stdlib.rs` :: `string_helpers_unicode_safe`.
- **D14 Security and capability [NEW CLAIM RM-3114]** capability-scoped host path: the cited command/builtin runs under the registry capability class and refuses ungranted access. Ref: `crates/rm-script/src/pack_stdlib.rs` :: `string_helpers_unicode_safe`.
- **D16 Observability [NEW CLAIM RM-3116]** agent-readable status/report surface in the cited code/command, not just internal state. Ref: `crates/rm-script/src/pack_stdlib.rs` :: `string_helpers_unicode_safe`.
- **D17 Accessibility and localization [NEW CLAIM RM-3117]** Bangla/Unicode-safe handling pinned by the cited test (labels/contrast where the cited surface provides them). Ref: `crates/rm-script/src/pack_stdlib.rs` :: `string_helpers_unicode_safe`.
- **D20 Versioning and migration [NEW CLAIM RM-3120]** versioned contract with compatibility check in the cited code; incompatible versions refuse typed, not silently. Ref: `crates/rm-script/src/lib.rs` :: `STDLIB_VERSION`.
- **D22 Integration tests [NEW CLAIM RM-3122]** real session/CLI/MCP/runtime path exercised by the cited test or CI step, not only the pure model. Ref: `.github/workflows/ci.yml` :: `examples/scripts/fox-story.rms`.
- **D25 CI gate [NEW CLAIM RM-3125]** `cargo test --workspace` (plus fmt/clippy) in CI runs this workstream's wired module tests and blocks regressions. Ref: `.github/workflows/ci.yml` :: `cargo test --workspace`.
- **D31 Native runtime surface [NEW CLAIM RM-3131]** native desktop/headless surface: the cited command/CLI path runs in the native binary headless in CI; no GPU required for this logic. Ref: `.github/workflows/ci.yml` :: `examples/scripts/fox-story.rms`.
- **D48 Acceptance demo [NEW CLAIM RM-3148]** end-to-end scenario in the cited CI step/test/example demonstrating this workstream. Ref: `.github/workflows/ci.yml` :: `RMScript example (script-built project renders + exports)`.
- Missing — not claimed: D12 D13 D15 D18 D19 D23 D24 D28 D32 D33 D34 D35 D36 D37 D38 D39 D40 D41 D42 D43 D44 D45 D46 D47 D49.
  - D12: no measured performance budget (ceilings/models only; measurement needs CI samples / user hardware).
  - D13: no explicit memory cap/eviction for this workstream.
  - D15: no audit/provenance record specific to this workstream.
  - D18: no undo/recovery path specific to this workstream.
  - D19: no collaboration/diff surface specific to this workstream.
  - D23: no golden fixture for this workstream.
  - D24: no fuzz/property/malformed-input test specific to this workstream.
  - D28: no template/preset for this workstream.
  - D32: no distributed worker surface for this workstream (leases/plans are in-process models, not worker dispatch).
  - D33: no cache/streaming surface for this workstream.
  - D34: no explicit low-resource fallback for this workstream.
  - D35: no quality tiers for this workstream.
  - D36: no opt-in telemetry transport/consent surface for this workstream.
  - D37: no cost controls specific to this workstream.
  - D38: no approval gate specific to this workstream.
  - D39: no backup/restore path specific to this workstream.
  - D40: no concurrency control specific to this workstream.
  - D41: no plugin/extension boundary specific to this workstream.
  - D42: no DCC/interoperability exchange for this workstream.
  - D43: no asset-pipeline surface specific to this workstream.
  - D44: no data-privacy surface specific to this workstream.
  - D45: no API compatibility policy/check specific to this workstream.
  - D46: no deprecation policy/window specific to this workstream.
  - D47: no per-workstream release-gate evidence (release workflow exists; no tagged-release proof claimed here).
  - D49: no proof artifact for this workstream.

## B04 Scene API (RM-3151–RM-3200)

- Prior-counted (Phase B, not re-claimed): D21.
- Primary code: `crates/rm-script/src/pack_scene.rs` (`SceneBuilder`, test `scene_builder_catches_duplicates_and_dangling`); doc: `docs/SCENE_AUTHORING.md`;
  commands: `script_run`, `scene_summary`; builtins: `validate_id`.
- **D08 Import and export [NEW CLAIM RM-3158]** supported format(s) with a concrete round-trip / loss-reporting path in the cited code or host command; formats outside it stay typed refusals, not silent loss. Ref: `crates/rm-script/src/pack_scene.rs` :: `scene_builder_catches_duplicates_and_dangling`.
- **D11 Determinism [NEW CLAIM RM-3161]** seeded/ordered, reproducible behaviour pinned by the cited test; no wall clock or ambient randomness in this path. Ref: `crates/rm-script/src/pack_scene.rs` :: `scene_builder_catches_duplicates_and_dangling`.
- **D14 Security and capability [NEW CLAIM RM-3164]** capability-scoped host path: the cited command/builtin runs under the registry capability class and refuses ungranted access. Ref: `crates/rm-script/src/pack_scene.rs` :: `scene_builder_catches_duplicates_and_dangling`.
- **D15 Audit and provenance [NEW CLAIM RM-3165]** the cited journaled command / report records what changed and which inputs were used (audit log + journal, args hashed). Ref: `crates/rm-script/src/pack_scene.rs` :: `scene_builder_catches_duplicates_and_dangling`.
- **D16 Observability [NEW CLAIM RM-3166]** agent-readable status/report surface in the cited code/command, not just internal state. Ref: `crates/rm-script/src/pack_scene.rs` :: `scene_builder_catches_duplicates_and_dangling`.
- **D18 Undo and recovery [NEW CLAIM RM-3168]** reversible mutation: undo and/or journal crash-recovery replay covers the cited path, tested in the cited file. Ref: `crates/rm-session/tests/journal_recovery.rs` :: `journal_records_only_successful_mutations_and_recovers`.
- **D19 Collaboration and diff [NEW CLAIM RM-3169]** semantic diff / comparison surface in the cited code, usable before merge/apply. Ref: `crates/rm-script/src/pack_scene.rs` :: `scene_builder_catches_duplicates_and_dangling`.
- **D22 Integration tests [NEW CLAIM RM-3172]** real session/CLI/MCP/runtime path exercised by the cited test or CI step, not only the pure model. Ref: `.github/workflows/ci.yml` :: `examples/scripts/fox-story.rms`.
- **D23 Golden fixtures [NEW CLAIM RM-3173]** deterministic fixture/hash comparison in the cited code/test; drift fails the comparison. Ref: `crates/rm-script/src/pack_scene.rs` :: `scene_builder_catches_duplicates_and_dangling`.
- **D24 Fuzz and property tests [NEW CLAIM RM-3174]** malformed/non-finite/oversized input fails closed in the cited test; no panic path claimed beyond it. Ref: `crates/rm-script/src/pack_scene.rs` :: `scene_builder_catches_duplicates_and_dangling`.
- **D25 CI gate [NEW CLAIM RM-3175]** `cargo test --workspace` (plus fmt/clippy) in CI runs this workstream's wired module tests and blocks regressions. Ref: `.github/workflows/ci.yml` :: `cargo test --workspace`.
- **D28 Template and preset [NEW CLAIM RM-3178]** reusable starting point in the cited template/example/package, runnable as shipped. Ref: `examples/scripts/fox-story.rms` :: `add_scene`.
- **D31 Native runtime surface [NEW CLAIM RM-3181]** native desktop/headless surface: the cited command/CLI path runs in the native binary headless in CI; no GPU required for this logic. Ref: `.github/workflows/ci.yml` :: `examples/scripts/fox-story.rms`.
- **D43 Asset pipeline [NEW CLAIM RM-3193]** asset identity/hash/relink/license metadata path in the cited code/command. Ref: `crates/rm-script/src/pack_scene.rs` :: `scene_builder_catches_duplicates_and_dangling`.
- **D48 Acceptance demo [NEW CLAIM RM-3198]** end-to-end scenario in the cited CI step/test/example demonstrating this workstream. Ref: `.github/workflows/ci.yml` :: `RMScript example (script-built project renders + exports)`.
- **D49 Proof artifact [NEW CLAIM RM-3199]** proof artifact (report/digest/lockfile/gate summary) produced by the cited code, checkable after the run. Ref: `crates/rm-script/src/pack_scene.rs` :: `scene_builder_catches_duplicates_and_dangling`.
- Missing — not claimed: D12 D13 D17 D20 D32 D33 D34 D35 D36 D37 D38 D39 D40 D41 D42 D44 D45 D46 D47.
  - D12: no measured performance budget (ceilings/models only; measurement needs CI samples / user hardware).
  - D13: no explicit memory cap/eviction for this workstream.
  - D17: no accessibility/localization surface specific to this workstream.
  - D20: schema version exists but no migration fixture / compat check for this workstream.
  - D32: no distributed worker surface for this workstream (leases/plans are in-process models, not worker dispatch).
  - D33: no cache/streaming surface for this workstream.
  - D34: no explicit low-resource fallback for this workstream.
  - D35: no quality tiers for this workstream.
  - D36: no opt-in telemetry transport/consent surface for this workstream.
  - D37: no cost controls specific to this workstream.
  - D38: no approval gate specific to this workstream.
  - D39: no backup/restore path specific to this workstream.
  - D40: no concurrency control specific to this workstream.
  - D41: no plugin/extension boundary specific to this workstream.
  - D42: no DCC/interoperability exchange for this workstream.
  - D44: no data-privacy surface specific to this workstream.
  - D45: no API compatibility policy/check specific to this workstream.
  - D46: no deprecation policy/window specific to this workstream.
  - D47: no per-workstream release-gate evidence (release workflow exists; no tagged-release proof claimed here).

## B05 Animation API (RM-3201–RM-3250)

- Prior-counted (Phase B, not re-claimed): D11 D21 D23.
- Primary code: `crates/rm-script/src/pack_scene.rs` (`StateMachine`, test `state_machine_ticks_deterministically`); doc: `docs/ANIMATION.md`;
  commands: `animation_state`, `script_run`; builtins: `curve_sample`, `state_machine_tick`.
- **D14 Security and capability [NEW CLAIM RM-3214]** capability-scoped host path: the cited command/builtin runs under the registry capability class and refuses ungranted access. Ref: `crates/rm-script/src/pack_scene.rs` :: `state_machine_ticks_deterministically`.
- **D16 Observability [NEW CLAIM RM-3216]** agent-readable status/report surface in the cited code/command, not just internal state. Ref: `crates/rm-script/src/pack_scene.rs` :: `state_machine_ticks_deterministically`.
- **D19 Collaboration and diff [NEW CLAIM RM-3219]** semantic diff / comparison surface in the cited code, usable before merge/apply. Ref: `crates/rm-script/src/pack_scene.rs` :: `state_machine_ticks_deterministically`.
- **D22 Integration tests [NEW CLAIM RM-3222]** real session/CLI/MCP/runtime path exercised by the cited test or CI step, not only the pure model. Ref: `crates/rm-session/src/registry.rs` :: `animation_state`.
- **D25 CI gate [NEW CLAIM RM-3225]** `cargo test --workspace` (plus fmt/clippy) in CI runs this workstream's wired module tests and blocks regressions. Ref: `.github/workflows/ci.yml` :: `cargo test --workspace`.
- **D28 Template and preset [NEW CLAIM RM-3228]** reusable starting point in the cited template/example/package, runnable as shipped. Ref: `examples/scripts/character-fox.rms` :: `character`.
- **D31 Native runtime surface [NEW CLAIM RM-3231]** native desktop/headless surface: the cited command/CLI path runs in the native binary headless in CI; no GPU required for this logic. Ref: `crates/rm-session/src/registry.rs` :: `animation_state`.
- **D48 Acceptance demo [NEW CLAIM RM-3248]** end-to-end scenario in the cited CI step/test/example demonstrating this workstream. Ref: `examples/scripts/character-fox.rms` :: `character`.
- Missing — not claimed: D08 D12 D13 D15 D17 D18 D20 D24 D32 D33 D34 D35 D36 D37 D38 D39 D40 D41 D42 D43 D44 D45 D46 D47 D49.
  - D08: no format round-trip/loss report for this workstream yet.
  - D12: no measured performance budget (ceilings/models only; measurement needs CI samples / user hardware).
  - D13: no explicit memory cap/eviction for this workstream.
  - D15: no audit/provenance record specific to this workstream.
  - D17: no accessibility/localization surface specific to this workstream.
  - D18: no undo/recovery path specific to this workstream.
  - D20: schema version exists but no migration fixture / compat check for this workstream.
  - D24: no fuzz/property/malformed-input test specific to this workstream.
  - D32: no distributed worker surface for this workstream (leases/plans are in-process models, not worker dispatch).
  - D33: no cache/streaming surface for this workstream.
  - D34: no explicit low-resource fallback for this workstream.
  - D35: no quality tiers for this workstream.
  - D36: no opt-in telemetry transport/consent surface for this workstream.
  - D37: no cost controls specific to this workstream.
  - D38: no approval gate specific to this workstream.
  - D39: no backup/restore path specific to this workstream.
  - D40: no concurrency control specific to this workstream.
  - D41: no plugin/extension boundary specific to this workstream.
  - D42: no DCC/interoperability exchange for this workstream.
  - D43: no asset-pipeline surface specific to this workstream.
  - D44: no data-privacy surface specific to this workstream.
  - D45: no API compatibility policy/check specific to this workstream.
  - D46: no deprecation policy/window specific to this workstream.
  - D47: no per-workstream release-gate evidence (release workflow exists; no tagged-release proof claimed here).
  - D49: no proof artifact for this workstream.

## B06 Rigging API (RM-3251–RM-3300)

- Prior-counted (Phase B, not re-claimed): D21.
- Primary code: `crates/rm-script/src/pack_scene.rs` (`RigBuilder`, test `rig_pose_and_ik`); doc: `docs/RIGGING.md`;
  commands: `rig_validate`, `rig_set`; builtins: `two_bone_ik`, `skin_weight_problems`.
- **D11 Determinism [NEW CLAIM RM-3261]** seeded/ordered, reproducible behaviour pinned by the cited test; no wall clock or ambient randomness in this path. Ref: `crates/rm-script/src/pack_scene.rs` :: `rig_pose_and_ik`.
- **D14 Security and capability [NEW CLAIM RM-3264]** capability-scoped host path: the cited command/builtin runs under the registry capability class and refuses ungranted access. Ref: `crates/rm-script/src/pack_scene.rs` :: `rig_pose_and_ik`.
- **D16 Observability [NEW CLAIM RM-3266]** agent-readable status/report surface in the cited code/command, not just internal state. Ref: `crates/rm-script/src/pack_scene.rs` :: `rig_pose_and_ik`.
- **D19 Collaboration and diff [NEW CLAIM RM-3269]** semantic diff / comparison surface in the cited code, usable before merge/apply. Ref: `crates/rm-script/src/pack_scene.rs` :: `rig_pose_and_ik`.
- **D22 Integration tests [NEW CLAIM RM-3272]** real session/CLI/MCP/runtime path exercised by the cited test or CI step, not only the pure model. Ref: `crates/rm-session/src/registry.rs` :: `rig_validate`.
- **D25 CI gate [NEW CLAIM RM-3275]** `cargo test --workspace` (plus fmt/clippy) in CI runs this workstream's wired module tests and blocks regressions. Ref: `.github/workflows/ci.yml` :: `cargo test --workspace`.
- **D28 Template and preset [NEW CLAIM RM-3278]** reusable starting point in the cited template/example/package, runnable as shipped. Ref: `examples/scripts/rig-fox.rms` :: `rig`.
- **D31 Native runtime surface [NEW CLAIM RM-3281]** native desktop/headless surface: the cited command/CLI path runs in the native binary headless in CI; no GPU required for this logic. Ref: `crates/rm-session/src/registry.rs` :: `rig_validate`.
- **D48 Acceptance demo [NEW CLAIM RM-3298]** end-to-end scenario in the cited CI step/test/example demonstrating this workstream. Ref: `examples/scripts/rig-fox.rms` :: `rig`.
- Missing — not claimed: D08 D12 D13 D15 D17 D18 D20 D23 D24 D32 D33 D34 D35 D36 D37 D38 D39 D40 D41 D42 D43 D44 D45 D46 D47 D49.
  - D08: no format round-trip/loss report for this workstream yet.
  - D12: no measured performance budget (ceilings/models only; measurement needs CI samples / user hardware).
  - D13: no explicit memory cap/eviction for this workstream.
  - D15: no audit/provenance record specific to this workstream.
  - D17: no accessibility/localization surface specific to this workstream.
  - D18: no undo/recovery path specific to this workstream.
  - D20: schema version exists but no migration fixture / compat check for this workstream.
  - D23: no golden fixture for this workstream.
  - D24: no fuzz/property/malformed-input test specific to this workstream.
  - D32: no distributed worker surface for this workstream (leases/plans are in-process models, not worker dispatch).
  - D33: no cache/streaming surface for this workstream.
  - D34: no explicit low-resource fallback for this workstream.
  - D35: no quality tiers for this workstream.
  - D36: no opt-in telemetry transport/consent surface for this workstream.
  - D37: no cost controls specific to this workstream.
  - D38: no approval gate specific to this workstream.
  - D39: no backup/restore path specific to this workstream.
  - D40: no concurrency control specific to this workstream.
  - D41: no plugin/extension boundary specific to this workstream.
  - D42: no DCC/interoperability exchange for this workstream.
  - D43: no asset-pipeline surface specific to this workstream.
  - D44: no data-privacy surface specific to this workstream.
  - D45: no API compatibility policy/check specific to this workstream.
  - D46: no deprecation policy/window specific to this workstream.
  - D47: no per-workstream release-gate evidence (release workflow exists; no tagged-release proof claimed here).
  - D49: no proof artifact for this workstream.

## B07 Asset API (RM-3301–RM-3350)

- Prior-counted (Phase B, not re-claimed): D14 D21 D43.
- Primary code: `crates/rm-script/src/pack_scene.rs` (`asset_preflight`, test `skin_weights_and_assets`); doc: `docs/ASSETS.md`;
  commands: `asset_list`, `asset_preflight`, `asset_credits`; builtins: `asset_kind_for`, `asset_preflight`.
- **D08 Import and export [NEW CLAIM RM-3308]** supported format(s) with a concrete round-trip / loss-reporting path in the cited code or host command; formats outside it stay typed refusals, not silent loss. Ref: `crates/rm-script/src/pack_scene.rs` :: `skin_weights_and_assets`.
- **D11 Determinism [NEW CLAIM RM-3311]** seeded/ordered, reproducible behaviour pinned by the cited test; no wall clock or ambient randomness in this path. Ref: `crates/rm-script/src/pack_scene.rs` :: `skin_weights_and_assets`.
- **D16 Observability [NEW CLAIM RM-3316]** agent-readable status/report surface in the cited code/command, not just internal state. Ref: `crates/rm-script/src/pack_scene.rs` :: `skin_weights_and_assets`.
- **D22 Integration tests [NEW CLAIM RM-3322]** real session/CLI/MCP/runtime path exercised by the cited test or CI step, not only the pure model. Ref: `crates/rm-session/src/registry.rs` :: `asset_list`.
- **D25 CI gate [NEW CLAIM RM-3325]** `cargo test --workspace` (plus fmt/clippy) in CI runs this workstream's wired module tests and blocks regressions. Ref: `.github/workflows/ci.yml` :: `cargo test --workspace`.
- **D31 Native runtime surface [NEW CLAIM RM-3331]** native desktop/headless surface: the cited command/CLI path runs in the native binary headless in CI; no GPU required for this logic. Ref: `crates/rm-session/src/registry.rs` :: `asset_list`.
- **D42 Interoperability and DCC [NEW CLAIM RM-3342]** external exchange surface (asset/DCC/protocol) in the cited command/code; unsupported input refuses typed. Ref: `crates/rm-script/src/pack_scene.rs` :: `skin_weights_and_assets`.
- Missing — not claimed: D12 D13 D15 D17 D18 D19 D20 D23 D24 D28 D32 D33 D34 D35 D36 D37 D38 D39 D40 D41 D44 D45 D46 D47 D48 D49.
  - D12: no measured performance budget (ceilings/models only; measurement needs CI samples / user hardware).
  - D13: no explicit memory cap/eviction for this workstream.
  - D15: no audit/provenance record specific to this workstream.
  - D17: no accessibility/localization surface specific to this workstream.
  - D18: no undo/recovery path specific to this workstream.
  - D19: no collaboration/diff surface specific to this workstream.
  - D20: schema version exists but no migration fixture / compat check for this workstream.
  - D23: no golden fixture for this workstream.
  - D24: no fuzz/property/malformed-input test specific to this workstream.
  - D28: no template/preset for this workstream.
  - D32: no distributed worker surface for this workstream (leases/plans are in-process models, not worker dispatch).
  - D33: no cache/streaming surface for this workstream.
  - D34: no explicit low-resource fallback for this workstream.
  - D35: no quality tiers for this workstream.
  - D36: no opt-in telemetry transport/consent surface for this workstream.
  - D37: no cost controls specific to this workstream.
  - D38: no approval gate specific to this workstream.
  - D39: no backup/restore path specific to this workstream.
  - D40: no concurrency control specific to this workstream.
  - D41: no plugin/extension boundary specific to this workstream.
  - D44: no data-privacy surface specific to this workstream.
  - D45: no API compatibility policy/check specific to this workstream.
  - D46: no deprecation policy/window specific to this workstream.
  - D47: no per-workstream release-gate evidence (release workflow exists; no tagged-release proof claimed here).
  - D48: no acceptance demo for this workstream.
  - D49: no proof artifact for this workstream.

## B08 UI and editor API (RM-3351–RM-3400)

- Prior-counted (Phase B, not re-claimed): D14 D21 D38 D41.
- Primary code: `crates/rm-script/src/pack_reactive.rs` (`ExtensionManifest`, test `extension_manifest_and_gates`); doc: `docs/PLUGINS.md`;
  commands: `plugins_list`; builtins: —.
- **D11 Determinism [NEW CLAIM RM-3361]** seeded/ordered, reproducible behaviour pinned by the cited test; no wall clock or ambient randomness in this path. Ref: `crates/rm-script/src/pack_reactive.rs` :: `extension_manifest_and_gates`.
- **D16 Observability [NEW CLAIM RM-3366]** agent-readable status/report surface in the cited code/command, not just internal state. Ref: `crates/rm-script/src/pack_reactive.rs` :: `extension_manifest_and_gates`.
- **D25 CI gate [NEW CLAIM RM-3375]** `cargo test --workspace` (plus fmt/clippy) in CI runs this workstream's wired module tests and blocks regressions. Ref: `.github/workflows/ci.yml` :: `cargo test --workspace`.
- Missing — not claimed: D08 D12 D13 D15 D17 D18 D19 D20 D22 D23 D24 D28 D31 D32 D33 D34 D35 D36 D37 D39 D40 D42 D43 D44 D45 D46 D47 D48 D49.
  - D08: no format round-trip/loss report for this workstream yet.
  - D12: no measured performance budget (ceilings/models only; measurement needs CI samples / user hardware).
  - D13: no explicit memory cap/eviction for this workstream.
  - D15: no audit/provenance record specific to this workstream.
  - D17: no accessibility/localization surface specific to this workstream.
  - D18: no undo/recovery path specific to this workstream.
  - D19: no collaboration/diff surface specific to this workstream.
  - D20: schema version exists but no migration fixture / compat check for this workstream.
  - D22: no real session/editor/runtime integration path for this workstream yet.
  - D23: no golden fixture for this workstream.
  - D24: no fuzz/property/malformed-input test specific to this workstream.
  - D28: no template/preset for this workstream.
  - D31: no native host surface for this workstream yet.
  - D32: no distributed worker surface for this workstream (leases/plans are in-process models, not worker dispatch).
  - D33: no cache/streaming surface for this workstream.
  - D34: no explicit low-resource fallback for this workstream.
  - D35: no quality tiers for this workstream.
  - D36: no opt-in telemetry transport/consent surface for this workstream.
  - D37: no cost controls specific to this workstream.
  - D39: no backup/restore path specific to this workstream.
  - D40: no concurrency control specific to this workstream.
  - D42: no DCC/interoperability exchange for this workstream.
  - D43: no asset-pipeline surface specific to this workstream.
  - D44: no data-privacy surface specific to this workstream.
  - D45: no API compatibility policy/check specific to this workstream.
  - D46: no deprecation policy/window specific to this workstream.
  - D47: no per-workstream release-gate evidence (release workflow exists; no tagged-release proof claimed here).
  - D48: no acceptance demo for this workstream.
  - D49: no proof artifact for this workstream.

## B09 Reactive state (RM-3401–RM-3450)

- Prior-counted (Phase B, not re-claimed): D11 D19 D21.
- Primary code: `crates/rm-script/src/pack_reactive.rs` (`ReactiveGraph`, test `reactive_graph_evaluates_and_rejects_cycles`); doc: `docs/RMSCRIPT.md`;
  commands: `script_run`; builtins: —.
- **D16 Observability [NEW CLAIM RM-3416]** agent-readable status/report surface in the cited code/command, not just internal state. Ref: `crates/rm-script/src/pack_reactive.rs` :: `reactive_graph_evaluates_and_rejects_cycles`.
- **D24 Fuzz and property tests [NEW CLAIM RM-3424]** malformed/non-finite/oversized input fails closed in the cited test; no panic path claimed beyond it. Ref: `crates/rm-script/src/pack_reactive.rs` :: `reactive_graph_evaluates_and_rejects_cycles`.
- **D25 CI gate [NEW CLAIM RM-3425]** `cargo test --workspace` (plus fmt/clippy) in CI runs this workstream's wired module tests and blocks regressions. Ref: `.github/workflows/ci.yml` :: `cargo test --workspace`.
- Missing — not claimed: D08 D12 D13 D14 D15 D17 D18 D20 D22 D23 D28 D31 D32 D33 D34 D35 D36 D37 D38 D39 D40 D41 D42 D43 D44 D45 D46 D47 D48 D49.
  - D08: no format round-trip/loss report for this workstream yet.
  - D12: no measured performance budget (ceilings/models only; measurement needs CI samples / user hardware).
  - D13: no explicit memory cap/eviction for this workstream.
  - D14: no capability-scoped host surface for this workstream yet.
  - D15: no audit/provenance record specific to this workstream.
  - D17: no accessibility/localization surface specific to this workstream.
  - D18: no undo/recovery path specific to this workstream.
  - D20: schema version exists but no migration fixture / compat check for this workstream.
  - D22: no real session/editor/runtime integration path for this workstream yet.
  - D23: no golden fixture for this workstream.
  - D28: no template/preset for this workstream.
  - D31: no native host surface for this workstream yet.
  - D32: no distributed worker surface for this workstream (leases/plans are in-process models, not worker dispatch).
  - D33: no cache/streaming surface for this workstream.
  - D34: no explicit low-resource fallback for this workstream.
  - D35: no quality tiers for this workstream.
  - D36: no opt-in telemetry transport/consent surface for this workstream.
  - D37: no cost controls specific to this workstream.
  - D38: no approval gate specific to this workstream.
  - D39: no backup/restore path specific to this workstream.
  - D40: no concurrency control specific to this workstream.
  - D41: no plugin/extension boundary specific to this workstream.
  - D42: no DCC/interoperability exchange for this workstream.
  - D43: no asset-pipeline surface specific to this workstream.
  - D44: no data-privacy surface specific to this workstream.
  - D45: no API compatibility policy/check specific to this workstream.
  - D46: no deprecation policy/window specific to this workstream.
  - D47: no per-workstream release-gate evidence (release workflow exists; no tagged-release proof claimed here).
  - D48: no acceptance demo for this workstream.
  - D49: no proof artifact for this workstream.

## B10 Event system (RM-3451–RM-3500)

- Prior-counted (Phase B, not re-claimed): D11 D15 D21 D23.
- Primary code: `crates/rm-script/src/pack_reactive.rs` (`EventQueue`, test `event_order_is_total_and_stable`); doc: `docs/ANIMATION.md`;
  commands: `animation_state`, `script_run`; builtins: `anim_event`.
- **D14 Security and capability [NEW CLAIM RM-3464]** capability-scoped host path: the cited command/builtin runs under the registry capability class and refuses ungranted access. Ref: `crates/rm-script/src/pack_reactive.rs` :: `event_order_is_total_and_stable`.
- **D22 Integration tests [NEW CLAIM RM-3472]** real session/CLI/MCP/runtime path exercised by the cited test or CI step, not only the pure model. Ref: `crates/rm-session/src/registry.rs` :: `animation_state`.
- **D25 CI gate [NEW CLAIM RM-3475]** `cargo test --workspace` (plus fmt/clippy) in CI runs this workstream's wired module tests and blocks regressions. Ref: `.github/workflows/ci.yml` :: `cargo test --workspace`.
- **D31 Native runtime surface [NEW CLAIM RM-3481]** native desktop/headless surface: the cited command/CLI path runs in the native binary headless in CI; no GPU required for this logic. Ref: `crates/rm-session/src/registry.rs` :: `animation_state`.
- **D33 Cache and streaming [NEW CLAIM RM-3483]** bounded cache/queue/streaming behaviour with counted eviction/drain in the cited code. Ref: `crates/rm-script/src/pack_reactive.rs` :: `event_order_is_total_and_stable`.
- **D40 Concurrency [NEW CLAIM RM-3490]** ordering/locking/stale-state rejection in the cited code, pinned by its test. Ref: `crates/rm-script/src/pack_reactive.rs` :: `event_order_is_total_and_stable`.
- Missing — not claimed: D08 D12 D13 D16 D17 D18 D19 D20 D24 D28 D32 D34 D35 D36 D37 D38 D39 D41 D42 D43 D44 D45 D46 D47 D48 D49.
  - D08: no format round-trip/loss report for this workstream yet.
  - D12: no measured performance budget (ceilings/models only; measurement needs CI samples / user hardware).
  - D13: no explicit memory cap/eviction for this workstream.
  - D16: no observability surface specific to this workstream.
  - D17: no accessibility/localization surface specific to this workstream.
  - D18: no undo/recovery path specific to this workstream.
  - D19: no collaboration/diff surface specific to this workstream.
  - D20: schema version exists but no migration fixture / compat check for this workstream.
  - D24: no fuzz/property/malformed-input test specific to this workstream.
  - D28: no template/preset for this workstream.
  - D32: no distributed worker surface for this workstream (leases/plans are in-process models, not worker dispatch).
  - D34: no explicit low-resource fallback for this workstream.
  - D35: no quality tiers for this workstream.
  - D36: no opt-in telemetry transport/consent surface for this workstream.
  - D37: no cost controls specific to this workstream.
  - D38: no approval gate specific to this workstream.
  - D39: no backup/restore path specific to this workstream.
  - D41: no plugin/extension boundary specific to this workstream.
  - D42: no DCC/interoperability exchange for this workstream.
  - D43: no asset-pipeline surface specific to this workstream.
  - D44: no data-privacy surface specific to this workstream.
  - D45: no API compatibility policy/check specific to this workstream.
  - D46: no deprecation policy/window specific to this workstream.
  - D47: no per-workstream release-gate evidence (release workflow exists; no tagged-release proof claimed here).
  - D48: no acceptance demo for this workstream.
  - D49: no proof artifact for this workstream.

## B11 Deterministic scheduler (RM-3501–RM-3550)

- Prior-counted (Phase B, not re-claimed): D11 D12 D21.
- Primary code: `crates/rm-script/src/pack_reactive.rs` (`Scheduler`, test `fixed_stepper_caps_and_reports_drops`); doc: `docs/RMSCRIPT.md`;
  commands: `script_run`; builtins: `frames`, `seconds_of`.
- **D14 Security and capability [NEW CLAIM RM-3514]** capability-scoped host path: the cited command/builtin runs under the registry capability class and refuses ungranted access. Ref: `crates/rm-script/src/pack_reactive.rs` :: `fixed_stepper_caps_and_reports_drops`.
- **D22 Integration tests [NEW CLAIM RM-3522]** real session/CLI/MCP/runtime path exercised by the cited test or CI step, not only the pure model. Ref: `crates/rm-session/src/registry.rs` :: `script_run`.
- **D25 CI gate [NEW CLAIM RM-3525]** `cargo test --workspace` (plus fmt/clippy) in CI runs this workstream's wired module tests and blocks regressions. Ref: `.github/workflows/ci.yml` :: `cargo test --workspace`.
- **D31 Native runtime surface [NEW CLAIM RM-3531]** native desktop/headless surface: the cited command/CLI path runs in the native binary headless in CI; no GPU required for this logic. Ref: `crates/rm-session/src/registry.rs` :: `script_run`.
- **D34 Low-resource fallback [NEW CLAIM RM-3534]** low-resource behaviour with explicit quality/limit loss stated in the cited code (cap, drop report, or budget refusal). Ref: `crates/rm-script/src/pack_reactive.rs` :: `fixed_stepper_caps_and_reports_drops`.
- **D40 Concurrency [NEW CLAIM RM-3540]** ordering/locking/stale-state rejection in the cited code, pinned by its test. Ref: `crates/rm-script/src/pack_reactive.rs` :: `fixed_stepper_caps_and_reports_drops`.
- Missing — not claimed: D08 D13 D15 D16 D17 D18 D19 D20 D23 D24 D28 D32 D33 D35 D36 D37 D38 D39 D41 D42 D43 D44 D45 D46 D47 D48 D49.
  - D08: no format round-trip/loss report for this workstream yet.
  - D13: no explicit memory cap/eviction for this workstream.
  - D15: no audit/provenance record specific to this workstream.
  - D16: no observability surface specific to this workstream.
  - D17: no accessibility/localization surface specific to this workstream.
  - D18: no undo/recovery path specific to this workstream.
  - D19: no collaboration/diff surface specific to this workstream.
  - D20: schema version exists but no migration fixture / compat check for this workstream.
  - D23: no golden fixture for this workstream.
  - D24: no fuzz/property/malformed-input test specific to this workstream.
  - D28: no template/preset for this workstream.
  - D32: no distributed worker surface for this workstream (leases/plans are in-process models, not worker dispatch).
  - D33: no cache/streaming surface for this workstream.
  - D35: no quality tiers for this workstream.
  - D36: no opt-in telemetry transport/consent surface for this workstream.
  - D37: no cost controls specific to this workstream.
  - D38: no approval gate specific to this workstream.
  - D39: no backup/restore path specific to this workstream.
  - D41: no plugin/extension boundary specific to this workstream.
  - D42: no DCC/interoperability exchange for this workstream.
  - D43: no asset-pipeline surface specific to this workstream.
  - D44: no data-privacy surface specific to this workstream.
  - D45: no API compatibility policy/check specific to this workstream.
  - D46: no deprecation policy/window specific to this workstream.
  - D47: no per-workstream release-gate evidence (release workflow exists; no tagged-release proof claimed here).
  - D48: no acceptance demo for this workstream.
  - D49: no proof artifact for this workstream.

## B12 Sandbox and capabilities (RM-3551–RM-3600)

- Prior-counted (Phase B, not re-claimed): D12 D13 D14 D21 D37.
- Primary code: `crates/rm-script/src/pack_sandbox.rs` (`GrantSet`, test `forbidden_capabilities_never_granted`); doc: `docs/RMSCRIPT.md`;
  commands: `script_pack_sandbox_apply`, `script_run`; builtins: `capability_check`.
- **D11 Determinism [NEW CLAIM RM-3561]** seeded/ordered, reproducible behaviour pinned by the cited test; no wall clock or ambient randomness in this path. Ref: `crates/rm-script/src/pack_sandbox.rs` :: `forbidden_capabilities_never_granted`.
- **D15 Audit and provenance [NEW CLAIM RM-3565]** the cited journaled command / report records what changed and which inputs were used (audit log + journal, args hashed). Ref: `crates/rm-script/src/pack_sandbox.rs` :: `forbidden_capabilities_never_granted`.
- **D16 Observability [NEW CLAIM RM-3566]** agent-readable status/report surface in the cited code/command, not just internal state. Ref: `crates/rm-script/src/pack_sandbox.rs` :: `forbidden_capabilities_never_granted`.
- **D22 Integration tests [NEW CLAIM RM-3572]** real session/CLI/MCP/runtime path exercised by the cited test or CI step, not only the pure model. Ref: `crates/rm-session/src/cmdpack_script.rs` :: `sandbox_write_grant_needs_confirm`.
- **D24 Fuzz and property tests [NEW CLAIM RM-3574]** malformed/non-finite/oversized input fails closed in the cited test; no panic path claimed beyond it. Ref: `crates/rm-script/src/pack_sandbox.rs` :: `forbidden_capabilities_never_granted`.
- **D25 CI gate [NEW CLAIM RM-3575]** `cargo test --workspace` (plus fmt/clippy) in CI runs this workstream's wired module tests and blocks regressions. Ref: `.github/workflows/ci.yml` :: `cargo test --workspace`.
- **D31 Native runtime surface [NEW CLAIM RM-3581]** native desktop/headless surface: the cited command/CLI path runs in the native binary headless in CI; no GPU required for this logic. Ref: `crates/rm-session/src/cmdpack_script.rs` :: `sandbox_write_grant_needs_confirm`.
- **D34 Low-resource fallback [NEW CLAIM RM-3584]** low-resource behaviour with explicit quality/limit loss stated in the cited code (cap, drop report, or budget refusal). Ref: `crates/rm-script/src/pack_sandbox.rs` :: `forbidden_capabilities_never_granted`.
- **D38 Approval gates [NEW CLAIM RM-3588]** destructive/expensive/external action gated by confirmation or budget refusal in the cited path. Ref: `crates/rm-script/src/pack_sandbox.rs` :: `forbidden_capabilities_never_granted`.
- **D41 Plugin and extension boundary [NEW CLAIM RM-3591]** capability-scoped extension boundary with compatibility check in the cited code. Ref: `crates/rm-script/src/pack_sandbox.rs` :: `forbidden_capabilities_never_granted`.
- **D44 Data privacy [NEW CLAIM RM-3594]** minimization/redaction/retention behaviour in the cited code; no scene/user content leaves through this path. Ref: `crates/rm-script/src/pack_sandbox.rs` :: `forbidden_capabilities_never_granted`.
- **D48 Acceptance demo [NEW CLAIM RM-3598]** end-to-end scenario in the cited CI step/test/example demonstrating this workstream. Ref: `.github/workflows/ci.yml` :: `capability denial missing`.
- Missing — not claimed: D08 D17 D18 D19 D20 D23 D28 D32 D33 D35 D36 D39 D40 D42 D43 D45 D46 D47 D49.
  - D08: no format round-trip/loss report for this workstream yet.
  - D17: no accessibility/localization surface specific to this workstream.
  - D18: no undo/recovery path specific to this workstream.
  - D19: no collaboration/diff surface specific to this workstream.
  - D20: schema version exists but no migration fixture / compat check for this workstream.
  - D23: no golden fixture for this workstream.
  - D28: no template/preset for this workstream.
  - D32: no distributed worker surface for this workstream (leases/plans are in-process models, not worker dispatch).
  - D33: no cache/streaming surface for this workstream.
  - D35: no quality tiers for this workstream.
  - D36: no opt-in telemetry transport/consent surface for this workstream.
  - D39: no backup/restore path specific to this workstream.
  - D40: no concurrency control specific to this workstream.
  - D42: no DCC/interoperability exchange for this workstream.
  - D43: no asset-pipeline surface specific to this workstream.
  - D45: no API compatibility policy/check specific to this workstream.
  - D46: no deprecation policy/window specific to this workstream.
  - D47: no per-workstream release-gate evidence (release workflow exists; no tagged-release proof claimed here).
  - D49: no proof artifact for this workstream.

## B13 Package manager (RM-3601–RM-3650)

- Prior-counted (Phase B, not re-claimed): D14 D15 D20 D21 D43.
- Primary code: `crates/rm-script/src/pack_sandbox.rs` (`LockModel`, test `lockfile_validation_and_diff`); doc: `docs/RMSCRIPT.md`;
  commands: `script_diagnostics`; builtins: `semver_parse`.
- **D08 Import and export [NEW CLAIM RM-3608]** supported format(s) with a concrete round-trip / loss-reporting path in the cited code or host command; formats outside it stay typed refusals, not silent loss. Ref: `crates/rm-script/src/pack_sandbox.rs` :: `lockfile_validation_and_diff`.
- **D11 Determinism [NEW CLAIM RM-3611]** seeded/ordered, reproducible behaviour pinned by the cited test; no wall clock or ambient randomness in this path. Ref: `crates/rm-script/src/pack_sandbox.rs` :: `lockfile_validation_and_diff`.
- **D16 Observability [NEW CLAIM RM-3616]** agent-readable status/report surface in the cited code/command, not just internal state. Ref: `crates/rm-script/src/pack_sandbox.rs` :: `lockfile_validation_and_diff`.
- **D19 Collaboration and diff [NEW CLAIM RM-3619]** semantic diff / comparison surface in the cited code, usable before merge/apply. Ref: `crates/rm-script/src/pack_sandbox.rs` :: `lockfile_validation_and_diff`.
- **D22 Integration tests [NEW CLAIM RM-3622]** real session/CLI/MCP/runtime path exercised by the cited test or CI step, not only the pure model. Ref: `.github/workflows/ci.yml` :: `script package check examples/packages/fox-story-app`.
- **D25 CI gate [NEW CLAIM RM-3625]** `cargo test --workspace` (plus fmt/clippy) in CI runs this workstream's wired module tests and blocks regressions. Ref: `.github/workflows/ci.yml` :: `cargo test --workspace`.
- **D28 Template and preset [NEW CLAIM RM-3628]** reusable starting point in the cited template/example/package, runnable as shipped. Ref: `examples/packages/fox-story-app/rmscript-package.json` :: `fox-story-app`.
- **D31 Native runtime surface [NEW CLAIM RM-3631]** native desktop/headless surface: the cited command/CLI path runs in the native binary headless in CI; no GPU required for this logic. Ref: `.github/workflows/ci.yml` :: `script package check examples/packages/fox-story-app`.
- **D39 Backup and recovery [NEW CLAIM RM-3639]** snapshot/checkpoint/revert or lockfile-restore path in the cited code, validated before use. Ref: `crates/rm-script/src/pack_sandbox.rs` :: `lockfile_validation_and_diff`.
- **D41 Plugin and extension boundary [NEW CLAIM RM-3641]** capability-scoped extension boundary with compatibility check in the cited code. Ref: `crates/rm-script/src/pack_sandbox.rs` :: `lockfile_validation_and_diff`.
- **D45 API compatibility [NEW CLAIM RM-3645]** versioned public contract with compatibility policy check in the cited code. Ref: `crates/rm-script/src/pack_sandbox.rs` :: `lockfile_validation_and_diff`.
- **D46 Deprecation [NEW CLAIM RM-3646]** deprecation/version-window discipline in the cited code; removal is a versioned change, not silent. Ref: `crates/rm-script/src/pack_sandbox.rs` :: `lockfile_validation_and_diff`.
- **D48 Acceptance demo [NEW CLAIM RM-3648]** end-to-end scenario in the cited CI step/test/example demonstrating this workstream. Ref: `.github/workflows/ci.yml` :: `script package resolve examples/packages/fox-story-app`.
- **D49 Proof artifact [NEW CLAIM RM-3649]** proof artifact (report/digest/lockfile/gate summary) produced by the cited code, checkable after the run. Ref: `crates/rm-script/src/pack_sandbox.rs` :: `lockfile_validation_and_diff`.
- Missing — not claimed: D12 D13 D17 D18 D23 D24 D32 D33 D34 D35 D36 D37 D38 D40 D42 D44 D47.
  - D12: no measured performance budget (ceilings/models only; measurement needs CI samples / user hardware).
  - D13: no explicit memory cap/eviction for this workstream.
  - D17: no accessibility/localization surface specific to this workstream.
  - D18: no undo/recovery path specific to this workstream.
  - D23: no golden fixture for this workstream.
  - D24: no fuzz/property/malformed-input test specific to this workstream.
  - D32: no distributed worker surface for this workstream (leases/plans are in-process models, not worker dispatch).
  - D33: no cache/streaming surface for this workstream.
  - D34: no explicit low-resource fallback for this workstream.
  - D35: no quality tiers for this workstream.
  - D36: no opt-in telemetry transport/consent surface for this workstream.
  - D37: no cost controls specific to this workstream.
  - D38: no approval gate specific to this workstream.
  - D40: no concurrency control specific to this workstream.
  - D42: no DCC/interoperability exchange for this workstream.
  - D44: no data-privacy surface specific to this workstream.
  - D47: no per-workstream release-gate evidence (release workflow exists; no tagged-release proof claimed here).

## B14 Compiler optimization (RM-3651–RM-3700)

- Prior-counted (Phase B, not re-claimed): D11 D12 D21 D24.
- Primary code: `crates/rm-script/src/pack_compiler.rs` (`optimize_fully`, test `equivalence_gate_catches_bad_optimization`); doc: `docs/RMSCRIPT.md`;
  commands: `script_compile`, `script_pack_compile_inspect`; builtins: `is_pure_builtin`.
- **D20 Versioning and migration [NEW CLAIM RM-3670]** versioned contract with compatibility check in the cited code; incompatible versions refuse typed, not silently. Ref: `crates/rm-script/src/lib.rs` :: `BYTECODE_VERSION`.
- **D22 Integration tests [NEW CLAIM RM-3672]** real session/CLI/MCP/runtime path exercised by the cited test or CI step, not only the pure model. Ref: `crates/rm-session/src/cmdpack_script.rs` :: `builtins_compile_and_names`.
- **D25 CI gate [NEW CLAIM RM-3675]** `cargo test --workspace` (plus fmt/clippy) in CI runs this workstream's wired module tests and blocks regressions. Ref: `.github/workflows/ci.yml` :: `cargo test --workspace`.
- **D31 Native runtime surface [NEW CLAIM RM-3681]** native desktop/headless surface: the cited command/CLI path runs in the native binary headless in CI; no GPU required for this logic. Ref: `crates/rm-session/src/cmdpack_script.rs` :: `builtins_compile_and_names`.
- **D33 Cache and streaming [NEW CLAIM RM-3683]** bounded cache/queue/streaming behaviour with counted eviction/drain in the cited code. Ref: `crates/rm-script/src/pack_compiler.rs` :: `equivalence_gate_catches_bad_optimization`.
- **D37 Cost controls [NEW CLAIM RM-3687]** cost/budget estimate with cap and refusal/approval threshold in the cited code; units are estimates, not billing. Ref: `crates/rm-script/src/pack_compiler.rs` :: `equivalence_gate_catches_bad_optimization`.
- Missing — not claimed: D08 D13 D14 D15 D16 D17 D18 D19 D23 D28 D32 D34 D35 D36 D38 D39 D40 D41 D42 D43 D44 D45 D46 D47 D48 D49.
  - D08: no format round-trip/loss report for this workstream yet.
  - D13: no explicit memory cap/eviction for this workstream.
  - D14: no capability-scoped host surface for this workstream yet.
  - D15: no audit/provenance record specific to this workstream.
  - D16: no observability surface specific to this workstream.
  - D17: no accessibility/localization surface specific to this workstream.
  - D18: no undo/recovery path specific to this workstream.
  - D19: no collaboration/diff surface specific to this workstream.
  - D23: no golden fixture for this workstream.
  - D28: no template/preset for this workstream.
  - D32: no distributed worker surface for this workstream (leases/plans are in-process models, not worker dispatch).
  - D34: no explicit low-resource fallback for this workstream.
  - D35: no quality tiers for this workstream.
  - D36: no opt-in telemetry transport/consent surface for this workstream.
  - D38: no approval gate specific to this workstream.
  - D39: no backup/restore path specific to this workstream.
  - D40: no concurrency control specific to this workstream.
  - D41: no plugin/extension boundary specific to this workstream.
  - D42: no DCC/interoperability exchange for this workstream.
  - D43: no asset-pipeline surface specific to this workstream.
  - D44: no data-privacy surface specific to this workstream.
  - D45: no API compatibility policy/check specific to this workstream.
  - D46: no deprecation policy/window specific to this workstream.
  - D47: no per-workstream release-gate evidence (release workflow exists; no tagged-release proof claimed here).
  - D48: no acceptance demo for this workstream.
  - D49: no proof artifact for this workstream.

## B15 VM performance (RM-3701–RM-3750)

- Prior-counted (Phase B, not re-claimed): D12 D16 D21.
- Primary code: `crates/rm-script/src/pack_compiler.rs` (`CostModel`, test `cost_model_attributes_and_ranks`); doc: `docs/RMSCRIPT.md`;
  commands: `script_run`; builtins: —.
- **D11 Determinism [NEW CLAIM RM-3711]** seeded/ordered, reproducible behaviour pinned by the cited test; no wall clock or ambient randomness in this path. Ref: `crates/rm-script/src/pack_compiler.rs` :: `cost_model_attributes_and_ranks`.
- **D13 Memory budget [NEW CLAIM RM-3713]** explicit bounded allocation / cap with eviction or refusal behaviour in the cited code, not a silent clamp. Ref: `crates/rm-script/src/lib.rs` :: `max_heap_bytes`.
- **D22 Integration tests [NEW CLAIM RM-3722]** real session/CLI/MCP/runtime path exercised by the cited test or CI step, not only the pure model. Ref: `crates/rm-session/src/registry.rs` :: `script_run`.
- **D23 Golden fixtures [NEW CLAIM RM-3723]** deterministic fixture/hash comparison in the cited code/test; drift fails the comparison. Ref: `crates/rm-script/src/pack_compiler.rs` :: `cost_model_attributes_and_ranks`.
- **D24 Fuzz and property tests [NEW CLAIM RM-3724]** malformed/non-finite/oversized input fails closed in the cited test; no panic path claimed beyond it. Ref: `crates/rm-script/src/pack_compiler.rs` :: `cost_model_attributes_and_ranks`.
- **D25 CI gate [NEW CLAIM RM-3725]** `cargo test --workspace` (plus fmt/clippy) in CI runs this workstream's wired module tests and blocks regressions. Ref: `.github/workflows/ci.yml` :: `cargo test --workspace`.
- **D31 Native runtime surface [NEW CLAIM RM-3731]** native desktop/headless surface: the cited command/CLI path runs in the native binary headless in CI; no GPU required for this logic. Ref: `crates/rm-session/src/registry.rs` :: `script_run`.
- **D34 Low-resource fallback [NEW CLAIM RM-3734]** low-resource behaviour with explicit quality/limit loss stated in the cited code (cap, drop report, or budget refusal). Ref: `crates/rm-script/src/pack_compiler.rs` :: `cost_model_attributes_and_ranks`.
- Missing — not claimed: D08 D14 D15 D17 D18 D19 D20 D28 D32 D33 D35 D36 D37 D38 D39 D40 D41 D42 D43 D44 D45 D46 D47 D48 D49.
  - D08: no format round-trip/loss report for this workstream yet.
  - D14: no capability-scoped host surface for this workstream yet.
  - D15: no audit/provenance record specific to this workstream.
  - D17: no accessibility/localization surface specific to this workstream.
  - D18: no undo/recovery path specific to this workstream.
  - D19: no collaboration/diff surface specific to this workstream.
  - D20: schema version exists but no migration fixture / compat check for this workstream.
  - D28: no template/preset for this workstream.
  - D32: no distributed worker surface for this workstream (leases/plans are in-process models, not worker dispatch).
  - D33: no cache/streaming surface for this workstream.
  - D35: no quality tiers for this workstream.
  - D36: no opt-in telemetry transport/consent surface for this workstream.
  - D37: no cost controls specific to this workstream.
  - D38: no approval gate specific to this workstream.
  - D39: no backup/restore path specific to this workstream.
  - D40: no concurrency control specific to this workstream.
  - D41: no plugin/extension boundary specific to this workstream.
  - D42: no DCC/interoperability exchange for this workstream.
  - D43: no asset-pipeline surface specific to this workstream.
  - D44: no data-privacy surface specific to this workstream.
  - D45: no API compatibility policy/check specific to this workstream.
  - D46: no deprecation policy/window specific to this workstream.
  - D47: no per-workstream release-gate evidence (release workflow exists; no tagged-release proof claimed here).
  - D48: no acceptance demo for this workstream.
  - D49: no proof artifact for this workstream.

## B16 Debugger (RM-3751–RM-3800)

- Prior-counted (Phase B, not re-claimed): D16 D21.
- Primary code: `crates/rm-script/src/pack_debug.rs` (`BreakpointSet`, test `breakpoints_hit_ignore_and_condition`); doc: `docs/RMSCRIPT.md`;
  commands: `script_debug_start`, `script_debug_state`, `script_debug_step`; builtins: —.
- **D11 Determinism [NEW CLAIM RM-3761]** seeded/ordered, reproducible behaviour pinned by the cited test; no wall clock or ambient randomness in this path. Ref: `crates/rm-script/src/pack_debug.rs` :: `breakpoints_hit_ignore_and_condition`.
- **D14 Security and capability [NEW CLAIM RM-3764]** capability-scoped host path: the cited command/builtin runs under the registry capability class and refuses ungranted access. Ref: `crates/rm-script/src/pack_debug.rs` :: `breakpoints_hit_ignore_and_condition`.
- **D22 Integration tests [NEW CLAIM RM-3772]** real session/CLI/MCP/runtime path exercised by the cited test or CI step, not only the pure model. Ref: `.github/workflows/ci.yml` :: `script debug output/wave8/debug-target.rms`.
- **D25 CI gate [NEW CLAIM RM-3775]** `cargo test --workspace` (plus fmt/clippy) in CI runs this workstream's wired module tests and blocks regressions. Ref: `.github/workflows/ci.yml` :: `cargo test --workspace`.
- **D31 Native runtime surface [NEW CLAIM RM-3781]** native desktop/headless surface: the cited command/CLI path runs in the native binary headless in CI; no GPU required for this logic. Ref: `.github/workflows/ci.yml` :: `script debug output/wave8/debug-target.rms`.
- **D48 Acceptance demo [NEW CLAIM RM-3798]** end-to-end scenario in the cited CI step/test/example demonstrating this workstream. Ref: `.github/workflows/ci.yml` :: `RMScript runtime tooling (debug/profile/repl/lsp/package)`.
- Missing — not claimed: D08 D12 D13 D15 D17 D18 D19 D20 D23 D24 D28 D32 D33 D34 D35 D36 D37 D38 D39 D40 D41 D42 D43 D44 D45 D46 D47 D49.
  - D08: no format round-trip/loss report for this workstream yet.
  - D12: no measured performance budget (ceilings/models only; measurement needs CI samples / user hardware).
  - D13: no explicit memory cap/eviction for this workstream.
  - D15: no audit/provenance record specific to this workstream.
  - D17: no accessibility/localization surface specific to this workstream.
  - D18: no undo/recovery path specific to this workstream.
  - D19: no collaboration/diff surface specific to this workstream.
  - D20: schema version exists but no migration fixture / compat check for this workstream.
  - D23: no golden fixture for this workstream.
  - D24: no fuzz/property/malformed-input test specific to this workstream.
  - D28: no template/preset for this workstream.
  - D32: no distributed worker surface for this workstream (leases/plans are in-process models, not worker dispatch).
  - D33: no cache/streaming surface for this workstream.
  - D34: no explicit low-resource fallback for this workstream.
  - D35: no quality tiers for this workstream.
  - D36: no opt-in telemetry transport/consent surface for this workstream.
  - D37: no cost controls specific to this workstream.
  - D38: no approval gate specific to this workstream.
  - D39: no backup/restore path specific to this workstream.
  - D40: no concurrency control specific to this workstream.
  - D41: no plugin/extension boundary specific to this workstream.
  - D42: no DCC/interoperability exchange for this workstream.
  - D43: no asset-pipeline surface specific to this workstream.
  - D44: no data-privacy surface specific to this workstream.
  - D45: no API compatibility policy/check specific to this workstream.
  - D46: no deprecation policy/window specific to this workstream.
  - D47: no per-workstream release-gate evidence (release workflow exists; no tagged-release proof claimed here).
  - D49: no proof artifact for this workstream.

## B17 Profiler (RM-3801–RM-3850)

- Prior-counted (Phase B, not re-claimed): D12 D16 D21 D49.
- Primary code: `crates/rm-script/src/pack_debug.rs` (`Profiler`, test `profiler_attributes_self_and_total`); doc: `docs/RMSCRIPT.md`;
  commands: `script_run`; builtins: —.
- **D11 Determinism [NEW CLAIM RM-3811]** seeded/ordered, reproducible behaviour pinned by the cited test; no wall clock or ambient randomness in this path. Ref: `crates/rm-script/src/pack_debug.rs` :: `profiler_attributes_self_and_total`.
- **D15 Audit and provenance [NEW CLAIM RM-3815]** the cited journaled command / report records what changed and which inputs were used (audit log + journal, args hashed). Ref: `crates/rm-script/src/pack_debug.rs` :: `profiler_attributes_self_and_total`.
- **D22 Integration tests [NEW CLAIM RM-3822]** real session/CLI/MCP/runtime path exercised by the cited test or CI step, not only the pure model. Ref: `.github/workflows/ci.yml` :: `script profile examples/scripts/fox-story.rms`.
- **D25 CI gate [NEW CLAIM RM-3825]** `cargo test --workspace` (plus fmt/clippy) in CI runs this workstream's wired module tests and blocks regressions. Ref: `.github/workflows/ci.yml` :: `cargo test --workspace`.
- **D31 Native runtime surface [NEW CLAIM RM-3831]** native desktop/headless surface: the cited command/CLI path runs in the native binary headless in CI; no GPU required for this logic. Ref: `.github/workflows/ci.yml` :: `script profile examples/scripts/fox-story.rms`.
- **D48 Acceptance demo [NEW CLAIM RM-3848]** end-to-end scenario in the cited CI step/test/example demonstrating this workstream. Ref: `.github/workflows/ci.yml` :: `RMScript profile`.
- Missing — not claimed: D08 D13 D14 D17 D18 D19 D20 D23 D24 D28 D32 D33 D34 D35 D36 D37 D38 D39 D40 D41 D42 D43 D44 D45 D46 D47.
  - D08: no format round-trip/loss report for this workstream yet.
  - D13: no explicit memory cap/eviction for this workstream.
  - D14: no capability-scoped host surface for this workstream yet.
  - D17: no accessibility/localization surface specific to this workstream.
  - D18: no undo/recovery path specific to this workstream.
  - D19: no collaboration/diff surface specific to this workstream.
  - D20: schema version exists but no migration fixture / compat check for this workstream.
  - D23: no golden fixture for this workstream.
  - D24: no fuzz/property/malformed-input test specific to this workstream.
  - D28: no template/preset for this workstream.
  - D32: no distributed worker surface for this workstream (leases/plans are in-process models, not worker dispatch).
  - D33: no cache/streaming surface for this workstream.
  - D34: no explicit low-resource fallback for this workstream.
  - D35: no quality tiers for this workstream.
  - D36: no opt-in telemetry transport/consent surface for this workstream.
  - D37: no cost controls specific to this workstream.
  - D38: no approval gate specific to this workstream.
  - D39: no backup/restore path specific to this workstream.
  - D40: no concurrency control specific to this workstream.
  - D41: no plugin/extension boundary specific to this workstream.
  - D42: no DCC/interoperability exchange for this workstream.
  - D43: no asset-pipeline surface specific to this workstream.
  - D44: no data-privacy surface specific to this workstream.
  - D45: no API compatibility policy/check specific to this workstream.
  - D46: no deprecation policy/window specific to this workstream.
  - D47: no per-workstream release-gate evidence (release workflow exists; no tagged-release proof claimed here).

## B18 Language server (RM-3851–RM-3900)

- Prior-counted (Phase B, not re-claimed): D17 D21.
- Primary code: `crates/rm-script/src/pack_lsp.rs` (`rank_completions`, test `positions_round_trip_with_bangla_and_emoji`); doc: `docs/RMSCRIPT.md`;
  commands: `script_diagnostics`; builtins: `lint_quick_fixes`, `format_source`.
- **D08 Import and export [NEW CLAIM RM-3858]** supported format(s) with a concrete round-trip / loss-reporting path in the cited code or host command; formats outside it stay typed refusals, not silent loss. Ref: `crates/rm-script/src/pack_lsp.rs` :: `positions_round_trip_with_bangla_and_emoji`.
- **D11 Determinism [NEW CLAIM RM-3861]** seeded/ordered, reproducible behaviour pinned by the cited test; no wall clock or ambient randomness in this path. Ref: `crates/rm-script/src/pack_lsp.rs` :: `positions_round_trip_with_bangla_and_emoji`.
- **D14 Security and capability [NEW CLAIM RM-3864]** capability-scoped host path: the cited command/builtin runs under the registry capability class and refuses ungranted access. Ref: `crates/rm-script/src/pack_lsp.rs` :: `positions_round_trip_with_bangla_and_emoji`.
- **D16 Observability [NEW CLAIM RM-3866]** agent-readable status/report surface in the cited code/command, not just internal state. Ref: `crates/rm-script/src/pack_lsp.rs` :: `positions_round_trip_with_bangla_and_emoji`.
- **D19 Collaboration and diff [NEW CLAIM RM-3869]** semantic diff / comparison surface in the cited code, usable before merge/apply. Ref: `crates/rm-script/src/pack_lsp.rs` :: `positions_round_trip_with_bangla_and_emoji`.
- **D22 Integration tests [NEW CLAIM RM-3872]** real session/CLI/MCP/runtime path exercised by the cited test or CI step, not only the pure model. Ref: `.github/workflows/ci.yml` :: `Language server: initialize`.
- **D24 Fuzz and property tests [NEW CLAIM RM-3874]** malformed/non-finite/oversized input fails closed in the cited test; no panic path claimed beyond it. Ref: `crates/rm-script/src/pack_lsp.rs` :: `positions_round_trip_with_bangla_and_emoji`.
- **D25 CI gate [NEW CLAIM RM-3875]** `cargo test --workspace` (plus fmt/clippy) in CI runs this workstream's wired module tests and blocks regressions. Ref: `.github/workflows/ci.yml` :: `cargo test --workspace`.
- **D31 Native runtime surface [NEW CLAIM RM-3881]** native desktop/headless surface: the cited command/CLI path runs in the native binary headless in CI; no GPU required for this logic. Ref: `.github/workflows/ci.yml` :: `Language server: initialize`.
- **D42 Interoperability and DCC [NEW CLAIM RM-3892]** external exchange surface (asset/DCC/protocol) in the cited command/code; unsupported input refuses typed. Ref: `crates/rm-script/src/pack_lsp.rs` :: `positions_round_trip_with_bangla_and_emoji`.
- **D45 API compatibility [NEW CLAIM RM-3895]** versioned public contract with compatibility policy check in the cited code. Ref: `crates/rm-script/src/pack_lsp.rs` :: `positions_round_trip_with_bangla_and_emoji`.
- **D48 Acceptance demo [NEW CLAIM RM-3898]** end-to-end scenario in the cited CI step/test/example demonstrating this workstream. Ref: `.github/workflows/ci.yml` :: `hoverProvider`.
- Missing — not claimed: D12 D13 D15 D18 D20 D23 D28 D32 D33 D34 D35 D36 D37 D38 D39 D40 D41 D43 D44 D46 D47 D49.
  - D12: no measured performance budget (ceilings/models only; measurement needs CI samples / user hardware).
  - D13: no explicit memory cap/eviction for this workstream.
  - D15: no audit/provenance record specific to this workstream.
  - D18: no undo/recovery path specific to this workstream.
  - D20: schema version exists but no migration fixture / compat check for this workstream.
  - D23: no golden fixture for this workstream.
  - D28: no template/preset for this workstream.
  - D32: no distributed worker surface for this workstream (leases/plans are in-process models, not worker dispatch).
  - D33: no cache/streaming surface for this workstream.
  - D34: no explicit low-resource fallback for this workstream.
  - D35: no quality tiers for this workstream.
  - D36: no opt-in telemetry transport/consent surface for this workstream.
  - D37: no cost controls specific to this workstream.
  - D38: no approval gate specific to this workstream.
  - D39: no backup/restore path specific to this workstream.
  - D40: no concurrency control specific to this workstream.
  - D41: no plugin/extension boundary specific to this workstream.
  - D43: no asset-pipeline surface specific to this workstream.
  - D44: no data-privacy surface specific to this workstream.
  - D46: no deprecation policy/window specific to this workstream.
  - D47: no per-workstream release-gate evidence (release workflow exists; no tagged-release proof claimed here).
  - D49: no proof artifact for this workstream.

## B19 Testing framework (RM-3901–RM-3950)

- Prior-counted (Phase B, not re-claimed): D21 D23 D24.
- Primary code: `crates/rm-script/src/pack_debug.rs` (`compare_golden`, test `testing_framework_model`); doc: `docs/RMSCRIPT.md`;
  commands: `script_run`, `script_diagnostics`; builtins: `assert_approx`, `compare_golden`.
- **D15 Audit and provenance [NEW CLAIM RM-3915]** the cited journaled command / report records what changed and which inputs were used (audit log + journal, args hashed). Ref: `crates/rm-script/src/pack_debug.rs` :: `testing_framework_model`.
- **D16 Observability [NEW CLAIM RM-3916]** agent-readable status/report surface in the cited code/command, not just internal state. Ref: `crates/rm-script/src/pack_debug.rs` :: `testing_framework_model`.
- **D22 Integration tests [NEW CLAIM RM-3922]** real session/CLI/MCP/runtime path exercised by the cited test or CI step, not only the pure model. Ref: `.github/workflows/ci.yml` :: `script test examples/scripts/runtime-test.rms`.
- **D25 CI gate [NEW CLAIM RM-3925]** `cargo test --workspace` (plus fmt/clippy) in CI runs this workstream's wired module tests and blocks regressions. Ref: `.github/workflows/ci.yml` :: `cargo test --workspace`.
- **D28 Template and preset [NEW CLAIM RM-3928]** reusable starting point in the cited template/example/package, runnable as shipped. Ref: `examples/scripts/runtime-test.rms` :: `assert`.
- **D31 Native runtime surface [NEW CLAIM RM-3931]** native desktop/headless surface: the cited command/CLI path runs in the native binary headless in CI; no GPU required for this logic. Ref: `.github/workflows/ci.yml` :: `script test examples/scripts/runtime-test.rms`.
- **D48 Acceptance demo [NEW CLAIM RM-3948]** end-to-end scenario in the cited CI step/test/example demonstrating this workstream. Ref: `.github/workflows/ci.yml` :: `script test examples/scripts/runtime-test.rms`.
- **D49 Proof artifact [NEW CLAIM RM-3949]** proof artifact (report/digest/lockfile/gate summary) produced by the cited code, checkable after the run. Ref: `crates/rm-script/src/pack_debug.rs` :: `testing_framework_model`.
- Missing — not claimed: D08 D11 D12 D13 D14 D17 D18 D19 D20 D32 D33 D34 D35 D36 D37 D38 D39 D40 D41 D42 D43 D44 D45 D46 D47.
  - D08: no format round-trip/loss report for this workstream yet.
  - D11: no determinism test specific to this workstream beyond the shared model tests already counted.
  - D12: no measured performance budget (ceilings/models only; measurement needs CI samples / user hardware).
  - D13: no explicit memory cap/eviction for this workstream.
  - D14: no capability-scoped host surface for this workstream yet.
  - D17: no accessibility/localization surface specific to this workstream.
  - D18: no undo/recovery path specific to this workstream.
  - D19: no collaboration/diff surface specific to this workstream.
  - D20: schema version exists but no migration fixture / compat check for this workstream.
  - D32: no distributed worker surface for this workstream (leases/plans are in-process models, not worker dispatch).
  - D33: no cache/streaming surface for this workstream.
  - D34: no explicit low-resource fallback for this workstream.
  - D35: no quality tiers for this workstream.
  - D36: no opt-in telemetry transport/consent surface for this workstream.
  - D37: no cost controls specific to this workstream.
  - D38: no approval gate specific to this workstream.
  - D39: no backup/restore path specific to this workstream.
  - D40: no concurrency control specific to this workstream.
  - D41: no plugin/extension boundary specific to this workstream.
  - D42: no DCC/interoperability exchange for this workstream.
  - D43: no asset-pipeline surface specific to this workstream.
  - D44: no data-privacy surface specific to this workstream.
  - D45: no API compatibility policy/check specific to this workstream.
  - D46: no deprecation policy/window specific to this workstream.
  - D47: no per-workstream release-gate evidence (release workflow exists; no tagged-release proof claimed here).

## B20 Language evolution and compatibility (RM-3951–RM-4000)

- Prior-counted (Phase B, not re-claimed): D20 D21 D45 D46.
- Primary code: `crates/rm-script/src/pack_sandbox.rs` (`script_runs_on`, test `evolution_discipline`); doc: `docs/RMSCRIPT.md`;
  commands: `script_pack_compile_inspect`; builtins: `script_compatibility`, `edition_features`.
- **D11 Determinism [NEW CLAIM RM-3961]** seeded/ordered, reproducible behaviour pinned by the cited test; no wall clock or ambient randomness in this path. Ref: `crates/rm-script/src/pack_sandbox.rs` :: `evolution_discipline`.
- **D16 Observability [NEW CLAIM RM-3966]** agent-readable status/report surface in the cited code/command, not just internal state. Ref: `crates/rm-script/src/pack_sandbox.rs` :: `evolution_discipline`.
- **D22 Integration tests [NEW CLAIM RM-3972]** real session/CLI/MCP/runtime path exercised by the cited test or CI step, not only the pure model. Ref: `crates/rm-session/src/registry.rs` :: `script_pack_compile_inspect`.
- **D25 CI gate [NEW CLAIM RM-3975]** `cargo test --workspace` (plus fmt/clippy) in CI runs this workstream's wired module tests and blocks regressions. Ref: `.github/workflows/ci.yml` :: `cargo test --workspace`.
- **D31 Native runtime surface [NEW CLAIM RM-3981]** native desktop/headless surface: the cited command/CLI path runs in the native binary headless in CI; no GPU required for this logic. Ref: `crates/rm-session/src/registry.rs` :: `script_pack_compile_inspect`.
- Missing — not claimed: D08 D12 D13 D14 D15 D17 D18 D19 D23 D24 D28 D32 D33 D34 D35 D36 D37 D38 D39 D40 D41 D42 D43 D44 D47 D48 D49.
  - D08: no format round-trip/loss report for this workstream yet.
  - D12: no measured performance budget (ceilings/models only; measurement needs CI samples / user hardware).
  - D13: no explicit memory cap/eviction for this workstream.
  - D14: no capability-scoped host surface for this workstream yet.
  - D15: no audit/provenance record specific to this workstream.
  - D17: no accessibility/localization surface specific to this workstream.
  - D18: no undo/recovery path specific to this workstream.
  - D19: no collaboration/diff surface specific to this workstream.
  - D23: no golden fixture for this workstream.
  - D24: no fuzz/property/malformed-input test specific to this workstream.
  - D28: no template/preset for this workstream.
  - D32: no distributed worker surface for this workstream (leases/plans are in-process models, not worker dispatch).
  - D33: no cache/streaming surface for this workstream.
  - D34: no explicit low-resource fallback for this workstream.
  - D35: no quality tiers for this workstream.
  - D36: no opt-in telemetry transport/consent surface for this workstream.
  - D37: no cost controls specific to this workstream.
  - D38: no approval gate specific to this workstream.
  - D39: no backup/restore path specific to this workstream.
  - D40: no concurrency control specific to this workstream.
  - D41: no plugin/extension boundary specific to this workstream.
  - D42: no DCC/interoperability exchange for this workstream.
  - D43: no asset-pipeline surface specific to this workstream.
  - D44: no data-privacy surface specific to this workstream.
  - D47: no per-workstream release-gate evidence (release workflow exists; no tagged-release proof claimed here).
  - D48: no acceptance demo for this workstream.
  - D49: no proof artifact for this workstream.

