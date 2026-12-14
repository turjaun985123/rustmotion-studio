# Phase H writer 1 — Per-workstream real proof, domain A (A01–A20)

Branch `mega/h-a` off main `84f89c2` (ledger 2,917/10,000). Scope:
workstreams A01–A20 (RM-2001–3000), dimensions D08 and D11–D49.
New files only; nothing wired into `lib.rs` by this writer — the
integrator declares the `proof_a_*` modules, runs CI, and only then
may the ledger promote cells. No local builds/tests were run
(workspace law: GitHub Actions is the judge).

## Why this replaces the Phase G envelope

Phase G claimed 851 A+B cells on a generic seeded envelope (one model
set seeded with workstream id/title/host command; host resolved but
never executed) and the Phase G audit counted them zero
(`PROGRAM_STATUS.md`, Phase G counting method). This phase writes
the opposite shape for domain A: each workstream test builds a
workstream-specific fixture from the actual `agent_*` types,
executes the actual validators/commands, and pins golden output
values. Shared code (`proof_a_common.rs`) is only serde/digest/
backup/manifest/timing mechanics; it contains no workstream
evidence and no cell rests on it alone.

## Counting honesty

- Slice: 20 workstreams × 40 dimensions (D08, D11–D49) = 800 cells.
- Prior-counted (Phase B/E/F): **252**, listed per workstream, never re-claimed.
- **Newly claimed here: 220 cells** (explicit list in `docs/mega/h-a-cells.md`).
- Missing / not claimed: **328**, stated per workstream below.
- D30/D32/D36/D42/D47 claim zero: no web, distributed, telemetry,
  DCC or release proof exists in the agent modules.
- D12 = wall-clock budget over scaled real executions, not a
  hardware benchmark. D22/D31 = native in-process integration,
  not a live editor/GPU session. D27 = worked example executed
  in-test, not a separate tutorial page.
- The integrator may downgrade any cell it judges too mechanical
  (D08/D39/D49 share serde/digest mechanics); the `A0n Dxx` markers
  in the proof sources and `proof_a_validate.rs` make that audit
  mechanical. Generic deep-pack/envelope evidence is not used.

## A01 Agent skill routing and discovery (RM-2001–RM-2050)

- Fixture/execution: `builtin_catalog()` + `route`/`discover`/`validate_catalog`, real `agent_skill_apply` command; test `a01_routing_real_proof`.
- Prior-counted (not re-claimed): D11 D14 D15 D16 D17 D20 D21 D22 D25 D26 D27 D28 D31 D41 D45 D46 D48.
- **D08 Import and export [NEW CLAIM RM-2008]** — serde export/import of the real workstream value, byte-identical re-export, malformed import refused.
- **D12 Performance budget [NEW CLAIM RM-2012]** — wall-clock budget over scaled executions of the real function, result invariant at scale.
- **D18 Undo and recovery [NEW CLAIM RM-2018]** — recovery path executed (restore/reclaim/repair/rollback) with state intact.
- **D19 Collaboration and diff [NEW CLAIM RM-2019]** — real diff between two workstream states/grants/policies, differences named.
- **D23 Golden fixtures [NEW CLAIM RM-2023]** — pinned golden values from the fixture output.
- **D24 Fuzz and property tests [NEW CLAIM RM-2024]** — malformed/property sweep over the real parser/validator, refused by category.
- **D29 CLI surface [NEW CLAIM RM-2029]** — real session command executed + CLI path pinned from `cmdpack_agent::SPECS`.
- **D34 Low-resource fallback [NEW CLAIM RM-2034]** — low-resource/budget fallback with named losses.
- **D38 Approval gates [NEW CLAIM RM-2038]** — real approval/gate decision blocks or escalates.
- **D39 Backup and recovery [NEW CLAIM RM-2039]** — checksummed backup, corruption refused, restore re-validated by the workstream validator.
- **D40 Concurrency [NEW CLAIM RM-2040]** — order/stale-state/concurrency rejection by the real type.
- **D49 Proof artifact [NEW CLAIM RM-2049]** — proof manifest digest over the real export + pinned verdict fields, tamper detected.
- Missing — not claimed: D13 D30 D32 D33 D35 D36 D37 D42 D43 D44 D47.
  - D13: no memory bound enforced by this workstream.
  - D30: no web runtime surface.
  - D32: no distributed worker dispatch (in-process only).
  - D33: no cache/streaming surface in this workstream.
  - D35: no genuine quality-tier behaviour proven here.
  - D36: no opt-in telemetry transport/consent surface.
  - D37: no genuine cost accounting proven here.
  - D42: no glTF/USD/Blender exchange executed.
  - D43: no genuine asset-pipeline behaviour proven here.
  - D44: no genuine privacy/redaction surface proven here.
  - D47: no release-gate proof.

## A02 Natural-language production intent (RM-2051–RM-2100)

- Fixture/execution: `parse_intent` on fox-short requests, real `agent_intent_inspect`; test `a02_intent_real_proof`.
- Prior-counted (not re-claimed): D11 D13 D15 D16 D17 D21 D22 D25 D26 D27 D31 D48.
- **D08 Import and export [NEW CLAIM RM-2058]** — serde export/import of the real workstream value, byte-identical re-export, malformed import refused.
- **D12 Performance budget [NEW CLAIM RM-2062]** — wall-clock budget over scaled executions of the real function, result invariant at scale.
- **D14 Security and capability [NEW CLAIM RM-2064]** — fail-closed security behaviour of the real validator/policy.
- **D18 Undo and recovery [NEW CLAIM RM-2068]** — recovery path executed (restore/reclaim/repair/rollback) with state intact.
- **D23 Golden fixtures [NEW CLAIM RM-2073]** — pinned golden values from the fixture output.
- **D24 Fuzz and property tests [NEW CLAIM RM-2074]** — malformed/property sweep over the real parser/validator, refused by category.
- **D29 CLI surface [NEW CLAIM RM-2079]** — real session command executed + CLI path pinned from `cmdpack_agent::SPECS`.
- **D39 Backup and recovery [NEW CLAIM RM-2089]** — checksummed backup, corruption refused, restore re-validated by the workstream validator.
- **D44 Data privacy [NEW CLAIM RM-2094]** — secret-shaped text redacted by `redact_secrets`, surrounding content preserved.
- **D45 API compatibility [NEW CLAIM RM-2095]** — exported contract field names / schema version pinned.
- **D49 Proof artifact [NEW CLAIM RM-2099]** — proof manifest digest over the real export + pinned verdict fields, tamper detected.
- Missing — not claimed: D19 D20 D28 D30 D32 D33 D34 D35 D36 D37 D38 D40 D41 D42 D43 D46 D47.
  - D19: no collaboration/diff proof written here.
  - D20: no versioning/migration fixture proven here.
  - D28: no template/preset proven here.
  - D30: no web runtime surface.
  - D32: no distributed worker dispatch (in-process only).
  - D33: no cache/streaming surface in this workstream.
  - D34: no genuine low-resource fallback proven here.
  - D35: no genuine quality-tier behaviour proven here.
  - D36: no opt-in telemetry transport/consent surface.
  - D37: no genuine cost accounting proven here.
  - D38: no genuine approval gate proven here.
  - D40: no genuine concurrency/stale-state proof here.
  - D41: no genuine plugin/extension boundary proven here.
  - D42: no glTF/USD/Blender exchange executed.
  - D43: no genuine asset-pipeline behaviour proven here.
  - D46: no deprecation mechanism exists in the agent modules.
  - D47: no release-gate proof.

