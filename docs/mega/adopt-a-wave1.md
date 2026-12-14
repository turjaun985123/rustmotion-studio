# Adoption Wave 1 — Domain A surface adoption (Agentic Studio RM-2001..3000)

Base: main 86bc77d, counted 3,816/10,000. Source pool: the w-a
invented-surface cells `docs/mega/fix-a-audit.md` counted zero —
D29 CLI x15, D45 API compatibility x15, D41 plugin boundary x15,
D28 template/preset x12 (57 cells in scope; D46 x19, D20 x17,
D17 x5 deferred to a later tranche per wave order).
Implementation: `crates/rm-session/src/adopt_a_surfaces.rs`
(tests inside; coordinator wires the module — see below).
Counting rule unchanged: a cell counts only where the real
surface executes in a CI test on a subject genuinely tied to
that workstream. **Newly counted: 41. Still zero: 16.**

## How each surface is real (and its honest limit)

- **D29 CLI**: the shipped verb is `rustmotion pack <kebab path>
  --args '<json>'` (`crates/rm-cli/src/cmdpack_cmd.rs`): resolve
  the kebab path against `cmdpack_index::all_specs`, then run
  `SessionManager::dispatch`. `rm-cli` depends on `rm-session`,
  so the test executes exactly that resolution + dispatch
  in-process (the h-a D29 precedent, strengthened from handler
  call to full dispatch with capability gate + recording).
  Limit: the clap argument parsing itself is not executed from
  this crate; no verb is invented to fill a gap.
- **D45 API compatibility**: per-workstream pins transcribed
  from the real `registry::COMMAND_REGISTRY` (category,
  mutating, journaled, capability, approval, confirm arg) plus
  the real `PackSpec` argument schema for pack commands,
  checked by the executed `registry_compat_problems` (with a
  drifted-pin negative control) and against the live
  `command_registry` dispatch. Limit: non-pack commands carry
  no argument schema in the registry, so their pin covers the
  registry fields only.
- **D41 plugin boundary**: hooks execute through the real
  plugin runtime — the Wave 5 subprocess host behind
  `plugin_run` (`rm-collab::plugins`) running the one shipped
  runnable plugin, `plugins/subtitle-lint`, on the real
  fox-dialogue cues. `crates/rm-plugin` is a pure-logic SDK no
  crate depends on and its example WASM modules do not exist,
  so manifest-model hooks are not counted.
- **D28 template/preset**: shipped content is loaded and used —
  `templates/*` via `templates_list` / `template_validate` /
  `template_instantiate`, `skills/rustmotion-control` skill +
  control contract, rig control-rig presets.

## Counted: 41 cells

### D29 CLI surface — 14 counted (distinct verb per workstream)

| WS | RM | Shipped verb (`rustmotion pack …`) | Subject executed |
| --- | --- | --- | --- |
| A04 | RM-2179 | `editor-pack-palette inspect` | Synthesized command name `edit_apply_batch` ranked top with classification echo |
| A06 | RM-2279 | `render-pack-camera inspect` | Reference subject (radius/height fraction) fit: FOV, fit distance, shot scale |
| A08 | RM-2379 | `rig-pack-retarget inspect` | Source skeleton bones → retarget roles |
| A09 | RM-2429 | `proof-golden inspect` | Preview golden drift: hamming 0 identical, 1 one-bit |
| A10 | RM-2479 | `pipeline-queue inspect` | Waiting agent job aging raises effective priority |
| A11 | RM-2529 | `proof-evidence inspect` | 90-day memory vs 30-day freshness limit flagged stale; digest shape |
| A12 | RM-2579 | `security-grant apply` | Grant refused without `confirm_grant` (`confirmation_required`); dry-run plan unrecorded with it |
| A14 | RM-2679 | `proof-claim inspect` | Compatibility claim unsatisfied, required evidence named |
| A15 | RM-2729 | `pipeline-job inspect` | Job frame count + dedupe key (observer correlation) |
| A16 | RM-2779 | `perf-frame-budget inspect` | Playback budget verdict both ways (1 ms pass, 1000 ms triaged) |
| A17 | RM-2829 | `trust-license inspect` | MIT permissive; made-up SPDX unknown (fail-closed) |
| A18 | RM-2879 | `production-schedule inspect` | 300-frame chunk plan covers all frames |
| A19 | RM-2929 | `production-bundle inspect` | Lone project role = incomplete handoff, missing roles named |
| A20 | RM-2979 | `plugin-manifest inspect` | Shipped `examples/plugins/template-pack/plugin.json` loaded and validated; declared ≠ granted |

### D45 API compatibility — 15 counted

