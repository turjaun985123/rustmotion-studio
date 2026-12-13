# Mega Phase A — Pipeline / Distributed / Collab slice

Branch `mega/pipeline`. **Code-exists only**: nothing here is
closed in the ledger. Modules are self-contained pure state
machines (injected time, no I/O/network/process), not yet
wired into `lib.rs`, session/MCP/CLI/editor, or persistence —
coordinator integrates centrally in Phase B. Tests are
written but **unverified** (no local builds; CI is judge).
`rustfmt` was unavailable on this VM, so formatting is
hand-kept close to rustfmt style; Phase B may reformat.

Files (all new, disjoint):

| File | Covers |
| --- | --- |
| `crates/rm-distributed/src/pipeline_jobs.rs` | job model, priority, progress, logs, audit, metrics, semantics |
| `crates/rm-distributed/src/pipeline_queue.rs` | queue, leases, retries, dedupe, cancel, chaos vocabulary |
| `crates/rm-distributed/src/pipeline_workers.rs` | worker registry, matching, GPU pools, quotas, autoscale |
| `crates/rm-distributed/src/pipeline_artifacts.rs` | idempotent commits, backends, cache, reconciliation, checkpoints |
| `crates/rm-distributed/src/pipeline_schedule.rs` | DAG, cost/budget, tenant keys, secrets, sandbox, webhooks, API model |
| `crates/rm-collab/src/collab_review.rs` | anchors, annotations, approvals, packages, share links, notifications |
| `crates/rm-collab/src/collab_presence.rs` | presence, entity locks, intents |
| `crates/rm-collab/src/collab_merge.rs` | semantic diff, 3-way merge, branches, snapshots, history, restore |
| `crates/rm-collab/src/collab_acceptance.rs` | dashboard model, runbook, test matrix, acceptance script |

## Plan 2 WS16: RM-1751..1800 (50/50 code-exists, partial)