## A03 Agent planning and decomposition (RM-2101–RM-2150)

- Fixture/execution: `decompose_film` two-scene audio plan, budget caps, real `agent_plan_inspect|apply`; test `a03_planning_real_proof`.
- Prior-counted (not re-claimed): D11 D13 D14 D15 D16 D18 D21 D22 D25 D26 D27 D28 D31 D37 D38 D40 D48.
- **D08 Import and export [NEW CLAIM RM-2108]** — serde export/import of the real workstream value, byte-identical re-export, malformed import refused.
- **D12 Performance budget [NEW CLAIM RM-2112]** — wall-clock budget over scaled executions of the real function, result invariant at scale.
- **D17 Accessibility and localization [NEW CLAIM RM-2117]** — Bangla text / subtitle-contrast behaviour through the real type.
- **D23 Golden fixtures [NEW CLAIM RM-2123]** — pinned golden values from the fixture output.
- **D24 Fuzz and property tests [NEW CLAIM RM-2124]** — malformed/property sweep over the real parser/validator, refused by category.
- **D29 CLI surface [NEW CLAIM RM-2129]** — real session command executed + CLI path pinned from `cmdpack_agent::SPECS`.
- **D34 Low-resource fallback [NEW CLAIM RM-2134]** — low-resource/budget fallback with named losses.
- **D39 Backup and recovery [NEW CLAIM RM-2139]** — checksummed backup, corruption refused, restore re-validated by the workstream validator.
- **D41 Plugin and extension boundary [NEW CLAIM RM-2141]** — extension boundary: unregistered tool/builtin/skill refused, registered resolves.
- **D44 Data privacy [NEW CLAIM RM-2144]** — secret-shaped text redacted by `redact_secrets`, surrounding content preserved.
- **D45 API compatibility [NEW CLAIM RM-2145]** — exported contract field names / schema version pinned.
- **D49 Proof artifact [NEW CLAIM RM-2149]** — proof manifest digest over the real export + pinned verdict fields, tamper detected.
- Missing — not claimed: D19 D20 D30 D32 D33 D35 D36 D42 D43 D46 D47.
  - D19: no collaboration/diff proof written here.
  - D20: no versioning/migration fixture proven here.
  - D30: no web runtime surface.
  - D32: no distributed worker dispatch (in-process only).
  - D33: no cache/streaming surface in this workstream.
  - D35: no genuine quality-tier behaviour proven here.
  - D36: no opt-in telemetry transport/consent surface.
  - D42: no glTF/USD/Blender exchange executed.
  - D43: no genuine asset-pipeline behaviour proven here.
  - D46: no deprecation mechanism exists in the agent modules.
  - D47: no release-gate proof.

## A04 Typed command synthesis (RM-2151–RM-2200)

- Fixture/execution: `validate_tool_call`/`validate_edit_batch` over a typed tool catalog; test `a04_commands_real_proof`.
- Prior-counted (not re-claimed): D11 D13 D14 D15 D16 D18 D21 D22 D24 D25 D26 D27 D31.
- **D08 Import and export [NEW CLAIM RM-2158]** — serde export/import of the real workstream value, byte-identical re-export, malformed import refused.
- **D12 Performance budget [NEW CLAIM RM-2162]** — wall-clock budget over scaled executions of the real function, result invariant at scale.
- **D23 Golden fixtures [NEW CLAIM RM-2173]** — pinned golden values from the fixture output.
- **D39 Backup and recovery [NEW CLAIM RM-2189]** — checksummed backup, corruption refused, restore re-validated by the workstream validator.
- **D41 Plugin and extension boundary [NEW CLAIM RM-2191]** — extension boundary: unregistered tool/builtin/skill refused, registered resolves.
- **D43 Asset pipeline [NEW CLAIM RM-2193]** — asset identity/path/material/artifact handling in the real type.
- **D44 Data privacy [NEW CLAIM RM-2194]** — secret-shaped text redacted by `redact_secrets`, surrounding content preserved.
- **D48 Acceptance demo [NEW CLAIM RM-2198]** — end-to-end acceptance scenario for the workstream.
- **D49 Proof artifact [NEW CLAIM RM-2199]** — proof manifest digest over the real export + pinned verdict fields, tamper detected.
- Missing — not claimed: D17 D19 D20 D28 D29 D30 D32 D33 D34 D35 D36 D37 D38 D40 D42 D45 D46 D47.
  - D17: no localization/accessibility behaviour proven here.
  - D19: no collaboration/diff proof written here.
  - D20: no versioning/migration fixture proven here.
  - D28: no template/preset proven here.
  - D29: no CLI/session command exists for this workstream.
  - D30: no web runtime surface.
  - D32: no distributed worker dispatch (in-process only).
  - D33: no cache/streaming surface in this workstream.
  - D34: no genuine low-resource fallback proven here.
  - D35: no genuine quality-tier behaviour proven here.
  - D36: no opt-in telemetry transport/consent surface.
  - D37: no genuine cost accounting proven here.
  - D38: no genuine approval gate proven here.
  - D40: no genuine concurrency/stale-state proof here.
  - D42: no glTF/USD/Blender exchange executed.
  - D45: no API-compat contract pinned here.
  - D46: no deprecation mechanism exists in the agent modules.
  - D47: no release-gate proof.

## A05 RMScript generation and repair (RM-2201–RM-2250)

