# Phase G writer 4 — G+H adoption + Plan 2 WS16–20 whole-item closure push

Branch `mega/g-gh` off main `0503e37` (ledger
2,615/10,000). **New files only**; nothing wired into
any `lib.rs`, no existing file edited, no local
builds/tests (workspace law: GitHub Actions CI is the
judge after the integrator wires the modules). Tests
use injected IO (recording/failing journal, real
journal encode+replay bytes, temp-dir signal files,
injected executor handlers) and are **unverified**
until CI runs them.

Companion: `docs/mega/g-gh-cells.md` — file/cell map
and integrator wiring. This doc is the adoption
evidence, the item-by-item WS16–20 accounting, and
the honest remainder.

## What Phase F left, what this slice does

Phase F (`docs/mega/f-gh-evidence.md`, wired in main)
built the real hosts and named the adoption step.
Phase F's ledger "Remaining / blocked" and "Next"
list exactly four host-adoption items for G+H; this
slice writes all four as tested models, plus the
whole-item accounting every phase since B deferred:

| Phase F remainder | This slice | Real vs injected |
| --- | --- | --- |
| `PackJobStatus2` inside `PackJobState` | `crates/rm-session/src/bind3_pack_job_adoption.rs` | `PackJobState2` (identical fields, status-2), `AdoptedJobBook` as sole mutator (lease/heartbeat/finish/release/cancel/requeue with fencing + exactly-once), adoption from `PackState`+`LeaseBook` incl. completed tombstones, undo inverses that refuse to un-complete, versioned journal events + replay, legacy-row migration, downgrade refusal naming blockers. Integrator swaps the field type and retires the side books |
| `Coordinator::restore` for leased/completed/cancelled | `crates/rm-distributed/src/bind3_coordinator_restore.rs` | Validated restore plan (quarantine refused by default, payload-length and fencing-floor checks, expired-lease requeue) + `RestoredCoordinator` table mirroring live semantics: holder re-registers and reports, completed judged by success+output_len (bytes never journaled), cancelled retry by identical resubmit, blocked-payload jobs visible but never claimable until bytes resolve, post-restore mutations journal-before-change. Round-trip test drives a live coordinator → real journal bytes → rebuild → restore → finish |
| Worker render-job executor kind (echo today) | `crates/rm-distributed/src/bind3_worker_executors.rs` | Closed kind vocabulary (`echo/render_chunk/encode_chunk/analysis/custom`), versioned validated envelope (frame range, safe output name, workspace-relative project, size caps), capability-gated dispatch to injected handlers, monotonic progress, SHA-256 result receipt envelope, legacy payloads echo only on explicit opt-in. No handler here renders — integrator registers real render/encode closures in `rm-cli` |
| Live drain signal channel | `crates/rm-distributed/src/bind3_worker_drain.rs` | Atomic signal file beside the journal (`<journal>.drain.json`), worker-id + nonce addressed, pre-existing signal is stale for a new run (reported, not obeyed), corrupt signal errors instead of silently draining or ignoring, `DrainGate` loop adapter. Integrator polls it in the worker loop and writes it from `host worker drain` |
| Plan 2 WS16–20 whole items RM-1751..2000 (zero counted since Phase B) | `crates/rm-session/src/bind3_ws16_20_catalog.rs` + table below | All 250 items classified item-by-item against main evidence: **17 ready-candidates, 102 partial, 115 model/docs, 16 blocked**. Zero closed here; ready-candidates are a promotion list for integrator adjudication, not a claim |

## WS16–20 whole-item accounting: method

Judged item-by-item against the roadmap text
(`analysis/plan-2/roadmap/16..20-*.md`), the Phase A
cell maps (`pipeline/perf/security/plugin/product-
cells.md`), and what Phases B–F actually wired and
CI-proved (`PROGRAM_STATUS.md` Phase B–F sections,
`e-gh`/`f-gh` evidence). Where a cell map's stated
gap was closed by a later phase, the evidence column
says so; where it was not, the cell map's own limit
stands. Status vocabulary:

- **ready-candidate** — whole item text met by wired,
  CI-tested code/docs in main; integrator may promote
  after re-checking the row. Not closed by this doc.
- **partial** — real evidence, named gap remains.
- **model/docs** — pure-logic model or docs only.
- **blocked** — human decision, external
  service/hosting, signing keys, or real hardware.

| Workstream | Ready | Partial | Model/docs | Blocked |
| --- | ---: | ---: | ---: | ---: |
| WS16 pipeline/distributed/collab (1751–1800) | 4 | 24 | 22 | 0 |
| WS17 performance/scale (1801–1850) | 0 | 17 | 29 | 4 |
| WS18 verification/security (1851–1900) | 5 | 25 | 19 | 1 |
| WS19 plugins/ecosystem (1901–1950) | 3 | 19 | 22 | 6 |
| WS20 product/docs/community (1951–2000) | 5 | 17 | 23 | 5 |
| **Total** | **17** | **102** | **115** | **16** |

The 17 ready-candidates: RM-1754 (leases), RM-1764
(cancel), RM-1792 (review packages), RM-1795
(pipeline tests), RM-1857 (rig tests), RM-1858
(animation tests), RM-1869 (audit trail), RM-1885
(redaction), RM-1895 (disclosure policy), RM-1902
(plugin manifest), RM-1903 (capability
declarations), RM-1950 (extension invariants),
RM-1956 (example projects), RM-1975 (changelog),
RM-1984 (code of conduct), RM-1985 (disclosure),
RM-1987 (issue/PR templates). Suggested integrator
counting after adjudication: up to 17 whole items,
each re-checked against its row — not 17 by default.

Why so few, honestly: WS17 has zero ready-candidates
because its items demand measured performance and
the measurements belong to the user's Vega 7 PC
(RM-1850 law); WS16's queue/coordinator/worker stack
is real but its items also demand transports,
backends, and services (HTTP API, object storage,
webhooks, autoscale actuator) that remain models;
WS19/WS20 items repeatedly demand hosting, signing,
moderation, and human verdicts. The partial column
is where the next phases earn: each partial row's
evidence names the specific host/wiring/measurement
that would move it.

