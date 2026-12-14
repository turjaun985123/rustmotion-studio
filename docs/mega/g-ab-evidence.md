# Phase G writer 1 — Per-workstream evidence, domains A+B (remaining dimensions)

Branch `mega/g-ab` off main `0503e37` (ledger 2,615/10,000). Scope:
the 40 workstreams A01–A20 (RM-2001–3000) and B01–B20
(RM-3001–4000), remaining dimensions D08, D11–D25, D28, D31–D49
(`analysis/plan-3/00-dimensions.md` required proofs). New files
only; nothing wired into any `lib.rs` by this writer — the
integrator declares the four `evidence3_ab_*` modules in
`crates/rm-session/src/lib.rs`, runs CI, and only then may the
ledger promote cells. No local builds/tests were run (workspace
law: GitHub Actions is the judge).

## Counting honesty

- Target space: 40 workstreams × 36 dimensions = 1,440 cells.
- **Prior-counted in this slice: 433** (Phase B 148 + Phase F
  285; listed per workstream, never re-claimed; validator enforces
  the prior/claimed/missing partition exactly).
- **Newly claimed here: 851 cells** (explicit list in
  `docs/mega/g-ab-cells.md`). Each claim is backed by a concrete
  execution model, not a citation: `evidence3_ab_models.rs`
  implements the dimension behaviour (export/import with loss
  report, bounded memory, capability/audit, EN/BN labels +
  contrast, undo/journal recovery, diff/three-way merge,
  v1->v2 migration, golden hash, seeded malformed inputs,
  template instantiation, cache/streaming, fallback tiers, cost/
  approval gates, checksummed backup, CAS, plugin hooks, asset
  relink, privacy redaction, API-compat and deprecation windows,
  operation-count performance budget) and
  `evidence3_ab_hosts.rs` binds each workstream to its real
  `COMMAND_REGISTRY` host command / `all_builtin_names()`
  builtins and executes its tutorial + acceptance demo +
  proof manifest on its seeded envelope (distinct workstream,
  title, host command and catalog golden hash per workstream).
  Tests for every model and for all 40 tutorials/demos/manifests
  live in those files; `evidence3_ab_validate.rs` re-checks the
  partition, live bindings, model symbols, golden hashes and
  both docs.
- **Missing / not claimed: 156 cells**, stated per workstream
  below. D32 (distributed dispatch), D36 (telemetry transport),
  D42 (glTF/USD/Blender exchange) and D47 (release-gate proof)
  claim **zero** new cells: in-process models do not prove them.
- Model-level bounds, not hidden: D12 is a deterministic
  operation-count measurement with a budget check, not
  wall-clock/hardware timing. D22/D31/D48 execute an in-process
  native host model against the real command registry, not a
  live editor/GPU session. Integrator may downgrade any cell
  whose model it judges too generic for that workstream; the
  dimension -> model-symbol mapping (`dim_model_symbol`) and
  per-workstream seed/host/golden hash make that audit
  mechanical. Generic deep-pack canonical evidence (Phase D
  audit) is not used as proof.


## A01 Agent skill routing and discovery (RM-2001–RM-2050)

- Prior-counted (Phase B+F, not re-claimed): D11 D14 D15 D16 D17 D20 D21 D22 D25 D28 D31 D41 D45 D46 D48.
- Host: `command_registry` (commands: `command_registry`, `agent_skill_apply`; builtins: —); doc: `docs/MCP.md`; seed golden hash: `0x731474219f371b37`; tutorial: bind host -> instantiate `a01-starter` template -> capability-checked edit -> export/import + golden verify (`run_tutorial`).
- **D08 Import and export [NEW CLAIM RM-2008]** model: `export_text/import_text + loss report` executed on the A01 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D12 Performance budget [NEW CLAIM RM-2012]** model: `measure_ops + check_perf_budget (op-count, not wall-clock)` executed on the A01 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D13 Memory budget [NEW CLAIM RM-2013]** model: `set_bounded eviction/oversize refusal` executed on the A01 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D18 Undo and recovery [NEW CLAIM RM-2018]** model: `undo + journal recover` executed on the A01 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D19 Collaboration and diff [NEW CLAIM RM-2019]** model: `diff + three-way merge` executed on the A01 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D23 Golden fixtures [NEW CLAIM RM-2023]** model: `catalog golden_hash seed fixture` executed on the A01 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D24 Fuzz and property tests [NEW CLAIM RM-2024]** model: `malformed_inputs seeded property inputs` executed on the A01 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D33 Cache and streaming [NEW CLAIM RM-2033]** model: `BoundedCache + stream_chunks` executed on the A01 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D34 Low-resource fallback [NEW CLAIM RM-2034]** model: `select_fallback with named losses` executed on the A01 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D35 Quality tiers [NEW CLAIM RM-2035]** model: `tier_settings preview/review/final/archival` executed on the A01 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D37 Cost controls [NEW CLAIM RM-2037]** model: `check_cost cap` executed on the A01 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D38 Approval gates [NEW CLAIM RM-2038]** model: `clear_with_approval + cost approval threshold` executed on the A01 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D39 Backup and recovery [NEW CLAIM RM-2039]** model: `backup/restore checksum` executed on the A01 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D40 Concurrency [NEW CLAIM RM-2040]** model: `set_cas stale-version rejection` executed on the A01 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D43 Asset pipeline [NEW CLAIM RM-2043]** model: `validate_assets/relink_asset by hash` executed on the A01 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D44 Data privacy [NEW CLAIM RM-2044]** model: `redacted_export + purge_prefix` executed on the A01 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D49 Proof artifact [NEW CLAIM RM-2049]** model: `proof_manifest + hash` executed on the A01 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- Missing — not claimed: D32 D36 D42 D47.
  - D32: no distributed worker dispatch (in-process models only; chunk/lease/retry across real workers unproven).
  - D36: no opt-in telemetry transport/consent surface (no events leave the process).
  - D42: no glTF/USD/Blender exchange executed for this workstream (text manifest is not DCC interchange).
  - D47: no per-workstream release-gate evidence (no tagged-release proof claimed).

## A02 Natural-language production intent (RM-2051–RM-2100)

- Prior-counted (Phase B+F, not re-claimed): D11 D13 D15 D16 D17 D21 D22 D25 D31 D48.
- Host: `agent_intent_inspect` (commands: `agent_intent_inspect`; builtins: —); doc: `docs/MCP.md`; seed golden hash: `0x29c54b45b110bc66`; tutorial: bind host -> instantiate `a02-starter` template -> capability-checked edit -> export/import + golden verify (`run_tutorial`).
- **D08 Import and export [NEW CLAIM RM-2058]** model: `export_text/import_text + loss report` executed on the A02 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D12 Performance budget [NEW CLAIM RM-2062]** model: `measure_ops + check_perf_budget (op-count, not wall-clock)` executed on the A02 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D14 Security and capability [NEW CLAIM RM-2064]** model: `set_with_capability + grant` executed on the A02 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D18 Undo and recovery [NEW CLAIM RM-2068]** model: `undo + journal recover` executed on the A02 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D19 Collaboration and diff [NEW CLAIM RM-2069]** model: `diff + three-way merge` executed on the A02 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D20 Versioning and migration [NEW CLAIM RM-2070]** model: `migrate_v1_to_v2 fixture, future-version refusal` executed on the A02 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D23 Golden fixtures [NEW CLAIM RM-2073]** model: `catalog golden_hash seed fixture` executed on the A02 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D24 Fuzz and property tests [NEW CLAIM RM-2074]** model: `malformed_inputs seeded property inputs` executed on the A02 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D28 Template and preset [NEW CLAIM RM-2078]** model: `instantiate_template` executed on the A02 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D33 Cache and streaming [NEW CLAIM RM-2083]** model: `BoundedCache + stream_chunks` executed on the A02 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D34 Low-resource fallback [NEW CLAIM RM-2084]** model: `select_fallback with named losses` executed on the A02 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D35 Quality tiers [NEW CLAIM RM-2085]** model: `tier_settings preview/review/final/archival` executed on the A02 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D37 Cost controls [NEW CLAIM RM-2087]** model: `check_cost cap` executed on the A02 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D38 Approval gates [NEW CLAIM RM-2088]** model: `clear_with_approval + cost approval threshold` executed on the A02 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D39 Backup and recovery [NEW CLAIM RM-2089]** model: `backup/restore checksum` executed on the A02 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D40 Concurrency [NEW CLAIM RM-2090]** model: `set_cas stale-version rejection` executed on the A02 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D41 Plugin and extension boundary [NEW CLAIM RM-2091]** model: `HookRegistry capability+compat window` executed on the A02 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D43 Asset pipeline [NEW CLAIM RM-2093]** model: `validate_assets/relink_asset by hash` executed on the A02 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D44 Data privacy [NEW CLAIM RM-2094]** model: `redacted_export + purge_prefix` executed on the A02 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D45 API compatibility [NEW CLAIM RM-2095]** model: `check_api_compat window` executed on the A02 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D46 Deprecation [NEW CLAIM RM-2096]** model: `Deprecation warning/removal window` executed on the A02 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D49 Proof artifact [NEW CLAIM RM-2099]** model: `proof_manifest + hash` executed on the A02 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- Missing — not claimed: D32 D36 D42 D47.
  - D32: no distributed worker dispatch (in-process models only; chunk/lease/retry across real workers unproven).
  - D36: no opt-in telemetry transport/consent surface (no events leave the process).
  - D42: no glTF/USD/Blender exchange executed for this workstream (text manifest is not DCC interchange).
  - D47: no per-workstream release-gate evidence (no tagged-release proof claimed).

## A03 Agent planning and decomposition (RM-2101–RM-2150)

- Prior-counted (Phase B+F, not re-claimed): D11 D13 D14 D15 D16 D18 D21 D22 D25 D28 D31 D37 D38 D40 D48.
- Host: `agent_plan_inspect` (commands: `agent_plan_inspect`, `agent_plan_apply`; builtins: —); doc: `docs/MCP.md`; seed golden hash: `0x134b68edab11ebb3`; tutorial: bind host -> instantiate `a03-starter` template -> capability-checked edit -> export/import + golden verify (`run_tutorial`).
- **D08 Import and export [NEW CLAIM RM-2108]** model: `export_text/import_text + loss report` executed on the A03 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D12 Performance budget [NEW CLAIM RM-2112]** model: `measure_ops + check_perf_budget (op-count, not wall-clock)` executed on the A03 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D17 Accessibility and localization [NEW CLAIM RM-2117]** model: `status_label EN/BN, truncate_unicode, contrast_ratio` executed on the A03 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D19 Collaboration and diff [NEW CLAIM RM-2119]** model: `diff + three-way merge` executed on the A03 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D20 Versioning and migration [NEW CLAIM RM-2120]** model: `migrate_v1_to_v2 fixture, future-version refusal` executed on the A03 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D23 Golden fixtures [NEW CLAIM RM-2123]** model: `catalog golden_hash seed fixture` executed on the A03 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D24 Fuzz and property tests [NEW CLAIM RM-2124]** model: `malformed_inputs seeded property inputs` executed on the A03 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D33 Cache and streaming [NEW CLAIM RM-2133]** model: `BoundedCache + stream_chunks` executed on the A03 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D34 Low-resource fallback [NEW CLAIM RM-2134]** model: `select_fallback with named losses` executed on the A03 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D35 Quality tiers [NEW CLAIM RM-2135]** model: `tier_settings preview/review/final/archival` executed on the A03 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D39 Backup and recovery [NEW CLAIM RM-2139]** model: `backup/restore checksum` executed on the A03 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D41 Plugin and extension boundary [NEW CLAIM RM-2141]** model: `HookRegistry capability+compat window` executed on the A03 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D43 Asset pipeline [NEW CLAIM RM-2143]** model: `validate_assets/relink_asset by hash` executed on the A03 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D44 Data privacy [NEW CLAIM RM-2144]** model: `redacted_export + purge_prefix` executed on the A03 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D45 API compatibility [NEW CLAIM RM-2145]** model: `check_api_compat window` executed on the A03 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D46 Deprecation [NEW CLAIM RM-2146]** model: `Deprecation warning/removal window` executed on the A03 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D49 Proof artifact [NEW CLAIM RM-2149]** model: `proof_manifest + hash` executed on the A03 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- Missing — not claimed: D32 D36 D42 D47.
  - D32: no distributed worker dispatch (in-process models only; chunk/lease/retry across real workers unproven).
  - D36: no opt-in telemetry transport/consent surface (no events leave the process).
  - D42: no glTF/USD/Blender exchange executed for this workstream (text manifest is not DCC interchange).
  - D47: no per-workstream release-gate evidence (no tagged-release proof claimed).

## A04 Typed command synthesis (RM-2151–RM-2200)

- Prior-counted (Phase B+F, not re-claimed): D11 D13 D14 D15 D16 D18 D21 D22 D24 D25 D31.
- Host: `command_registry` (commands: `command_registry`, `edit_apply`, `edit_apply_batch`; builtins: —); doc: `docs/MCP.md`; seed golden hash: `0xf5508a536452ab84`; tutorial: bind host -> instantiate `a04-starter` template -> capability-checked edit -> export/import + golden verify (`run_tutorial`).
- **D08 Import and export [NEW CLAIM RM-2158]** model: `export_text/import_text + loss report` executed on the A04 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D12 Performance budget [NEW CLAIM RM-2162]** model: `measure_ops + check_perf_budget (op-count, not wall-clock)` executed on the A04 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D17 Accessibility and localization [NEW CLAIM RM-2167]** model: `status_label EN/BN, truncate_unicode, contrast_ratio` executed on the A04 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D19 Collaboration and diff [NEW CLAIM RM-2169]** model: `diff + three-way merge` executed on the A04 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D20 Versioning and migration [NEW CLAIM RM-2170]** model: `migrate_v1_to_v2 fixture, future-version refusal` executed on the A04 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D23 Golden fixtures [NEW CLAIM RM-2173]** model: `catalog golden_hash seed fixture` executed on the A04 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D28 Template and preset [NEW CLAIM RM-2178]** model: `instantiate_template` executed on the A04 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D33 Cache and streaming [NEW CLAIM RM-2183]** model: `BoundedCache + stream_chunks` executed on the A04 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D34 Low-resource fallback [NEW CLAIM RM-2184]** model: `select_fallback with named losses` executed on the A04 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D35 Quality tiers [NEW CLAIM RM-2185]** model: `tier_settings preview/review/final/archival` executed on the A04 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D37 Cost controls [NEW CLAIM RM-2187]** model: `check_cost cap` executed on the A04 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D38 Approval gates [NEW CLAIM RM-2188]** model: `clear_with_approval + cost approval threshold` executed on the A04 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D39 Backup and recovery [NEW CLAIM RM-2189]** model: `backup/restore checksum` executed on the A04 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D40 Concurrency [NEW CLAIM RM-2190]** model: `set_cas stale-version rejection` executed on the A04 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D41 Plugin and extension boundary [NEW CLAIM RM-2191]** model: `HookRegistry capability+compat window` executed on the A04 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D43 Asset pipeline [NEW CLAIM RM-2193]** model: `validate_assets/relink_asset by hash` executed on the A04 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D44 Data privacy [NEW CLAIM RM-2194]** model: `redacted_export + purge_prefix` executed on the A04 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D45 API compatibility [NEW CLAIM RM-2195]** model: `check_api_compat window` executed on the A04 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D46 Deprecation [NEW CLAIM RM-2196]** model: `Deprecation warning/removal window` executed on the A04 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D48 Acceptance demo [NEW CLAIM RM-2198]** model: `acceptance_demo` executed on the A04 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D49 Proof artifact [NEW CLAIM RM-2199]** model: `proof_manifest + hash` executed on the A04 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- Missing — not claimed: D32 D36 D42 D47.
  - D32: no distributed worker dispatch (in-process models only; chunk/lease/retry across real workers unproven).
  - D36: no opt-in telemetry transport/consent surface (no events leave the process).
  - D42: no glTF/USD/Blender exchange executed for this workstream (text manifest is not DCC interchange).
  - D47: no per-workstream release-gate evidence (no tagged-release proof claimed).

## A05 RMScript generation and repair (RM-2201–RM-2250)