- Fixture/execution: `lint_rmscript`/`repair_decision` on starter+broken scripts, real `agent_script_lint_inspect`; test `a05_script_repair_real_proof`.
- Prior-counted (not re-claimed): D11 D12 D14 D17 D21 D22 D24 D25 D26 D27 D31.
- **D08 Import and export [NEW CLAIM RM-2208]** — serde export/import of the real workstream value, byte-identical re-export, malformed import refused.
- **D15 Audit and provenance [NEW CLAIM RM-2215]** — real `ProvenanceLog` hash chain over the workstream action, tamper detected.
- **D16 Observability [NEW CLAIM RM-2216]** — agent-readable status/counts derived from the real output.
- **D18 Undo and recovery [NEW CLAIM RM-2218]** — recovery path executed (restore/reclaim/repair/rollback) with state intact.
- **D19 Collaboration and diff [NEW CLAIM RM-2219]** — real diff between two workstream states/grants/policies, differences named.
- **D23 Golden fixtures [NEW CLAIM RM-2223]** — pinned golden values from the fixture output.
- **D28 Template and preset [NEW CLAIM RM-2228]** — reusable preset/template fixture executed and accepted.
- **D29 CLI surface [NEW CLAIM RM-2229]** — real session command executed + CLI path pinned from `cmdpack_agent::SPECS`.
- **D39 Backup and recovery [NEW CLAIM RM-2239]** — checksummed backup, corruption refused, restore re-validated by the workstream validator.
- **D41 Plugin and extension boundary [NEW CLAIM RM-2241]** — extension boundary: unregistered tool/builtin/skill refused, registered resolves.
- **D44 Data privacy [NEW CLAIM RM-2244]** — secret-shaped text redacted by `redact_secrets`, surrounding content preserved.
- **D45 API compatibility [NEW CLAIM RM-2245]** — exported contract field names / schema version pinned.
- **D48 Acceptance demo [NEW CLAIM RM-2248]** — end-to-end acceptance scenario for the workstream.
- **D49 Proof artifact [NEW CLAIM RM-2249]** — proof manifest digest over the real export + pinned verdict fields, tamper detected.
- Missing — not claimed: D13 D20 D30 D32 D33 D34 D35 D36 D37 D38 D40 D42 D43 D46 D47.
  - D13: no memory bound enforced by this workstream.
  - D20: no versioning/migration fixture proven here.
  - D30: no web runtime surface.
  - D32: no distributed worker dispatch (in-process only).
  - D33: no cache/streaming surface in this workstream.
  - D34: no genuine low-resource fallback proven here.
  - D35: no genuine quality-tier behaviour proven here.
  - D36: no opt-in telemetry transport/consent surface.
  - D37: no genuine cost accounting proven here.
  - D38: no genuine approval gate proven here.
  - D40: no genuine concurrency/stale-state proof here.
  - D42: no glTF/USD/Blender exchange executed.
  - D43: no genuine asset-pipeline behaviour proven here.
  - D46: no deprecation mechanism exists in the agent modules.
  - D47: no release-gate proof.

## A06 Visual grounding and reference analysis (RM-2251–RM-2300)

- Fixture/execution: `evaluate_constraints` reference preset (coverage/hue/luminance) + critique integration; test `a06_grounding_real_proof`.
- Prior-counted (not re-claimed): D11 D15 D16 D21 D24 D25 D26.
- **D08 Import and export [NEW CLAIM RM-2258]** — serde export/import of the real workstream value, byte-identical re-export, malformed import refused.
- **D12 Performance budget [NEW CLAIM RM-2262]** — wall-clock budget over scaled executions of the real function, result invariant at scale.
- **D14 Security and capability [NEW CLAIM RM-2264]** — fail-closed security behaviour of the real validator/policy.
- **D17 Accessibility and localization [NEW CLAIM RM-2267]** — Bangla text / subtitle-contrast behaviour through the real type.
- **D22 Integration tests [NEW CLAIM RM-2272]** — native integration between real `agent_*` modules/commands.
- **D23 Golden fixtures [NEW CLAIM RM-2273]** — pinned golden values from the fixture output.
- **D27 Tutorial and example [NEW CLAIM RM-2277]** — worked example executed end to end in the test (narrated in fixture line).
- **D28 Template and preset [NEW CLAIM RM-2278]** — reusable preset/template fixture executed and accepted.
- **D31 Native runtime surface [NEW CLAIM RM-2281]** — native in-process execution path (no browser/GPU surface).
- **D39 Backup and recovery [NEW CLAIM RM-2289]** — checksummed backup, corruption refused, restore re-validated by the workstream validator.
- **D43 Asset pipeline [NEW CLAIM RM-2293]** — asset identity/path/material/artifact handling in the real type.
- **D48 Acceptance demo [NEW CLAIM RM-2298]** — end-to-end acceptance scenario for the workstream.
- **D49 Proof artifact [NEW CLAIM RM-2299]** — proof manifest digest over the real export + pinned verdict fields, tamper detected.
- Missing — not claimed: D13 D18 D19 D20 D29 D30 D32 D33 D34 D35 D36 D37 D38 D40 D41 D42 D44 D45 D46 D47.
  - D13: no memory bound enforced by this workstream.
  - D18: no undo/recovery proof written here.
  - D19: no collaboration/diff proof written here.
  - D20: no versioning/migration fixture proven here.
  - D29: no CLI/session command exists for this workstream.
  - D30: no web runtime surface.
  - D32: no distributed worker dispatch (in-process only).
  - D33: no cache/streaming surface in this workstream.
  - D34: no genuine low-resource fallback proven here.
  - D35: no genuine quality-tier behaviour proven here.
  - D36: no opt-in telemetry transport/consent surface.
  - D37: no genuine cost accounting proven here.
  - D38: no genuine approval gate proven here.
  - D40: no genuine concurrency/stale-state proof here.
  - D41: no genuine plugin/extension boundary proven here.
  - D42: no glTF/USD/Blender exchange executed.
  - D44: no genuine privacy/redaction surface proven here.
  - D45: no API-compat contract pinned here.
  - D46: no deprecation mechanism exists in the agent modules.
  - D47: no release-gate proof.

## A07 Scene inspection and reasoning (RM-2301–RM-2350)

- Fixture/execution: `summarize_scene`/`descendants`/`blast_radius`/`material_users` on fox scene; test `a07_scene_real_proof`.
- Prior-counted (not re-claimed): D11 D14 D16 D19 D21 D22 D25 D26 D27 D31.
- **D08 Import and export [NEW CLAIM RM-2308]** — serde export/import of the real workstream value, byte-identical re-export, malformed import refused.
- **D12 Performance budget [NEW CLAIM RM-2312]** — wall-clock budget over scaled executions of the real function, result invariant at scale.
- **D15 Audit and provenance [NEW CLAIM RM-2315]** — real `ProvenanceLog` hash chain over the workstream action, tamper detected.
- **D17 Accessibility and localization [NEW CLAIM RM-2317]** — Bangla text / subtitle-contrast behaviour through the real type.
- **D23 Golden fixtures [NEW CLAIM RM-2323]** — pinned golden values from the fixture output.
- **D24 Fuzz and property tests [NEW CLAIM RM-2324]** — malformed/property sweep over the real parser/validator, refused by category.
- **D39 Backup and recovery [NEW CLAIM RM-2339]** — checksummed backup, corruption refused, restore re-validated by the workstream validator.
- **D43 Asset pipeline [NEW CLAIM RM-2343]** — asset identity/path/material/artifact handling in the real type.
- **D48 Acceptance demo [NEW CLAIM RM-2348]** — end-to-end acceptance scenario for the workstream.
- **D49 Proof artifact [NEW CLAIM RM-2349]** — proof manifest digest over the real export + pinned verdict fields, tamper detected.
- Missing — not claimed: D13 D18 D20 D28 D29 D30 D32 D33 D34 D35 D36 D37 D38 D40 D41 D42 D44 D45 D46 D47.
  - D13: no memory bound enforced by this workstream.
  - D18: no undo/recovery proof written here.
  - D20: no versioning/migration fixture proven here.
  - D28: no template/preset proven here.
  - D29: no CLI/session command exists for this workstream.
  - D30: no web runtime surface.
  - D32: no distributed worker dispatch (in-process only).
  - D33: no cache/streaming surface in this workstream.
  - D34: no genuine low-resource fallback proven here.
  - D35: no genuine quality-tier behaviour proven here.
  - D36: no opt-in telemetry transport/consent surface.
  - D37: no genuine cost accounting proven here.
  - D38: no genuine approval gate proven here.
  - D40: no genuine concurrency/stale-state proof here.
  - D41: no genuine plugin/extension boundary proven here.
  - D42: no glTF/USD/Blender exchange executed.
  - D44: no genuine privacy/redaction surface proven here.
  - D45: no API-compat contract pinned here.
  - D46: no deprecation mechanism exists in the agent modules.
  - D47: no release-gate proof.