| Item | Evidence (file :: test) | Honest limit |
| --- | --- | --- |
| RM-1751 job model | pipeline_jobs :: lifecycle_transitions_and_terminal_guard, job_validation_* | in-memory schema; no durable store yet |
| RM-1752 queue | pipeline_queue :: priority_and_aging_order, fairness_* | no persistence/transport |
| RM-1753 worker registry | pipeline_workers :: registry_heartbeat_stale_and_drain | registration transport not built |
| RM-1754 leases | pipeline_queue :: lease_expiry_reclaim_and_fencing, heartbeat_* | single-process state machine |
| RM-1755 retries | pipeline_queue :: retry_backoff_bounded_and_classified | — |
| RM-1756 idempotent commits | pipeline_artifacts :: idempotent_commit_exactly_once | store is in-memory model |
| RM-1757 artifact backends | pipeline_artifacts :: backend_addressing_and_validation | addressing/validation only; no byte movement, no S3/network client |
| RM-1758 content cache | pipeline_artifacts :: cache_lru_eviction_and_keys | in-memory index only |
| RM-1759 dependency scheduling | pipeline_schedule :: dag_order_levels_critical_path | not wired to queue execution |
| RM-1760 resource matching | pipeline_workers :: matching_reasons_and_pick, software_fallback_* | — |
| RM-1761 GPU pools | pipeline_workers :: pool_capacity_counts | metadata model; no device probing |
| RM-1762 priority classes | pipeline_jobs :: priority_classes_order_and_weight | — |
| RM-1763 quotas | pipeline_workers :: quotas_admit_acquire_release | — |
| RM-1764 cancellation | pipeline_queue :: cancel_revokes_leases_preserves_verified | — |
| RM-1765 progress events | pipeline_jobs :: progress_and_remaining_units | event model; no streaming transport |
| RM-1766 centralized logs | pipeline_jobs :: log_ring_bounds_and_attribution | bounded ring model; no log service |
| RM-1767 cost estimates | pipeline_schedule :: cost_estimate_exact | rates caller-supplied |
| RM-1768 budget caps | pipeline_schedule :: budget_reserve_warn_hard_stop | — |
| RM-1769 multi-tenant isolation | pipeline_schedule :: tenant_keys_isolate; jobs/queue/artifacts tenant checks | enforced in models, not in a hosted service |
| RM-1770 scoped secrets | pipeline_schedule :: secrets_scoped_and_redacted | references+redaction only; no vault/resolver |
| RM-1771 sandbox allowlists | pipeline_schedule :: sandbox_allowlists | policy check only; no OS sandbox enforcement |
| RM-1772 reconciliation | pipeline_artifacts :: reconciliation_categories | scan inputs caller-supplied |
| RM-1773 dedupe | pipeline_queue :: dedupe_identical_work | — |
| RM-1774 checkpoint resume | pipeline_artifacts :: checkpoint_resume_reuses_only_verified | — |
| RM-1775 autoscaling hooks | pipeline_workers :: autoscale_up_down_and_clamp | advice only; no actuator |
| RM-1776 observability | pipeline_jobs :: metrics_rollup | rollup model; no metrics exporter |
| RM-1777 audit events | pipeline_jobs :: audit_chain_detects_tampering | hash-chained in-memory log |
| RM-1778 signed webhooks | pipeline_schedule :: webhook_sign_verify_replay (RFC 4231 vector) | no HTTP delivery/retry sender |
| RM-1779 HTTP API | pipeline_schedule :: api_contract_routes_and_errors | contract model only; no server |
| RM-1780 MCP tools | pipeline_schedule :: api_contract_routes_and_errors (tool names) | names/contract only; not registered |
| RM-1781 anchored comments | collab_review :: anchors_and_mentions | complements existing comments.rs; not unified |
| RM-1782 frame annotations | collab_review :: timecode_frame_accurate, frame_annotation_with_camera | — |
| RM-1783 approvals | collab_review :: approval_quorum_and_stale_revision, delivery_gate_blockers | — |
| RM-1784 presence | collab_presence :: presence_lifecycle_and_isolation | no realtime transport |
| RM-1785 locks/intents | collab_presence :: lock_exclusive_renew_steal_expired, intents_* | single-process table |
| RM-1786 semantic diff | collab_merge :: semantic_diff_categories | entity/field model; project-format adapter not built |
| RM-1787 three-way merge | collab_merge :: merge_disjoint_fields_auto, merge_same_field_*, merge_delete_* | same adapter limit |
| RM-1788 branches | collab_merge :: branches_snapshots_merge | in-memory store |
| RM-1789 snapshots | collab_merge :: snapshot_immutable_verify | FNV digest (rm-collab has no sha2); not cryptographic |
| RM-1790 history | collab_merge :: history_timeline_queries | — |
| RM-1791 selective restore | collab_merge :: selective_restore_entities_and_kind | — |
| RM-1792 review packages | collab_review :: review_package_requires_entries | manifest model; no archive writer here |
| RM-1793 share links | collab_review :: share_link_expiry_scope_revoke | token hash is FNV (not crypto); needs sha2 in integration |
| RM-1794 notifications | collab_review :: notifications_dedupe_and_fanout | inbox model; no email/push transport |
| RM-1795 pipeline tests | 74 unit tests across the 9 files; matrix in collab_acceptance :: test_matrix_areas | unit level only; integration tests Phase B |
| RM-1796 chaos tests | pipeline_queue :: chaos_vocabulary_complete + lease/commit/poison tests | fault vocabulary + unit invariants; no chaos harness run |
| RM-1797 operator docs | collab_acceptance :: runbook_covers_scaling_recovery_security + this file | structured runbook; prose docs page not written |
| RM-1798 dashboard | collab_acceptance :: dashboard_bands_and_alerts | snapshot/alert model; no UI |
| RM-1799 acceptance production | collab_acceptance :: acceptance_script_valid_and_ordered | scripted scenario; not executed end-to-end |
| RM-1800 semantics doc | pipeline_jobs :: semantics_vocabulary + module docs | vocabulary in code; standalone docs page owed |

## Plan 3 Domain G cells (code-exists, partial)

Cell id convention assumed: workstream base + (dimension-1),
per `07-production-cloud.md` ranges and `00-dimensions.md`.
Only dimensions with direct code+test evidence in this slice
are claimed; each cell inherits the honest limits above.
Unclaimed G workstreams (G01 asset ingestion, G02 DCC, G03
format, G15 finishing, G16 A/V, G17 delivery, G18 compliance)
belong to other slices / earlier waves.

Evidence key: jobs=pipeline_jobs, queue=pipeline_queue,
workers=pipeline_workers, artifacts=pipeline_artifacts,
schedule=pipeline_schedule, review=collab_review,
presence=collab_presence, merge=collab_merge,
acceptance=collab_acceptance. Every claimed dimension maps
to the tests named in the Plan 2 table for that workstream's
items (e.g. G06 dims -> RM-1752/1754/1755/1764 tests).