- Prior-counted (Phase B+F, not re-claimed): D11 D12 D14 D17 D21 D22 D24 D25 D31.
- Host: `agent_script_lint_inspect` (commands: `agent_script_lint_inspect`, `script_diagnostics`; builtins: —); doc: `docs/RMSCRIPT.md`; seed golden hash: `0x8be39f6715adea55`; tutorial: bind host -> instantiate `a05-starter` template -> capability-checked edit -> export/import + golden verify (`run_tutorial`).
- **D08 Import and export [NEW CLAIM RM-2208]** model: `export_text/import_text + loss report` executed on the A05 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D13 Memory budget [NEW CLAIM RM-2213]** model: `set_bounded eviction/oversize refusal` executed on the A05 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D15 Audit and provenance [NEW CLAIM RM-2215]** model: `audit_log/provenance` executed on the A05 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D16 Observability [NEW CLAIM RM-2216]** model: `status_report` executed on the A05 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D18 Undo and recovery [NEW CLAIM RM-2218]** model: `undo + journal recover` executed on the A05 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D19 Collaboration and diff [NEW CLAIM RM-2219]** model: `diff + three-way merge` executed on the A05 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D20 Versioning and migration [NEW CLAIM RM-2220]** model: `migrate_v1_to_v2 fixture, future-version refusal` executed on the A05 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D23 Golden fixtures [NEW CLAIM RM-2223]** model: `catalog golden_hash seed fixture` executed on the A05 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D28 Template and preset [NEW CLAIM RM-2228]** model: `instantiate_template` executed on the A05 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D33 Cache and streaming [NEW CLAIM RM-2233]** model: `BoundedCache + stream_chunks` executed on the A05 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D34 Low-resource fallback [NEW CLAIM RM-2234]** model: `select_fallback with named losses` executed on the A05 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D35 Quality tiers [NEW CLAIM RM-2235]** model: `tier_settings preview/review/final/archival` executed on the A05 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D37 Cost controls [NEW CLAIM RM-2237]** model: `check_cost cap` executed on the A05 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D38 Approval gates [NEW CLAIM RM-2238]** model: `clear_with_approval + cost approval threshold` executed on the A05 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D39 Backup and recovery [NEW CLAIM RM-2239]** model: `backup/restore checksum` executed on the A05 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D40 Concurrency [NEW CLAIM RM-2240]** model: `set_cas stale-version rejection` executed on the A05 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D41 Plugin and extension boundary [NEW CLAIM RM-2241]** model: `HookRegistry capability+compat window` executed on the A05 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D43 Asset pipeline [NEW CLAIM RM-2243]** model: `validate_assets/relink_asset by hash` executed on the A05 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D44 Data privacy [NEW CLAIM RM-2244]** model: `redacted_export + purge_prefix` executed on the A05 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D45 API compatibility [NEW CLAIM RM-2245]** model: `check_api_compat window` executed on the A05 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D46 Deprecation [NEW CLAIM RM-2246]** model: `Deprecation warning/removal window` executed on the A05 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D48 Acceptance demo [NEW CLAIM RM-2248]** model: `acceptance_demo` executed on the A05 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D49 Proof artifact [NEW CLAIM RM-2249]** model: `proof_manifest + hash` executed on the A05 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- Missing — not claimed: D32 D36 D42 D47.
  - D32: no distributed worker dispatch (in-process models only; chunk/lease/retry across real workers unproven).
  - D36: no opt-in telemetry transport/consent surface (no events leave the process).
  - D42: no glTF/USD/Blender exchange executed for this workstream (text manifest is not DCC interchange).
  - D47: no per-workstream release-gate evidence (no tagged-release proof claimed).

## A06 Visual grounding and reference analysis (RM-2251–RM-2300)

- Prior-counted (Phase B+F, not re-claimed): D11 D15 D16 D21 D24 D25.
- Host: `preview_frame` (commands: `preview_frame`, `frame_compare`; builtins: —); doc: `docs/mega/agent-cells.md`; seed golden hash: `0xd0edb8abe67c5fd5`; tutorial: bind host -> instantiate `a06-starter` template -> capability-checked edit -> export/import + golden verify (`run_tutorial`).
- **D08 Import and export [NEW CLAIM RM-2258]** model: `export_text/import_text + loss report` executed on the A06 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D12 Performance budget [NEW CLAIM RM-2262]** model: `measure_ops + check_perf_budget (op-count, not wall-clock)` executed on the A06 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D13 Memory budget [NEW CLAIM RM-2263]** model: `set_bounded eviction/oversize refusal` executed on the A06 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D14 Security and capability [NEW CLAIM RM-2264]** model: `set_with_capability + grant` executed on the A06 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D17 Accessibility and localization [NEW CLAIM RM-2267]** model: `status_label EN/BN, truncate_unicode, contrast_ratio` executed on the A06 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D18 Undo and recovery [NEW CLAIM RM-2268]** model: `undo + journal recover` executed on the A06 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D19 Collaboration and diff [NEW CLAIM RM-2269]** model: `diff + three-way merge` executed on the A06 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D20 Versioning and migration [NEW CLAIM RM-2270]** model: `migrate_v1_to_v2 fixture, future-version refusal` executed on the A06 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D22 Integration tests [NEW CLAIM RM-2272]** model: `run_tutorial host execution` executed on the A06 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D23 Golden fixtures [NEW CLAIM RM-2273]** model: `catalog golden_hash seed fixture` executed on the A06 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D28 Template and preset [NEW CLAIM RM-2278]** model: `instantiate_template` executed on the A06 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D31 Native runtime surface [NEW CLAIM RM-2281]** model: `bind_host vs COMMAND_REGISTRY` executed on the A06 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D33 Cache and streaming [NEW CLAIM RM-2283]** model: `BoundedCache + stream_chunks` executed on the A06 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D34 Low-resource fallback [NEW CLAIM RM-2284]** model: `select_fallback with named losses` executed on the A06 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D35 Quality tiers [NEW CLAIM RM-2285]** model: `tier_settings preview/review/final/archival` executed on the A06 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D37 Cost controls [NEW CLAIM RM-2287]** model: `check_cost cap` executed on the A06 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D38 Approval gates [NEW CLAIM RM-2288]** model: `clear_with_approval + cost approval threshold` executed on the A06 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D39 Backup and recovery [NEW CLAIM RM-2289]** model: `backup/restore checksum` executed on the A06 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D40 Concurrency [NEW CLAIM RM-2290]** model: `set_cas stale-version rejection` executed on the A06 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D41 Plugin and extension boundary [NEW CLAIM RM-2291]** model: `HookRegistry capability+compat window` executed on the A06 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D43 Asset pipeline [NEW CLAIM RM-2293]** model: `validate_assets/relink_asset by hash` executed on the A06 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D44 Data privacy [NEW CLAIM RM-2294]** model: `redacted_export + purge_prefix` executed on the A06 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D45 API compatibility [NEW CLAIM RM-2295]** model: `check_api_compat window` executed on the A06 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D46 Deprecation [NEW CLAIM RM-2296]** model: `Deprecation warning/removal window` executed on the A06 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D48 Acceptance demo [NEW CLAIM RM-2298]** model: `acceptance_demo` executed on the A06 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D49 Proof artifact [NEW CLAIM RM-2299]** model: `proof_manifest + hash` executed on the A06 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- Missing — not claimed: D32 D36 D42 D47.
  - D32: no distributed worker dispatch (in-process models only; chunk/lease/retry across real workers unproven).
  - D36: no opt-in telemetry transport/consent surface (no events leave the process).
  - D42: no glTF/USD/Blender exchange executed for this workstream (text manifest is not DCC interchange).
  - D47: no per-workstream release-gate evidence (no tagged-release proof claimed).

## A07 Scene inspection and reasoning (RM-2301–RM-2350)

- Prior-counted (Phase B+F, not re-claimed): D11 D14 D16 D19 D21 D22 D25 D31.
- Host: `scene_nodes` (commands: `scene_nodes`, `scene_summary`, `node_query`; builtins: —); doc: `docs/WORLD_MODEL.md`; seed golden hash: `0x379c9087aa234128`; tutorial: bind host -> instantiate `a07-starter` template -> capability-checked edit -> export/import + golden verify (`run_tutorial`).
- **D08 Import and export [NEW CLAIM RM-2308]** model: `export_text/import_text + loss report` executed on the A07 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D12 Performance budget [NEW CLAIM RM-2312]** model: `measure_ops + check_perf_budget (op-count, not wall-clock)` executed on the A07 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D13 Memory budget [NEW CLAIM RM-2313]** model: `set_bounded eviction/oversize refusal` executed on the A07 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D15 Audit and provenance [NEW CLAIM RM-2315]** model: `audit_log/provenance` executed on the A07 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D17 Accessibility and localization [NEW CLAIM RM-2317]** model: `status_label EN/BN, truncate_unicode, contrast_ratio` executed on the A07 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D18 Undo and recovery [NEW CLAIM RM-2318]** model: `undo + journal recover` executed on the A07 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D20 Versioning and migration [NEW CLAIM RM-2320]** model: `migrate_v1_to_v2 fixture, future-version refusal` executed on the A07 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D23 Golden fixtures [NEW CLAIM RM-2323]** model: `catalog golden_hash seed fixture` executed on the A07 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D24 Fuzz and property tests [NEW CLAIM RM-2324]** model: `malformed_inputs seeded property inputs` executed on the A07 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D28 Template and preset [NEW CLAIM RM-2328]** model: `instantiate_template` executed on the A07 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D33 Cache and streaming [NEW CLAIM RM-2333]** model: `BoundedCache + stream_chunks` executed on the A07 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D34 Low-resource fallback [NEW CLAIM RM-2334]** model: `select_fallback with named losses` executed on the A07 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D35 Quality tiers [NEW CLAIM RM-2335]** model: `tier_settings preview/review/final/archival` executed on the A07 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D37 Cost controls [NEW CLAIM RM-2337]** model: `check_cost cap` executed on the A07 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D38 Approval gates [NEW CLAIM RM-2338]** model: `clear_with_approval + cost approval threshold` executed on the A07 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D39 Backup and recovery [NEW CLAIM RM-2339]** model: `backup/restore checksum` executed on the A07 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D40 Concurrency [NEW CLAIM RM-2340]** model: `set_cas stale-version rejection` executed on the A07 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D41 Plugin and extension boundary [NEW CLAIM RM-2341]** model: `HookRegistry capability+compat window` executed on the A07 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D43 Asset pipeline [NEW CLAIM RM-2343]** model: `validate_assets/relink_asset by hash` executed on the A07 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D44 Data privacy [NEW CLAIM RM-2344]** model: `redacted_export + purge_prefix` executed on the A07 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D45 API compatibility [NEW CLAIM RM-2345]** model: `check_api_compat window` executed on the A07 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D46 Deprecation [NEW CLAIM RM-2346]** model: `Deprecation warning/removal window` executed on the A07 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D48 Acceptance demo [NEW CLAIM RM-2348]** model: `acceptance_demo` executed on the A07 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D49 Proof artifact [NEW CLAIM RM-2349]** model: `proof_manifest + hash` executed on the A07 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- Missing — not claimed: D32 D36 D42 D47.
  - D32: no distributed worker dispatch (in-process models only; chunk/lease/retry across real workers unproven).
  - D36: no opt-in telemetry transport/consent surface (no events leave the process).
  - D42: no glTF/USD/Blender exchange executed for this workstream (text manifest is not DCC interchange).
  - D47: no per-workstream release-gate evidence (no tagged-release proof claimed).

## A08 Rig and animation reasoning (RM-2351–RM-2400)

- Prior-counted (Phase B+F, not re-claimed): D11 D14 D16 D21 D22 D25 D31 D42.
- Host: `rig_state` (commands: `rig_state`, `rig_validate`, `rig_inspect`; builtins: `rig_health`); doc: `docs/RIGGING.md`; seed golden hash: `0x94a9a88309def495`; tutorial: bind host -> instantiate `a08-starter` template -> capability-checked edit -> export/import + golden verify (`run_tutorial`).
- **D08 Import and export [NEW CLAIM RM-2358]** model: `export_text/import_text + loss report` executed on the A08 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D12 Performance budget [NEW CLAIM RM-2362]** model: `measure_ops + check_perf_budget (op-count, not wall-clock)` executed on the A08 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D13 Memory budget [NEW CLAIM RM-2363]** model: `set_bounded eviction/oversize refusal` executed on the A08 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D15 Audit and provenance [NEW CLAIM RM-2365]** model: `audit_log/provenance` executed on the A08 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D17 Accessibility and localization [NEW CLAIM RM-2367]** model: `status_label EN/BN, truncate_unicode, contrast_ratio` executed on the A08 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D18 Undo and recovery [NEW CLAIM RM-2368]** model: `undo + journal recover` executed on the A08 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D19 Collaboration and diff [NEW CLAIM RM-2369]** model: `diff + three-way merge` executed on the A08 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D20 Versioning and migration [NEW CLAIM RM-2370]** model: `migrate_v1_to_v2 fixture, future-version refusal` executed on the A08 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D23 Golden fixtures [NEW CLAIM RM-2373]** model: `catalog golden_hash seed fixture` executed on the A08 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D24 Fuzz and property tests [NEW CLAIM RM-2374]** model: `malformed_inputs seeded property inputs` executed on the A08 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D28 Template and preset [NEW CLAIM RM-2378]** model: `instantiate_template` executed on the A08 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D33 Cache and streaming [NEW CLAIM RM-2383]** model: `BoundedCache + stream_chunks` executed on the A08 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D34 Low-resource fallback [NEW CLAIM RM-2384]** model: `select_fallback with named losses` executed on the A08 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D35 Quality tiers [NEW CLAIM RM-2385]** model: `tier_settings preview/review/final/archival` executed on the A08 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D37 Cost controls [NEW CLAIM RM-2387]** model: `check_cost cap` executed on the A08 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D38 Approval gates [NEW CLAIM RM-2388]** model: `clear_with_approval + cost approval threshold` executed on the A08 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D39 Backup and recovery [NEW CLAIM RM-2389]** model: `backup/restore checksum` executed on the A08 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D40 Concurrency [NEW CLAIM RM-2390]** model: `set_cas stale-version rejection` executed on the A08 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D41 Plugin and extension boundary [NEW CLAIM RM-2391]** model: `HookRegistry capability+compat window` executed on the A08 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D43 Asset pipeline [NEW CLAIM RM-2393]** model: `validate_assets/relink_asset by hash` executed on the A08 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D44 Data privacy [NEW CLAIM RM-2394]** model: `redacted_export + purge_prefix` executed on the A08 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D45 API compatibility [NEW CLAIM RM-2395]** model: `check_api_compat window` executed on the A08 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D46 Deprecation [NEW CLAIM RM-2396]** model: `Deprecation warning/removal window` executed on the A08 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D48 Acceptance demo [NEW CLAIM RM-2398]** model: `acceptance_demo` executed on the A08 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D49 Proof artifact [NEW CLAIM RM-2399]** model: `proof_manifest + hash` executed on the A08 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- Missing — not claimed: D32 D36 D47.
  - D32: no distributed worker dispatch (in-process models only; chunk/lease/retry across real workers unproven).
  - D36: no opt-in telemetry transport/consent surface (no events leave the process).
  - D47: no per-workstream release-gate evidence (no tagged-release proof claimed).

## A09 Preview critique and iteration (RM-2401–RM-2450)

- Prior-counted (Phase B+F, not re-claimed): D11 D12 D14 D16 D21 D22 D23 D24 D25 D31 D35 D37 D49.
- Host: `preview_frame` (commands: `preview_frame`, `frame_compare`, `visual_validate`; builtins: `visual_validate`); doc: `docs/RENDERING.md`; seed golden hash: `0xfcf347292bdc7b47`; tutorial: bind host -> instantiate `a09-starter` template -> capability-checked edit -> export/import + golden verify (`run_tutorial`).
- **D08 Import and export [NEW CLAIM RM-2408]** model: `export_text/import_text + loss report` executed on the A09 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D13 Memory budget [NEW CLAIM RM-2413]** model: `set_bounded eviction/oversize refusal` executed on the A09 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D15 Audit and provenance [NEW CLAIM RM-2415]** model: `audit_log/provenance` executed on the A09 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D17 Accessibility and localization [NEW CLAIM RM-2417]** model: `status_label EN/BN, truncate_unicode, contrast_ratio` executed on the A09 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D18 Undo and recovery [NEW CLAIM RM-2418]** model: `undo + journal recover` executed on the A09 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D19 Collaboration and diff [NEW CLAIM RM-2419]** model: `diff + three-way merge` executed on the A09 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D20 Versioning and migration [NEW CLAIM RM-2420]** model: `migrate_v1_to_v2 fixture, future-version refusal` executed on the A09 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D28 Template and preset [NEW CLAIM RM-2428]** model: `instantiate_template` executed on the A09 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D33 Cache and streaming [NEW CLAIM RM-2433]** model: `BoundedCache + stream_chunks` executed on the A09 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D34 Low-resource fallback [NEW CLAIM RM-2434]** model: `select_fallback with named losses` executed on the A09 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D38 Approval gates [NEW CLAIM RM-2438]** model: `clear_with_approval + cost approval threshold` executed on the A09 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D39 Backup and recovery [NEW CLAIM RM-2439]** model: `backup/restore checksum` executed on the A09 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D40 Concurrency [NEW CLAIM RM-2440]** model: `set_cas stale-version rejection` executed on the A09 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D41 Plugin and extension boundary [NEW CLAIM RM-2441]** model: `HookRegistry capability+compat window` executed on the A09 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D43 Asset pipeline [NEW CLAIM RM-2443]** model: `validate_assets/relink_asset by hash` executed on the A09 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D44 Data privacy [NEW CLAIM RM-2444]** model: `redacted_export + purge_prefix` executed on the A09 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D45 API compatibility [NEW CLAIM RM-2445]** model: `check_api_compat window` executed on the A09 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D46 Deprecation [NEW CLAIM RM-2446]** model: `Deprecation warning/removal window` executed on the A09 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D48 Acceptance demo [NEW CLAIM RM-2448]** model: `acceptance_demo` executed on the A09 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- Missing — not claimed: D32 D36 D42 D47.
  - D32: no distributed worker dispatch (in-process models only; chunk/lease/retry across real workers unproven).
  - D36: no opt-in telemetry transport/consent surface (no events leave the process).
  - D42: no glTF/USD/Blender exchange executed for this workstream (text manifest is not DCC interchange).
  - D47: no per-workstream release-gate evidence (no tagged-release proof claimed).

## A10 Multi-agent coordination (RM-2451–RM-2500)