## A08 Rig and animation reasoning (RM-2351–RM-2400)

- Fixture/execution: `inspect_rig`/`chain_reach`/`ik_reachable`/weights/pose/`retarget_report` on fox rig; test `a08_rig_real_proof`.
- Prior-counted (not re-claimed): D11 D14 D16 D21 D22 D25 D26 D27 D31 D42.
- **D08 Import and export [NEW CLAIM RM-2358]** — serde export/import of the real workstream value, byte-identical re-export, malformed import refused.
- **D12 Performance budget [NEW CLAIM RM-2362]** — wall-clock budget over scaled executions of the real function, result invariant at scale.
- **D13 Memory budget [NEW CLAIM RM-2363]** — real influence/memory bound enforced by the workstream validator.
- **D15 Audit and provenance [NEW CLAIM RM-2365]** — real `ProvenanceLog` hash chain over the workstream action, tamper detected.
- **D17 Accessibility and localization [NEW CLAIM RM-2367]** — Bangla text / subtitle-contrast behaviour through the real type.
- **D19 Collaboration and diff [NEW CLAIM RM-2369]** — real diff between two workstream states/grants/policies, differences named.
- **D23 Golden fixtures [NEW CLAIM RM-2373]** — pinned golden values from the fixture output.
- **D24 Fuzz and property tests [NEW CLAIM RM-2374]** — malformed/property sweep over the real parser/validator, refused by category.
- **D39 Backup and recovery [NEW CLAIM RM-2389]** — checksummed backup, corruption refused, restore re-validated by the workstream validator.
- **D48 Acceptance demo [NEW CLAIM RM-2398]** — end-to-end acceptance scenario for the workstream.
- **D49 Proof artifact [NEW CLAIM RM-2399]** — proof manifest digest over the real export + pinned verdict fields, tamper detected.
- Missing — not claimed: D18 D20 D28 D29 D30 D32 D33 D34 D35 D36 D37 D38 D40 D41 D43 D44 D45 D46 D47.
  - D18: no undo/recovery proof written here.
  - D20: no versioning/migration fixture proven here.
  - D28: no template/preset proven here.
  - D29: no CLI/session command exists for this workstream.
  - D30: no web runtime surface.
  - D32: no distributed worker dispatch (in-process only).
  - D33: no cache/streaming surface in this workstream.
  - D34: no genuine low-resource fallback proven here.
  - D35: no genuine quality-tier behaviour proven here.
  - D36: no opt-in telemetry transport/consent surface.
  - D37: no genuine cost accounting proven here.
  - D38: no genuine approval gate proven here.
  - D40: no genuine concurrency/stale-state proof here.
  - D41: no genuine plugin/extension boundary proven here.
  - D43: no genuine asset-pipeline behaviour proven here.
  - D44: no genuine privacy/redaction surface proven here.
  - D45: no API-compat contract pinned here.
  - D46: no deprecation mechanism exists in the agent modules.
  - D47: no release-gate proof.

## A09 Preview critique and iteration (RM-2401–RM-2450)

- Fixture/execution: `critique_preview`/`iteration_decision` on good/dark/unreadable previews; test `a09_critique_real_proof`.
- Prior-counted (not re-claimed): D11 D12 D14 D16 D21 D22 D23 D24 D25 D26 D27 D31 D35 D37 D49.
- **D08 Import and export [NEW CLAIM RM-2408]** — serde export/import of the real workstream value, byte-identical re-export, malformed import refused.
- **D17 Accessibility and localization [NEW CLAIM RM-2417]** — Bangla text / subtitle-contrast behaviour through the real type.
- **D19 Collaboration and diff [NEW CLAIM RM-2419]** — real diff between two workstream states/grants/policies, differences named.
- **D28 Template and preset [NEW CLAIM RM-2428]** — reusable preset/template fixture executed and accepted.
- **D38 Approval gates [NEW CLAIM RM-2438]** — real approval/gate decision blocks or escalates.
- **D39 Backup and recovery [NEW CLAIM RM-2439]** — checksummed backup, corruption refused, restore re-validated by the workstream validator.
- **D43 Asset pipeline [NEW CLAIM RM-2443]** — asset identity/path/material/artifact handling in the real type.
- **D44 Data privacy [NEW CLAIM RM-2444]** — secret-shaped text redacted by `redact_secrets`, surrounding content preserved.
- **D48 Acceptance demo [NEW CLAIM RM-2448]** — end-to-end acceptance scenario for the workstream.
- Missing — not claimed: D13 D15 D18 D20 D29 D30 D32 D33 D34 D36 D40 D41 D42 D45 D46 D47.
  - D13: no memory bound enforced by this workstream.
  - D15: no provenance proof written here.
  - D18: no undo/recovery proof written here.
  - D20: no versioning/migration fixture proven here.
  - D29: no CLI/session command exists for this workstream.
  - D30: no web runtime surface.
  - D32: no distributed worker dispatch (in-process only).
  - D33: no cache/streaming surface in this workstream.
  - D34: no genuine low-resource fallback proven here.
  - D36: no opt-in telemetry transport/consent surface.
  - D40: no genuine concurrency/stale-state proof here.
  - D41: no genuine plugin/extension boundary proven here.
  - D42: no glTF/USD/Blender exchange executed.
  - D45: no API-compat contract pinned here.
  - D46: no deprecation mechanism exists in the agent modules.
  - D47: no release-gate proof.

## A10 Multi-agent coordination (RM-2451–RM-2500)