## Per-adoption evidence and limits

### PackJobStatus2 adoption (G06/G07, WS16)

- Adoption is lossless in the forward direction:
  queued/cancelled rows migrate, leased/completed
  facts come from the Phase E/F books, completed
  tombstones survive their row vanishing. Downgrade
  refuses with blocker ids instead of requeueing
  finished work.
- The book is the only mutator and enforces the
  Phase F transition table plus fencing generations
  that never repeat per job; undo inverses restore
  exact prior rows but refuse to remove or
  un-complete a completed job.
- Limits: `PackState`, `actuator_pipeline`, session
  dispatch, and journal replay in `lib.rs` are
  untouched (new-files law). The integrator edit is
  specified in-module; until it lands, `LeaseBook` +
  `StatusBook` remain the live split.

### Coordinator restore (G06/G08/G14, WS16)

- Restore brings back all four states, not just
  queued: the round-trip test proves a pre-restart
  lease holder finishes after restore, a completed
  job judges duplicates by success+length, and a
  cancelled job retries by identical resubmit.
- Blocked payloads are the honest centre: the journal
  carries `payload_len` only, so an unresolved queued
  job restores visible-but-unclaimable and unblocks
  only on exact-length bytes (or an identical
  resubmit carrying them).
- Limits: parallel table, not yet `Coordinator`
  itself (`Entry` is private); worker registrations
  still re-register; output bytes for pre-restart
  completions live in artifact storage, not here.
  Quarantined journals restore only on explicit
  operator opt-in.

### Worker executors (G07/G08/G15, WS16)

- Unknown kinds, missing handlers, missing
  capabilities, traversal in project/output names,
  empty/oversize frame ranges, and oversize
  payloads/outputs are all stable-coded refusals —
  nothing falls back to echo, and legacy raw payloads
  echo only when the operator opted in.
- Results are receipt envelopes with SHA-256 of the
  handler result, so artifact commits can be verified
  against reports; advertised kinds/capabilities
  render as JSON for registration and CLI summaries.
- Limits: no render/encode handler exists in this
  crate by design (no such dependency). Real handlers,
  `--executor` CLI selection, and one end-to-end
  render job in `host check` are integrator work;
  until then "worker executes render jobs" is not
  claimed.

### Live drain signal (G07/G19, WS16)

- Nonce + worker-id addressing means a stale signal
  cannot drain a later run and another worker's
  signal cannot drain this one; both are reported
  once, not obeyed and not spammed.
- Atomic temp+rename writes; corrupt signals error
  at startup and mid-run without draining.
- Limits: same-filesystem only, matching the
  loopback-only worker. No socket/OS-signal/cross-
  host drain; the loop call site is integrator work.

## Blocked / not claimed (unchanged)

Remote transport with TLS/auth, WASM plugin runtime,
OS confinement (`ApiGateOnly` stands), vault/secret
resolver, platform publishing, hosted multi-tenant
service, parallel multi-slot worker pool, snapshot
writer, chunk concatenation/audio slicing, signing
keys/first tagged release, marketplace hosting,
Vega 7 real-GPU proof, real-display editor verdict,
named D50 owners, measured D12 samples. None is
advanced beyond the four adoption models above, and
none is claimed. **Zero cells closed, zero whole
items closed, zero ledger movement** in this slice.

## Item-by-item WS16–20 status (RM-1751..RM-2000)

### WS16 (RM-1751..RM-1800)