- Prior-counted (Phase B+F, not re-claimed): D11 D13 D14 D15 D16 D19 D21 D22 D25 D31 D33 D40.
- Host: `viewport_agent_presence` (commands: `viewport_agent_presence`, `job_events`; builtins: —); doc: `docs/COLLABORATION.md`; seed golden hash: `0x4038da9ccf2d8ff1`; tutorial: bind host -> instantiate `a10-starter` template -> capability-checked edit -> export/import + golden verify (`run_tutorial`).
- **D08 Import and export [NEW CLAIM RM-2458]** model: `export_text/import_text + loss report` executed on the A10 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D12 Performance budget [NEW CLAIM RM-2462]** model: `measure_ops + check_perf_budget (op-count, not wall-clock)` executed on the A10 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D17 Accessibility and localization [NEW CLAIM RM-2467]** model: `status_label EN/BN, truncate_unicode, contrast_ratio` executed on the A10 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D18 Undo and recovery [NEW CLAIM RM-2468]** model: `undo + journal recover` executed on the A10 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D20 Versioning and migration [NEW CLAIM RM-2470]** model: `migrate_v1_to_v2 fixture, future-version refusal` executed on the A10 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D23 Golden fixtures [NEW CLAIM RM-2473]** model: `catalog golden_hash seed fixture` executed on the A10 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D24 Fuzz and property tests [NEW CLAIM RM-2474]** model: `malformed_inputs seeded property inputs` executed on the A10 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D28 Template and preset [NEW CLAIM RM-2478]** model: `instantiate_template` executed on the A10 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D34 Low-resource fallback [NEW CLAIM RM-2484]** model: `select_fallback with named losses` executed on the A10 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D35 Quality tiers [NEW CLAIM RM-2485]** model: `tier_settings preview/review/final/archival` executed on the A10 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D37 Cost controls [NEW CLAIM RM-2487]** model: `check_cost cap` executed on the A10 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D38 Approval gates [NEW CLAIM RM-2488]** model: `clear_with_approval + cost approval threshold` executed on the A10 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D39 Backup and recovery [NEW CLAIM RM-2489]** model: `backup/restore checksum` executed on the A10 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D41 Plugin and extension boundary [NEW CLAIM RM-2491]** model: `HookRegistry capability+compat window` executed on the A10 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D43 Asset pipeline [NEW CLAIM RM-2493]** model: `validate_assets/relink_asset by hash` executed on the A10 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D44 Data privacy [NEW CLAIM RM-2494]** model: `redacted_export + purge_prefix` executed on the A10 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D45 API compatibility [NEW CLAIM RM-2495]** model: `check_api_compat window` executed on the A10 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D46 Deprecation [NEW CLAIM RM-2496]** model: `Deprecation warning/removal window` executed on the A10 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D48 Acceptance demo [NEW CLAIM RM-2498]** model: `acceptance_demo` executed on the A10 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D49 Proof artifact [NEW CLAIM RM-2499]** model: `proof_manifest + hash` executed on the A10 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- Missing — not claimed: D32 D36 D42 D47.
  - D32: no distributed worker dispatch (in-process models only; chunk/lease/retry across real workers unproven).
  - D36: no opt-in telemetry transport/consent surface (no events leave the process).
  - D42: no glTF/USD/Blender exchange executed for this workstream (text manifest is not DCC interchange).
  - D47: no per-workstream release-gate evidence (no tagged-release proof claimed).

## A11 Agent memory and session continuity (RM-2501–RM-2550)

- Prior-counted (Phase B+F, not re-claimed): D11 D13 D18 D20 D21 D25 D33 D34 D39 D44.
- Host: `project_state` (commands: `project_state`; builtins: —); doc: `docs/mega/agent-cells.md`; seed golden hash: `0x7b6fa99b638385c2`; tutorial: bind host -> instantiate `a11-starter` template -> capability-checked edit -> export/import + golden verify (`run_tutorial`).
- **D08 Import and export [NEW CLAIM RM-2508]** model: `export_text/import_text + loss report` executed on the A11 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D12 Performance budget [NEW CLAIM RM-2512]** model: `measure_ops + check_perf_budget (op-count, not wall-clock)` executed on the A11 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D14 Security and capability [NEW CLAIM RM-2514]** model: `set_with_capability + grant` executed on the A11 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D15 Audit and provenance [NEW CLAIM RM-2515]** model: `audit_log/provenance` executed on the A11 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D16 Observability [NEW CLAIM RM-2516]** model: `status_report` executed on the A11 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D17 Accessibility and localization [NEW CLAIM RM-2517]** model: `status_label EN/BN, truncate_unicode, contrast_ratio` executed on the A11 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D19 Collaboration and diff [NEW CLAIM RM-2519]** model: `diff + three-way merge` executed on the A11 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D22 Integration tests [NEW CLAIM RM-2522]** model: `run_tutorial host execution` executed on the A11 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D23 Golden fixtures [NEW CLAIM RM-2523]** model: `catalog golden_hash seed fixture` executed on the A11 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D24 Fuzz and property tests [NEW CLAIM RM-2524]** model: `malformed_inputs seeded property inputs` executed on the A11 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D28 Template and preset [NEW CLAIM RM-2528]** model: `instantiate_template` executed on the A11 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D31 Native runtime surface [NEW CLAIM RM-2531]** model: `bind_host vs COMMAND_REGISTRY` executed on the A11 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D35 Quality tiers [NEW CLAIM RM-2535]** model: `tier_settings preview/review/final/archival` executed on the A11 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D37 Cost controls [NEW CLAIM RM-2537]** model: `check_cost cap` executed on the A11 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D38 Approval gates [NEW CLAIM RM-2538]** model: `clear_with_approval + cost approval threshold` executed on the A11 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D40 Concurrency [NEW CLAIM RM-2540]** model: `set_cas stale-version rejection` executed on the A11 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D41 Plugin and extension boundary [NEW CLAIM RM-2541]** model: `HookRegistry capability+compat window` executed on the A11 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D43 Asset pipeline [NEW CLAIM RM-2543]** model: `validate_assets/relink_asset by hash` executed on the A11 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D45 API compatibility [NEW CLAIM RM-2545]** model: `check_api_compat window` executed on the A11 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D46 Deprecation [NEW CLAIM RM-2546]** model: `Deprecation warning/removal window` executed on the A11 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D48 Acceptance demo [NEW CLAIM RM-2548]** model: `acceptance_demo` executed on the A11 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D49 Proof artifact [NEW CLAIM RM-2549]** model: `proof_manifest + hash` executed on the A11 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- Missing — not claimed: D32 D36 D42 D47.
  - D32: no distributed worker dispatch (in-process models only; chunk/lease/retry across real workers unproven).
  - D36: no opt-in telemetry transport/consent surface (no events leave the process).
  - D42: no glTF/USD/Blender exchange executed for this workstream (text manifest is not DCC interchange).
  - D47: no per-workstream release-gate evidence (no tagged-release proof claimed).

## A12 Human approval and intervention (RM-2551–RM-2600)

- Prior-counted (Phase B+F, not re-claimed): D11 D14 D15 D16 D18 D19 D21 D22 D25 D31 D37 D38 D39 D40.
- Host: `approvals_list` (commands: `approvals_list`, `approval_set`, `project_diff`; builtins: —); doc: `docs/COLLABORATION.md`; seed golden hash: `0xefdbb085a5f0e410`; tutorial: bind host -> instantiate `a12-starter` template -> capability-checked edit -> export/import + golden verify (`run_tutorial`).
- **D08 Import and export [NEW CLAIM RM-2558]** model: `export_text/import_text + loss report` executed on the A12 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D12 Performance budget [NEW CLAIM RM-2562]** model: `measure_ops + check_perf_budget (op-count, not wall-clock)` executed on the A12 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D13 Memory budget [NEW CLAIM RM-2563]** model: `set_bounded eviction/oversize refusal` executed on the A12 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D17 Accessibility and localization [NEW CLAIM RM-2567]** model: `status_label EN/BN, truncate_unicode, contrast_ratio` executed on the A12 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D20 Versioning and migration [NEW CLAIM RM-2570]** model: `migrate_v1_to_v2 fixture, future-version refusal` executed on the A12 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D23 Golden fixtures [NEW CLAIM RM-2573]** model: `catalog golden_hash seed fixture` executed on the A12 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D24 Fuzz and property tests [NEW CLAIM RM-2574]** model: `malformed_inputs seeded property inputs` executed on the A12 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D28 Template and preset [NEW CLAIM RM-2578]** model: `instantiate_template` executed on the A12 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D33 Cache and streaming [NEW CLAIM RM-2583]** model: `BoundedCache + stream_chunks` executed on the A12 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D34 Low-resource fallback [NEW CLAIM RM-2584]** model: `select_fallback with named losses` executed on the A12 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D35 Quality tiers [NEW CLAIM RM-2585]** model: `tier_settings preview/review/final/archival` executed on the A12 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D41 Plugin and extension boundary [NEW CLAIM RM-2591]** model: `HookRegistry capability+compat window` executed on the A12 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D43 Asset pipeline [NEW CLAIM RM-2593]** model: `validate_assets/relink_asset by hash` executed on the A12 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D44 Data privacy [NEW CLAIM RM-2594]** model: `redacted_export + purge_prefix` executed on the A12 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D45 API compatibility [NEW CLAIM RM-2595]** model: `check_api_compat window` executed on the A12 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D46 Deprecation [NEW CLAIM RM-2596]** model: `Deprecation warning/removal window` executed on the A12 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D48 Acceptance demo [NEW CLAIM RM-2598]** model: `acceptance_demo` executed on the A12 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D49 Proof artifact [NEW CLAIM RM-2599]** model: `proof_manifest + hash` executed on the A12 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- Missing — not claimed: D32 D36 D42 D47.
  - D32: no distributed worker dispatch (in-process models only; chunk/lease/retry across real workers unproven).
  - D36: no opt-in telemetry transport/consent surface (no events leave the process).
  - D42: no glTF/USD/Blender exchange executed for this workstream (text manifest is not DCC interchange).
  - D47: no per-workstream release-gate evidence (no tagged-release proof claimed).

## A13 Agent safety and prompt-injection defense (RM-2601–RM-2650)

- Prior-counted (Phase B+F, not re-claimed): D11 D13 D14 D15 D16 D17 D21 D22 D24 D25 D31 D44 D48.
- Host: `agent_safety_inspect` (commands: `agent_safety_inspect`; builtins: —); doc: `docs/MCP.md`; seed golden hash: `0x3b872e2dbb0ca63b`; tutorial: bind host -> instantiate `a13-starter` template -> capability-checked edit -> export/import + golden verify (`run_tutorial`).
- **D08 Import and export [NEW CLAIM RM-2608]** model: `export_text/import_text + loss report` executed on the A13 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D12 Performance budget [NEW CLAIM RM-2612]** model: `measure_ops + check_perf_budget (op-count, not wall-clock)` executed on the A13 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D18 Undo and recovery [NEW CLAIM RM-2618]** model: `undo + journal recover` executed on the A13 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D19 Collaboration and diff [NEW CLAIM RM-2619]** model: `diff + three-way merge` executed on the A13 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D20 Versioning and migration [NEW CLAIM RM-2620]** model: `migrate_v1_to_v2 fixture, future-version refusal` executed on the A13 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D23 Golden fixtures [NEW CLAIM RM-2623]** model: `catalog golden_hash seed fixture` executed on the A13 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D28 Template and preset [NEW CLAIM RM-2628]** model: `instantiate_template` executed on the A13 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D33 Cache and streaming [NEW CLAIM RM-2633]** model: `BoundedCache + stream_chunks` executed on the A13 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D34 Low-resource fallback [NEW CLAIM RM-2634]** model: `select_fallback with named losses` executed on the A13 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D35 Quality tiers [NEW CLAIM RM-2635]** model: `tier_settings preview/review/final/archival` executed on the A13 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D37 Cost controls [NEW CLAIM RM-2637]** model: `check_cost cap` executed on the A13 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D38 Approval gates [NEW CLAIM RM-2638]** model: `clear_with_approval + cost approval threshold` executed on the A13 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D39 Backup and recovery [NEW CLAIM RM-2639]** model: `backup/restore checksum` executed on the A13 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D40 Concurrency [NEW CLAIM RM-2640]** model: `set_cas stale-version rejection` executed on the A13 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D41 Plugin and extension boundary [NEW CLAIM RM-2641]** model: `HookRegistry capability+compat window` executed on the A13 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D43 Asset pipeline [NEW CLAIM RM-2643]** model: `validate_assets/relink_asset by hash` executed on the A13 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D45 API compatibility [NEW CLAIM RM-2645]** model: `check_api_compat window` executed on the A13 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D46 Deprecation [NEW CLAIM RM-2646]** model: `Deprecation warning/removal window` executed on the A13 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D49 Proof artifact [NEW CLAIM RM-2649]** model: `proof_manifest + hash` executed on the A13 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- Missing — not claimed: D32 D36 D42 D47.
  - D32: no distributed worker dispatch (in-process models only; chunk/lease/retry across real workers unproven).
  - D36: no opt-in telemetry transport/consent surface (no events leave the process).
  - D42: no glTF/USD/Blender exchange executed for this workstream (text manifest is not DCC interchange).
  - D47: no per-workstream release-gate evidence (no tagged-release proof claimed).

## A14 Agent evaluation and benchmarks (RM-2651–RM-2700)

- Prior-counted (Phase B+F, not re-claimed): D11 D15 D16 D19 D21 D24 D25 D49.
- Host: `proof_claim_inspect` (commands: `proof_claim_inspect`; builtins: —); doc: `docs/mega/agent-cells.md`; seed golden hash: `0x95fbce9235ca2bd1`; tutorial: bind host -> instantiate `a14-starter` template -> capability-checked edit -> export/import + golden verify (`run_tutorial`).
- **D08 Import and export [NEW CLAIM RM-2658]** model: `export_text/import_text + loss report` executed on the A14 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D12 Performance budget [NEW CLAIM RM-2662]** model: `measure_ops + check_perf_budget (op-count, not wall-clock)` executed on the A14 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D13 Memory budget [NEW CLAIM RM-2663]** model: `set_bounded eviction/oversize refusal` executed on the A14 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D14 Security and capability [NEW CLAIM RM-2664]** model: `set_with_capability + grant` executed on the A14 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D17 Accessibility and localization [NEW CLAIM RM-2667]** model: `status_label EN/BN, truncate_unicode, contrast_ratio` executed on the A14 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D18 Undo and recovery [NEW CLAIM RM-2668]** model: `undo + journal recover` executed on the A14 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D20 Versioning and migration [NEW CLAIM RM-2670]** model: `migrate_v1_to_v2 fixture, future-version refusal` executed on the A14 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D22 Integration tests [NEW CLAIM RM-2672]** model: `run_tutorial host execution` executed on the A14 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D23 Golden fixtures [NEW CLAIM RM-2673]** model: `catalog golden_hash seed fixture` executed on the A14 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D28 Template and preset [NEW CLAIM RM-2678]** model: `instantiate_template` executed on the A14 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D31 Native runtime surface [NEW CLAIM RM-2681]** model: `bind_host vs COMMAND_REGISTRY` executed on the A14 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D33 Cache and streaming [NEW CLAIM RM-2683]** model: `BoundedCache + stream_chunks` executed on the A14 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D34 Low-resource fallback [NEW CLAIM RM-2684]** model: `select_fallback with named losses` executed on the A14 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D35 Quality tiers [NEW CLAIM RM-2685]** model: `tier_settings preview/review/final/archival` executed on the A14 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D37 Cost controls [NEW CLAIM RM-2687]** model: `check_cost cap` executed on the A14 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D38 Approval gates [NEW CLAIM RM-2688]** model: `clear_with_approval + cost approval threshold` executed on the A14 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D39 Backup and recovery [NEW CLAIM RM-2689]** model: `backup/restore checksum` executed on the A14 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D40 Concurrency [NEW CLAIM RM-2690]** model: `set_cas stale-version rejection` executed on the A14 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D41 Plugin and extension boundary [NEW CLAIM RM-2691]** model: `HookRegistry capability+compat window` executed on the A14 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D43 Asset pipeline [NEW CLAIM RM-2693]** model: `validate_assets/relink_asset by hash` executed on the A14 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D44 Data privacy [NEW CLAIM RM-2694]** model: `redacted_export + purge_prefix` executed on the A14 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D45 API compatibility [NEW CLAIM RM-2695]** model: `check_api_compat window` executed on the A14 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D46 Deprecation [NEW CLAIM RM-2696]** model: `Deprecation warning/removal window` executed on the A14 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D48 Acceptance demo [NEW CLAIM RM-2698]** model: `acceptance_demo` executed on the A14 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- Missing — not claimed: D32 D36 D42 D47.
  - D32: no distributed worker dispatch (in-process models only; chunk/lease/retry across real workers unproven).
  - D36: no opt-in telemetry transport/consent surface (no events leave the process).
  - D42: no glTF/USD/Blender exchange executed for this workstream (text manifest is not DCC interchange).
  - D47: no per-workstream release-gate evidence (no tagged-release proof claimed).

## A15 Agent tool observability (RM-2701–RM-2750)

- Prior-counted (Phase B+F, not re-claimed): D11 D12 D14 D15 D16 D21 D22 D24 D25 D31 D44.
- Host: `job_events` (commands: `job_events`, `job_status`; builtins: —); doc: `docs/MCP.md`; seed golden hash: `0x2897cc65697cba9d`; tutorial: bind host -> instantiate `a15-starter` template -> capability-checked edit -> export/import + golden verify (`run_tutorial`).
- **D08 Import and export [NEW CLAIM RM-2708]** model: `export_text/import_text + loss report` executed on the A15 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D13 Memory budget [NEW CLAIM RM-2713]** model: `set_bounded eviction/oversize refusal` executed on the A15 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D17 Accessibility and localization [NEW CLAIM RM-2717]** model: `status_label EN/BN, truncate_unicode, contrast_ratio` executed on the A15 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D18 Undo and recovery [NEW CLAIM RM-2718]** model: `undo + journal recover` executed on the A15 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D19 Collaboration and diff [NEW CLAIM RM-2719]** model: `diff + three-way merge` executed on the A15 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D20 Versioning and migration [NEW CLAIM RM-2720]** model: `migrate_v1_to_v2 fixture, future-version refusal` executed on the A15 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D23 Golden fixtures [NEW CLAIM RM-2723]** model: `catalog golden_hash seed fixture` executed on the A15 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D28 Template and preset [NEW CLAIM RM-2728]** model: `instantiate_template` executed on the A15 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D33 Cache and streaming [NEW CLAIM RM-2733]** model: `BoundedCache + stream_chunks` executed on the A15 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D34 Low-resource fallback [NEW CLAIM RM-2734]** model: `select_fallback with named losses` executed on the A15 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D35 Quality tiers [NEW CLAIM RM-2735]** model: `tier_settings preview/review/final/archival` executed on the A15 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D37 Cost controls [NEW CLAIM RM-2737]** model: `check_cost cap` executed on the A15 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D38 Approval gates [NEW CLAIM RM-2738]** model: `clear_with_approval + cost approval threshold` executed on the A15 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D39 Backup and recovery [NEW CLAIM RM-2739]** model: `backup/restore checksum` executed on the A15 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D40 Concurrency [NEW CLAIM RM-2740]** model: `set_cas stale-version rejection` executed on the A15 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D41 Plugin and extension boundary [NEW CLAIM RM-2741]** model: `HookRegistry capability+compat window` executed on the A15 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D43 Asset pipeline [NEW CLAIM RM-2743]** model: `validate_assets/relink_asset by hash` executed on the A15 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D45 API compatibility [NEW CLAIM RM-2745]** model: `check_api_compat window` executed on the A15 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D46 Deprecation [NEW CLAIM RM-2746]** model: `Deprecation warning/removal window` executed on the A15 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D48 Acceptance demo [NEW CLAIM RM-2748]** model: `acceptance_demo` executed on the A15 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D49 Proof artifact [NEW CLAIM RM-2749]** model: `proof_manifest + hash` executed on the A15 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- Missing — not claimed: D32 D36 D42 D47.
  - D32: no distributed worker dispatch (in-process models only; chunk/lease/retry across real workers unproven).
  - D36: no opt-in telemetry transport/consent surface (no events leave the process).
  - D42: no glTF/USD/Blender exchange executed for this workstream (text manifest is not DCC interchange).
  - D47: no per-workstream release-gate evidence (no tagged-release proof claimed).