- Fixture/execution: presence/`duplicate_claims`/`LeaseTable`/`ActivityFeed`/`select_context`; test `a10_coordination_real_proof`.
- Prior-counted (not re-claimed): D11 D13 D14 D15 D16 D19 D21 D22 D25 D26 D27 D31 D33 D40.
- **D08 Import and export [NEW CLAIM RM-2458]** — serde export/import of the real workstream value, byte-identical re-export, malformed import refused.
- **D12 Performance budget [NEW CLAIM RM-2462]** — wall-clock budget over scaled executions of the real function, result invariant at scale.
- **D17 Accessibility and localization [NEW CLAIM RM-2467]** — Bangla text / subtitle-contrast behaviour through the real type.
- **D18 Undo and recovery [NEW CLAIM RM-2468]** — recovery path executed (restore/reclaim/repair/rollback) with state intact.
- **D23 Golden fixtures [NEW CLAIM RM-2473]** — pinned golden values from the fixture output.
- **D24 Fuzz and property tests [NEW CLAIM RM-2474]** — malformed/property sweep over the real parser/validator, refused by category.
- **D34 Low-resource fallback [NEW CLAIM RM-2484]** — low-resource/budget fallback with named losses.
- **D37 Cost controls [NEW CLAIM RM-2487]** — real cost accounting (tokens/tool calls/ticks) reported and bounded.
- **D39 Backup and recovery [NEW CLAIM RM-2489]** — checksummed backup, corruption refused, restore re-validated by the workstream validator.
- **D44 Data privacy [NEW CLAIM RM-2494]** — secret-shaped text redacted by `redact_secrets`, surrounding content preserved.
- **D48 Acceptance demo [NEW CLAIM RM-2498]** — end-to-end acceptance scenario for the workstream.
- **D49 Proof artifact [NEW CLAIM RM-2499]** — proof manifest digest over the real export + pinned verdict fields, tamper detected.
- Missing — not claimed: D20 D28 D29 D30 D32 D35 D36 D38 D41 D42 D43 D45 D46 D47.
  - D20: no versioning/migration fixture proven here.
  - D28: no template/preset proven here.
  - D29: no CLI/session command exists for this workstream.
  - D30: no web runtime surface.
  - D32: no distributed worker dispatch (in-process only).
  - D35: no genuine quality-tier behaviour proven here.
  - D36: no opt-in telemetry transport/consent surface.
  - D38: no genuine approval gate proven here.
  - D41: no genuine plugin/extension boundary proven here.
  - D42: no glTF/USD/Blender exchange executed.
  - D43: no genuine asset-pipeline behaviour proven here.
  - D45: no API-compat contract pinned here.
  - D46: no deprecation mechanism exists in the agent modules.
  - D47: no release-gate proof.

## A11 Agent memory and session continuity (RM-2501–RM-2550)

- Fixture/execution: `validate_checkpoint`/`select_context`/feed/lease resume scenario; test `a11_memory_real_proof`.
- Prior-counted (not re-claimed): D11 D13 D18 D20 D21 D25 D26 D33 D34 D39 D44.
- **D08 Import and export [NEW CLAIM RM-2508]** — serde export/import of the real workstream value, byte-identical re-export, malformed import refused.
- **D12 Performance budget [NEW CLAIM RM-2512]** — wall-clock budget over scaled executions of the real function, result invariant at scale.
- **D14 Security and capability [NEW CLAIM RM-2514]** — fail-closed security behaviour of the real validator/policy.
- **D15 Audit and provenance [NEW CLAIM RM-2515]** — real `ProvenanceLog` hash chain over the workstream action, tamper detected.
- **D16 Observability [NEW CLAIM RM-2516]** — agent-readable status/counts derived from the real output.
- **D22 Integration tests [NEW CLAIM RM-2522]** — native integration between real `agent_*` modules/commands.
- **D23 Golden fixtures [NEW CLAIM RM-2523]** — pinned golden values from the fixture output.
- **D24 Fuzz and property tests [NEW CLAIM RM-2524]** — malformed/property sweep over the real parser/validator, refused by category.
- **D27 Tutorial and example [NEW CLAIM RM-2527]** — worked example executed end to end in the test (narrated in fixture line).
- **D31 Native runtime surface [NEW CLAIM RM-2531]** — native in-process execution path (no browser/GPU surface).
- **D37 Cost controls [NEW CLAIM RM-2537]** — real cost accounting (tokens/tool calls/ticks) reported and bounded.
- **D40 Concurrency [NEW CLAIM RM-2540]** — order/stale-state/concurrency rejection by the real type.
- **D48 Acceptance demo [NEW CLAIM RM-2548]** — end-to-end acceptance scenario for the workstream.
- **D49 Proof artifact [NEW CLAIM RM-2549]** — proof manifest digest over the real export + pinned verdict fields, tamper detected.
- Missing — not claimed: D17 D19 D28 D29 D30 D32 D35 D36 D38 D41 D42 D43 D45 D46 D47.
  - D17: no localization/accessibility behaviour proven here.
  - D19: no collaboration/diff proof written here.
  - D28: no template/preset proven here.
  - D29: no CLI/session command exists for this workstream.
  - D30: no web runtime surface.
  - D32: no distributed worker dispatch (in-process only).
  - D35: no genuine quality-tier behaviour proven here.
  - D36: no opt-in telemetry transport/consent surface.
  - D38: no genuine approval gate proven here.
  - D41: no genuine plugin/extension boundary proven here.
  - D42: no glTF/USD/Blender exchange executed.
  - D43: no genuine asset-pipeline behaviour proven here.
  - D45: no API-compat contract pinned here.
  - D46: no deprecation mechanism exists in the agent modules.
  - D47: no release-gate proof.

## A12 Human approval and intervention (RM-2551–RM-2600)

- Fixture/execution: `decide` policy matrix, `ApprovalRequest` lifecycle, `DiffProposal`; test `a12_approval_real_proof`.
- Prior-counted (not re-claimed): D11 D14 D15 D16 D18 D19 D21 D22 D25 D26 D27 D31 D37 D38 D39 D40.
- **D08 Import and export [NEW CLAIM RM-2558]** — serde export/import of the real workstream value, byte-identical re-export, malformed import refused.
- **D12 Performance budget [NEW CLAIM RM-2562]** — wall-clock budget over scaled executions of the real function, result invariant at scale.
- **D17 Accessibility and localization [NEW CLAIM RM-2567]** — Bangla text / subtitle-contrast behaviour through the real type.
- **D23 Golden fixtures [NEW CLAIM RM-2573]** — pinned golden values from the fixture output.
- **D24 Fuzz and property tests [NEW CLAIM RM-2574]** — malformed/property sweep over the real parser/validator, refused by category.
- **D35 Quality tiers [NEW CLAIM RM-2585]** — real tier/policy levels with different outcomes per tier.
- **D44 Data privacy [NEW CLAIM RM-2594]** — secret-shaped text redacted by `redact_secrets`, surrounding content preserved.
- **D48 Acceptance demo [NEW CLAIM RM-2598]** — end-to-end acceptance scenario for the workstream.
- **D49 Proof artifact [NEW CLAIM RM-2599]** — proof manifest digest over the real export + pinned verdict fields, tamper detected.
- Missing — not claimed: D13 D20 D28 D29 D30 D32 D33 D34 D36 D41 D42 D43 D45 D46 D47.
  - D13: no memory bound enforced by this workstream.
  - D20: no versioning/migration fixture proven here.
  - D28: no template/preset proven here.
  - D29: no CLI/session command exists for this workstream.
  - D30: no web runtime surface.
  - D32: no distributed worker dispatch (in-process only).
  - D33: no cache/streaming surface in this workstream.
  - D34: no genuine low-resource fallback proven here.
  - D36: no opt-in telemetry transport/consent surface.
  - D41: no genuine plugin/extension boundary proven here.
  - D42: no glTF/USD/Blender exchange executed.
  - D43: no genuine asset-pipeline behaviour proven here.
  - D45: no API-compat contract pinned here.
  - D46: no deprecation mechanism exists in the agent modules.
  - D47: no release-gate proof.

## A13 Agent safety and prompt-injection defense (RM-2601–RM-2650)