| Item | Status | Evidence (main, CI-tested unless model/docs) |
| --- | --- | --- |
| RM-1751 Define a durable production job model for scenes, scripts, rigs, renders, exports, and analysis | partial | pack jobs + coordinator table + journal (Phases D-F); bind3 adoption rows |
| RM-1752 Add a queue with priorities, visibility timeouts, fairness, and dead-letter handling | partial | coordinator priority claim + pack queue commands session/MCP/CLI (Phases C-F) |
| RM-1753 Add a worker registry with capabilities, versions, health, and capacity | partial | worker registry model + host worker run/status + capabilities (bind3 executors) |
| RM-1754 Add lease-based task assignment with revocation and stale-worker detection | ready-candidate | coordinator + LeaseBook leases, fencing, expiry; host check CI (Phases E-F) |
| RM-1755 Add typed retry policies with bounded backoff and failure classification | partial | pipeline_queue :: retry_backoff_bounded_and_classified / — |
| RM-1756 Make chunk and artifact commits idempotent by job, task, and digest | partial | idempotent submit/report/commit models; artifact commit journal kind |
| RM-1757 Add local, network, and object-storage artifact backends | model/docs | pipeline_artifacts :: backend_addressing_and_validation / addressing/validation only; no byte movement, no S3/network client |
| RM-1758 Add content-addressed caching for frames, rigs, animation, simulation, and previews | model/docs | pipeline_artifacts :: cache_lru_eviction_and_keys / in-memory index only |
| RM-1759 Add dependency-aware scheduling for import, simulation, rendering, audio, and encode | model/docs | pipeline_schedule :: dag_order_levels_critical_path / not wired to queue execution |
| RM-1760 Add resource matching for CPU, memory, GPU, codecs, and software fallback | model/docs | pipeline_workers :: matching_reasons_and_pick, software_fallback_* / — |
| RM-1761 Add GPU worker pools with device, driver, and benchmark metadata | model/docs | pipeline_workers :: pool_capacity_counts / metadata model; no device probing |
| RM-1762 Add priority classes for interactive, review, and batch work | partial | pipeline_jobs :: priority_classes_order_and_weight / — |
| RM-1763 Add quotas and concurrency limits per project, user, and worker pool | model/docs | pipeline_workers :: quotas_admit_acquire_release / — |
| RM-1764 Add cancellation that revokes leases and preserves verified completed artifacts | ready-candidate | cancel revokes lease, preserve obligation, in coordinator + pack state (Phases D-F) |
| RM-1765 Add progress events for queued, running, failed, and remaining units | partial | pipeline_jobs :: progress_and_remaining_units / event model; no streaming transport |
| RM-1766 Add centralized logs with job and chunk attribution | partial | pipeline_jobs :: log_ring_bounds_and_attribution / bounded ring model; no log service |
| RM-1767 Add cost estimates for CPU, GPU, storage, and egress | model/docs | pipeline_schedule :: cost_estimate_exact / rates caller-supplied |
| RM-1768 Add budget caps and hard stops for expensive production jobs | model/docs | pipeline_schedule :: budget_reserve_warn_hard_stop / — |
| RM-1769 Add multi-tenant isolation for projects, artifacts, caches, and logs | partial | tenant-scoped claim/lease/enforcer checks (Phases E-F) |
| RM-1770 Add scoped secret injection without leaking credentials into manifests or logs | partial | scoped refs + redaction + persisted server-config enforcer (Phase F) |
| RM-1771 Add worker sandboxing and path allowlists | partial | allowlist policy + subprocess ApiGateOnly + grant enforcement (Phases D-F) |
| RM-1772 Add reconciliation for missing, corrupt, duplicate, or orphaned artifacts | model/docs | pipeline_artifacts :: reconciliation_categories / scan inputs caller-supplied |
| RM-1773 Add deduplication of identical work across jobs | partial | pipeline_queue :: dedupe_identical_work / — |
| RM-1774 Add resume from a verified checkpoint after interruption | partial | journal replay rebuild (Phase F) + bind3 restore model |
| RM-1775 Add autoscaling hooks driven by queue depth and projected completion time | partial | pipeline_workers :: autoscale_up_down_and_clamp / advice only; no actuator |
| RM-1776 Add observability for latency, throughput, retries, and integrity | model/docs | job notifications, counts JSON, host check events; no exporter |
| RM-1777 Add audit events for submission, approval, cancellation, access, and deletion | model/docs | session audit log + hash-chained audit model |
| RM-1778 Add signed webhooks with replay protection | partial | pipeline_schedule :: webhook_sign_verify_replay (RFC 4231 vector) / no HTTP delivery/retry sender |
| RM-1779 Add a stable HTTP API for jobs, status, cancellation, and artifacts | model/docs | pipeline_schedule :: api_contract_routes_and_errors / contract model only; no server |
| RM-1780 Add MCP tools for submitting and monitoring production jobs | partial | 53 pack commands incl. pipeline via MCP 1:1 registry (Phase C) |
| RM-1781 Add project comments anchored to entities, frames, shots, rigs, and scripts | partial | Wave 5 comments/review; collab anchors model |
| RM-1782 Add frame-accurate review annotations with timecode and camera metadata | partial | collab_review :: timecode_frame_accurate, frame_annotation_with_camera / — |
| RM-1783 Add approval states for shots, scenes, and final deliveries | partial | Wave 5 approvals + quorum model |
| RM-1784 Add human and agent presence with current selection and task context | model/docs | collab_presence :: presence_lifecycle_and_isolation / no realtime transport |
| RM-1785 Add entity locks and intent announcements for concurrent agents | partial | collab_presence :: lock_exclusive_renew_steal_expired, intents_* / single-process table |
| RM-1786 Add semantic project diffs for scene graphs, scripts, rigs, and animation | model/docs | collab_merge :: semantic_diff_categories / entity/field model; project-format adapter not built |
| RM-1787 Add three-way merge assistance using stable IDs and explicit conflicts | model/docs | collab_merge :: merge_disjoint_fields_auto, merge_same_field_*, merge_delete_* / same adapter limit |
| RM-1788 Add branches for alternate shots, character variants, and client versions | model/docs | collab_merge :: branches_snapshots_merge / in-memory store |
| RM-1789 Add immutable snapshots with hashes and labels | partial | collab_merge :: snapshot_immutable_verify / FNV digest (rm-collab has no sha2); not cryptographic |
| RM-1790 Add history timelines for edits, script runs, renders, and approvals | model/docs | collab_merge :: history_timeline_queries / — |
| RM-1791 Add selective restore for scenes, rigs, clips, assets, and parameters | model/docs | collab_merge :: selective_restore_entities_and_kind / — |
| RM-1792 Add review packages containing video, captions, notes, and manifests | ready-candidate | Wave 20 review package tar with manifest/credits/contact sheet |
| RM-1793 Add share links with expiry, scope, revocation, and watermark options | model/docs | collab_review :: share_link_expiry_scope_revoke / token hash is FNV (not crypto); needs sha2 in integration |
| RM-1794 Add notifications for mentions, approvals, failures, and completed jobs | partial | collab_review :: notifications_dedupe_and_fanout / inbox model; no email/push transport |
| RM-1795 Add tests for queue, leases, retries, cancellation, and artifact verification | ready-candidate | queue/lease/retry/cancel/verify tests wired, CI-green (Phases B-F) |
| RM-1796 Add chaos tests for worker loss, duplicate commits, partial uploads, and partitions | model/docs | pipeline_queue :: chaos_vocabulary_complete + lease/commit/poison tests / fault vocabulary + unit invariants; no chaos harness run |
| RM-1797 Add operator documentation for scaling, recovery, and security | partial | docs/WORKERS.md + runbook model; scaling/recovery prose partial |
| RM-1798 Add a production dashboard for jobs, workers, costs, and integrity | model/docs | collab_acceptance :: dashboard_bands_and_alerts / snapshot/alert model; no UI |
| RM-1799 Add a multi-user, multi-agent acceptance production | model/docs | collab_acceptance :: acceptance_script_valid_and_ordered / scripted scenario; not executed end-to-end |
| RM-1800 Document exactly-once, at-least-once, and best-effort pipeline semantics | partial | semantics vocabulary in pipeline_jobs + this ledger; standalone page owed |

### WS17 (RM-1801..RM-1850)