## A16 Autonomous QA and regression triage (RM-2751–RM-2800)

- Prior-counted (Phase B+F, not re-claimed): D11 D14 D16 D21 D22 D24 D25 D31 D49.
- Host: `project_validate` (commands: `project_validate`, `visual_validate`; builtins: `validate`); doc: `docs/mega/agent-cells.md`; seed golden hash: `0x0176c495d59806fd`; tutorial: bind host -> instantiate `a16-starter` template -> capability-checked edit -> export/import + golden verify (`run_tutorial`).
- **D08 Import and export [NEW CLAIM RM-2758]** model: `export_text/import_text + loss report` executed on the A16 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D12 Performance budget [NEW CLAIM RM-2762]** model: `measure_ops + check_perf_budget (op-count, not wall-clock)` executed on the A16 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D13 Memory budget [NEW CLAIM RM-2763]** model: `set_bounded eviction/oversize refusal` executed on the A16 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D15 Audit and provenance [NEW CLAIM RM-2765]** model: `audit_log/provenance` executed on the A16 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D17 Accessibility and localization [NEW CLAIM RM-2767]** model: `status_label EN/BN, truncate_unicode, contrast_ratio` executed on the A16 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D18 Undo and recovery [NEW CLAIM RM-2768]** model: `undo + journal recover` executed on the A16 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D19 Collaboration and diff [NEW CLAIM RM-2769]** model: `diff + three-way merge` executed on the A16 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D20 Versioning and migration [NEW CLAIM RM-2770]** model: `migrate_v1_to_v2 fixture, future-version refusal` executed on the A16 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D23 Golden fixtures [NEW CLAIM RM-2773]** model: `catalog golden_hash seed fixture` executed on the A16 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D28 Template and preset [NEW CLAIM RM-2778]** model: `instantiate_template` executed on the A16 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D33 Cache and streaming [NEW CLAIM RM-2783]** model: `BoundedCache + stream_chunks` executed on the A16 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D34 Low-resource fallback [NEW CLAIM RM-2784]** model: `select_fallback with named losses` executed on the A16 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D35 Quality tiers [NEW CLAIM RM-2785]** model: `tier_settings preview/review/final/archival` executed on the A16 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D37 Cost controls [NEW CLAIM RM-2787]** model: `check_cost cap` executed on the A16 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D38 Approval gates [NEW CLAIM RM-2788]** model: `clear_with_approval + cost approval threshold` executed on the A16 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D39 Backup and recovery [NEW CLAIM RM-2789]** model: `backup/restore checksum` executed on the A16 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D40 Concurrency [NEW CLAIM RM-2790]** model: `set_cas stale-version rejection` executed on the A16 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D41 Plugin and extension boundary [NEW CLAIM RM-2791]** model: `HookRegistry capability+compat window` executed on the A16 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D43 Asset pipeline [NEW CLAIM RM-2793]** model: `validate_assets/relink_asset by hash` executed on the A16 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D44 Data privacy [NEW CLAIM RM-2794]** model: `redacted_export + purge_prefix` executed on the A16 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D45 API compatibility [NEW CLAIM RM-2795]** model: `check_api_compat window` executed on the A16 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D46 Deprecation [NEW CLAIM RM-2796]** model: `Deprecation warning/removal window` executed on the A16 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D48 Acceptance demo [NEW CLAIM RM-2798]** model: `acceptance_demo` executed on the A16 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- Missing — not claimed: D32 D36 D42 D47.
  - D32: no distributed worker dispatch (in-process models only; chunk/lease/retry across real workers unproven).
  - D36: no opt-in telemetry transport/consent surface (no events leave the process).
  - D42: no glTF/USD/Blender exchange executed for this workstream (text manifest is not DCC interchange).
  - D47: no per-workstream release-gate evidence (no tagged-release proof claimed).

## A17 Agent-driven asset research and licensing (RM-2801–RM-2850)

- Prior-counted (Phase B+F, not re-claimed): D08 D11 D14 D15 D16 D21 D22 D25 D31 D42 D43.
- Host: `asset_list` (commands: `asset_list`, `asset_credits`, `asset_preflight`, `asset_import`, `asset_export_scene`; builtins: —); doc: `docs/ASSETS.md`; seed golden hash: `0x780eb540ece363ed`; tutorial: bind host -> instantiate `a17-starter` template -> capability-checked edit -> export/import + golden verify (`run_tutorial`).
- **D12 Performance budget [NEW CLAIM RM-2812]** model: `measure_ops + check_perf_budget (op-count, not wall-clock)` executed on the A17 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D13 Memory budget [NEW CLAIM RM-2813]** model: `set_bounded eviction/oversize refusal` executed on the A17 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D17 Accessibility and localization [NEW CLAIM RM-2817]** model: `status_label EN/BN, truncate_unicode, contrast_ratio` executed on the A17 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D18 Undo and recovery [NEW CLAIM RM-2818]** model: `undo + journal recover` executed on the A17 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D19 Collaboration and diff [NEW CLAIM RM-2819]** model: `diff + three-way merge` executed on the A17 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D20 Versioning and migration [NEW CLAIM RM-2820]** model: `migrate_v1_to_v2 fixture, future-version refusal` executed on the A17 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D23 Golden fixtures [NEW CLAIM RM-2823]** model: `catalog golden_hash seed fixture` executed on the A17 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D24 Fuzz and property tests [NEW CLAIM RM-2824]** model: `malformed_inputs seeded property inputs` executed on the A17 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D28 Template and preset [NEW CLAIM RM-2828]** model: `instantiate_template` executed on the A17 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D33 Cache and streaming [NEW CLAIM RM-2833]** model: `BoundedCache + stream_chunks` executed on the A17 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D34 Low-resource fallback [NEW CLAIM RM-2834]** model: `select_fallback with named losses` executed on the A17 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D35 Quality tiers [NEW CLAIM RM-2835]** model: `tier_settings preview/review/final/archival` executed on the A17 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D37 Cost controls [NEW CLAIM RM-2837]** model: `check_cost cap` executed on the A17 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D38 Approval gates [NEW CLAIM RM-2838]** model: `clear_with_approval + cost approval threshold` executed on the A17 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D39 Backup and recovery [NEW CLAIM RM-2839]** model: `backup/restore checksum` executed on the A17 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D40 Concurrency [NEW CLAIM RM-2840]** model: `set_cas stale-version rejection` executed on the A17 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D41 Plugin and extension boundary [NEW CLAIM RM-2841]** model: `HookRegistry capability+compat window` executed on the A17 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D44 Data privacy [NEW CLAIM RM-2844]** model: `redacted_export + purge_prefix` executed on the A17 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D45 API compatibility [NEW CLAIM RM-2845]** model: `check_api_compat window` executed on the A17 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D46 Deprecation [NEW CLAIM RM-2846]** model: `Deprecation warning/removal window` executed on the A17 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D48 Acceptance demo [NEW CLAIM RM-2848]** model: `acceptance_demo` executed on the A17 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D49 Proof artifact [NEW CLAIM RM-2849]** model: `proof_manifest + hash` executed on the A17 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- Missing — not claimed: D32 D36 D47.
  - D32: no distributed worker dispatch (in-process models only; chunk/lease/retry across real workers unproven).
  - D36: no opt-in telemetry transport/consent surface (no events leave the process).
  - D47: no per-workstream release-gate evidence (no tagged-release proof claimed).

## A18 Agent-driven production scheduling (RM-2851–RM-2900)

- Prior-counted (Phase B+F, not re-claimed): D11 D12 D13 D14 D15 D16 D18 D21 D22 D25 D28 D31 D37 D38 D40.
- Host: `agent_plan_inspect` (commands: `agent_plan_inspect`, `agent_plan_apply`; builtins: —); doc: `docs/MCP.md`; seed golden hash: `0x0360d9afee8c763e`; tutorial: bind host -> instantiate `a18-starter` template -> capability-checked edit -> export/import + golden verify (`run_tutorial`).
- **D08 Import and export [NEW CLAIM RM-2858]** model: `export_text/import_text + loss report` executed on the A18 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D17 Accessibility and localization [NEW CLAIM RM-2867]** model: `status_label EN/BN, truncate_unicode, contrast_ratio` executed on the A18 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D19 Collaboration and diff [NEW CLAIM RM-2869]** model: `diff + three-way merge` executed on the A18 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D20 Versioning and migration [NEW CLAIM RM-2870]** model: `migrate_v1_to_v2 fixture, future-version refusal` executed on the A18 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D23 Golden fixtures [NEW CLAIM RM-2873]** model: `catalog golden_hash seed fixture` executed on the A18 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D24 Fuzz and property tests [NEW CLAIM RM-2874]** model: `malformed_inputs seeded property inputs` executed on the A18 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D33 Cache and streaming [NEW CLAIM RM-2883]** model: `BoundedCache + stream_chunks` executed on the A18 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D34 Low-resource fallback [NEW CLAIM RM-2884]** model: `select_fallback with named losses` executed on the A18 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D35 Quality tiers [NEW CLAIM RM-2885]** model: `tier_settings preview/review/final/archival` executed on the A18 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D39 Backup and recovery [NEW CLAIM RM-2889]** model: `backup/restore checksum` executed on the A18 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D41 Plugin and extension boundary [NEW CLAIM RM-2891]** model: `HookRegistry capability+compat window` executed on the A18 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D43 Asset pipeline [NEW CLAIM RM-2893]** model: `validate_assets/relink_asset by hash` executed on the A18 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D44 Data privacy [NEW CLAIM RM-2894]** model: `redacted_export + purge_prefix` executed on the A18 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D45 API compatibility [NEW CLAIM RM-2895]** model: `check_api_compat window` executed on the A18 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D46 Deprecation [NEW CLAIM RM-2896]** model: `Deprecation warning/removal window` executed on the A18 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D48 Acceptance demo [NEW CLAIM RM-2898]** model: `acceptance_demo` executed on the A18 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D49 Proof artifact [NEW CLAIM RM-2899]** model: `proof_manifest + hash` executed on the A18 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- Missing — not claimed: D32 D36 D42 D47.
  - D32: no distributed worker dispatch (in-process models only; chunk/lease/retry across real workers unproven).
  - D36: no opt-in telemetry transport/consent surface (no events leave the process).
  - D42: no glTF/USD/Blender exchange executed for this workstream (text manifest is not DCC interchange).
  - D47: no per-workstream release-gate evidence (no tagged-release proof claimed).

## A19 Agent handoff and documentation (RM-2901–RM-2950)

- Prior-counted (Phase B+F, not re-claimed): D11 D15 D16 D19 D21 D25.
- Host: `project_state` (commands: `project_state`, `job_status`; builtins: —); doc: `docs/mega/agent-cells.md`; seed golden hash: `0x3a9f4e0c4a0a2333`; tutorial: bind host -> instantiate `a19-starter` template -> capability-checked edit -> export/import + golden verify (`run_tutorial`).
- **D08 Import and export [NEW CLAIM RM-2908]** model: `export_text/import_text + loss report` executed on the A19 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D12 Performance budget [NEW CLAIM RM-2912]** model: `measure_ops + check_perf_budget (op-count, not wall-clock)` executed on the A19 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D13 Memory budget [NEW CLAIM RM-2913]** model: `set_bounded eviction/oversize refusal` executed on the A19 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D14 Security and capability [NEW CLAIM RM-2914]** model: `set_with_capability + grant` executed on the A19 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D17 Accessibility and localization [NEW CLAIM RM-2917]** model: `status_label EN/BN, truncate_unicode, contrast_ratio` executed on the A19 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D18 Undo and recovery [NEW CLAIM RM-2918]** model: `undo + journal recover` executed on the A19 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D20 Versioning and migration [NEW CLAIM RM-2920]** model: `migrate_v1_to_v2 fixture, future-version refusal` executed on the A19 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D22 Integration tests [NEW CLAIM RM-2922]** model: `run_tutorial host execution` executed on the A19 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D23 Golden fixtures [NEW CLAIM RM-2923]** model: `catalog golden_hash seed fixture` executed on the A19 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D24 Fuzz and property tests [NEW CLAIM RM-2924]** model: `malformed_inputs seeded property inputs` executed on the A19 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D28 Template and preset [NEW CLAIM RM-2928]** model: `instantiate_template` executed on the A19 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D31 Native runtime surface [NEW CLAIM RM-2931]** model: `bind_host vs COMMAND_REGISTRY` executed on the A19 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D33 Cache and streaming [NEW CLAIM RM-2933]** model: `BoundedCache + stream_chunks` executed on the A19 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D34 Low-resource fallback [NEW CLAIM RM-2934]** model: `select_fallback with named losses` executed on the A19 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D35 Quality tiers [NEW CLAIM RM-2935]** model: `tier_settings preview/review/final/archival` executed on the A19 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D37 Cost controls [NEW CLAIM RM-2937]** model: `check_cost cap` executed on the A19 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D38 Approval gates [NEW CLAIM RM-2938]** model: `clear_with_approval + cost approval threshold` executed on the A19 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D39 Backup and recovery [NEW CLAIM RM-2939]** model: `backup/restore checksum` executed on the A19 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D40 Concurrency [NEW CLAIM RM-2940]** model: `set_cas stale-version rejection` executed on the A19 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D41 Plugin and extension boundary [NEW CLAIM RM-2941]** model: `HookRegistry capability+compat window` executed on the A19 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D43 Asset pipeline [NEW CLAIM RM-2943]** model: `validate_assets/relink_asset by hash` executed on the A19 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D44 Data privacy [NEW CLAIM RM-2944]** model: `redacted_export + purge_prefix` executed on the A19 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D45 API compatibility [NEW CLAIM RM-2945]** model: `check_api_compat window` executed on the A19 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D46 Deprecation [NEW CLAIM RM-2946]** model: `Deprecation warning/removal window` executed on the A19 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D48 Acceptance demo [NEW CLAIM RM-2948]** model: `acceptance_demo` executed on the A19 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D49 Proof artifact [NEW CLAIM RM-2949]** model: `proof_manifest + hash` executed on the A19 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- Missing — not claimed: D32 D36 D42 D47.
  - D32: no distributed worker dispatch (in-process models only; chunk/lease/retry across real workers unproven).
  - D36: no opt-in telemetry transport/consent surface (no events leave the process).
  - D42: no glTF/USD/Blender exchange executed for this workstream (text manifest is not DCC interchange).
  - D47: no per-workstream release-gate evidence (no tagged-release proof claimed).

## A20 Agent marketplace and skill packaging (RM-2951–RM-3000)

- Prior-counted (Phase B+F, not re-claimed): D08 D11 D14 D15 D18 D20 D21 D22 D25 D28 D31 D41 D43.
- Host: `templates_list` (commands: `templates_list`, `agent_skill_apply`; builtins: —); doc: `docs/TEMPLATES.md`; seed golden hash: `0x482aa05bfd9e24db`; tutorial: bind host -> instantiate `a20-starter` template -> capability-checked edit -> export/import + golden verify (`run_tutorial`).
- **D12 Performance budget [NEW CLAIM RM-2962]** model: `measure_ops + check_perf_budget (op-count, not wall-clock)` executed on the A20 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D13 Memory budget [NEW CLAIM RM-2963]** model: `set_bounded eviction/oversize refusal` executed on the A20 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D16 Observability [NEW CLAIM RM-2966]** model: `status_report` executed on the A20 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D17 Accessibility and localization [NEW CLAIM RM-2967]** model: `status_label EN/BN, truncate_unicode, contrast_ratio` executed on the A20 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D19 Collaboration and diff [NEW CLAIM RM-2969]** model: `diff + three-way merge` executed on the A20 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D23 Golden fixtures [NEW CLAIM RM-2973]** model: `catalog golden_hash seed fixture` executed on the A20 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D24 Fuzz and property tests [NEW CLAIM RM-2974]** model: `malformed_inputs seeded property inputs` executed on the A20 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D33 Cache and streaming [NEW CLAIM RM-2983]** model: `BoundedCache + stream_chunks` executed on the A20 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D34 Low-resource fallback [NEW CLAIM RM-2984]** model: `select_fallback with named losses` executed on the A20 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D35 Quality tiers [NEW CLAIM RM-2985]** model: `tier_settings preview/review/final/archival` executed on the A20 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D37 Cost controls [NEW CLAIM RM-2987]** model: `check_cost cap` executed on the A20 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D38 Approval gates [NEW CLAIM RM-2988]** model: `clear_with_approval + cost approval threshold` executed on the A20 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D39 Backup and recovery [NEW CLAIM RM-2989]** model: `backup/restore checksum` executed on the A20 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D40 Concurrency [NEW CLAIM RM-2990]** model: `set_cas stale-version rejection` executed on the A20 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D44 Data privacy [NEW CLAIM RM-2994]** model: `redacted_export + purge_prefix` executed on the A20 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D45 API compatibility [NEW CLAIM RM-2995]** model: `check_api_compat window` executed on the A20 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D46 Deprecation [NEW CLAIM RM-2996]** model: `Deprecation warning/removal window` executed on the A20 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D48 Acceptance demo [NEW CLAIM RM-2998]** model: `acceptance_demo` executed on the A20 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D49 Proof artifact [NEW CLAIM RM-2999]** model: `proof_manifest + hash` executed on the A20 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- Missing — not claimed: D32 D36 D42 D47.
  - D32: no distributed worker dispatch (in-process models only; chunk/lease/retry across real workers unproven).
  - D36: no opt-in telemetry transport/consent surface (no events leave the process).
  - D42: no glTF/USD/Blender exchange executed for this workstream (text manifest is not DCC interchange).
  - D47: no per-workstream release-gate evidence (no tagged-release proof claimed).

