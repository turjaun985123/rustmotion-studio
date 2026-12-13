# Phase E writer 4 — Per-workstream evidence, domains G+H

Branch `mega/e-gh` off main `0487a33` (ledger 1,581/10,000).
Scope: concrete evidence for all 40 workstreams of
`analysis/plan-3/07-production-cloud.md` (G01–G20,
RM-8001–9000) and `analysis/plan-3/08-trust-ecosystem.md`
(H01–H20, RM-9001–10000), judged against the 50 dimensions
in `analysis/plan-3/00-dimensions.md`, plus the host
bindings/consumers in `docs/mega/e-gh-cells.md`.

## Method (anti-circular)

Phase D audited the deep pack's 4,085 model-claimed cells
to zero because a generic engine accepting its own
canonical record is not per-workstream proof. This doc
therefore cites only workstream-specific artifacts:
named source files, named cell maps with their claimed
dimension lists, shipped docs/examples, and CI evidence
already recorded in `PROGRAM_STATUS.md` (Phase D green
run 49172360704 on `7a8e09d`, merged `d176911`). A row
saying "model + tests" means pure logic with unit tests
wired into its crate; it does not mean a host, service,
measurement, or human verdict exists. Nothing in this doc
closes a cell or moves the ledger; promotion is the
integrator's call after wiring + CI, per dimension.

Status key: **Wired** = in main and CI-tested;
**Model** = wired pure logic + tests, host/service absent;
**Docs** = written artifact, no executable proof;
**This slice** = new `bind_*` code in this branch,
unwired and unverified until the integrator wires it;
**Blocked** = needs human/external/hardware input.

Prior cell claims this evidence rests on (code-exists,
partial, not closed): pipeline slice 119 G cells
(`docs/mega/pipeline-cells.md`), production slice 74 G
cells (`docs/mega/production-cells.md`), trust slice 84 H
cells (`docs/mega/trust-cells.md`), security slice H01/
H02/H03/H06/H10/H12/H13/H17/H18 dimension rows
(`docs/mega/security-cells.md`), plugin slice H06/H07
(`docs/mega/plugin-cells.md`), product docs cells
(`docs/mega/product-cells.md`).

## Domain G — Production pipeline & cloud (RM-8001–9000)