- Fixture/execution: `scan_untrusted`/`redact_secrets`/provenance/`recovery_action`, real `agent_safety_inspect`; test `a13_safety_real_proof`.
- Prior-counted (not re-claimed): D11 D13 D14 D15 D16 D17 D21 D22 D24 D25 D26 D27 D31 D44 D48.
- **D08 Import and export [NEW CLAIM RM-2608]** — serde export/import of the real workstream value, byte-identical re-export, malformed import refused.
- **D12 Performance budget [NEW CLAIM RM-2612]** — wall-clock budget over scaled executions of the real function, result invariant at scale.
- **D18 Undo and recovery [NEW CLAIM RM-2618]** — recovery path executed (restore/reclaim/repair/rollback) with state intact.
- **D23 Golden fixtures [NEW CLAIM RM-2623]** — pinned golden values from the fixture output.
- **D29 CLI surface [NEW CLAIM RM-2629]** — real session command executed + CLI path pinned from `cmdpack_agent::SPECS`.
- **D33 Cache and streaming [NEW CLAIM RM-2633]** — bounded/truncating input handling at the named cap.
- **D35 Quality tiers [NEW CLAIM RM-2635]** — real tier/policy levels with different outcomes per tier.
- **D38 Approval gates [NEW CLAIM RM-2638]** — real approval/gate decision blocks or escalates.
- **D39 Backup and recovery [NEW CLAIM RM-2639]** — checksummed backup, corruption refused, restore re-validated by the workstream validator.
- **D40 Concurrency [NEW CLAIM RM-2640]** — order/stale-state/concurrency rejection by the real type.
- **D45 API compatibility [NEW CLAIM RM-2645]** — exported contract field names / schema version pinned.
- **D49 Proof artifact [NEW CLAIM RM-2649]** — proof manifest digest over the real export + pinned verdict fields, tamper detected.
- Missing — not claimed: D19 D20 D28 D30 D32 D34 D36 D37 D41 D42 D43 D46 D47.
  - D19: no collaboration/diff proof written here.
  - D20: no versioning/migration fixture proven here.
  - D28: no template/preset proven here.
  - D30: no web runtime surface.
  - D32: no distributed worker dispatch (in-process only).
  - D34: no genuine low-resource fallback proven here.
  - D36: no opt-in telemetry transport/consent surface.
  - D37: no genuine cost accounting proven here.
  - D41: no genuine plugin/extension boundary proven here.
  - D42: no glTF/USD/Blender exchange executed.
  - D43: no genuine asset-pipeline behaviour proven here.
  - D46: no deprecation mechanism exists in the agent modules.
  - D47: no release-gate proof.

## A14 Agent evaluation and benchmarks (RM-2651–RM-2700)

- Fixture/execution: `summarize_eval`/`compare_eval` over cases produced by real routing/safety checks; test `a14_eval_real_proof`.
- Prior-counted (not re-claimed): D11 D15 D16 D19 D21 D24 D25 D26 D49.
- **D08 Import and export [NEW CLAIM RM-2658]** — serde export/import of the real workstream value, byte-identical re-export, malformed import refused.
- **D12 Performance budget [NEW CLAIM RM-2662]** — wall-clock budget over scaled executions of the real function, result invariant at scale.
- **D22 Integration tests [NEW CLAIM RM-2672]** — native integration between real `agent_*` modules/commands.
- **D23 Golden fixtures [NEW CLAIM RM-2673]** — pinned golden values from the fixture output.
- **D27 Tutorial and example [NEW CLAIM RM-2677]** — worked example executed end to end in the test (narrated in fixture line).
- **D31 Native runtime surface [NEW CLAIM RM-2681]** — native in-process execution path (no browser/GPU surface).
- **D37 Cost controls [NEW CLAIM RM-2687]** — real cost accounting (tokens/tool calls/ticks) reported and bounded.
- **D39 Backup and recovery [NEW CLAIM RM-2689]** — checksummed backup, corruption refused, restore re-validated by the workstream validator.
- **D48 Acceptance demo [NEW CLAIM RM-2698]** — end-to-end acceptance scenario for the workstream.
- Missing — not claimed: D13 D14 D17 D18 D20 D28 D29 D30 D32 D33 D34 D35 D36 D38 D40 D41 D42 D43 D44 D45 D46 D47.
  - D13: no memory bound enforced by this workstream.
  - D14: no security/capability proof written here.
  - D17: no localization/accessibility behaviour proven here.
  - D18: no undo/recovery proof written here.
  - D20: no versioning/migration fixture proven here.
  - D28: no template/preset proven here.
  - D29: no CLI/session command exists for this workstream.
  - D30: no web runtime surface.
  - D32: no distributed worker dispatch (in-process only).
  - D33: no cache/streaming surface in this workstream.
  - D34: no genuine low-resource fallback proven here.
  - D35: no genuine quality-tier behaviour proven here.
  - D36: no opt-in telemetry transport/consent surface.
  - D38: no genuine approval gate proven here.
  - D40: no genuine concurrency/stale-state proof here.
  - D41: no genuine plugin/extension boundary proven here.
  - D42: no glTF/USD/Blender exchange executed.
  - D43: no genuine asset-pipeline behaviour proven here.
  - D44: no genuine privacy/redaction surface proven here.
  - D45: no API-compat contract pinned here.
  - D46: no deprecation mechanism exists in the agent modules.
  - D47: no release-gate proof.

## A15 Agent tool observability (RM-2701–RM-2750)

- Fixture/execution: `summarize_trace` over plan/lint/render/publish spans; test `a15_observability_real_proof`.
- Prior-counted (not re-claimed): D11 D12 D14 D15 D16 D21 D22 D24 D25 D26 D27 D31 D44.
- **D08 Import and export [NEW CLAIM RM-2708]** — serde export/import of the real workstream value, byte-identical re-export, malformed import refused.
- **D19 Collaboration and diff [NEW CLAIM RM-2719]** — real diff between two workstream states/grants/policies, differences named.
- **D23 Golden fixtures [NEW CLAIM RM-2723]** — pinned golden values from the fixture output.
- **D37 Cost controls [NEW CLAIM RM-2737]** — real cost accounting (tokens/tool calls/ticks) reported and bounded.
- **D38 Approval gates [NEW CLAIM RM-2738]** — real approval/gate decision blocks or escalates.
- **D39 Backup and recovery [NEW CLAIM RM-2739]** — checksummed backup, corruption refused, restore re-validated by the workstream validator.
- **D48 Acceptance demo [NEW CLAIM RM-2748]** — end-to-end acceptance scenario for the workstream.
- **D49 Proof artifact [NEW CLAIM RM-2749]** — proof manifest digest over the real export + pinned verdict fields, tamper detected.
- Missing — not claimed: D13 D17 D18 D20 D28 D29 D30 D32 D33 D34 D35 D36 D40 D41 D42 D43 D45 D46 D47.
  - D13: no memory bound enforced by this workstream.
  - D17: no localization/accessibility behaviour proven here.
  - D18: no undo/recovery proof written here.
  - D20: no versioning/migration fixture proven here.
  - D28: no template/preset proven here.
  - D29: no CLI/session command exists for this workstream.
  - D30: no web runtime surface.
  - D32: no distributed worker dispatch (in-process only).
  - D33: no cache/streaming surface in this workstream.
  - D34: no genuine low-resource fallback proven here.
  - D35: no genuine quality-tier behaviour proven here.
  - D36: no opt-in telemetry transport/consent surface.
  - D40: no genuine concurrency/stale-state proof here.
  - D41: no genuine plugin/extension boundary proven here.
  - D42: no glTF/USD/Blender exchange executed.
  - D43: no genuine asset-pipeline behaviour proven here.
  - D45: no API-compat contract pinned here.
  - D46: no deprecation mechanism exists in the agent modules.
  - D47: no release-gate proof.