| Item | Status | Evidence (main, CI-tested unless model/docs) |
| --- | --- | --- |
| RM-1801 Define performance budgets for startup, scene load, viewport, script, animation, render, and web playback | partial | `perf_budgets::PerformanceBudgets` (7 lines) / Wire into session/CLI reporting |
| RM-1802 Build a repeatable benchmark suite for scene, rig, animation, physics, renderer, and web runtime | partial | bench suite specs + bench judge in host check; runner partial |
| RM-1803 Add CPU and GPU profiling with per-phase breakdowns | model/docs | `perf_stats::PhaseBreakdown` / Instrumentation hooks in eval/render |
| RM-1804 Add renderer timestamp queries and pass timing | model/docs | `perf_stats::PassTimingRecord` (+honest unsupported flag) / wgpu query-set wiring in rm-render |
| RM-1805 Reuse GPU buffers, textures, pipelines, and bind groups across frames | partial | `perf_cache::BufferPoolPlan` / Apply to wgpu buffer/texture/pipeline pools |
| RM-1806 Add culling and spatial indexing for large scenes | partial | Wave 10 culling/instancing/LOD wired in renderer |
| RM-1807 Add instancing and batching for repeated meshes and materials | partial | `perf_batching::plan_batches` / GPU instance-buffer submission |
| RM-1808 Add LOD selection and animation LOD | partial | `perf_culling::{LodChain,AnimLod}` / Mesh LOD assets + evaluator hook |
| RM-1809 Add streaming or activation ranges for large worlds and asset sets | model/docs | `perf_culling::{StreamingRange,plan_stream_loads}` / Async asset loader integration |
| RM-1810 Add explicit memory budgets for meshes, textures, animation, physics, and caches | model/docs | `perf_budgets::MemoryBudgets` / Live usage accounting feed |
| RM-1811 Add allocation tracking and leak detection for long sessions | model/docs | `perf_schedule::AllocTracker` / Allocator/site instrumentation |
| RM-1812 Add bounded multithreading for scene evaluation and asset processing | partial | `perf_schedule::WorkerPoolPlan` / Executor (rayon/std threads) wiring |
| RM-1813 Parallelize independent animation, physics, and render preparation work deterministically | partial | `perf_schedule::{partition_ranges,partition_weighted,plan_waves}` / Apply to anim/physics/render-prep |
| RM-1814 Optimize the RMScript VM for scene construction and per-frame updates | model/docs | `perf_kernels::VmBudget` (budget + hot opcodes) / Hook into rm-script VM dispatch |
| RM-1815 Optimize animation evaluation and keyframe lookup | model/docs | `perf_kernels::KeyframeIndex` (hint+binary search) / Adopt in rm-animation sampling |
| RM-1816 Optimize skinning and morph-target deformation | partial | `perf_kernels::{SkinningCost,prune_influences,pack_bone_palette}` / GPU skinning path selection wiring |
| RM-1817 Optimize physics broadphase, solver, cloth, and particles | model/docs | `perf_kernels::{broadphase_pairs,SimCostModel}` / Adopt in rm-core sim solver |
| RM-1818 Reduce texture memory through compression, mipmaps, and streaming | partial | `perf_cache::{TextureFormatClass,fit_texture_budget}` / Compression/streaming pipeline wiring |
| RM-1819 Reduce shader variants and compile-time permutations | model/docs | `perf_cache::ShaderVariantBudget` / Audit real variant axes vs budget |
| RM-1820 Persist pipeline caches where supported | model/docs | `perf_cache::PipelineCacheKey` / Platform cache serialize/restore |
| RM-1821 Reduce startup time by deferring nonessential initialization | model/docs | `perf_schedule::{InitPhase,plan_startup}` / Classify real startup tasks |
| RM-1822 Maintain editor frame-time budgets during playback, scrubbing, and selection | model/docs | `perf_budgets::editor_frame_budget_ms` / Editor HUD/gate wiring |
| RM-1823 Add web runtime frame pacing and memory budgets | model/docs | `perf_budgets::FramePacer` + web profile / rm-web player wiring |
| RM-1824 Add mobile-specific quality and memory tiers | blocked | `perf_budgets::{DeviceClass,device_profile}` / Real-device matrix (user hardware) |
| RM-1825 Add large-scene stress fixtures with thousands of nodes and assets | model/docs | `perf_bench::LargeSceneSpec::generate` (seeded) / Materialize fixture + run |
| RM-1826 Add stress tests for rigs, particles, cloth, and long timelines | model/docs | `perf_bench::StressSpec::standard_set` / Materialize + run |
| RM-1827 Add regression gates with meaningful thresholds and machine metadata | partial | regression gate model + bench judge hardware gate (Phase D) |
| RM-1828 Track frame-time percentiles, not just averages | partial | `perf_stats::{FrameTimeStats,PercentileSummary,FrameHistogram}` / Feed from frame loop |
| RM-1829 Use asynchronous readback for previews, thumbnails, and verification | model/docs | `perf_schedule::ReadbackQueue` / wgpu map_async wiring |
| RM-1830 Add staging-buffer pooling and asynchronous uploads | model/docs | `perf_cache::StagingRing` / wgpu upload path wiring |
| RM-1831 Improve draw sorting and state-change minimization | model/docs | `perf_batching::{sort_batches,count_state_changes}` / Apply in render submission |
| RM-1832 Track and reduce draw calls in representative scenes | partial | `perf_batching::DrawCallReport` / Report in bench/showcase output |
| RM-1833 Batch text, overlays, and UI rendering | model/docs | `perf_batching::plan_ui_batches` / Overlay renderer wiring |
| RM-1834 Add particle and effect performance tiers | model/docs | `perf_batching::EffectTier` / Emitter wiring |
| RM-1835 Add cloth and hair budgets with graceful quality fallback | model/docs | `perf_batching::ClothHairBudget` fallback ladder / Solver wiring |
| RM-1836 Optimize scene queries and selection in large hierarchies | partial | `perf_culling::{Bvh,SpatialGrid}` / Editor picking wiring |
| RM-1837 Optimize asset I/O and import throughput | model/docs | `perf_schedule::plan_io_chunks` / Parallel importer wiring |
| RM-1838 Add cache warming for repeated previews and renders | model/docs | `perf_cache::warming_plan` / Preview/render warm-up hook |
| RM-1839 Track compiler and RMScript build times | model/docs | `perf_stats::BuildTimeRecord` / CI recording step |
| RM-1840 Track native and WASM binary sizes | model/docs | `perf_stats::{BinarySizeRecord,size_delta}` / CI recording step |
| RM-1841 Add WASM memory limits and startup budgets | partial | Wave 19 wasm bundle measured 4,960,832 bytes; budget model |
| RM-1842 Add thermal/power documentation for sustained workloads | model/docs | `DeviceProfile::thermal_note` per class / Expand into docs page with measured data (user devices) |
| RM-1843 Define quality tiers that map to measurable settings | partial | `perf_budgets::{QualityTier,QualitySettings,QualityScaler}` / Renderer settings application |
| RM-1844 Add a device and browser capability matrix | blocked | `perf_budgets::CapabilityEntry` / Populate from real devices/browsers |
| RM-1845 Document performance profiles for laptop, workstation, CI, and mobile | model/docs | `perf_budgets::named_profiles` / Docs page + measured validation |
| RM-1846 Add a 3D production acceptance benchmark | blocked | `perf_bench::acceptance_criteria` (hardware-gated) / **Blocked: run on user's Vega 7** |
| RM-1847 Add a web playback acceptance benchmark | partial | Wave 19 headless Chrome WebGL2 proof; acceptance bench not formalized |
| RM-1848 Maintain an optimization backlog derived from profiles | model/docs | `perf_stats::optimization_backlog`, `VmBudget::hot_opcodes` / Feed from real profiles |
| RM-1849 Add resource cleanup verification after scene and job completion | model/docs | `perf_schedule::ResourceLedger`, `LruCache::clear_unpinned` / Scene/job teardown hooks |
| RM-1850 Document measured baselines and never claim performance without evidence | blocked | `perf_stats::BaselineRecord` validation + citation / **Blocked: baselines need user-PC runs** |

