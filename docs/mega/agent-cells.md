# Agentic Studio pack — Plan 3 domain A cell map (Phase A write-all)

Range RM-2001..RM-3000: 20 workstreams (A01–A20) × 50 dimensions
(D01–D50, `analysis/plan-3/00-dimensions.md`). Cell number for
workstream `A0n` (base `2001 + (n-1)*50`) and dimension `Dxx` is
`base + xx - 1`. Example: A12 × D38 = RM-2551 + 37 = RM-2588.

Status honesty: **code-exists ≠ closed.** Phase A wrote pure-logic
modules that are not yet wired into `lib.rs`, so nothing here is
CI-verified yet. A cell is listed as *claimed* only when this pack
contains real code, a model, validation, or tests evidencing that
dimension for that workstream. Phase B wires the modules, runs CI,
fixes fallout, and only then may ledger items close.

## Files

| File | Workstreams | Contents |
| --- | --- | --- |
| `crates/rm-session/src/agent_routing.rs` | A01, A20 | Skill catalog, deterministic routing with explanations, discovery, semver, package-manifest validation, builtin catalog |
| `crates/rm-session/src/agent_intent.rs` | A02 | NL request → structured intent: deliverable, duration, aspect, language (incl. Bangla detection), constraints, assumptions, open questions |
| `crates/rm-session/src/agent_planning.rs` | A03, A18 | Task DAG validation/cycle paths, topo order, parallel waves, critical path, budget report, capped schedule, film decomposition template |
| `crates/rm-session/src/agent_commands.rs` | A04, A05 | Tool-spec validation (capability, types, path confinement), edit-batch validation, RMScript lint + repair-loop decisions |
| `crates/rm-session/src/agent_grounding.rs` | A06, A07, A08 | Reference constraints with tolerances, scene summary/descendants/blast-radius, rig inspection, IK reach, weights/pose/retarget checks |
| `crates/rm-session/src/agent_critique.rs` | A09, A16 | Preview critique scoring, iteration accept/stuck/exhausted decisions, QA regression triage + gate summary |
| `crates/rm-session/src/agent_coordination.rs` | A10, A11 | Presence/staleness, bounded activity feed, work leases, duplicate-claim detection, context budgeting, checkpoint validation |
| `crates/rm-session/src/agent_approval.rs` | A12 | Autonomy levels, approval policy matrix, approval lifecycle with expiry/takeover, diff proposals with base-hash check + revert plan |
| `crates/rm-session/src/agent_safety.rs` | A13 (+D15/D18 shared) | Prompt-injection scan, secret redaction, provenance hash chain, error-recovery policy |
| `crates/rm-session/src/agent_eval.rs` | A14, A15, A17, A19 | Eval summaries/comparison, tool-span trace summaries, asset license judging, handoff rendering + completeness rubric |

All modules: self-contained (std + serde / serde_json only, both
already `rm-session` dependencies), no I/O, no wall clock (abstract
ticks), no randomness, no `crate::` references, `#[cfg(test)]`
tests inside each file. Deterministic ordering everywhere (D11).

## Claimed cells (code exists, pending Phase B CI)

183 of 1000 cells claimed. Per workstream, dimension IDs claimed:

| WS | Range | Claimed dimensions | Count | Evidence (primary) |
| --- | --- | --- | ---: | --- |
| A01 routing/discovery | RM-2001–2050 | D01 D02 D03 D09 D10 D11 D14 D15 D16 D21 D26 D28 | 12 | `route`, `discover`, `builtin_catalog`, explanation blockers |
| A02 intent | RM-2051–2100 | D01 D02 D09 D10 D11 D13 D15 D17 D21 D26 | 10 | `parse_intent`, assumptions/open-questions, Bangla detection |
| A03 planning | RM-2101–2150 | D01 D02 D03 D09 D10 D11 D21 D26 D28 D40 | 10 | `TaskPlan::validate/execution_order/parallel_waves`, `decompose_film` |
| A04 command synthesis | RM-2151–2200 | D01 D02 D07 D09 D10 D13 D14 D21 D24 D26 | 10 | `ToolSpec`, `validate_tool_call`, `validate_edit_batch`, path confinement |
| A05 RMScript repair | RM-2201–2250 | D01 D02 D09 D10 D11 D12 D14 D21 D24 D26 | 10 | `lint_rmscript`, did-you-mean, `repair_decision` |
| A06 visual grounding | RM-2251–2300 | D01 D02 D09 D11 D15 D21 D26 | 7 | `ReferenceConstraint`, `evaluate_constraints` (hue wrap, fail-closed) |
| A07 scene reasoning | RM-2301–2350 | D01 D02 D03 D09 D10 D11 D19 D21 D26 | 9 | `summarize_scene`, `descendants`, `blast_radius`, `material_users` |
| A08 rig reasoning | RM-2351–2400 | D01 D02 D09 D10 D11 D21 D26 | 7 | `inspect_rig`, `ik_reachable`, `validate_weights/pose`, `retarget_report` |
| A09 preview critique | RM-2401–2450 | D01 D02 D09 D11 D12 D16 D21 D26 D37 | 9 | `critique_preview`, `iteration_decision` |
| A10 multi-agent | RM-2451–2500 | D01 D02 D11 D13 D15 D16 D19 D21 D26 D40 | 10 | `AgentPresence`, `ActivityFeed`, `LeaseTable`, `duplicate_claims` |
| A11 memory/continuity | RM-2501–2550 | D01 D02 D09 D10 D11 D13 D18 D21 D26 D33 | 11 | `select_context` (pinned overflow), `validate_checkpoint` |
| A12 approval | RM-2551–2600 | D01 D02 D09 D10 D11 D14 D18 D19 D21 D26 D38 D40 | 12 | `decide` policy matrix, `ApprovalRequest`, `DiffProposal` |
| A13 safety | RM-2601–2650 | D01 D02 D09 D10 D11 D13 D14 D15 D16 D21 D24 D26 D44 | 13 | `scan_untrusted`, `redact_secrets`, `ProvenanceLog`, `recovery_action` |
| A14 evaluation | RM-2651–2700 | D01 D02 D11 D16 D21 D26 | 6 | `summarize_eval`, `compare_eval` |
| A15 observability | RM-2701–2750 | D01 D02 D11 D12 D15 D16 D21 D26 | 8 | `ToolSpan`, `summarize_trace` (malformed-span detection) |
| A16 QA triage | RM-2751–2800 | D01 D02 D09 D11 D16 D21 D26 | 7 | `triage_observations`, `qa_gate` |
| A17 asset licensing | RM-2801–2850 | D01 D02 D09 D14 D15 D21 D26 D43 | 8 | `judge_asset` (fail-closed unknown license, attribution, checksum) |
| A18 scheduling | RM-2851–2900 | D01 D02 D09 D11 D12 D21 D26 D37 D40 | 9 | `budget_report`, `schedule_within_budget`, critical path |
| A19 handoff | RM-2901–2950 | D01 D02 D11 D21 D26 | 5 | `render_handoff`, `score_handoff` rubric |
| A20 skill packaging | RM-2951–3000 | D01 D02 D03 D09 D10 D14 D20 D21 D26 D41 | 10 | `SkillPackageManifest`, `validate_package`, `SkillVersion::satisfies` |