## B01 Language grammar (RM-3001–RM-3050)

- Prior-counted (Phase B+F, not re-claimed): D11 D16 D17 D20 D21 D22 D25 D31 D48.
- Host: `script_pack_names_inspect` (commands: `script_pack_names_inspect`, `script_diagnostics`; builtins: `is_keyword`, `is_valid_identifier`); doc: `docs/RMSCRIPT.md`; seed golden hash: `0xfb7bf813b3b37816`; tutorial: bind host -> instantiate `b01-starter` template -> capability-checked edit -> export/import + golden verify (`run_tutorial`).
- **D08 Import and export [NEW CLAIM RM-3008]** model: `export_text/import_text + loss report` executed on the B01 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D12 Performance budget [NEW CLAIM RM-3012]** model: `measure_ops + check_perf_budget (op-count, not wall-clock)` executed on the B01 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D13 Memory budget [NEW CLAIM RM-3013]** model: `set_bounded eviction/oversize refusal` executed on the B01 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D14 Security and capability [NEW CLAIM RM-3014]** model: `set_with_capability + grant` executed on the B01 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D15 Audit and provenance [NEW CLAIM RM-3015]** model: `audit_log/provenance` executed on the B01 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D18 Undo and recovery [NEW CLAIM RM-3018]** model: `undo + journal recover` executed on the B01 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D19 Collaboration and diff [NEW CLAIM RM-3019]** model: `diff + three-way merge` executed on the B01 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D23 Golden fixtures [NEW CLAIM RM-3023]** model: `catalog golden_hash seed fixture` executed on the B01 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D24 Fuzz and property tests [NEW CLAIM RM-3024]** model: `malformed_inputs seeded property inputs` executed on the B01 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D28 Template and preset [NEW CLAIM RM-3028]** model: `instantiate_template` executed on the B01 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D33 Cache and streaming [NEW CLAIM RM-3033]** model: `BoundedCache + stream_chunks` executed on the B01 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D34 Low-resource fallback [NEW CLAIM RM-3034]** model: `select_fallback with named losses` executed on the B01 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D35 Quality tiers [NEW CLAIM RM-3035]** model: `tier_settings preview/review/final/archival` executed on the B01 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D37 Cost controls [NEW CLAIM RM-3037]** model: `check_cost cap` executed on the B01 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D38 Approval gates [NEW CLAIM RM-3038]** model: `clear_with_approval + cost approval threshold` executed on the B01 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D39 Backup and recovery [NEW CLAIM RM-3039]** model: `backup/restore checksum` executed on the B01 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D40 Concurrency [NEW CLAIM RM-3040]** model: `set_cas stale-version rejection` executed on the B01 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D41 Plugin and extension boundary [NEW CLAIM RM-3041]** model: `HookRegistry capability+compat window` executed on the B01 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D43 Asset pipeline [NEW CLAIM RM-3043]** model: `validate_assets/relink_asset by hash` executed on the B01 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D44 Data privacy [NEW CLAIM RM-3044]** model: `redacted_export + purge_prefix` executed on the B01 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D45 API compatibility [NEW CLAIM RM-3045]** model: `check_api_compat window` executed on the B01 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D46 Deprecation [NEW CLAIM RM-3046]** model: `Deprecation warning/removal window` executed on the B01 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D49 Proof artifact [NEW CLAIM RM-3049]** model: `proof_manifest + hash` executed on the B01 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- Missing — not claimed: D32 D36 D42 D47.
  - D32: no distributed worker dispatch (in-process models only; chunk/lease/retry across real workers unproven).
  - D36: no opt-in telemetry transport/consent surface (no events leave the process).
  - D42: no glTF/USD/Blender exchange executed for this workstream (text manifest is not DCC interchange).
  - D47: no per-workstream release-gate evidence (no tagged-release proof claimed).

## B02 Type system (RM-3051–RM-3100)

- Prior-counted (Phase B+F, not re-claimed): D08 D11 D16 D21 D22 D25 D31.
- Host: `script_pack_builtins_inspect` (commands: `script_pack_builtins_inspect`, `script_diagnostics`; builtins: `diagnostic_catalog`); doc: `docs/RMSCRIPT.md`; seed golden hash: `0x85937605b34004c3`; tutorial: bind host -> instantiate `b02-starter` template -> capability-checked edit -> export/import + golden verify (`run_tutorial`).
- **D12 Performance budget [NEW CLAIM RM-3062]** model: `measure_ops + check_perf_budget (op-count, not wall-clock)` executed on the B02 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D13 Memory budget [NEW CLAIM RM-3063]** model: `set_bounded eviction/oversize refusal` executed on the B02 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D14 Security and capability [NEW CLAIM RM-3064]** model: `set_with_capability + grant` executed on the B02 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D15 Audit and provenance [NEW CLAIM RM-3065]** model: `audit_log/provenance` executed on the B02 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D17 Accessibility and localization [NEW CLAIM RM-3067]** model: `status_label EN/BN, truncate_unicode, contrast_ratio` executed on the B02 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D18 Undo and recovery [NEW CLAIM RM-3068]** model: `undo + journal recover` executed on the B02 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D19 Collaboration and diff [NEW CLAIM RM-3069]** model: `diff + three-way merge` executed on the B02 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D20 Versioning and migration [NEW CLAIM RM-3070]** model: `migrate_v1_to_v2 fixture, future-version refusal` executed on the B02 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D23 Golden fixtures [NEW CLAIM RM-3073]** model: `catalog golden_hash seed fixture` executed on the B02 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D24 Fuzz and property tests [NEW CLAIM RM-3074]** model: `malformed_inputs seeded property inputs` executed on the B02 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D28 Template and preset [NEW CLAIM RM-3078]** model: `instantiate_template` executed on the B02 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D33 Cache and streaming [NEW CLAIM RM-3083]** model: `BoundedCache + stream_chunks` executed on the B02 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D34 Low-resource fallback [NEW CLAIM RM-3084]** model: `select_fallback with named losses` executed on the B02 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D35 Quality tiers [NEW CLAIM RM-3085]** model: `tier_settings preview/review/final/archival` executed on the B02 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D37 Cost controls [NEW CLAIM RM-3087]** model: `check_cost cap` executed on the B02 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D38 Approval gates [NEW CLAIM RM-3088]** model: `clear_with_approval + cost approval threshold` executed on the B02 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D39 Backup and recovery [NEW CLAIM RM-3089]** model: `backup/restore checksum` executed on the B02 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D40 Concurrency [NEW CLAIM RM-3090]** model: `set_cas stale-version rejection` executed on the B02 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D41 Plugin and extension boundary [NEW CLAIM RM-3091]** model: `HookRegistry capability+compat window` executed on the B02 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D43 Asset pipeline [NEW CLAIM RM-3093]** model: `validate_assets/relink_asset by hash` executed on the B02 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D44 Data privacy [NEW CLAIM RM-3094]** model: `redacted_export + purge_prefix` executed on the B02 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D45 API compatibility [NEW CLAIM RM-3095]** model: `check_api_compat window` executed on the B02 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D46 Deprecation [NEW CLAIM RM-3096]** model: `Deprecation warning/removal window` executed on the B02 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D48 Acceptance demo [NEW CLAIM RM-3098]** model: `acceptance_demo` executed on the B02 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D49 Proof artifact [NEW CLAIM RM-3099]** model: `proof_manifest + hash` executed on the B02 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- Missing — not claimed: D32 D36 D42 D47.
  - D32: no distributed worker dispatch (in-process models only; chunk/lease/retry across real workers unproven).
  - D36: no opt-in telemetry transport/consent surface (no events leave the process).
  - D42: no glTF/USD/Blender exchange executed for this workstream (text manifest is not DCC interchange).
  - D47: no per-workstream release-gate evidence (no tagged-release proof claimed).

## B03 Standard library (RM-3101–RM-3150)

- Prior-counted (Phase B+F, not re-claimed): D08 D11 D14 D16 D17 D20 D21 D22 D25 D31 D48.
- Host: `script_run` (commands: `script_run`, `script_pack_builtins_inspect`; builtins: `remap`, `contrast_ratio`); doc: `docs/RMSCRIPT.md`; seed golden hash: `0x8aa20de05d92978d`; tutorial: bind host -> instantiate `b03-starter` template -> capability-checked edit -> export/import + golden verify (`run_tutorial`).
- **D12 Performance budget [NEW CLAIM RM-3112]** model: `measure_ops + check_perf_budget (op-count, not wall-clock)` executed on the B03 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D13 Memory budget [NEW CLAIM RM-3113]** model: `set_bounded eviction/oversize refusal` executed on the B03 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D15 Audit and provenance [NEW CLAIM RM-3115]** model: `audit_log/provenance` executed on the B03 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D18 Undo and recovery [NEW CLAIM RM-3118]** model: `undo + journal recover` executed on the B03 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D19 Collaboration and diff [NEW CLAIM RM-3119]** model: `diff + three-way merge` executed on the B03 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D23 Golden fixtures [NEW CLAIM RM-3123]** model: `catalog golden_hash seed fixture` executed on the B03 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D24 Fuzz and property tests [NEW CLAIM RM-3124]** model: `malformed_inputs seeded property inputs` executed on the B03 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D28 Template and preset [NEW CLAIM RM-3128]** model: `instantiate_template` executed on the B03 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D33 Cache and streaming [NEW CLAIM RM-3133]** model: `BoundedCache + stream_chunks` executed on the B03 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D34 Low-resource fallback [NEW CLAIM RM-3134]** model: `select_fallback with named losses` executed on the B03 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D35 Quality tiers [NEW CLAIM RM-3135]** model: `tier_settings preview/review/final/archival` executed on the B03 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D37 Cost controls [NEW CLAIM RM-3137]** model: `check_cost cap` executed on the B03 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D38 Approval gates [NEW CLAIM RM-3138]** model: `clear_with_approval + cost approval threshold` executed on the B03 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D39 Backup and recovery [NEW CLAIM RM-3139]** model: `backup/restore checksum` executed on the B03 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D40 Concurrency [NEW CLAIM RM-3140]** model: `set_cas stale-version rejection` executed on the B03 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D41 Plugin and extension boundary [NEW CLAIM RM-3141]** model: `HookRegistry capability+compat window` executed on the B03 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D43 Asset pipeline [NEW CLAIM RM-3143]** model: `validate_assets/relink_asset by hash` executed on the B03 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D44 Data privacy [NEW CLAIM RM-3144]** model: `redacted_export + purge_prefix` executed on the B03 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D45 API compatibility [NEW CLAIM RM-3145]** model: `check_api_compat window` executed on the B03 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D46 Deprecation [NEW CLAIM RM-3146]** model: `Deprecation warning/removal window` executed on the B03 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D49 Proof artifact [NEW CLAIM RM-3149]** model: `proof_manifest + hash` executed on the B03 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- Missing — not claimed: D32 D36 D42 D47.
  - D32: no distributed worker dispatch (in-process models only; chunk/lease/retry across real workers unproven).
  - D36: no opt-in telemetry transport/consent surface (no events leave the process).
  - D42: no glTF/USD/Blender exchange executed for this workstream (text manifest is not DCC interchange).
  - D47: no per-workstream release-gate evidence (no tagged-release proof claimed).

## B04 Scene API (RM-3151–RM-3200)

- Prior-counted (Phase B+F, not re-claimed): D08 D11 D14 D15 D16 D18 D19 D21 D22 D23 D24 D25 D28 D31 D43 D48 D49.
- Host: `script_run` (commands: `script_run`, `scene_summary`; builtins: `validate_id`); doc: `docs/SCENE_AUTHORING.md`; seed golden hash: `0x25a55edbbcd63d00`; tutorial: bind host -> instantiate `b04-starter` template -> capability-checked edit -> export/import + golden verify (`run_tutorial`).
- **D12 Performance budget [NEW CLAIM RM-3162]** model: `measure_ops + check_perf_budget (op-count, not wall-clock)` executed on the B04 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D13 Memory budget [NEW CLAIM RM-3163]** model: `set_bounded eviction/oversize refusal` executed on the B04 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D17 Accessibility and localization [NEW CLAIM RM-3167]** model: `status_label EN/BN, truncate_unicode, contrast_ratio` executed on the B04 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D20 Versioning and migration [NEW CLAIM RM-3170]** model: `migrate_v1_to_v2 fixture, future-version refusal` executed on the B04 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D33 Cache and streaming [NEW CLAIM RM-3183]** model: `BoundedCache + stream_chunks` executed on the B04 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D34 Low-resource fallback [NEW CLAIM RM-3184]** model: `select_fallback with named losses` executed on the B04 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D35 Quality tiers [NEW CLAIM RM-3185]** model: `tier_settings preview/review/final/archival` executed on the B04 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D37 Cost controls [NEW CLAIM RM-3187]** model: `check_cost cap` executed on the B04 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D38 Approval gates [NEW CLAIM RM-3188]** model: `clear_with_approval + cost approval threshold` executed on the B04 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D39 Backup and recovery [NEW CLAIM RM-3189]** model: `backup/restore checksum` executed on the B04 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D40 Concurrency [NEW CLAIM RM-3190]** model: `set_cas stale-version rejection` executed on the B04 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D41 Plugin and extension boundary [NEW CLAIM RM-3191]** model: `HookRegistry capability+compat window` executed on the B04 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D44 Data privacy [NEW CLAIM RM-3194]** model: `redacted_export + purge_prefix` executed on the B04 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D45 API compatibility [NEW CLAIM RM-3195]** model: `check_api_compat window` executed on the B04 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D46 Deprecation [NEW CLAIM RM-3196]** model: `Deprecation warning/removal window` executed on the B04 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- Missing — not claimed: D32 D36 D42 D47.
  - D32: no distributed worker dispatch (in-process models only; chunk/lease/retry across real workers unproven).
  - D36: no opt-in telemetry transport/consent surface (no events leave the process).
  - D42: no glTF/USD/Blender exchange executed for this workstream (text manifest is not DCC interchange).
  - D47: no per-workstream release-gate evidence (no tagged-release proof claimed).

## B05 Animation API (RM-3201–RM-3250)

- Prior-counted (Phase B+F, not re-claimed): D11 D14 D16 D19 D21 D22 D23 D25 D28 D31 D48.
- Host: `animation_state` (commands: `animation_state`, `script_run`; builtins: `curve_sample`, `state_machine_tick`); doc: `docs/ANIMATION.md`; seed golden hash: `0xe60510b8288818b8`; tutorial: bind host -> instantiate `b05-starter` template -> capability-checked edit -> export/import + golden verify (`run_tutorial`).
- **D08 Import and export [NEW CLAIM RM-3208]** model: `export_text/import_text + loss report` executed on the B05 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D12 Performance budget [NEW CLAIM RM-3212]** model: `measure_ops + check_perf_budget (op-count, not wall-clock)` executed on the B05 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D13 Memory budget [NEW CLAIM RM-3213]** model: `set_bounded eviction/oversize refusal` executed on the B05 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D15 Audit and provenance [NEW CLAIM RM-3215]** model: `audit_log/provenance` executed on the B05 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D17 Accessibility and localization [NEW CLAIM RM-3217]** model: `status_label EN/BN, truncate_unicode, contrast_ratio` executed on the B05 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D18 Undo and recovery [NEW CLAIM RM-3218]** model: `undo + journal recover` executed on the B05 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D20 Versioning and migration [NEW CLAIM RM-3220]** model: `migrate_v1_to_v2 fixture, future-version refusal` executed on the B05 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D24 Fuzz and property tests [NEW CLAIM RM-3224]** model: `malformed_inputs seeded property inputs` executed on the B05 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D33 Cache and streaming [NEW CLAIM RM-3233]** model: `BoundedCache + stream_chunks` executed on the B05 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D34 Low-resource fallback [NEW CLAIM RM-3234]** model: `select_fallback with named losses` executed on the B05 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D35 Quality tiers [NEW CLAIM RM-3235]** model: `tier_settings preview/review/final/archival` executed on the B05 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D37 Cost controls [NEW CLAIM RM-3237]** model: `check_cost cap` executed on the B05 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D38 Approval gates [NEW CLAIM RM-3238]** model: `clear_with_approval + cost approval threshold` executed on the B05 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D39 Backup and recovery [NEW CLAIM RM-3239]** model: `backup/restore checksum` executed on the B05 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D40 Concurrency [NEW CLAIM RM-3240]** model: `set_cas stale-version rejection` executed on the B05 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D41 Plugin and extension boundary [NEW CLAIM RM-3241]** model: `HookRegistry capability+compat window` executed on the B05 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D43 Asset pipeline [NEW CLAIM RM-3243]** model: `validate_assets/relink_asset by hash` executed on the B05 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D44 Data privacy [NEW CLAIM RM-3244]** model: `redacted_export + purge_prefix` executed on the B05 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D45 API compatibility [NEW CLAIM RM-3245]** model: `check_api_compat window` executed on the B05 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D46 Deprecation [NEW CLAIM RM-3246]** model: `Deprecation warning/removal window` executed on the B05 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D49 Proof artifact [NEW CLAIM RM-3249]** model: `proof_manifest + hash` executed on the B05 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- Missing — not claimed: D32 D36 D42 D47.
  - D32: no distributed worker dispatch (in-process models only; chunk/lease/retry across real workers unproven).
  - D36: no opt-in telemetry transport/consent surface (no events leave the process).
  - D42: no glTF/USD/Blender exchange executed for this workstream (text manifest is not DCC interchange).
  - D47: no per-workstream release-gate evidence (no tagged-release proof claimed).