### WS18 (RM-1851..RM-1900)

| Item | Status | Evidence (main, CI-tested unless model/docs) |
| --- | --- | --- |
| RM-1851 Define a stable error taxonomy for scene, script, rig, render, web, and production failures | partial | code / `verify_taxonomy::TAXONOMY` (scene/script/rig/render/web/production/security), validation, legacy-code mapping (partial mapping table) |
| RM-1852 Add golden 3D scenes covering transforms, materials, lights, shadows, transparency, and text | partial | partial / comparison contract in `verify_determinism`; the golden scenes/renders themselves are renderer/CI work — blocked here |
| RM-1853 Add deterministic frame hashes with documented tolerances | partial | code / `frame_hash`, `compare_frames`, `FrameTolerance` |
| RM-1854 Add a determinism matrix across native, WebGPU, WebGL2, CPU fallback, and platforms | partial | code (model) / `MatrixCell`, `summarize_matrix` (unmeasured blocks claim); measured cells need CI/hardware runs — blocked |
| RM-1855 Add parser, compiler, VM, and script-runtime fuzzing | model/docs | partial / corpus/mutation/property harness in `verify_fuzz`; running it against parser/VM is fix-phase/CI |
| RM-1856 Add asset parser fuzzing for glTF, images, audio, fonts, archives, and scene files | model/docs | partial / seed corpora for glTF/archive/scene/subtitle; parser runs blocked as above |
| RM-1857 Add rig tests for hierarchy, skinning, constraints, IK, and retargeting | ready-candidate | Wave 13 rig tests CI-green (hierarchy/skinning/IK/retarget) |
| RM-1858 Add animation tests for curves, blending, state machines, and export sampling | ready-candidate | Wave 12 animation tests CI-green (curves/blend/state/export) |
| RM-1859 Add physics determinism and collision regression fixtures | partial | blocked / simulation slice |
| RM-1860 Add web runtime tests for load, render, playback, teardown, and browser differences | partial | Wave 19 web runtime browser proof + node web tests in CI |
| RM-1861 Add MCP contract tests for schemas, errors, approvals, and job events | partial | MCP conformance suite + registry/MCP 1:1 tests (Phases B-C) |
| RM-1862 Add agent-skill evaluations for realistic production tasks | model/docs | blocked / needs eval harness + realistic tasks |
| RM-1863 Sandbox RMScript by default with no ambient filesystem, network, or process access | partial | code (policy) / `GrantSet::sandbox_default`; VM enforcement wiring is fix-phase |
| RM-1864 Add capability grants for assets, scripts, render, export, network, and plugins | partial | capability grants + server-config enforcement persisted (Phase F) |
| RM-1865 Enforce path canonicalization, root allowlists, and symlink-escape denial | partial | workspace allowlist (Wave 1) + security_paths canonicalization model |
| RM-1866 Add script memory, CPU, allocation, and execution-time limits | partial | code (accounting) / `ScriptBudget`/`BudgetMeter`; VM charging hooks fix-phase |
| RM-1867 Isolate plugins and native extensions behind a capability boundary | partial | code (policy) / attenuation rule in `security_capability`; process/WASM isolation itself is plugin slice — blocked |
| RM-1868 Keep secrets out of projects, scripts, logs, manifests, previews, and agent outputs | partial | code / `security_redact::{scan_text,redact_json,assert_secret_free}`; call-site wiring fix-phase |
| RM-1869 Add an append-only audit trail for sensitive commands and approvals | ready-candidate | append-only session audit + hash-chained AuditTrail model |
| RM-1870 Add dependency scanning and SBOM generation | partial | SBOM 629 components (Wave 6) + provenance model |
| RM-1871 Sign releases, installers, and update manifests | blocked | partial / `SignatureClaim`, `UpdateEntry`; real signing keys + crypto verification blocked — explicitly not faked |
| RM-1872 Add build provenance and reproducible-release checks | partial | code (model) / `Provenance`, `check_reproducible`; CI double-build proof fix-phase |
| RM-1873 Write a threat model covering project files, scripts, assets, fonts, plugins, browsers, workers, and MCP | model/docs | partial / inputs/boundaries encoded in `security_injection` + this doc; the full written threat-model document is still owed |
| RM-1874 Treat project text, scripts, subtitles, and metadata as untrusted prompt-injection content | partial | code / origin labels, invisible-char stripping, heuristic signals, fencing |
| RM-1875 Add decompression, media, node-count, and script-size limits | partial | code / `SizeLimits` checks |
| RM-1876 Add denial-of-service protections for huge scenes, loops, shaders, and render graphs | partial | code (budgets) / `TraversalBudget`, `RateLimiter` actor cap, size limits; enforcement wiring fix-phase |
| RM-1877 Add rate limits and request-size limits to local and remote services | model/docs | code / `TokenBucket`, `RateLimiter`, `check_request` |
| RM-1878 Authenticate and scope MCP and web-review access | partial | authenticated HTTP MCP (Wave 6) + scoped tokens model |
| RM-1879 Use TLS and origin validation for browser-facing services | model/docs | partial / `origin_allowed`, `check_transport` policy; TLS termination itself blocked (transport) |
| RM-1880 Enforce CSP and secure webview defaults | model/docs | code (policy) / `CspPolicy` builder + auditor; header emission in editor/web fix-phase |
| RM-1881 Apply least-privilege desktop capabilities and filesystem scopes | model/docs | code (policy) / `DesktopScope::least_privilege` + widening report; Tauri config wiring fix-phase |
| RM-1882 Protect archive extraction from traversal, bombs, and device-file attacks | partial | code / `validate_archive` (traversal/bomb/link/device/dupes) |
| RM-1883 Harden media and model parsers with bounds and integrity checks | model/docs | partial / `declared_fits` overflow guard + fuzz seeds; per-parser adoption fix-phase |
| RM-1884 Use secure temporary directories and cleanup verification | model/docs | code / `temp_dir_name`, `check_cleanup_target` |
| RM-1885 Redact usernames, tokens, paths, and private URLs from diagnostics | ready-candidate | security_redact scan/redact wired + tests |
| RM-1886 Add project permission manifests declaring required capabilities | model/docs | code / `PermissionManifest::validate/partition` (request ≠ grant) |
| RM-1887 Add approval gates for destructive, paid, networked, and published actions | partial | approval gates: confirm gates in pack handlers (Phase C) + model |
| RM-1888 Add security incident response and advisory procedures | model/docs | blocked / process/runbook document, not code; owed as docs |
| RM-1889 Add security regression tests for path, archive, argument, and secret cases | partial | code (cases) / path/archive/secret/injection cases in module tests; CI execution fix-phase |
| RM-1890 Add fuzz and security checks to the release pipeline | model/docs | partial / `ReleaseGate::Security` + harness; CI workflow changes are outside disjoint-file scope — blocked here |
| RM-1891 Add a compatibility matrix for script, scene, plugin, and web-runtime versions | model/docs | code (model) / `CompatRow`, unknown-version rejection; populated matrix data fix-phase |
| RM-1892 Add release gates for tests, determinism, security, docs, and migrations | model/docs | code (model) / `evaluate_release` (unmeasured blocks); CI wiring blocked as RM-1890 |
| RM-1893 Add support bundles with versions, profiles, and redacted diagnostics | model/docs | code (model) / `SupportBundle::shareable`; bundle assembly fix-phase |
| RM-1894 Document every security boundary and unsupported trust assumption | model/docs | partial / module docs state boundaries; consolidated security-boundary doc still owed |
| RM-1895 Add a vulnerability reporting and disclosure policy | ready-candidate | root SECURITY.md promoted + CI-gated (Phase C) |
| RM-1896 Add an end-to-end security acceptance scenario with an untrusted project | partial | partial / primitives exist (manifest partition, fencing, preflight); end-to-end scenario test fix-phase |
| RM-1897 Add a preflight that blocks render on invalid rigs, missing assets, or insecure scripts | partial | preflight aggregation model; Wave 20 preflight partial in ledger |
| RM-1898 Add governance for human approval of agent-produced final assets | model/docs | code (policy) / `FinalDelivery`/`Paid` named-human + no self-approval |
| RM-1899 Add an auditable release evidence bundle | model/docs | code (model) / `validate_evidence_bundle`; bundle production fix-phase |
| RM-1900 Document what is verified in CI, what needs real hardware, and what remains unknown | partial | code (model) / `VerificationClaim` (no evidence ⇒ Unknown), matrix unmeasured state; populated ledger fix-phase |