| WS | Concrete evidence | Honest limit / next proof |
| --- | --- | --- |
| G01 Asset ingestion (8001) | Model: `crates/rm-encoding/src/pack_ingest.rs` (identity/dedupe/relink/quarantine/derivatives, 12 dims claimed); Wired: `crates/rm-core/src/assets.rs`, Wave 18 asset import/CLI/session commands in ledger | Importer probes caller-supplied facts in the pack; conformance suite over real hostile assets (D24 fuzz, D48 demo) not run |
| G02 DCC interchange (8051) | Wired: glTF/GLB import+export round-trip, OBJ/STL/PLY/USDA/SVG/Lottie subsets, typed-unsupported FBX/Alembic/USDZ (Wave 18); Model: `pack_ingest` capability matrix + loss report (9 dims) | FBX/Alembic/Blend unsupported; texture bytes name-referenced not embedded (OBJ/fox grey); Blender bridge Blocked (absent on runner) |
| G03 Project format (8101) | Wired: format v4 multi-scene, stable UIDs, migration golden (Wave 2), `docs/PROJECT_FORMAT.md`; Model: `pack_ingest` header/migration plan/reference graph (9 dims) | Migration suite covers v1–v4 fixtures in repo only; no third-party project corpus |
| G04 Versioning/diff/merge (8151) | Model: `crates/rm-collab/src/collab_merge.rs` semantic diff, 3-way merge, branches/snapshots/restore (12 dims); Wired: `crates/rm-collab/src/diff.rs` entity/frame diff (Wave 5) | Project-format adapter (entity map ↔ rm-core project) not built; snapshot digest FNV in collab, not cryptographic |
| G05 Review/approval (8201) | Wired: comments/review/approvals (Wave 5, two-reviewer proof); Model: `collab_review.rs` anchors/annotations/quorum/share links (10 dims) | No realtime transport, email/push, or hosted review; share-link token hash FNV |
| G06 Job queue (8251) | Model: `pipeline_jobs.rs` + `pipeline_queue.rs` priority/leases/retries/dedupe/cancel (11 dims); Wired hosts: `host_journal.rs`, `host_transport.rs`, `host_worker.rs`; This slice: `bind_coordinator.rs` leasing + `bind_job_source.rs` journal discipline, `bind_worker_lease.rs` session lease book | No durable hosted queue service; coordinator table rebuild from journal replay is integrator work; chaos harness against real processes not run |
| G07 Worker fleet (8301) | Model: `pipeline_workers.rs` registry/matching/pools/quotas/autoscale advice (10 dims); Wired: `host_worker.rs` loop + `rustmotion host check` CI step; This slice: tenant-scoped claim/heartbeat/release binding | No worker binary/CLI surface beyond `host check`, no GPU device probing, autoscale has no actuator, execution synchronous (no multi-slot pool) |
| G08 Distributed render (8351) | Wired: chunk planning/manifests/verify/assemble in `crates/rm-distributed/src/lib.rs` + `queue.rs`, distributed multi-scene MP4 (Wave 2); Model: queue/artifacts/schedule (12 dims); This slice: claim→report exactly-once binding | Loopback transport only, no TLS/auth/remote workers; no chaos/reconnect run; payload bytes ride JSON frames (frame cap bounds job size) |
| G09 Artifact storage (8401) | Model: `pipeline_artifacts.rs` idempotent commits/backends/cache/checkpoints (11 dims); Wired: `host_journal.rs` `ArtifactCommitted` sync policy, content-addressed assets (Wave 18 pack/unpack hash-verified) | No object-storage/network client, no byte movement beyond local files; retention lifecycle is model-only |
| G10 Cost/budget (8451) | Model: `pipeline_schedule.rs` cost estimate + budget reserve/warn/hard-stop (7 dims), `pack_schedule_cost.rs` rate-card estimates | Rates caller-supplied planning constants; no billing, metering, or egress measurement exists or is claimed |
| G11 Multi-tenant (8501) | Model: tenant keys/isolation checks in `pipeline_schedule.rs`, jobs/queue/artifacts (7 dims); This slice: tenant-scoped worker claim (`bind_coordinator`), tenant lease filter (`bind_worker_lease`) | No hosted multi-tenant deployment; unscoped local worker leases any tenant by design (stated, single-tenant local) |
| G12 Secrets/sandbox (8551) | Model: scoped secret references + redaction, sandbox allowlists (7 dims); Wired: `security_redact.rs`, `security_paths.rs`, subprocess API gate `host_subprocess.rs`; This slice: `bind_grant_enforcement.rs` pending→enforced + check side | No vault/resolver, no OS sandbox, no WASM runtime; subprocess remains `ApiGateOnly`, not confinement |
| G13 Observability/SRE (8601) | Model: metrics rollup, hash-chained audit, dashboard bands/alerts (7 dims); Wired: session audit log, job notifications, `host check` CI evidence | No metrics/log exporter, no operations dashboard UI, no SLO measurement on a running service |
| G14 Backup/recovery (8651) | Wired: `host_journal.rs` replay recovery, torn-tail truncation, atomic compaction, advisory lock; session journal recovery (Wave 6); Model: checkpoints/snapshots (7 dims) | No snapshot writer producing compaction markers, no restore drill on a killed process, no off-site backup |
| G15 Encoding/finishing (8701) | Wired: `crates/rm-encoding/src/finishing.rs` profiles/codecs/two-pass/batch+resume, ffprobe-verified outputs (Wave 20); Model: rendition ladder/chunk plans (15 dims); This slice: `bind_delivery_encoder.rs` chunk-plan execution + resume + receipt verification over injected encoder | Encoder binding is injected IO — this slice does not claim FFmpeg ran; HDR is metadata over SDR frames; alpha content mostly opaque |
| G16 Audio/subtitles (8751) | Wired: `crates/rm-audio/src/finishing.rs` buses/ducking/loudness/stems, `crates/rm-compositor/src/subtitles.rs` burn-in/soft tracks/ASS karaoke/caption QA (Wave 20); Model: `pack_audio_qa.rs`, `pack_subtitle_qa.rs`, localization packs (8 dims) | Visible-char counting is not full grapheme segmentation; script detection coarse ranges, not CLDR; loudness targets are planning constants to re-verify per platform |
| G17 Delivery/publishing (8801) | Model: `pack_delivery.rs` social presets/naming/manifest/publish gate/archival (12 dims); Wired: review packages, batch outputs (Wave 20); This slice: delivery status flips only on verified chunk receipts | No platform publishing API, upload, or approval-to-publish host; publish gate is a model, external publish is Blocked on accounts/approval |
| G18 Compliance/licensing (8851) | Model: `pack_compliance.rs` license kinds/rights/credits/privacy checklist/audit gate (9 dims); `trust_license.rs` SPDX classification | Bookkeeping, not legal advice; unknown licenses block by design; no license audit over a real shipped bundle yet |
| G19 Pipeline automation (8901) | Wired: CLI + MCP + session command registry parity (Phase C 265 surface instances), signed-webhook model, `host` CLI; Model: API contract routes (10 dims) | No HTTP pipeline server, webhook sender, scheduler, or CI-triggered production run beyond repo CI |
| G20 Production acceptance (8951) | Model: `collab_acceptance.rs` dashboard/runbook/test matrix/acceptance script (8 dims); Wired: showcase productions per wave with ffprobe/manifest evidence in ledger | No single signed end-to-end production bundle from source to verified delivery; acceptance script not executed as one run; Vega 7 real-GPU verdict Blocked on user hardware |