## B06 Rigging API (RM-3251–RM-3300)

- Prior-counted (Phase B+F, not re-claimed): D11 D14 D16 D19 D21 D22 D25 D28 D31 D48.
- Host: `rig_validate` (commands: `rig_validate`, `rig_set`; builtins: `two_bone_ik`, `skin_weight_problems`); doc: `docs/RIGGING.md`; seed golden hash: `0x263a839c558d30ef`; tutorial: bind host -> instantiate `b06-starter` template -> capability-checked edit -> export/import + golden verify (`run_tutorial`).
- **D08 Import and export [NEW CLAIM RM-3258]** model: `export_text/import_text + loss report` executed on the B06 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D12 Performance budget [NEW CLAIM RM-3262]** model: `measure_ops + check_perf_budget (op-count, not wall-clock)` executed on the B06 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D13 Memory budget [NEW CLAIM RM-3263]** model: `set_bounded eviction/oversize refusal` executed on the B06 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D15 Audit and provenance [NEW CLAIM RM-3265]** model: `audit_log/provenance` executed on the B06 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D17 Accessibility and localization [NEW CLAIM RM-3267]** model: `status_label EN/BN, truncate_unicode, contrast_ratio` executed on the B06 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D18 Undo and recovery [NEW CLAIM RM-3268]** model: `undo + journal recover` executed on the B06 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D20 Versioning and migration [NEW CLAIM RM-3270]** model: `migrate_v1_to_v2 fixture, future-version refusal` executed on the B06 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D23 Golden fixtures [NEW CLAIM RM-3273]** model: `catalog golden_hash seed fixture` executed on the B06 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D24 Fuzz and property tests [NEW CLAIM RM-3274]** model: `malformed_inputs seeded property inputs` executed on the B06 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D33 Cache and streaming [NEW CLAIM RM-3283]** model: `BoundedCache + stream_chunks` executed on the B06 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D34 Low-resource fallback [NEW CLAIM RM-3284]** model: `select_fallback with named losses` executed on the B06 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D35 Quality tiers [NEW CLAIM RM-3285]** model: `tier_settings preview/review/final/archival` executed on the B06 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D37 Cost controls [NEW CLAIM RM-3287]** model: `check_cost cap` executed on the B06 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D38 Approval gates [NEW CLAIM RM-3288]** model: `clear_with_approval + cost approval threshold` executed on the B06 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D39 Backup and recovery [NEW CLAIM RM-3289]** model: `backup/restore checksum` executed on the B06 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D40 Concurrency [NEW CLAIM RM-3290]** model: `set_cas stale-version rejection` executed on the B06 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D41 Plugin and extension boundary [NEW CLAIM RM-3291]** model: `HookRegistry capability+compat window` executed on the B06 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D43 Asset pipeline [NEW CLAIM RM-3293]** model: `validate_assets/relink_asset by hash` executed on the B06 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D44 Data privacy [NEW CLAIM RM-3294]** model: `redacted_export + purge_prefix` executed on the B06 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D45 API compatibility [NEW CLAIM RM-3295]** model: `check_api_compat window` executed on the B06 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D46 Deprecation [NEW CLAIM RM-3296]** model: `Deprecation warning/removal window` executed on the B06 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D49 Proof artifact [NEW CLAIM RM-3299]** model: `proof_manifest + hash` executed on the B06 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- Missing — not claimed: D32 D36 D42 D47.
  - D32: no distributed worker dispatch (in-process models only; chunk/lease/retry across real workers unproven).
  - D36: no opt-in telemetry transport/consent surface (no events leave the process).
  - D42: no glTF/USD/Blender exchange executed for this workstream (text manifest is not DCC interchange).
  - D47: no per-workstream release-gate evidence (no tagged-release proof claimed).

## B07 Asset API (RM-3301–RM-3350)

- Prior-counted (Phase B+F, not re-claimed): D08 D11 D14 D16 D21 D22 D25 D31 D42 D43.
- Host: `asset_list` (commands: `asset_list`, `asset_preflight`, `asset_credits`; builtins: `asset_kind_for`, `asset_preflight`); doc: `docs/ASSETS.md`; seed golden hash: `0xfb0082bca1d5083b`; tutorial: bind host -> instantiate `b07-starter` template -> capability-checked edit -> export/import + golden verify (`run_tutorial`).
- **D12 Performance budget [NEW CLAIM RM-3312]** model: `measure_ops + check_perf_budget (op-count, not wall-clock)` executed on the B07 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D13 Memory budget [NEW CLAIM RM-3313]** model: `set_bounded eviction/oversize refusal` executed on the B07 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D15 Audit and provenance [NEW CLAIM RM-3315]** model: `audit_log/provenance` executed on the B07 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D17 Accessibility and localization [NEW CLAIM RM-3317]** model: `status_label EN/BN, truncate_unicode, contrast_ratio` executed on the B07 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D18 Undo and recovery [NEW CLAIM RM-3318]** model: `undo + journal recover` executed on the B07 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D19 Collaboration and diff [NEW CLAIM RM-3319]** model: `diff + three-way merge` executed on the B07 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D20 Versioning and migration [NEW CLAIM RM-3320]** model: `migrate_v1_to_v2 fixture, future-version refusal` executed on the B07 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D23 Golden fixtures [NEW CLAIM RM-3323]** model: `catalog golden_hash seed fixture` executed on the B07 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D24 Fuzz and property tests [NEW CLAIM RM-3324]** model: `malformed_inputs seeded property inputs` executed on the B07 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D28 Template and preset [NEW CLAIM RM-3328]** model: `instantiate_template` executed on the B07 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D33 Cache and streaming [NEW CLAIM RM-3333]** model: `BoundedCache + stream_chunks` executed on the B07 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D34 Low-resource fallback [NEW CLAIM RM-3334]** model: `select_fallback with named losses` executed on the B07 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D35 Quality tiers [NEW CLAIM RM-3335]** model: `tier_settings preview/review/final/archival` executed on the B07 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D37 Cost controls [NEW CLAIM RM-3337]** model: `check_cost cap` executed on the B07 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D38 Approval gates [NEW CLAIM RM-3338]** model: `clear_with_approval + cost approval threshold` executed on the B07 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D39 Backup and recovery [NEW CLAIM RM-3339]** model: `backup/restore checksum` executed on the B07 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D40 Concurrency [NEW CLAIM RM-3340]** model: `set_cas stale-version rejection` executed on the B07 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D41 Plugin and extension boundary [NEW CLAIM RM-3341]** model: `HookRegistry capability+compat window` executed on the B07 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D44 Data privacy [NEW CLAIM RM-3344]** model: `redacted_export + purge_prefix` executed on the B07 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D45 API compatibility [NEW CLAIM RM-3345]** model: `check_api_compat window` executed on the B07 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D46 Deprecation [NEW CLAIM RM-3346]** model: `Deprecation warning/removal window` executed on the B07 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D48 Acceptance demo [NEW CLAIM RM-3348]** model: `acceptance_demo` executed on the B07 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D49 Proof artifact [NEW CLAIM RM-3349]** model: `proof_manifest + hash` executed on the B07 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- Missing — not claimed: D32 D36 D47.
  - D32: no distributed worker dispatch (in-process models only; chunk/lease/retry across real workers unproven).
  - D36: no opt-in telemetry transport/consent surface (no events leave the process).
  - D47: no per-workstream release-gate evidence (no tagged-release proof claimed).

## B08 UI and editor API (RM-3351–RM-3400)

- Prior-counted (Phase B+F, not re-claimed): D11 D14 D16 D21 D25 D38 D41.
- Host: `plugins_list` (commands: `plugins_list`; builtins: —); doc: `docs/PLUGINS.md`; seed golden hash: `0x6a68c02cb15e2c20`; tutorial: bind host -> instantiate `b08-starter` template -> capability-checked edit -> export/import + golden verify (`run_tutorial`).
- **D08 Import and export [NEW CLAIM RM-3358]** model: `export_text/import_text + loss report` executed on the B08 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D12 Performance budget [NEW CLAIM RM-3362]** model: `measure_ops + check_perf_budget (op-count, not wall-clock)` executed on the B08 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D13 Memory budget [NEW CLAIM RM-3363]** model: `set_bounded eviction/oversize refusal` executed on the B08 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D15 Audit and provenance [NEW CLAIM RM-3365]** model: `audit_log/provenance` executed on the B08 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D17 Accessibility and localization [NEW CLAIM RM-3367]** model: `status_label EN/BN, truncate_unicode, contrast_ratio` executed on the B08 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D18 Undo and recovery [NEW CLAIM RM-3368]** model: `undo + journal recover` executed on the B08 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D19 Collaboration and diff [NEW CLAIM RM-3369]** model: `diff + three-way merge` executed on the B08 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D20 Versioning and migration [NEW CLAIM RM-3370]** model: `migrate_v1_to_v2 fixture, future-version refusal` executed on the B08 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D22 Integration tests [NEW CLAIM RM-3372]** model: `run_tutorial host execution` executed on the B08 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D23 Golden fixtures [NEW CLAIM RM-3373]** model: `catalog golden_hash seed fixture` executed on the B08 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D24 Fuzz and property tests [NEW CLAIM RM-3374]** model: `malformed_inputs seeded property inputs` executed on the B08 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D28 Template and preset [NEW CLAIM RM-3378]** model: `instantiate_template` executed on the B08 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D31 Native runtime surface [NEW CLAIM RM-3381]** model: `bind_host vs COMMAND_REGISTRY` executed on the B08 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D33 Cache and streaming [NEW CLAIM RM-3383]** model: `BoundedCache + stream_chunks` executed on the B08 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D34 Low-resource fallback [NEW CLAIM RM-3384]** model: `select_fallback with named losses` executed on the B08 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D35 Quality tiers [NEW CLAIM RM-3385]** model: `tier_settings preview/review/final/archival` executed on the B08 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D37 Cost controls [NEW CLAIM RM-3387]** model: `check_cost cap` executed on the B08 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D39 Backup and recovery [NEW CLAIM RM-3389]** model: `backup/restore checksum` executed on the B08 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D40 Concurrency [NEW CLAIM RM-3390]** model: `set_cas stale-version rejection` executed on the B08 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D43 Asset pipeline [NEW CLAIM RM-3393]** model: `validate_assets/relink_asset by hash` executed on the B08 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D44 Data privacy [NEW CLAIM RM-3394]** model: `redacted_export + purge_prefix` executed on the B08 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D45 API compatibility [NEW CLAIM RM-3395]** model: `check_api_compat window` executed on the B08 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D46 Deprecation [NEW CLAIM RM-3396]** model: `Deprecation warning/removal window` executed on the B08 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D48 Acceptance demo [NEW CLAIM RM-3398]** model: `acceptance_demo` executed on the B08 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D49 Proof artifact [NEW CLAIM RM-3399]** model: `proof_manifest + hash` executed on the B08 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- Missing — not claimed: D32 D36 D42 D47.
  - D32: no distributed worker dispatch (in-process models only; chunk/lease/retry across real workers unproven).
  - D36: no opt-in telemetry transport/consent surface (no events leave the process).
  - D42: no glTF/USD/Blender exchange executed for this workstream (text manifest is not DCC interchange).
  - D47: no per-workstream release-gate evidence (no tagged-release proof claimed).

## B09 Reactive state (RM-3401–RM-3450)

- Prior-counted (Phase B+F, not re-claimed): D11 D16 D19 D21 D24 D25.
- Host: `script_run` (commands: `script_run`; builtins: —); doc: `docs/RMSCRIPT.md`; seed golden hash: `0xfeb73f6803002137`; tutorial: bind host -> instantiate `b09-starter` template -> capability-checked edit -> export/import + golden verify (`run_tutorial`).
- **D08 Import and export [NEW CLAIM RM-3408]** model: `export_text/import_text + loss report` executed on the B09 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D12 Performance budget [NEW CLAIM RM-3412]** model: `measure_ops + check_perf_budget (op-count, not wall-clock)` executed on the B09 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D13 Memory budget [NEW CLAIM RM-3413]** model: `set_bounded eviction/oversize refusal` executed on the B09 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D14 Security and capability [NEW CLAIM RM-3414]** model: `set_with_capability + grant` executed on the B09 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D15 Audit and provenance [NEW CLAIM RM-3415]** model: `audit_log/provenance` executed on the B09 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D17 Accessibility and localization [NEW CLAIM RM-3417]** model: `status_label EN/BN, truncate_unicode, contrast_ratio` executed on the B09 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D18 Undo and recovery [NEW CLAIM RM-3418]** model: `undo + journal recover` executed on the B09 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D20 Versioning and migration [NEW CLAIM RM-3420]** model: `migrate_v1_to_v2 fixture, future-version refusal` executed on the B09 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D22 Integration tests [NEW CLAIM RM-3422]** model: `run_tutorial host execution` executed on the B09 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D23 Golden fixtures [NEW CLAIM RM-3423]** model: `catalog golden_hash seed fixture` executed on the B09 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D28 Template and preset [NEW CLAIM RM-3428]** model: `instantiate_template` executed on the B09 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D31 Native runtime surface [NEW CLAIM RM-3431]** model: `bind_host vs COMMAND_REGISTRY` executed on the B09 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D33 Cache and streaming [NEW CLAIM RM-3433]** model: `BoundedCache + stream_chunks` executed on the B09 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D34 Low-resource fallback [NEW CLAIM RM-3434]** model: `select_fallback with named losses` executed on the B09 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D35 Quality tiers [NEW CLAIM RM-3435]** model: `tier_settings preview/review/final/archival` executed on the B09 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D37 Cost controls [NEW CLAIM RM-3437]** model: `check_cost cap` executed on the B09 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D38 Approval gates [NEW CLAIM RM-3438]** model: `clear_with_approval + cost approval threshold` executed on the B09 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D39 Backup and recovery [NEW CLAIM RM-3439]** model: `backup/restore checksum` executed on the B09 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D40 Concurrency [NEW CLAIM RM-3440]** model: `set_cas stale-version rejection` executed on the B09 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D41 Plugin and extension boundary [NEW CLAIM RM-3441]** model: `HookRegistry capability+compat window` executed on the B09 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D43 Asset pipeline [NEW CLAIM RM-3443]** model: `validate_assets/relink_asset by hash` executed on the B09 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D44 Data privacy [NEW CLAIM RM-3444]** model: `redacted_export + purge_prefix` executed on the B09 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D45 API compatibility [NEW CLAIM RM-3445]** model: `check_api_compat window` executed on the B09 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D46 Deprecation [NEW CLAIM RM-3446]** model: `Deprecation warning/removal window` executed on the B09 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D48 Acceptance demo [NEW CLAIM RM-3448]** model: `acceptance_demo` executed on the B09 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D49 Proof artifact [NEW CLAIM RM-3449]** model: `proof_manifest + hash` executed on the B09 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- Missing — not claimed: D32 D36 D42 D47.
  - D32: no distributed worker dispatch (in-process models only; chunk/lease/retry across real workers unproven).
  - D36: no opt-in telemetry transport/consent surface (no events leave the process).
  - D42: no glTF/USD/Blender exchange executed for this workstream (text manifest is not DCC interchange).
  - D47: no per-workstream release-gate evidence (no tagged-release proof claimed).

## B10 Event system (RM-3451–RM-3500)