### WS19 (RM-1901..RM-1950)

| Item | Status | Evidence (main, CI-tested unless model/docs) |
| --- | --- | --- |
| RM-1901 Publish a plugin API for commands, events, asset adapters, render hooks, and editor panels | partial | P / contributions.rs declares all five + activation events; host dispatch wiring pending |
| RM-1902 Define a plugin manifest with ID, version, compatibility, capabilities, and entry points | ready-candidate | manifest v2 schema + validation, rm-plugin wired (Phase B) |
| RM-1903 Add capability declarations for filesystem, network, render, asset, and editor access | ready-candidate | granular capability declarations + grant enforcement (Phases E-F) |
| RM-1904 Add install, enable, disable, update, and uninstall lifecycle operations | partial | lifecycle state machine + session/panel enable-disable (Phases C-F) |
| RM-1905 Isolate plugins so crashes and faults cannot corrupt the core session | partial | P / fault budget + quarantine + sandbox policy; OS/WASM enforcement pending |
| RM-1906 Add a local plugin registry for development and offline installations | model/docs | M / registry.rs discovery merge + index; file IO is host |
| RM-1907 Add a curated marketplace or index with signing and compatibility metadata | blocked | P / index + listing gate + trust model; hosting B (no spending) |
| RM-1908 Publish an SDK with templates, examples, and typed API bindings | partial | P / crate API + scaffold_manifest + 5 examples; published SDK package pending |
| RM-1909 Add WASM plugins as the default portable extension format | partial | P / kind/entry/policy modelled; WASM runtime B (host work) |
| RM-1910 Define a native-plugin ABI only for cases that cannot be served by WASM | model/docs | P / native kind + abi_version + approval warning; loader pending |
| RM-1911 Add editor extension points for panels, inspectors, commands, and overlays | partial | P / declarative contributions validated; editor rendering pending (E19 overlap) |
| RM-1912 Add renderer extension points for passes, materials, and post effects | partial | P / render-hook slots + cost classes; renderer execution pending |
| RM-1913 Add asset importer and derivative-provider extension points | partial | P / asset-adapter contribution; execution pending |
| RM-1914 Add DCC bridge plugins for Blender and other interchange tools | blocked | B / contribution shape ready; bridge plugin itself not built |
| RM-1915 Add agent-tool extension points with schema validation and permission checks | model/docs | M / object-schema requirement + agent_tool capability + approval flag |
| RM-1916 Add RMScript package support for reusable scene, rig, and animation libraries | partial | P / rmscript_package kind/entry/capability; package loader wiring pending |
| RM-1917 Add template packages for scenes, materials, rigs, cameras, and production presets | model/docs | M / template contributions + template-pack example |
| RM-1918 Add plugin signing and checksum verification | partial | P / checksums computed; signature crypto injected via trait, real verifier wiring pending |
| RM-1919 Add license and attribution metadata to plugin packages | model/docs | M / LicenseInfo + listing gate requires SPDX |
| RM-1920 Add compatibility checks against engine, scene, script, and MCP versions | model/docs | M / version.rs compat matrix report |
| RM-1921 Version plugin APIs with deprecation windows | model/docs | M / ApiWindow + CompatibleDeprecated |
| RM-1922 Document the plugin SDK and security model | partial | docs/PLUGINS.md + plugin-cells invariants |
| RM-1923 Add runnable plugin examples for importers, panels, render passes, and agent tools | partial | P / 5 manifests validate; runnable binaries blocked on WASM runtime |
| RM-1924 Add plugin unit, integration, and compatibility tests | partial | P / unit tests in-crate; integration after wiring |
| RM-1925 Add conformance tests for marketplace and registry packages | model/docs | M / conformance suite + listing gate tests |
| RM-1926 Add security review and permission auditing for plugins | model/docs | M / audit_permissions (unused grants, ungranted use) |
| RM-1927 Add performance budgets and profiling for plugins | model/docs | P / budgets + check_usage/check_perf; measured profiling pending |
| RM-1928 Add dependency management and lockfiles for plugin packages | model/docs | M / resolver + lockfile + drift |
| RM-1929 Add distribution through local files, registries, and optional marketplace | partial | P / source provenance model; fetch/hosting B |
| RM-1930 Add secure update channels and rollback | partial | P / update planning + escalation + rollback transitions; channel transport B |
| RM-1931 Add revocation for compromised plugins | model/docs | M / monotonic revocation list + lifecycle Revoke |
| RM-1932 Add opt-in telemetry with no content leakage | model/docs | M / field allowlist, drop-on-violation |
| RM-1933 Add marketplace moderation and review policy | blocked | P / listing rules modelled; operations/governance B |
| RM-1934 Add plugin usage analytics for maintainers with privacy controls | model/docs | P / aggregate-only model (downloads, allowlisted events); pipeline B |
| RM-1935 Add partner integration guidelines | model/docs | P / contribution/trust contracts are the guideline surface; partner doc pending |
| RM-1936 Add an optional Three.js migration plugin that generates RMScript and reports gaps | model/docs | B / not built; agent-tool/asset-adapter shape ready |
| RM-1937 Add a Blender bridge plugin example | blocked | B / not built (see RM-1914) |
| RM-1938 Add a web embedding plugin example | model/docs | B / not built; rm-web integration pending |
| RM-1939 Add a render-backend plugin example behind a capability boundary | partial | P / render-pass example manifest; backend execution pending |
| RM-1940 Add an asset-provider plugin example | partial | P / asset-importer example manifest; execution pending |
| RM-1941 Add plugin tooling for scaffolding, validation, signing, and publishing | model/docs | P / scaffold + validate + conformance modelled; CLI wiring + signing tool pending |
| RM-1942 Add CLI commands for plugin management | partial | v1 plugin CLI (Wave 5) + pack plugin commands (Phase C) |
| RM-1943 Add MCP tools for discovering and controlling approved plugins | partial | v1 plugin MCP tools + pack commands via MCP (Phase C) |
| RM-1944 Add community templates and contribution guidelines | model/docs | P / template pack + scaffold; guidelines doc pending |
| RM-1945 Add plugin ecosystem governance and compatibility policy | model/docs | P / policy modelled (listing/deprecation); governance decision B |
| RM-1946 Add an acceptance plugin that extends the editor and renderer | blocked | B / needs editor/renderer contribution wiring first |
| RM-1947 Add plugin migration guidance across API versions | model/docs | M / migration_steps + legacy manifest migration |
| RM-1948 Add support policy for first-party and third-party plugins | blocked | B / product/governance decision, not code |
| RM-1949 Add a public roadmap for extension points | model/docs | P / this map is the internal roadmap; publishing is coordinator/user call |
| RM-1950 Document the security and compatibility invariants of every extension boundary | ready-candidate | invariants in plugin-cells + rm-plugin lib docs |