## Domain H — Trust, ecosystem & business (RM-9001–10000)

| WS | Concrete evidence | Honest limit / next proof |
| --- | --- | --- |
| H01 Security architecture (9001) | Model+Wired: `security_capability/audit/redact/paths/limits/auth/injection.rs`, taxonomy/preflight (security slice D02/D09/D10/D14/D15/D24/D38/D44); This slice: grant enforcement check side (pending allows nothing, segment-boundary prefixes, lifecycle gating) | Written threat-model doc still owed; heuristics are tripwires; no signature/TLS/key custody; enforcement host is injected, not a running server |
| H02 Supply chain (9051) | Model: `verify_provenance.rs` SBOM/provenance/evidence, `trust_audit.rs` attestation/custody (trust slice 4 dims + security D15/D24/D47/D49); Wired: SBOM 629 components + reproducible tarball (Wave 6) | Digest checks shape-only in trust model; no signing keys, no vuln-DB lookup, no signed release |
| H03 Release engineering (9101) | Model: `trust_release.rs` semver/channels/deprecation/compat/checklist/rollback; Docs: `docs/mega/product-release-policy.md`; `.github/workflows/release.yml` exists | No release tagged in Phase C/D; rollback drill and channel promotion are human/process, Blocked on signing/first tag decision |
| H04 Documentation (9151) | Docs: 35 `docs/*.md` references (MCP, PLUGINS, WORKERS, FINISHING, …), `docs/mega/product-docs-map.md`, tutorials EN/BN | No docs build/link/example check automation; README rewrite owed; doc-check CI gate Blocked on integrator |
| H05 Templates/examples (9201) | Wired: `templates/` (6), `projects/examples/` (13), `crates/rm-collab/src/templates.rs`, template renders (Wave 5); Docs: `docs/TEMPLATES.md`, product templates gallery | No template gallery UI or acceptance render per template in CI; marketplace distribution absent |
| H06 Plugin SDK (9251) | Model: `crates/rm-plugin/` manifest v2/capability/contributions/lifecycle/registry/trust/sandbox/conformance + 5 `examples/plugins/`; Wired hosts: `host_declarative.rs`, `host_subprocess.rs` (API gate); This slice: plugin grant enforcement + enabled-only check | WASM runtime and OS confinement not built; editor rendering of declarative panels not consumed; published SDK package absent |
| H07 Marketplace (9301) | Model: offline index/search, listing gate, signing/compat metadata, revocation (plugin slice); `examples/registry/fox-helpers` | Hosting/moderation/operations Blocked (no spending, no service); unsigned remote packages refused by design, no curated index exists |
| H08 Partner integrations (9351) | Model: `trust_governance.rs` partner contract + certification thresholds (10 dims) | No partner exists; D47/D50 model-only; DCC/web/cloud partner matrix is a contract shape, not integrations |
| H09 Community/governance (9401) | Docs+Model: `CODE_OF_CONDUCT.md`, issue/PR templates promoted and CI-gated (Phase C), proposal/quorum/recusal model (7 dims), product community-governance doc | Moderation/roadmap operation is human work; no community metrics or decision-record corpus beyond repo history |
| H10 Support/operations (9451) | Model: `trust_support.rs` severity/SLA-target/escalation/bundle manifest; Docs: product support runbook | SLA values are internal targets, not a promise; no support staffing, drill, or bundle assembly host |
| H11 Licensing/business (9501) | Model: `trust_license.rs` core-never-gated invariant, offline entitlement+grace, seats (9 dims); Docs: product licensing boundary, root `LICENSE` | No payment/hosting/activation exists or is claimed; commercial offering needs maintainer business decision (Blocked-human) |
| H12 Benchmarking/showcases (9551) | Model: `trust_metrics.rs` stats + claim verification (unverified on mixed/noisy evidence), determinism matrix contract; Wired: bench/golden judges + `host check` (Phase D), showcase stills/MP4 per wave | No public benchmark report; hardware baselines `AwaitingHardware`; Vega 7 numbers Blocked on user PC |
| H13 Compatibility (9601) | Model: generated matrix defaulting `Unknown`, breaking-surface extraction, `rm-plugin/src/version.rs` compat checks; Docs: `docs/COMPATIBILITY.md`, trust release-compatibility | Per-release populated matrix data owed; unknown-version rejection is model-level |
| H14 Migration (9651) | Model: `MigrationReport` (unnamed losses/irreversibility are problems), Three.js converter + parity fixtures (Wave 10), legacy manifest migration | No guided migration service/pilot; Three.js migration plugin not built; fidelity numbers are supplied, not measured on a pilot |
| H15 Training/certification (9701) | Model: rubric grading (≥70% + ≥half per required item); Docs: first-render tutorials EN/BN, `skills/rustmotion-control` | No certification authority claimed; course fixtures/graded exercises beyond tutorials absent |
| H16 Accessibility/localization (9751) | Wired: EN/BN editor UI, Bangla subtitle shaping with bundled font (Wave 19/20), RTL/font-scale cockpit (Wave 17); Docs: product accessibility + Bangla/RTL localization | Screen-reader pass and real-display verdict Blocked on user; no accessibility audit artifact |
| H17 Data privacy (9801) | Model: `trust_privacy.rs` consent/retention/minimization/PIA, redaction + auth scopes (security D14/D44); content categories never leave device regardless of consent | Export/delete are planning models, execution wiring owed; no hosted data exists to govern yet |
| H18 Incident response (9851) | Model: incident state machine, comms cadence, postmortem completeness, hash-chained audit as detection evidence (7 dims) | Drills are human/process Blocked; disclosure policy beyond root `SECURITY.md` and procedures doc owed |
| H19 Adoption metrics (9901) | Model: task-success-not-vanity metric rules, sample adequacy, k-anonymous rollup suppression (7 dims); Docs: product adoption metrics | No telemetry pipeline or adoption dashboard; opt-in telemetry emission not wired (panel action blocks honestly) |
| H20 Long-horizon research (9951) | Model: bounded experiments requiring hypothesis/metric/budget/exit criteria, ship/kill decisions (7 dims); Docs: product roadmap executable | Research portfolio is a decision model; no funded experiments, exit-criteria reviews are human |

## What this slice adds to the evidence

Five binding consumers (details and cell mapping in
`docs/mega/e-gh-cells.md`): `JobSource` over transport +
journal, coordinator leasing queued jobs, session worker
leasing `Queued` pack jobs, delivery encoder chunk-plan
execution, and grant enforcement. They deepen evidence
for G06/G07/G08/G11/G12/G15/G17/H01/H06 — the exact
"host bindings / actuator consumers" remainder Phase D
left in `PROGRAM_STATUS.md` — but they are unwired in
this branch, so they add zero closed cells and zero
ledger count until the integrator wires them and CI is
green. Suggested integrator counting, following the
Phase D method: execution instances (one per binding
consumer exercised end-to-end in CI), not dimension
cells.