RM-2195 (A04), RM-2295 (A06), RM-2345 (A07), RM-2395 (A08),
RM-2445 (A09), RM-2495 (A10), RM-2545 (A11), RM-2595 (A12),
RM-2695 (A14), RM-2745 (A15), RM-2795 (A16), RM-2845 (A17),
RM-2895 (A18), RM-2945 (A19), RM-2995 (A20). Each pins 3–4 real
registry commands the workstream's agent code is written
against (e.g. A07: `scene_summary`/`scene_nodes`/`node_query`/
`node_world_transform`; A12: `approval_set`/`approvals_list`/
`security_grant_apply` incl. `confirm_grant` + destructive
approval class; A20: `plugin_manifest_inspect`/`plugins_list`/
`plugin_run` incl. destructive class). Compatibility check
executed, negative control included, live `command_registry`
dispatch serves every pinned name.

### D41 plugin boundary — 4 counted (subtitle-lint hook executed)

- A09 RM-2441: critique verdict flips with threshold (lenient
  `ok=true`, strict `ok=false`) on real cues.
- A12 RM-2591: read-only host refuses `plugin_run` outright
  (`capability_denied`) — hook needs a write grant to run.
- A13 RM-2641: read-only plugin's `comment_add` callback denied
  by the capability gate; no comment written.
- A16 RM-2791: QA lint findings over the real fox-dialogue cues
  via the plugin's `subtitles_list` callback.

### D28 template/preset — 8 counted (shipped content loaded/used)

- A02 RM-2078: `dialogue-scene` Bangla preset manifest +
  variables loaded and validated via dispatch.
- A04 RM-2178: shipped control contract's 29 named commands all
  verified present in the real registry.
- A07 RM-2328: `explainer-short` instantiated, opened,
  `scene_summary` over the resulting scene.
- A08 RM-2378: biped/quadruped control-rig presets load with
  distinct control/IK structure.
- A13 RM-2628: shipped `rustmotion-control` SKILL.md loaded as
  data, passes `agent_safety_inspect` (safe, no secret shapes).
- A14 RM-2678: whole 6-template catalog evaluates valid in one
  `template_validate` dispatch.
- A16 RM-2778: `social-clip` instantiated and passes
  `project_validate` QA gate (valid, no errors).
- A17 RM-2828: every shipped template declares MIT; classified
  permissive via `trust_license_inspect`.

## Still zero: 16 cells, with reasons

- **D29 A07 RM-2329**: no pack verb performs scene inspection.
  `rustmotion world` exists but bypasses session dispatch
  (calls `rm_core::world` directly from `rm-cli`), so it cannot
  be executed honestly from `rm-session`; mapping it to
  `scene_summary` dispatch would invent the CLI surface.
  Next step: a scene pack verb, or move this cell's test into
  `rm-cli`.
- **D41 x11** — A02 RM-2091, A06 RM-2291, A07 RM-2341,
  A08 RM-2391, A10 RM-2491, A11 RM-2541, A14 RM-2691,
  A15 RM-2741, A17 RM-2841, A18 RM-2891, A19 RM-2941: the only
  runnable plugin is subtitle-lint; it has no genuine hook
  point for intent, grounding, scene/rig reasoning,
  coordination, memory, evaluation, observability, licensing,
  scheduling or handoff. `rm-plugin` contributions are manifest
  models (example WASM modules absent, no crate depends on
  `rm-plugin`). Next step: ship runnable plugins for those
  hook points, then execute them the same way.
- **D28 x4** — A10 RM-2478, A11 RM-2528, A12 RM-2578,
  A15 RM-2728: no shipped reusable template/preset content for
  multi-agent coordination, agent memory/checkpoints, approval
  policy, or tool observability (skill prose about approvals is
  not a reusable preset). Next step: ship preset content
  (e.g. approval-policy preset, checkpoint template) and load
  it in test.

Deferred this wave (not attempted, per wave order): D46 x19,
D20 x17, D17 x5.

## Partition vs fix-a audit

In-scope zeroed pool 57 = counted 41 + still-zero 16, disjoint
and exhaustive (asserted in
`counted_ids_partition_against_fix_a_zeroed_pool`). No cell
counted here was counted in the fix phase: every id above is
from the audit's w-a zeroed list for D29/D45/D41/D28. If CI is
green on the wired module, the ledger moves 3,816 → 3,857
(coordinator promotes; `PROGRAM_STATUS.md` not edited here).

## Wiring instructions for the coordinator

1. Add to `crates/rm-session/src/lib.rs` with the other Domain A
   modules: `pub mod adopt_a_surfaces;`
2. No registry change: this module adds no commands, so
   `COMMAND_REGISTRY` parity (`cmdpack_index::collisions`) is
   unaffected. It only reads the registry/spec tables.
3. `cargo fmt` was run on the new file only; no local build or
   test was run (CI-only law) — the module is unverified until
   CI runs `cargo test -p rm-session adopt_a_surfaces` (tests:
   `d29_cli_verbs_execute_on_workstream_subjects`,
   `d45_registry_pins_are_compatible_and_live`,
   `d41_subtitle_lint_hook_executes_through_plugin_runtime`,
   `d28_shipped_template_content_loads_and_is_used`,
   `counted_ids_partition_against_fix_a_zeroed_pool`).
   The D41 test spawns `python3` for the subtitle-lint plugin,
   same as the existing collab plugin test.