### WS20 (RM-1951..RM-2000)

| Item | Status | Evidence (main, CI-tested unless model/docs) |
| --- | --- | --- |
| RM-1951 Rewrite product positioning around deterministic, agent-directed 3D production with proof-carrying output | model/docs | docs-written / product-positioning.md |
| RM-1952 Rewrite the README with a 3D-first quick start, screenshots, limits, and clear non-goals | partial | spec-only (existing-file edit, out of slice) / positioning + capability matrix ready to lift |
| RM-1953 Add an install-to-first-3D-render tutorial with no hidden steps | partial | docs-written EN+BN / product-tutorial-first-render{,-bn}.md |
| RM-1954 Add native installer, portable package, and headless worker installation paths | partial | v0.1.0 tarball + editor .deb; headless worker run (Phase F); installer spec-only |
| RM-1955 Add starter templates for 3D product scenes, character dialogue, explainers, and social clips | partial | 6 templates incl. product/social/bangla, CI-validated (Phase B) |
| RM-1956 Add example projects for lifecycle, materials, rigging, animation, physics, and web embedding | ready-candidate | 13 example projects across lifecycle/materials/rig/anim/sim/web |
| RM-1957 Add a 3D showcase scene that demonstrates the engine rather than a primitive cube | partial | already-existing + runbook / product-showcases.md |
| RM-1958 Add a rigged-character showcase with animation and facial performance | partial | already-existing + runbook / product-showcases.md |
| RM-1959 Add a browser showcase with WebGPU/WebGL2 fallback and embed code | partial | already-existing (Wave 19) + runbook / product-showcases.md |
| RM-1960 Add an agent/MCP showcase that builds and renders a scene live | partial | already-existing + runbook / product-showcases.md |
| RM-1961 Document the architecture, crate boundaries, and session flow | partial | already-existing / docs/ARCHITECTURE.md via product-docs-map.md |
| RM-1962 Publish the RMScript language reference and standard library | partial | already-existing / docs/RMSCRIPT.md via docs-map |
| RM-1963 Publish the public Rust, CLI, MCP, and web API references | partial | already-existing / CLI/MCP/WEB docs via docs-map |
| RM-1964 Publish the editor guide with viewport, timeline, rigging, and render workflows | partial | already-existing / docs/EDITOR.md via docs-map |
| RM-1965 Publish the rigging and character-animation guide | partial | already-existing / docs/RIGGING.md via docs-map |
| RM-1966 Publish the web runtime and Three.js migration guide | partial | already-existing / docs/WEB.md via docs-map |
| RM-1967 Publish the production delivery guide for video, audio, and subtitles | partial | already-existing / EXPORT/AUDIO/SUBTITLES via docs-map |
| RM-1968 Publish the security and governance guide for agent-operated studios | model/docs | docs-written (index+policy) / docs-map + community-governance |
| RM-1969 Publish migration guides for every breaking scene, script, and plugin change | model/docs | docs-written policy; per-change guides future / product-migration-deprecation.md |
| RM-1970 Version documentation with releases and provide offline-readable output | model/docs | docs-written policy / product-docs-map.md |
| RM-1971 Add documentation search and cross-linking | model/docs | docs-written (grep/RM-id index); site future / product-docs-map.md |
| RM-1972 Add automated checks for broken links, stale examples, and schema drift | model/docs | spec-only (CI wiring needed) / product-docs-map.md checklist |
| RM-1973 Add stable, beta, and nightly release channels | model/docs | docs-written policy / product-release-policy.md |
| RM-1974 Adopt semantic versioning for app, scene, script, plugin, web, and MCP APIs | model/docs | docs-written policy / product-migration-deprecation.md |
| RM-1975 Maintain a structured changelog | ready-candidate | CHANGELOG.md Keep-a-Changelog, maintained through Phase F |
| RM-1976 Add container images for headless 3D rendering and CI | model/docs | spec-only, not built / product-install-paths.md |
| RM-1977 Add package-manager distribution where platform conventions justify it | blocked | spec-only / product-install-paths.md |
| RM-1978 Add signed updates that preserve projects and plugin compatibility | blocked | spec-only / product-release-policy.md |
| RM-1979 Add crash reporting and diagnostics with explicit consent and redaction | model/docs | docs-written policy / product-support-runbook.md |
| RM-1980 Add a doctor command for GPU, browser, codec, font, and asset health | model/docs | spec-only (command not shipped) / product-support-runbook.md |
| RM-1981 Add a support policy with supported versions and escalation paths | model/docs | docs-written / product-support-runbook.md |
| RM-1982 Add community forums or discussion channels with moderation | blocked | docs-written (GitHub of record) / support-runbook + governance |
| RM-1983 Add contribution guides for engine, renderer, editor, docs, and plugins | partial | docs/CONTRIBUTING.md + community-governance doc |
| RM-1984 Add a code of conduct | ready-candidate | root CODE_OF_CONDUCT.md promoted + CI-gated (Phase C) |
| RM-1985 Add a vulnerability disclosure policy | ready-candidate | root SECURITY.md promoted + CI-gated (Phase C) |
| RM-1986 Add a public roadmap with status labels and non-goals | model/docs | docs-written labels/non-goals / governance + roadmap-executable |
| RM-1987 Add issue and pull-request templates requesting reproductions and fixtures | ready-candidate | .github issue + PR templates promoted + CI-gated (Phase C) |
| RM-1988 Add partner integration guidelines and compatibility marks | model/docs | docs-written / community-governance |
| RM-1989 Package the `rustmotion-control` skill with install and version checks | partial | skills/rustmotion-control packaged in repo; version checks partial |
| RM-1990 Add skill evaluations across 3D, rigging, animation, render, and failure scenarios | model/docs | docs-written suite; runs pending / product-skill-evals.md |
| RM-1991 Add a benchmark showcase comparing Three.js-style scenes and documenting tradeoffs | model/docs | docs-written honesty rules; no new numbers / product-showcases.md |
| RM-1992 Add a capability matrix for native, web, editor, renderer, rigging, and production features | model/docs | docs-written / product-positioning.md |
| RM-1993 Add licensing and attribution guidance for templates, assets, and plugins | model/docs | docs-written / product-licensing.md |
| RM-1994 Add accessibility documentation and acceptance criteria | blocked | docs-written; audit blocked-human / product-accessibility.md |
| RM-1995 Add localization guidance for the editor and subtitles, including Bangla and RTL | blocked | docs-written; RTL unverified / product-localization-bangla-rtl.md |
| RM-1996 Add adoption metrics for time-to-first-render, agent success, and crash-free sessions | model/docs | docs-written definitions / product-adoption-metrics.md |
| RM-1997 Add a release-readiness checklist covering tests, security, docs, migrations, and rollback | model/docs | docs-written / product-release-policy.md |
| RM-1998 Add a complete 3D production acceptance demo with RMScript, rigging, web export, and manifest | model/docs | spec/script written; CI run pending / product-acceptance-demo.md |
| RM-1999 Make every released artifact proof-carrying: source hash, build identity, asset hashes, and verification instructions | model/docs | docs-written policy / product-release-policy.md |
| RM-2000 Make this roadmap executable: every item has an owner, evidence, status, and proof artifact before completion | model/docs | this catalog: owner role + evidence + status per item; proof artifact still per-item |