## A16 Autonomous QA and regression triage (RM-2751–RM-2800)

- Fixture/execution: `triage_observations`/`qa_gate` on sharpness/rig/contrast/subtitle metrics; test `a16_qa_triage_real_proof`.
- Prior-counted (not re-claimed): D11 D14 D16 D21 D22 D24 D25 D26 D27 D31 D49.
- **D08 Import and export [NEW CLAIM RM-2758]** — serde export/import of the real workstream value, byte-identical re-export, malformed import refused.
- **D12 Performance budget [NEW CLAIM RM-2762]** — wall-clock budget over scaled executions of the real function, result invariant at scale.
- **D15 Audit and provenance [NEW CLAIM RM-2765]** — real `ProvenanceLog` hash chain over the workstream action, tamper detected.
- **D17 Accessibility and localization [NEW CLAIM RM-2767]** — Bangla text / subtitle-contrast behaviour through the real type.
- **D23 Golden fixtures [NEW CLAIM RM-2773]** — pinned golden values from the fixture output.
- **D38 Approval gates [NEW CLAIM RM-2788]** — real approval/gate decision blocks or escalates.
- **D39 Backup and recovery [NEW CLAIM RM-2789]** — checksummed backup, corruption refused, restore re-validated by the workstream validator.
- **D44 Data privacy [NEW CLAIM RM-2794]** — secret-shaped text redacted by `redact_secrets`, surrounding content preserved.
- **D48 Acceptance demo [NEW CLAIM RM-2798]** — end-to-end acceptance scenario for the workstream.
- Missing — not claimed: D13 D18 D19 D20 D28 D29 D30 D32 D33 D34 D35 D36 D37 D40 D41 D42 D43 D45 D46 D47.
  - D13: no memory bound enforced by this workstream.
  - D18: no undo/recovery proof written here.
  - D19: no collaboration/diff proof written here.
  - D20: no versioning/migration fixture proven here.
  - D28: no template/preset proven here.
  - D29: no CLI/session command exists for this workstream.
  - D30: no web runtime surface.
  - D32: no distributed worker dispatch (in-process only).
  - D33: no cache/streaming surface in this workstream.
  - D34: no genuine low-resource fallback proven here.
  - D35: no genuine quality-tier behaviour proven here.
  - D36: no opt-in telemetry transport/consent surface.
  - D37: no genuine cost accounting proven here.
  - D40: no genuine concurrency/stale-state proof here.
  - D41: no genuine plugin/extension boundary proven here.
  - D42: no glTF/USD/Blender exchange executed.
  - D43: no genuine asset-pipeline behaviour proven here.
  - D45: no API-compat contract pinned here.
  - D46: no deprecation mechanism exists in the agent modules.
  - D47: no release-gate proof.

## A17 Agent-driven asset research and licensing (RM-2801–RM-2850)

- Fixture/execution: `judge_asset` across distribution policies + asset-scout routing; test `a17_licensing_real_proof`.
- Prior-counted (not re-claimed): D08 D11 D14 D15 D16 D21 D22 D25 D26 D31 D42 D43.
- **D12 Performance budget [NEW CLAIM RM-2812]** — wall-clock budget over scaled executions of the real function, result invariant at scale.
- **D17 Accessibility and localization [NEW CLAIM RM-2817]** — Bangla text / subtitle-contrast behaviour through the real type.
- **D23 Golden fixtures [NEW CLAIM RM-2823]** — pinned golden values from the fixture output.
- **D24 Fuzz and property tests [NEW CLAIM RM-2824]** — malformed/property sweep over the real parser/validator, refused by category.
- **D27 Tutorial and example [NEW CLAIM RM-2827]** — worked example executed end to end in the test (narrated in fixture line).
- **D35 Quality tiers [NEW CLAIM RM-2835]** — real tier/policy levels with different outcomes per tier.
- **D39 Backup and recovery [NEW CLAIM RM-2839]** — checksummed backup, corruption refused, restore re-validated by the workstream validator.
- **D44 Data privacy [NEW CLAIM RM-2844]** — secret-shaped text redacted by `redact_secrets`, surrounding content preserved.
- **D48 Acceptance demo [NEW CLAIM RM-2848]** — end-to-end acceptance scenario for the workstream.
- **D49 Proof artifact [NEW CLAIM RM-2849]** — proof manifest digest over the real export + pinned verdict fields, tamper detected.
- Missing — not claimed: D13 D18 D19 D20 D28 D29 D30 D32 D33 D34 D36 D37 D38 D40 D41 D45 D46 D47.
  - D13: no memory bound enforced by this workstream.
  - D18: no undo/recovery proof written here.
  - D19: no collaboration/diff proof written here.
  - D20: no versioning/migration fixture proven here.
  - D28: no template/preset proven here.
  - D29: no CLI/session command exists for this workstream.
  - D30: no web runtime surface.
  - D32: no distributed worker dispatch (in-process only).
  - D33: no cache/streaming surface in this workstream.
  - D34: no genuine low-resource fallback proven here.
  - D36: no opt-in telemetry transport/consent surface.
  - D37: no genuine cost accounting proven here.
  - D38: no genuine approval gate proven here.
  - D40: no genuine concurrency/stale-state proof here.
  - D41: no genuine plugin/extension boundary proven here.
  - D45: no API-compat contract pinned here.
  - D46: no deprecation mechanism exists in the agent modules.
  - D47: no release-gate proof.

## A18 Agent-driven production scheduling (RM-2851–RM-2900)