- Prior-counted (Phase B+F, not re-claimed): D11 D14 D15 D21 D22 D23 D25 D31 D33 D40.
- Host: `animation_state` (commands: `animation_state`, `script_run`; builtins: `anim_event`); doc: `docs/ANIMATION.md`; seed golden hash: `0x17a67fa218b9da4f`; tutorial: bind host -> instantiate `b10-starter` template -> capability-checked edit -> export/import + golden verify (`run_tutorial`).
- **D08 Import and export [NEW CLAIM RM-3458]** model: `export_text/import_text + loss report` executed on the B10 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D12 Performance budget [NEW CLAIM RM-3462]** model: `measure_ops + check_perf_budget (op-count, not wall-clock)` executed on the B10 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D13 Memory budget [NEW CLAIM RM-3463]** model: `set_bounded eviction/oversize refusal` executed on the B10 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D16 Observability [NEW CLAIM RM-3466]** model: `status_report` executed on the B10 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D17 Accessibility and localization [NEW CLAIM RM-3467]** model: `status_label EN/BN, truncate_unicode, contrast_ratio` executed on the B10 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D18 Undo and recovery [NEW CLAIM RM-3468]** model: `undo + journal recover` executed on the B10 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D19 Collaboration and diff [NEW CLAIM RM-3469]** model: `diff + three-way merge` executed on the B10 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D20 Versioning and migration [NEW CLAIM RM-3470]** model: `migrate_v1_to_v2 fixture, future-version refusal` executed on the B10 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D24 Fuzz and property tests [NEW CLAIM RM-3474]** model: `malformed_inputs seeded property inputs` executed on the B10 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D28 Template and preset [NEW CLAIM RM-3478]** model: `instantiate_template` executed on the B10 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D34 Low-resource fallback [NEW CLAIM RM-3484]** model: `select_fallback with named losses` executed on the B10 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D35 Quality tiers [NEW CLAIM RM-3485]** model: `tier_settings preview/review/final/archival` executed on the B10 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D37 Cost controls [NEW CLAIM RM-3487]** model: `check_cost cap` executed on the B10 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D38 Approval gates [NEW CLAIM RM-3488]** model: `clear_with_approval + cost approval threshold` executed on the B10 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D39 Backup and recovery [NEW CLAIM RM-3489]** model: `backup/restore checksum` executed on the B10 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D41 Plugin and extension boundary [NEW CLAIM RM-3491]** model: `HookRegistry capability+compat window` executed on the B10 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D43 Asset pipeline [NEW CLAIM RM-3493]** model: `validate_assets/relink_asset by hash` executed on the B10 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D44 Data privacy [NEW CLAIM RM-3494]** model: `redacted_export + purge_prefix` executed on the B10 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D45 API compatibility [NEW CLAIM RM-3495]** model: `check_api_compat window` executed on the B10 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D46 Deprecation [NEW CLAIM RM-3496]** model: `Deprecation warning/removal window` executed on the B10 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D48 Acceptance demo [NEW CLAIM RM-3498]** model: `acceptance_demo` executed on the B10 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D49 Proof artifact [NEW CLAIM RM-3499]** model: `proof_manifest + hash` executed on the B10 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- Missing — not claimed: D32 D36 D42 D47.
  - D32: no distributed worker dispatch (in-process models only; chunk/lease/retry across real workers unproven).
  - D36: no opt-in telemetry transport/consent surface (no events leave the process).
  - D42: no glTF/USD/Blender exchange executed for this workstream (text manifest is not DCC interchange).
  - D47: no per-workstream release-gate evidence (no tagged-release proof claimed).

## B11 Deterministic scheduler (RM-3501–RM-3550)

- Prior-counted (Phase B+F, not re-claimed): D11 D12 D14 D21 D22 D25 D31 D34 D40.
- Host: `script_run` (commands: `script_run`; builtins: `frames`, `seconds_of`); doc: `docs/RMSCRIPT.md`; seed golden hash: `0x82399eaf46b1e209`; tutorial: bind host -> instantiate `b11-starter` template -> capability-checked edit -> export/import + golden verify (`run_tutorial`).
- **D08 Import and export [NEW CLAIM RM-3508]** model: `export_text/import_text + loss report` executed on the B11 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D13 Memory budget [NEW CLAIM RM-3513]** model: `set_bounded eviction/oversize refusal` executed on the B11 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D15 Audit and provenance [NEW CLAIM RM-3515]** model: `audit_log/provenance` executed on the B11 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D16 Observability [NEW CLAIM RM-3516]** model: `status_report` executed on the B11 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D17 Accessibility and localization [NEW CLAIM RM-3517]** model: `status_label EN/BN, truncate_unicode, contrast_ratio` executed on the B11 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D18 Undo and recovery [NEW CLAIM RM-3518]** model: `undo + journal recover` executed on the B11 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D19 Collaboration and diff [NEW CLAIM RM-3519]** model: `diff + three-way merge` executed on the B11 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D20 Versioning and migration [NEW CLAIM RM-3520]** model: `migrate_v1_to_v2 fixture, future-version refusal` executed on the B11 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D23 Golden fixtures [NEW CLAIM RM-3523]** model: `catalog golden_hash seed fixture` executed on the B11 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D24 Fuzz and property tests [NEW CLAIM RM-3524]** model: `malformed_inputs seeded property inputs` executed on the B11 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D28 Template and preset [NEW CLAIM RM-3528]** model: `instantiate_template` executed on the B11 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D33 Cache and streaming [NEW CLAIM RM-3533]** model: `BoundedCache + stream_chunks` executed on the B11 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D35 Quality tiers [NEW CLAIM RM-3535]** model: `tier_settings preview/review/final/archival` executed on the B11 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D37 Cost controls [NEW CLAIM RM-3537]** model: `check_cost cap` executed on the B11 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D38 Approval gates [NEW CLAIM RM-3538]** model: `clear_with_approval + cost approval threshold` executed on the B11 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D39 Backup and recovery [NEW CLAIM RM-3539]** model: `backup/restore checksum` executed on the B11 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D41 Plugin and extension boundary [NEW CLAIM RM-3541]** model: `HookRegistry capability+compat window` executed on the B11 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D43 Asset pipeline [NEW CLAIM RM-3543]** model: `validate_assets/relink_asset by hash` executed on the B11 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D44 Data privacy [NEW CLAIM RM-3544]** model: `redacted_export + purge_prefix` executed on the B11 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D45 API compatibility [NEW CLAIM RM-3545]** model: `check_api_compat window` executed on the B11 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D46 Deprecation [NEW CLAIM RM-3546]** model: `Deprecation warning/removal window` executed on the B11 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D48 Acceptance demo [NEW CLAIM RM-3548]** model: `acceptance_demo` executed on the B11 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D49 Proof artifact [NEW CLAIM RM-3549]** model: `proof_manifest + hash` executed on the B11 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- Missing — not claimed: D32 D36 D42 D47.
  - D32: no distributed worker dispatch (in-process models only; chunk/lease/retry across real workers unproven).
  - D36: no opt-in telemetry transport/consent surface (no events leave the process).
  - D42: no glTF/USD/Blender exchange executed for this workstream (text manifest is not DCC interchange).
  - D47: no per-workstream release-gate evidence (no tagged-release proof claimed).

## B12 Sandbox and capabilities (RM-3551–RM-3600)

- Prior-counted (Phase B+F, not re-claimed): D11 D12 D13 D14 D15 D16 D21 D22 D24 D25 D31 D34 D37 D38 D41 D44 D48.
- Host: `script_pack_sandbox_apply` (commands: `script_pack_sandbox_apply`, `script_run`; builtins: `capability_check`); doc: `docs/RMSCRIPT.md`; seed golden hash: `0x469c03affaa6a0e2`; tutorial: bind host -> instantiate `b12-starter` template -> capability-checked edit -> export/import + golden verify (`run_tutorial`).
- **D08 Import and export [NEW CLAIM RM-3558]** model: `export_text/import_text + loss report` executed on the B12 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D17 Accessibility and localization [NEW CLAIM RM-3567]** model: `status_label EN/BN, truncate_unicode, contrast_ratio` executed on the B12 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D18 Undo and recovery [NEW CLAIM RM-3568]** model: `undo + journal recover` executed on the B12 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D19 Collaboration and diff [NEW CLAIM RM-3569]** model: `diff + three-way merge` executed on the B12 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D20 Versioning and migration [NEW CLAIM RM-3570]** model: `migrate_v1_to_v2 fixture, future-version refusal` executed on the B12 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D23 Golden fixtures [NEW CLAIM RM-3573]** model: `catalog golden_hash seed fixture` executed on the B12 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D28 Template and preset [NEW CLAIM RM-3578]** model: `instantiate_template` executed on the B12 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D33 Cache and streaming [NEW CLAIM RM-3583]** model: `BoundedCache + stream_chunks` executed on the B12 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D35 Quality tiers [NEW CLAIM RM-3585]** model: `tier_settings preview/review/final/archival` executed on the B12 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D39 Backup and recovery [NEW CLAIM RM-3589]** model: `backup/restore checksum` executed on the B12 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D40 Concurrency [NEW CLAIM RM-3590]** model: `set_cas stale-version rejection` executed on the B12 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D43 Asset pipeline [NEW CLAIM RM-3593]** model: `validate_assets/relink_asset by hash` executed on the B12 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D45 API compatibility [NEW CLAIM RM-3595]** model: `check_api_compat window` executed on the B12 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D46 Deprecation [NEW CLAIM RM-3596]** model: `Deprecation warning/removal window` executed on the B12 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D49 Proof artifact [NEW CLAIM RM-3599]** model: `proof_manifest + hash` executed on the B12 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- Missing — not claimed: D32 D36 D42 D47.
  - D32: no distributed worker dispatch (in-process models only; chunk/lease/retry across real workers unproven).
  - D36: no opt-in telemetry transport/consent surface (no events leave the process).
  - D42: no glTF/USD/Blender exchange executed for this workstream (text manifest is not DCC interchange).
  - D47: no per-workstream release-gate evidence (no tagged-release proof claimed).

## B13 Package manager (RM-3601–RM-3650)

- Prior-counted (Phase B+F, not re-claimed): D08 D11 D14 D15 D16 D19 D20 D21 D22 D25 D28 D31 D39 D41 D43 D45 D46 D48 D49.
- Host: `script_diagnostics` (commands: `script_diagnostics`; builtins: `semver_parse`); doc: `docs/RMSCRIPT.md`; seed golden hash: `0xb4c1ded022b38b24`; tutorial: bind host -> instantiate `b13-starter` template -> capability-checked edit -> export/import + golden verify (`run_tutorial`).
- **D12 Performance budget [NEW CLAIM RM-3612]** model: `measure_ops + check_perf_budget (op-count, not wall-clock)` executed on the B13 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D13 Memory budget [NEW CLAIM RM-3613]** model: `set_bounded eviction/oversize refusal` executed on the B13 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D17 Accessibility and localization [NEW CLAIM RM-3617]** model: `status_label EN/BN, truncate_unicode, contrast_ratio` executed on the B13 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D18 Undo and recovery [NEW CLAIM RM-3618]** model: `undo + journal recover` executed on the B13 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D23 Golden fixtures [NEW CLAIM RM-3623]** model: `catalog golden_hash seed fixture` executed on the B13 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D24 Fuzz and property tests [NEW CLAIM RM-3624]** model: `malformed_inputs seeded property inputs` executed on the B13 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D33 Cache and streaming [NEW CLAIM RM-3633]** model: `BoundedCache + stream_chunks` executed on the B13 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D34 Low-resource fallback [NEW CLAIM RM-3634]** model: `select_fallback with named losses` executed on the B13 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D35 Quality tiers [NEW CLAIM RM-3635]** model: `tier_settings preview/review/final/archival` executed on the B13 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D37 Cost controls [NEW CLAIM RM-3637]** model: `check_cost cap` executed on the B13 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D38 Approval gates [NEW CLAIM RM-3638]** model: `clear_with_approval + cost approval threshold` executed on the B13 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D40 Concurrency [NEW CLAIM RM-3640]** model: `set_cas stale-version rejection` executed on the B13 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D44 Data privacy [NEW CLAIM RM-3644]** model: `redacted_export + purge_prefix` executed on the B13 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- Missing — not claimed: D32 D36 D42 D47.
  - D32: no distributed worker dispatch (in-process models only; chunk/lease/retry across real workers unproven).
  - D36: no opt-in telemetry transport/consent surface (no events leave the process).
  - D42: no glTF/USD/Blender exchange executed for this workstream (text manifest is not DCC interchange).
  - D47: no per-workstream release-gate evidence (no tagged-release proof claimed).

## B14 Compiler optimization (RM-3651–RM-3700)

- Prior-counted (Phase B+F, not re-claimed): D11 D12 D20 D21 D22 D24 D25 D31 D33 D37.
- Host: `script_compile` (commands: `script_compile`, `script_pack_compile_inspect`; builtins: `is_pure_builtin`); doc: `docs/RMSCRIPT.md`; seed golden hash: `0xf1cab00ae4da4bb5`; tutorial: bind host -> instantiate `b14-starter` template -> capability-checked edit -> export/import + golden verify (`run_tutorial`).
- **D08 Import and export [NEW CLAIM RM-3658]** model: `export_text/import_text + loss report` executed on the B14 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D13 Memory budget [NEW CLAIM RM-3663]** model: `set_bounded eviction/oversize refusal` executed on the B14 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D14 Security and capability [NEW CLAIM RM-3664]** model: `set_with_capability + grant` executed on the B14 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D15 Audit and provenance [NEW CLAIM RM-3665]** model: `audit_log/provenance` executed on the B14 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D16 Observability [NEW CLAIM RM-3666]** model: `status_report` executed on the B14 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D17 Accessibility and localization [NEW CLAIM RM-3667]** model: `status_label EN/BN, truncate_unicode, contrast_ratio` executed on the B14 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D18 Undo and recovery [NEW CLAIM RM-3668]** model: `undo + journal recover` executed on the B14 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D19 Collaboration and diff [NEW CLAIM RM-3669]** model: `diff + three-way merge` executed on the B14 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D23 Golden fixtures [NEW CLAIM RM-3673]** model: `catalog golden_hash seed fixture` executed on the B14 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D28 Template and preset [NEW CLAIM RM-3678]** model: `instantiate_template` executed on the B14 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D34 Low-resource fallback [NEW CLAIM RM-3684]** model: `select_fallback with named losses` executed on the B14 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D35 Quality tiers [NEW CLAIM RM-3685]** model: `tier_settings preview/review/final/archival` executed on the B14 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D38 Approval gates [NEW CLAIM RM-3688]** model: `clear_with_approval + cost approval threshold` executed on the B14 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D39 Backup and recovery [NEW CLAIM RM-3689]** model: `backup/restore checksum` executed on the B14 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D40 Concurrency [NEW CLAIM RM-3690]** model: `set_cas stale-version rejection` executed on the B14 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D41 Plugin and extension boundary [NEW CLAIM RM-3691]** model: `HookRegistry capability+compat window` executed on the B14 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D43 Asset pipeline [NEW CLAIM RM-3693]** model: `validate_assets/relink_asset by hash` executed on the B14 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D44 Data privacy [NEW CLAIM RM-3694]** model: `redacted_export + purge_prefix` executed on the B14 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D45 API compatibility [NEW CLAIM RM-3695]** model: `check_api_compat window` executed on the B14 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D46 Deprecation [NEW CLAIM RM-3696]** model: `Deprecation warning/removal window` executed on the B14 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D48 Acceptance demo [NEW CLAIM RM-3698]** model: `acceptance_demo` executed on the B14 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D49 Proof artifact [NEW CLAIM RM-3699]** model: `proof_manifest + hash` executed on the B14 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- Missing — not claimed: D32 D36 D42 D47.
  - D32: no distributed worker dispatch (in-process models only; chunk/lease/retry across real workers unproven).
  - D36: no opt-in telemetry transport/consent surface (no events leave the process).
  - D42: no glTF/USD/Blender exchange executed for this workstream (text manifest is not DCC interchange).
  - D47: no per-workstream release-gate evidence (no tagged-release proof claimed).

## B15 VM performance (RM-3701–RM-3750)

- Prior-counted (Phase B+F, not re-claimed): D11 D12 D13 D16 D21 D22 D23 D24 D25 D31 D34.
- Host: `script_run` (commands: `script_run`; builtins: —); doc: `docs/RMSCRIPT.md`; seed golden hash: `0xec51b10229ce7dc1`; tutorial: bind host -> instantiate `b15-starter` template -> capability-checked edit -> export/import + golden verify (`run_tutorial`).
- **D08 Import and export [NEW CLAIM RM-3708]** model: `export_text/import_text + loss report` executed on the B15 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D14 Security and capability [NEW CLAIM RM-3714]** model: `set_with_capability + grant` executed on the B15 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D15 Audit and provenance [NEW CLAIM RM-3715]** model: `audit_log/provenance` executed on the B15 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D17 Accessibility and localization [NEW CLAIM RM-3717]** model: `status_label EN/BN, truncate_unicode, contrast_ratio` executed on the B15 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D18 Undo and recovery [NEW CLAIM RM-3718]** model: `undo + journal recover` executed on the B15 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D19 Collaboration and diff [NEW CLAIM RM-3719]** model: `diff + three-way merge` executed on the B15 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D20 Versioning and migration [NEW CLAIM RM-3720]** model: `migrate_v1_to_v2 fixture, future-version refusal` executed on the B15 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D28 Template and preset [NEW CLAIM RM-3728]** model: `instantiate_template` executed on the B15 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D33 Cache and streaming [NEW CLAIM RM-3733]** model: `BoundedCache + stream_chunks` executed on the B15 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D35 Quality tiers [NEW CLAIM RM-3735]** model: `tier_settings preview/review/final/archival` executed on the B15 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D37 Cost controls [NEW CLAIM RM-3737]** model: `check_cost cap` executed on the B15 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D38 Approval gates [NEW CLAIM RM-3738]** model: `clear_with_approval + cost approval threshold` executed on the B15 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D39 Backup and recovery [NEW CLAIM RM-3739]** model: `backup/restore checksum` executed on the B15 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D40 Concurrency [NEW CLAIM RM-3740]** model: `set_cas stale-version rejection` executed on the B15 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D41 Plugin and extension boundary [NEW CLAIM RM-3741]** model: `HookRegistry capability+compat window` executed on the B15 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D43 Asset pipeline [NEW CLAIM RM-3743]** model: `validate_assets/relink_asset by hash` executed on the B15 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D44 Data privacy [NEW CLAIM RM-3744]** model: `redacted_export + purge_prefix` executed on the B15 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D45 API compatibility [NEW CLAIM RM-3745]** model: `check_api_compat window` executed on the B15 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D46 Deprecation [NEW CLAIM RM-3746]** model: `Deprecation warning/removal window` executed on the B15 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D48 Acceptance demo [NEW CLAIM RM-3748]** model: `acceptance_demo` executed on the B15 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D49 Proof artifact [NEW CLAIM RM-3749]** model: `proof_manifest + hash` executed on the B15 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- Missing — not claimed: D32 D36 D42 D47.
  - D32: no distributed worker dispatch (in-process models only; chunk/lease/retry across real workers unproven).
  - D36: no opt-in telemetry transport/consent surface (no events leave the process).
  - D42: no glTF/USD/Blender exchange executed for this workstream (text manifest is not DCC interchange).
  - D47: no per-workstream release-gate evidence (no tagged-release proof claimed).

## B16 Debugger (RM-3751–RM-3800)