Dimension key (claimed ones): D01 outcome/scope, D02 model/schema,
D03 identity/references, D07 agent/MCP tool shape, D09 validation,
D10 error taxonomy, D11 determinism, D12 performance budget,
D13 memory budget, D14 security/capability, D15 audit/provenance,
D16 observability, D17 accessibility/localization, D18 undo/recovery,
D19 collaboration/diff, D20 versioning/migration, D21 unit tests,
D24 fuzz/property-style malformed input, D26 documentation,
D28 template/preset, D33 cache/streaming bounds, D37 cost controls,
D38 approval gates, D40 concurrency, D41 plugin boundary,
D43 asset pipeline, D44 data privacy.

## Not claimed / blocked (honest list)

Everything not listed above — 817 cells — is **not** claimed.
The recurring blockers, by dimension:

- **D04 session API, D05 RMScript API, D06 editor surface,
  D29 CLI, D30 web runtime**: no wiring in this pack by design
  (disjoint-files rule: no `lib.rs`/registry/MCP/CLI/editor edits).
  Phase B integration work. D07 is claimed only for A04's tool-spec
  shape, not for live MCP tools.
- **D08 import/export round-trip**: manifest/license shapes exist
  (A17/A20) but no format round-trip proof.
- **D17** claimed only for A02 language detection; no RTL/labels/
  contrast work for agent surfaces.
- **D22 integration tests, D23 golden fixtures, D25 CI gate**:
  impossible in Phase A (modules unwired, no local builds by law).
  Phase B must add `mod agent_*;` lines, run CI, and add
  session/MCP-level integration tests before closing items.
- **D27 tutorial, D28** (except A01 catalog / A03 decomposition
  templates), **D31 native, D32 distributed, D34 low-resource,
  D35 quality tiers, D36 telemetry, D39 backup**: not attempted.
- **D42 DCC interoperability, D45 API compatibility policy,
  D46 deprecation, D47 release gate, D48 acceptance demo,
  D49 proof artifact, D50 ownership/runbook**: not attempted;
  A14/A19 outputs are shaped to feed D48/D49 later, not proof yet.
- **A06** has no image measurement (callers supply metrics);
  **A13** pattern scanning is a floor, not a proof — the real
  boundary is capability + approval policy; **A20** validates
  manifest shape/checksum format only, no signature verification
  or registry; **A17** license table is a small explicit set,
  unknown licenses fail closed.

## Phase B wiring notes

1. Add to `crates/rm-session/src/lib.rs`: `mod agent_approval;`
   `mod agent_commands;` `mod agent_coordination;`
   `mod agent_critique;` `mod agent_eval;` `mod agent_grounding;`
   `mod agent_intent;` `mod agent_planning;` `mod agent_routing;`
   `mod agent_safety;` — plus `pub use` re-exports as needed by
   MCP/editor surfaces.
2. Run `cargo fmt` (unavailable in the Phase A environment) and
   fix any clippy findings; expect possible `dead_code` relief via
   the `#![allow(dead_code)]` already present per module.
3. Add session commands / MCP tools / editor panels per workstream
   to claim D04–D07/D29; integration + golden tests for D22/D23;
   CI gate for D25. Only then update `PROGRAM_STATUS.md`.