- Fixture/execution: `decompose_film` + `schedule_within_budget`/`budget_report` diff; test `a18_scheduling_real_proof`.
- Prior-counted (not re-claimed): D11 D12 D13 D14 D15 D16 D18 D21 D22 D25 D26 D27 D28 D31 D37 D38 D40.
- **D08 Import and export [NEW CLAIM RM-2858]** — serde export/import of the real workstream value, byte-identical re-export, malformed import refused.
- **D17 Accessibility and localization [NEW CLAIM RM-2867]** — Bangla text / subtitle-contrast behaviour through the real type.
- **D19 Collaboration and diff [NEW CLAIM RM-2869]** — real diff between two workstream states/grants/policies, differences named.
- **D23 Golden fixtures [NEW CLAIM RM-2873]** — pinned golden values from the fixture output.
- **D24 Fuzz and property tests [NEW CLAIM RM-2874]** — malformed/property sweep over the real parser/validator, refused by category.
- **D39 Backup and recovery [NEW CLAIM RM-2889]** — checksummed backup, corruption refused, restore re-validated by the workstream validator.
- **D44 Data privacy [NEW CLAIM RM-2894]** — secret-shaped text redacted by `redact_secrets`, surrounding content preserved.
- **D48 Acceptance demo [NEW CLAIM RM-2898]** — end-to-end acceptance scenario for the workstream.
- **D49 Proof artifact [NEW CLAIM RM-2899]** — proof manifest digest over the real export + pinned verdict fields, tamper detected.
- Missing — not claimed: D20 D29 D30 D32 D33 D34 D35 D36 D41 D42 D43 D45 D46 D47.
  - D20: no versioning/migration fixture proven here.
  - D29: no CLI/session command exists for this workstream.
  - D30: no web runtime surface.
  - D32: no distributed worker dispatch (in-process only).
  - D33: no cache/streaming surface in this workstream.
  - D34: no genuine low-resource fallback proven here.
  - D35: no genuine quality-tier behaviour proven here.
  - D36: no opt-in telemetry transport/consent surface.
  - D41: no genuine plugin/extension boundary proven here.
  - D42: no glTF/USD/Blender exchange executed.
  - D43: no genuine asset-pipeline behaviour proven here.
  - D45: no API-compat contract pinned here.
  - D46: no deprecation mechanism exists in the agent modules.
  - D47: no release-gate proof.

## A19 Agent handoff and documentation (RM-2901–RM-2950)

- Fixture/execution: `render_handoff`/`score_handoff` + checkpoint agreement; test `a19_handoff_real_proof`.
- Prior-counted (not re-claimed): D11 D15 D16 D19 D21 D25 D26.
- **D08 Import and export [NEW CLAIM RM-2908]** — serde export/import of the real workstream value, byte-identical re-export, malformed import refused.
- **D12 Performance budget [NEW CLAIM RM-2912]** — wall-clock budget over scaled executions of the real function, result invariant at scale.
- **D14 Security and capability [NEW CLAIM RM-2914]** — fail-closed security behaviour of the real validator/policy.
- **D17 Accessibility and localization [NEW CLAIM RM-2917]** — Bangla text / subtitle-contrast behaviour through the real type.
- **D18 Undo and recovery [NEW CLAIM RM-2918]** — recovery path executed (restore/reclaim/repair/rollback) with state intact.
- **D22 Integration tests [NEW CLAIM RM-2922]** — native integration between real `agent_*` modules/commands.
- **D23 Golden fixtures [NEW CLAIM RM-2923]** — pinned golden values from the fixture output.
- **D24 Fuzz and property tests [NEW CLAIM RM-2924]** — malformed/property sweep over the real parser/validator, refused by category.
- **D27 Tutorial and example [NEW CLAIM RM-2927]** — worked example executed end to end in the test (narrated in fixture line).
- **D28 Template and preset [NEW CLAIM RM-2928]** — reusable preset/template fixture executed and accepted.
- **D31 Native runtime surface [NEW CLAIM RM-2931]** — native in-process execution path (no browser/GPU surface).
- **D39 Backup and recovery [NEW CLAIM RM-2939]** — checksummed backup, corruption refused, restore re-validated by the workstream validator.
- **D43 Asset pipeline [NEW CLAIM RM-2943]** — asset identity/path/material/artifact handling in the real type.
- **D44 Data privacy [NEW CLAIM RM-2944]** — secret-shaped text redacted by `redact_secrets`, surrounding content preserved.
- **D48 Acceptance demo [NEW CLAIM RM-2948]** — end-to-end acceptance scenario for the workstream.
- **D49 Proof artifact [NEW CLAIM RM-2949]** — proof manifest digest over the real export + pinned verdict fields, tamper detected.
- Missing — not claimed: D13 D20 D29 D30 D32 D33 D34 D35 D36 D37 D38 D40 D41 D42 D45 D46 D47.
  - D13: no memory bound enforced by this workstream.
  - D20: no versioning/migration fixture proven here.
  - D29: no CLI/session command exists for this workstream.
  - D30: no web runtime surface.
  - D32: no distributed worker dispatch (in-process only).
  - D33: no cache/streaming surface in this workstream.
  - D34: no genuine low-resource fallback proven here.
  - D35: no genuine quality-tier behaviour proven here.
  - D36: no opt-in telemetry transport/consent surface.
  - D37: no genuine cost accounting proven here.
  - D38: no genuine approval gate proven here.
  - D40: no genuine concurrency/stale-state proof here.
  - D41: no genuine plugin/extension boundary proven here.
  - D42: no glTF/USD/Blender exchange executed.
  - D45: no API-compat contract pinned here.
  - D46: no deprecation mechanism exists in the agent modules.
  - D47: no release-gate proof.

## A20 Agent marketplace and skill packaging (RM-2951–RM-3000)

- Fixture/execution: `validate_package`, `SkillVersion::satisfies`, tiered `discover`; test `a20_packaging_real_proof`.
- Prior-counted (not re-claimed): D08 D11 D14 D15 D18 D20 D21 D22 D25 D26 D27 D28 D31 D41 D43.
- **D12 Performance budget [NEW CLAIM RM-2962]** — wall-clock budget over scaled executions of the real function, result invariant at scale.
- **D16 Observability [NEW CLAIM RM-2966]** — agent-readable status/counts derived from the real output.
- **D19 Collaboration and diff [NEW CLAIM RM-2969]** — real diff between two workstream states/grants/policies, differences named.
- **D23 Golden fixtures [NEW CLAIM RM-2973]** — pinned golden values from the fixture output.
- **D24 Fuzz and property tests [NEW CLAIM RM-2974]** — malformed/property sweep over the real parser/validator, refused by category.
- **D34 Low-resource fallback [NEW CLAIM RM-2984]** — low-resource/budget fallback with named losses.
- **D35 Quality tiers [NEW CLAIM RM-2985]** — real tier/policy levels with different outcomes per tier.
- **D39 Backup and recovery [NEW CLAIM RM-2989]** — checksummed backup, corruption refused, restore re-validated by the workstream validator.
- **D44 Data privacy [NEW CLAIM RM-2994]** — secret-shaped text redacted by `redact_secrets`, surrounding content preserved.
- **D48 Acceptance demo [NEW CLAIM RM-2998]** — end-to-end acceptance scenario for the workstream.
- **D49 Proof artifact [NEW CLAIM RM-2999]** — proof manifest digest over the real export + pinned verdict fields, tamper detected.
- Missing — not claimed: D13 D17 D29 D30 D32 D33 D36 D37 D38 D40 D42 D45 D46 D47.
  - D13: no memory bound enforced by this workstream.
  - D17: no localization/accessibility behaviour proven here.
  - D29: no CLI/session command exists for this workstream.
  - D30: no web runtime surface.
  - D32: no distributed worker dispatch (in-process only).
  - D33: no cache/streaming surface in this workstream.
  - D36: no opt-in telemetry transport/consent surface.
  - D37: no genuine cost accounting proven here.
  - D38: no genuine approval gate proven here.
  - D40: no genuine concurrency/stale-state proof here.
  - D42: no glTF/USD/Blender exchange executed.
  - D45: no API-compat contract pinned here.
  - D46: no deprecation mechanism exists in the agent modules.
  - D47: no release-gate proof.