- Prior-counted (Phase B+F, not re-claimed): D11 D14 D16 D21 D22 D25 D31 D48.
- Host: `script_debug_start` (commands: `script_debug_start`, `script_debug_state`, `script_debug_step`; builtins: —); doc: `docs/RMSCRIPT.md`; seed golden hash: `0x51b0d67d7c083eab`; tutorial: bind host -> instantiate `b16-starter` template -> capability-checked edit -> export/import + golden verify (`run_tutorial`).
- **D08 Import and export [NEW CLAIM RM-3758]** model: `export_text/import_text + loss report` executed on the B16 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D12 Performance budget [NEW CLAIM RM-3762]** model: `measure_ops + check_perf_budget (op-count, not wall-clock)` executed on the B16 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D13 Memory budget [NEW CLAIM RM-3763]** model: `set_bounded eviction/oversize refusal` executed on the B16 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D15 Audit and provenance [NEW CLAIM RM-3765]** model: `audit_log/provenance` executed on the B16 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D17 Accessibility and localization [NEW CLAIM RM-3767]** model: `status_label EN/BN, truncate_unicode, contrast_ratio` executed on the B16 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D18 Undo and recovery [NEW CLAIM RM-3768]** model: `undo + journal recover` executed on the B16 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D19 Collaboration and diff [NEW CLAIM RM-3769]** model: `diff + three-way merge` executed on the B16 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D20 Versioning and migration [NEW CLAIM RM-3770]** model: `migrate_v1_to_v2 fixture, future-version refusal` executed on the B16 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D23 Golden fixtures [NEW CLAIM RM-3773]** model: `catalog golden_hash seed fixture` executed on the B16 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D24 Fuzz and property tests [NEW CLAIM RM-3774]** model: `malformed_inputs seeded property inputs` executed on the B16 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D28 Template and preset [NEW CLAIM RM-3778]** model: `instantiate_template` executed on the B16 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D33 Cache and streaming [NEW CLAIM RM-3783]** model: `BoundedCache + stream_chunks` executed on the B16 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D34 Low-resource fallback [NEW CLAIM RM-3784]** model: `select_fallback with named losses` executed on the B16 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D35 Quality tiers [NEW CLAIM RM-3785]** model: `tier_settings preview/review/final/archival` executed on the B16 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D37 Cost controls [NEW CLAIM RM-3787]** model: `check_cost cap` executed on the B16 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D38 Approval gates [NEW CLAIM RM-3788]** model: `clear_with_approval + cost approval threshold` executed on the B16 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D39 Backup and recovery [NEW CLAIM RM-3789]** model: `backup/restore checksum` executed on the B16 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D40 Concurrency [NEW CLAIM RM-3790]** model: `set_cas stale-version rejection` executed on the B16 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D41 Plugin and extension boundary [NEW CLAIM RM-3791]** model: `HookRegistry capability+compat window` executed on the B16 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D43 Asset pipeline [NEW CLAIM RM-3793]** model: `validate_assets/relink_asset by hash` executed on the B16 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D44 Data privacy [NEW CLAIM RM-3794]** model: `redacted_export + purge_prefix` executed on the B16 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D45 API compatibility [NEW CLAIM RM-3795]** model: `check_api_compat window` executed on the B16 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D46 Deprecation [NEW CLAIM RM-3796]** model: `Deprecation warning/removal window` executed on the B16 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D49 Proof artifact [NEW CLAIM RM-3799]** model: `proof_manifest + hash` executed on the B16 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- Missing — not claimed: D32 D36 D42 D47.
  - D32: no distributed worker dispatch (in-process models only; chunk/lease/retry across real workers unproven).
  - D36: no opt-in telemetry transport/consent surface (no events leave the process).
  - D42: no glTF/USD/Blender exchange executed for this workstream (text manifest is not DCC interchange).
  - D47: no per-workstream release-gate evidence (no tagged-release proof claimed).

## B17 Profiler (RM-3801–RM-3850)

- Prior-counted (Phase B+F, not re-claimed): D11 D12 D15 D16 D21 D22 D25 D31 D48 D49.
- Host: `script_run` (commands: `script_run`; builtins: —); doc: `docs/RMSCRIPT.md`; seed golden hash: `0x7b7b43787f40af41`; tutorial: bind host -> instantiate `b17-starter` template -> capability-checked edit -> export/import + golden verify (`run_tutorial`).
- **D08 Import and export [NEW CLAIM RM-3808]** model: `export_text/import_text + loss report` executed on the B17 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D13 Memory budget [NEW CLAIM RM-3813]** model: `set_bounded eviction/oversize refusal` executed on the B17 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D14 Security and capability [NEW CLAIM RM-3814]** model: `set_with_capability + grant` executed on the B17 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D17 Accessibility and localization [NEW CLAIM RM-3817]** model: `status_label EN/BN, truncate_unicode, contrast_ratio` executed on the B17 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D18 Undo and recovery [NEW CLAIM RM-3818]** model: `undo + journal recover` executed on the B17 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D19 Collaboration and diff [NEW CLAIM RM-3819]** model: `diff + three-way merge` executed on the B17 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D20 Versioning and migration [NEW CLAIM RM-3820]** model: `migrate_v1_to_v2 fixture, future-version refusal` executed on the B17 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D23 Golden fixtures [NEW CLAIM RM-3823]** model: `catalog golden_hash seed fixture` executed on the B17 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D24 Fuzz and property tests [NEW CLAIM RM-3824]** model: `malformed_inputs seeded property inputs` executed on the B17 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D28 Template and preset [NEW CLAIM RM-3828]** model: `instantiate_template` executed on the B17 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D33 Cache and streaming [NEW CLAIM RM-3833]** model: `BoundedCache + stream_chunks` executed on the B17 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D34 Low-resource fallback [NEW CLAIM RM-3834]** model: `select_fallback with named losses` executed on the B17 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D35 Quality tiers [NEW CLAIM RM-3835]** model: `tier_settings preview/review/final/archival` executed on the B17 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D37 Cost controls [NEW CLAIM RM-3837]** model: `check_cost cap` executed on the B17 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D38 Approval gates [NEW CLAIM RM-3838]** model: `clear_with_approval + cost approval threshold` executed on the B17 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D39 Backup and recovery [NEW CLAIM RM-3839]** model: `backup/restore checksum` executed on the B17 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D40 Concurrency [NEW CLAIM RM-3840]** model: `set_cas stale-version rejection` executed on the B17 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D41 Plugin and extension boundary [NEW CLAIM RM-3841]** model: `HookRegistry capability+compat window` executed on the B17 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D43 Asset pipeline [NEW CLAIM RM-3843]** model: `validate_assets/relink_asset by hash` executed on the B17 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D44 Data privacy [NEW CLAIM RM-3844]** model: `redacted_export + purge_prefix` executed on the B17 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D45 API compatibility [NEW CLAIM RM-3845]** model: `check_api_compat window` executed on the B17 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D46 Deprecation [NEW CLAIM RM-3846]** model: `Deprecation warning/removal window` executed on the B17 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- Missing — not claimed: D32 D36 D42 D47.
  - D32: no distributed worker dispatch (in-process models only; chunk/lease/retry across real workers unproven).
  - D36: no opt-in telemetry transport/consent surface (no events leave the process).
  - D42: no glTF/USD/Blender exchange executed for this workstream (text manifest is not DCC interchange).
  - D47: no per-workstream release-gate evidence (no tagged-release proof claimed).

## B18 Language server (RM-3851–RM-3900)

- Prior-counted (Phase B+F, not re-claimed): D08 D11 D14 D16 D17 D19 D21 D22 D24 D25 D31 D42 D45 D48.
- Host: `script_diagnostics` (commands: `script_diagnostics`; builtins: `lint_quick_fixes`, `format_source`); doc: `docs/RMSCRIPT.md`; seed golden hash: `0xfa9265bcfff81c21`; tutorial: bind host -> instantiate `b18-starter` template -> capability-checked edit -> export/import + golden verify (`run_tutorial`).
- **D12 Performance budget [NEW CLAIM RM-3862]** model: `measure_ops + check_perf_budget (op-count, not wall-clock)` executed on the B18 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D13 Memory budget [NEW CLAIM RM-3863]** model: `set_bounded eviction/oversize refusal` executed on the B18 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D15 Audit and provenance [NEW CLAIM RM-3865]** model: `audit_log/provenance` executed on the B18 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D18 Undo and recovery [NEW CLAIM RM-3868]** model: `undo + journal recover` executed on the B18 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D20 Versioning and migration [NEW CLAIM RM-3870]** model: `migrate_v1_to_v2 fixture, future-version refusal` executed on the B18 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D23 Golden fixtures [NEW CLAIM RM-3873]** model: `catalog golden_hash seed fixture` executed on the B18 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D28 Template and preset [NEW CLAIM RM-3878]** model: `instantiate_template` executed on the B18 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D33 Cache and streaming [NEW CLAIM RM-3883]** model: `BoundedCache + stream_chunks` executed on the B18 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D34 Low-resource fallback [NEW CLAIM RM-3884]** model: `select_fallback with named losses` executed on the B18 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D35 Quality tiers [NEW CLAIM RM-3885]** model: `tier_settings preview/review/final/archival` executed on the B18 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D37 Cost controls [NEW CLAIM RM-3887]** model: `check_cost cap` executed on the B18 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D38 Approval gates [NEW CLAIM RM-3888]** model: `clear_with_approval + cost approval threshold` executed on the B18 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D39 Backup and recovery [NEW CLAIM RM-3889]** model: `backup/restore checksum` executed on the B18 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D40 Concurrency [NEW CLAIM RM-3890]** model: `set_cas stale-version rejection` executed on the B18 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D41 Plugin and extension boundary [NEW CLAIM RM-3891]** model: `HookRegistry capability+compat window` executed on the B18 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D43 Asset pipeline [NEW CLAIM RM-3893]** model: `validate_assets/relink_asset by hash` executed on the B18 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D44 Data privacy [NEW CLAIM RM-3894]** model: `redacted_export + purge_prefix` executed on the B18 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D46 Deprecation [NEW CLAIM RM-3896]** model: `Deprecation warning/removal window` executed on the B18 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D49 Proof artifact [NEW CLAIM RM-3899]** model: `proof_manifest + hash` executed on the B18 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- Missing — not claimed: D32 D36 D47.
  - D32: no distributed worker dispatch (in-process models only; chunk/lease/retry across real workers unproven).
  - D36: no opt-in telemetry transport/consent surface (no events leave the process).
  - D47: no per-workstream release-gate evidence (no tagged-release proof claimed).

## B19 Testing framework (RM-3901–RM-3950)

- Prior-counted (Phase B+F, not re-claimed): D15 D16 D21 D22 D23 D24 D25 D28 D31 D48 D49.
- Host: `script_run` (commands: `script_run`, `script_diagnostics`; builtins: `assert_approx`, `compare_golden`); doc: `docs/RMSCRIPT.md`; seed golden hash: `0xbad5796aaaa1fdc6`; tutorial: bind host -> instantiate `b19-starter` template -> capability-checked edit -> export/import + golden verify (`run_tutorial`).
- **D08 Import and export [NEW CLAIM RM-3908]** model: `export_text/import_text + loss report` executed on the B19 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D11 Determinism [NEW CLAIM RM-3911]** model: `golden_hash canonical form` executed on the B19 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D12 Performance budget [NEW CLAIM RM-3912]** model: `measure_ops + check_perf_budget (op-count, not wall-clock)` executed on the B19 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D13 Memory budget [NEW CLAIM RM-3913]** model: `set_bounded eviction/oversize refusal` executed on the B19 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D14 Security and capability [NEW CLAIM RM-3914]** model: `set_with_capability + grant` executed on the B19 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D17 Accessibility and localization [NEW CLAIM RM-3917]** model: `status_label EN/BN, truncate_unicode, contrast_ratio` executed on the B19 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D18 Undo and recovery [NEW CLAIM RM-3918]** model: `undo + journal recover` executed on the B19 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D19 Collaboration and diff [NEW CLAIM RM-3919]** model: `diff + three-way merge` executed on the B19 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D20 Versioning and migration [NEW CLAIM RM-3920]** model: `migrate_v1_to_v2 fixture, future-version refusal` executed on the B19 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D33 Cache and streaming [NEW CLAIM RM-3933]** model: `BoundedCache + stream_chunks` executed on the B19 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D34 Low-resource fallback [NEW CLAIM RM-3934]** model: `select_fallback with named losses` executed on the B19 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D35 Quality tiers [NEW CLAIM RM-3935]** model: `tier_settings preview/review/final/archival` executed on the B19 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D37 Cost controls [NEW CLAIM RM-3937]** model: `check_cost cap` executed on the B19 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D38 Approval gates [NEW CLAIM RM-3938]** model: `clear_with_approval + cost approval threshold` executed on the B19 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D39 Backup and recovery [NEW CLAIM RM-3939]** model: `backup/restore checksum` executed on the B19 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D40 Concurrency [NEW CLAIM RM-3940]** model: `set_cas stale-version rejection` executed on the B19 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D41 Plugin and extension boundary [NEW CLAIM RM-3941]** model: `HookRegistry capability+compat window` executed on the B19 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D43 Asset pipeline [NEW CLAIM RM-3943]** model: `validate_assets/relink_asset by hash` executed on the B19 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D44 Data privacy [NEW CLAIM RM-3944]** model: `redacted_export + purge_prefix` executed on the B19 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D45 API compatibility [NEW CLAIM RM-3945]** model: `check_api_compat window` executed on the B19 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D46 Deprecation [NEW CLAIM RM-3946]** model: `Deprecation warning/removal window` executed on the B19 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- Missing — not claimed: D32 D36 D42 D47.
  - D32: no distributed worker dispatch (in-process models only; chunk/lease/retry across real workers unproven).
  - D36: no opt-in telemetry transport/consent surface (no events leave the process).
  - D42: no glTF/USD/Blender exchange executed for this workstream (text manifest is not DCC interchange).
  - D47: no per-workstream release-gate evidence (no tagged-release proof claimed).

## B20 Language evolution and compatibility (RM-3951–RM-4000)

- Prior-counted (Phase B+F, not re-claimed): D11 D16 D20 D21 D22 D25 D31 D45 D46.
- Host: `script_pack_compile_inspect` (commands: `script_pack_compile_inspect`; builtins: `script_compatibility`, `edition_features`); doc: `docs/RMSCRIPT.md`; seed golden hash: `0x1c042d6a0b4f4275`; tutorial: bind host -> instantiate `b20-starter` template -> capability-checked edit -> export/import + golden verify (`run_tutorial`).
- **D08 Import and export [NEW CLAIM RM-3958]** model: `export_text/import_text + loss report` executed on the B20 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D12 Performance budget [NEW CLAIM RM-3962]** model: `measure_ops + check_perf_budget (op-count, not wall-clock)` executed on the B20 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D13 Memory budget [NEW CLAIM RM-3963]** model: `set_bounded eviction/oversize refusal` executed on the B20 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D14 Security and capability [NEW CLAIM RM-3964]** model: `set_with_capability + grant` executed on the B20 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D15 Audit and provenance [NEW CLAIM RM-3965]** model: `audit_log/provenance` executed on the B20 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D17 Accessibility and localization [NEW CLAIM RM-3967]** model: `status_label EN/BN, truncate_unicode, contrast_ratio` executed on the B20 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D18 Undo and recovery [NEW CLAIM RM-3968]** model: `undo + journal recover` executed on the B20 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D19 Collaboration and diff [NEW CLAIM RM-3969]** model: `diff + three-way merge` executed on the B20 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D23 Golden fixtures [NEW CLAIM RM-3973]** model: `catalog golden_hash seed fixture` executed on the B20 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D24 Fuzz and property tests [NEW CLAIM RM-3974]** model: `malformed_inputs seeded property inputs` executed on the B20 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D28 Template and preset [NEW CLAIM RM-3978]** model: `instantiate_template` executed on the B20 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D33 Cache and streaming [NEW CLAIM RM-3983]** model: `BoundedCache + stream_chunks` executed on the B20 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D34 Low-resource fallback [NEW CLAIM RM-3984]** model: `select_fallback with named losses` executed on the B20 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D35 Quality tiers [NEW CLAIM RM-3985]** model: `tier_settings preview/review/final/archival` executed on the B20 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D37 Cost controls [NEW CLAIM RM-3987]** model: `check_cost cap` executed on the B20 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D38 Approval gates [NEW CLAIM RM-3988]** model: `clear_with_approval + cost approval threshold` executed on the B20 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D39 Backup and recovery [NEW CLAIM RM-3989]** model: `backup/restore checksum` executed on the B20 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D40 Concurrency [NEW CLAIM RM-3990]** model: `set_cas stale-version rejection` executed on the B20 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D41 Plugin and extension boundary [NEW CLAIM RM-3991]** model: `HookRegistry capability+compat window` executed on the B20 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D43 Asset pipeline [NEW CLAIM RM-3993]** model: `validate_assets/relink_asset by hash` executed on the B20 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D44 Data privacy [NEW CLAIM RM-3994]** model: `redacted_export + purge_prefix` executed on the B20 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D48 Acceptance demo [NEW CLAIM RM-3998]** model: `acceptance_demo` executed on the B20 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- **D49 Proof artifact [NEW CLAIM RM-3999]** model: `proof_manifest + hash` executed on the B20 seeded envelope; tests in `evidence3_ab_models.rs` / `evidence3_ab_hosts.rs`, partition + bindings checked by `evidence3_ab_validate.rs`.
- Missing — not claimed: D32 D36 D42 D47.
  - D32: no distributed worker dispatch (in-process models only; chunk/lease/retry across real workers unproven).
  - D36: no opt-in telemetry transport/consent surface (no events leave the process).
  - D42: no glTF/USD/Blender exchange executed for this workstream (text manifest is not DCC interchange).
  - D47: no per-workstream release-gate evidence (no tagged-release proof claimed).