| Workstream | Dimensions claimed | Evidence files |
| --- | --- | --- |
| G04 versioning/diff/merge | D02 D03 D09 D10 D11 D15 D18 D19 D20 D21 D39 D40 | merge, presence |
| G05 review/approval | D02 D03 D09 D10 D15 D16 D19 D21 D38 D44 | review |
| G06 job queue | D02 D03 D09 D10 D11 D15 D16 D18 D21 D32 D40 | jobs, queue |
| G07 worker fleet | D02 D09 D10 D12 D13 D14 D16 D21 D32 D34 | workers |
| G08 distributed render | D02 D03 D09 D10 D11 D15 D16 D18 D21 D32 D39 D40 | queue, artifacts, schedule |
| G09 artifact storage | D02 D03 D09 D10 D11 D13 D15 D21 D33 D39 D44 | artifacts |
| G10 cost/budget | D02 D09 D10 D16 D21 D37 D38 | schedule |
| G11 multi-tenant | D02 D09 D10 D14 D15 D21 D44 | schedule, jobs, review |
| G12 secrets/sandbox | D02 D09 D10 D14 D15 D21 D44 | schedule |
| G13 observability/SRE | D02 D10 D15 D16 D21 D26 D50 | jobs, acceptance |
| G14 backup/recovery | D02 D03 D09 D15 D18 D21 D39 | artifacts, merge |
| G19 pipeline automation | D02 D04 D07 D09 D10 D15 D21 D29 D38 D45 | schedule |
| G20 production acceptance | D02 D09 D15 D21 D47 D48 D49 D50 | acceptance |

### Claimed cell IDs

- G04 (12): RM-8152, RM-8153, RM-8159, RM-8160, RM-8161, RM-8165, RM-8168, RM-8169, RM-8170, RM-8171, RM-8189, RM-8190
- G05 (10): RM-8202, RM-8203, RM-8209, RM-8210, RM-8215, RM-8216, RM-8219, RM-8221, RM-8238, RM-8244
- G06 (11): RM-8252, RM-8253, RM-8259, RM-8260, RM-8261, RM-8265, RM-8266, RM-8268, RM-8271, RM-8282, RM-8290
- G07 (10): RM-8302, RM-8309, RM-8310, RM-8312, RM-8313, RM-8314, RM-8316, RM-8321, RM-8332, RM-8334
- G08 (12): RM-8352, RM-8353, RM-8359, RM-8360, RM-8361, RM-8365, RM-8366, RM-8368, RM-8371, RM-8382, RM-8389, RM-8390
- G09 (11): RM-8402, RM-8403, RM-8409, RM-8410, RM-8411, RM-8413, RM-8415, RM-8421, RM-8433, RM-8439, RM-8444
- G10 (7): RM-8452, RM-8459, RM-8460, RM-8466, RM-8471, RM-8487, RM-8488
- G11 (7): RM-8502, RM-8509, RM-8510, RM-8514, RM-8515, RM-8521, RM-8544
- G12 (7): RM-8552, RM-8559, RM-8560, RM-8564, RM-8565, RM-8571, RM-8594
- G13 (7): RM-8602, RM-8610, RM-8615, RM-8616, RM-8621, RM-8626, RM-8650
- G14 (7): RM-8652, RM-8653, RM-8659, RM-8665, RM-8668, RM-8671, RM-8689
- G19 (10): RM-8902, RM-8904, RM-8907, RM-8909, RM-8910, RM-8915, RM-8921, RM-8929, RM-8938, RM-8945
- G20 (8): RM-8952, RM-8959, RM-8965, RM-8971, RM-8997, RM-8998, RM-8999, RM-9000

Total claimed G cells: 119 (code-exists/partial, not closed).

## Remaining / blocked (Phase B integration)

- Wire modules into `lib.rs` (both crates), session/MCP/CLI/editor surfaces, registry/journal.
- Persistence: durable job/queue/artifact/approval stores (file or DB) + crash recovery.
- Transports: HTTP server (RM-1779), MCP registration (RM-1780), webhook sender, presence/notification realtime, log/metrics exporters.
- Artifact byte movement: local/network/object-storage clients; upload/download + assembly integration.
- Secret vault/resolver + OS sandbox enforcement (policy exists, enforcement does not).
- Autoscale actuator; GPU device probing/benchmark runner.
- Project-format adapter: Revision entity map <-> rm-core project (diff/merge/restore on real projects).
- Crypto: rm-collab snapshot/share digests are FNV; move to SHA-256 (needs dep or shared helper) before hosted use.
- Chaos harness execution (worker loss/partition against real processes), dashboard UI, acceptance production run.
- Standalone operator/semantics docs pages (RM-1797/RM-1800 prose).
- External-service dependent: hosted multi-tenant deployment, object storage, email/push — none claimed.

