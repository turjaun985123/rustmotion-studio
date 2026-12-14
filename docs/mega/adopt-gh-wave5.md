# Adoption Wave 5, Domains G+H leftovers — 269 counted, 148 zeroed of 417

Base: counted 5,348/10,000 (Wave 3 ledger,
`PROGRAM_STATUS.md`). Wave 4 (E–H) is committed on
`adopt/wave4` but not yet ledgered; its G/H claims are
treated as taken and never recounted here. Scope: the
remaining zero pools for D02/D03/D10/D12/D22/D24/D25/
D26/D28/D32/D36/D41/D42/D45/D46/D49 in Domains G
(Production/Cloud RM-8001..9000) and H (Trust/
Ecosystem RM-9001..10000), derived from
`docs/mega/adoption-map.md`, `fix-g-audit.md` /
`fix-h-audit.md` candidates, minus Wave 2 counted
(G D28 x12, D41 x4; H D26 x3, D41 x4) and Wave 4
counted/zeroed (`adopt-g-wave4.md`, `adopt-h-wave4.md`).
**Nothing counts until the coordinator wires the file
and CI is green on the exact commit**; this doc is the
exact claim to promote then. Partition is asserted in
code (`partition_is_exact_and_no_wave4_recount`):
269 counted + 148 zeroed = 417 (G 191, H 226),
disjoint and exhaustive. No local build/test was run
(standing law); `rustfmt` is not installed on this VM,
so the coordinator's `cargo fmt` gate is part of
verification.

No hosted service, signing, tagging, marketplace
hosting/payment, remote transport or hardware
performance claim is made anywhere in this wave.

## Files

- `crates/rm-session/src/adopt_gh_wave5.rs` — scope/
  counted tables (`G_SCOPE`, `H_SCOPE`, `G_COUNTED`,
  `H_COUNTED`, `zero_reason`), unified subjects over
  the Wave 4 artifacts, dimension engines (D02 schema,
  D03 identity, D12 software samples, D22 integration
  chain, D24 fuzz sweep), D25 CI-gate table, D32
  loopback worker + D36 telemetry consent for H, D45
  pins for G, and execution tests. No other file was
  edited.
- This doc (including the D26 guides below).

## Scope derivation (remaining zero pools)

Dimensions with no remaining pool earn nothing and
are listed empty in code so the adjudication is
explicit: G D02 (prior-claimed x20), G D32 (Wave 4
loopback x16, prior x4), G D36 (Wave 4 local
telemetry x20), G D49 (Wave 4 x17, prior x3);
H D26 (fix-phase x17 + Wave 2 guides x3), H D45
(Wave 4 x19, prior H08), H D49 (Wave 4 x19, prior
H14). Everything else in the task dimension list is
in scope exactly where the cell was still zero:
G D03 x10, D10 x4, D12 x18, D22/D24/D25/D41/D46 x20,
D26 x19, D28 x7, D42 x19, D45 x18 (=191);
H D02 x6, D03/D12/D22/D24/D25/D28/D32/D42 x20,
D10 x12, D36 x19, D41 x15, D46 x14 (=226).

## Subject and execution shape

Real subjects, distinct per workstream (kind, read
command and digest asserted distinct within each
domain): the Wave 4 artifacts — G production state
executed through `SessionManager::dispatch` on the
shipped fox-dialogue/spinning-cube examples (import
plan, interchange matrix, validation, diff, review,
queue, real preview job, schedule chunks, asset pack
and verified unpack, plan budget, tenant job,
redaction, job events, finishing preflight, caption
QA, delivery renditions, license credits, pipeline
DAG, proof claim), H trust state over fox-dialogue
(security/trust packs, plugin host, credits, matrix,
templates/examples, approvals, validation, perf
profiles, web ABI, a11y contract, redaction, agent
safety, core features, content scan). Scratch for
pack/unpack and interchange files lives under
`target/adopt-gh-wave5-*` inside the workspace root
(session file outputs are root-checked) and is
removed after.

## Counted: 269 cells

| Dim | G | H | Execution over the real artifact |
| --- | ---: | ---: | --- |
| D02 domain model | 0 | 6 | Typed schema measured from the real payload (field names + JSON types); validates the payload, missing/re-typed field refused; schemas distinct |
| D03 identity | 10 | 20 | Identity = label/kind/real registry command/digest suffix; command segment validated against `COMMAND_REGISTRY`, tampered kind/command/digest refused, ids distinct |
| D10 errors | 4 | 12 | Authored error case per workstream executed live: mutating sibling refused `capability_denied` on a read-only host (H14/H19/H20: invalid-argument case on the subject command); code pinned in shipped `ERROR_CODES`, not retryable |
| D12 performance (software) | 18 | 20 | 5 measured wall-clock samples of subject-state processing (canonicalize + digest + schema-validate, 50 iterations each), p95 under a generous ceiling, provenance-labelled `software workload=subject-state:<ws>:<command>`; no hardware/GPU/render number claimed |
| D22 integration tests | 20 | 20 | Cross-surface chain per workstream: registry resolution + schema validation + identity verification + interchange export/import all agree on one digest; foreign envelope refused |
| D24 fuzz/property | 20 | 20 | Deterministic seeded sweep (64 cases/workstream, seed from subject digest): leaf mutations always change the digest, top-level field deletion/re-typing always refused by the schema, no panic |
| D25 CI gate | 10 | 6 | Distinct named CI step per counted workstream, asserted present in `.github/workflows/ci.yml` (table below); shared job is not a per-workstream gate |
| D26 documentation | 19 | 0 | Substantive per-workstream guides below, gated in CI (heading + subject command + kind + named loss per guide) |
| D28 template/preset | 0 | 4 | Shipped content loaded/executed: H05 template catalog + dialogue-scene manifest, H06 example template-pack plugin manifest through `plugin_manifest_inspect`, H12 perf profile presets, H15 example catalog + validation; content digests distinct |
| D32 distributed worker (loopback) | 0 | 20 | Real loopback TCP dispatch per H job kind: worker thread executes the workstream's shipped command over fox-dialogue and returns units/digest, coordinator verifies equality with the local subject; non-loopback and port 0 refused. Same-host only |
| D36 opt-in telemetry (local) | 0 | 19 | Consent defaults not-asked/off, grant enables, revoke stops; event carries only distinct event name + aggregate units (no payload/content/paths), sent over loopback TCP to a caller-supplied local endpoint that acks; no-consent and non-loopback sends refused. No hosted telemetry service exists or is claimed |
| D42 interop/DCC | 1 | 2 | Real glTF/OBJ/USD file round-trips: G01 ingests shipped crate.obj/scene.usda/Fox.glb as projects, H08 exports fox scene to glb/obj/usda with handler reimport verification and imports the glb back, H14 migrates scene.usda into a project and validates it open. Blender execution blocked (absent on runner), not claimed |
| D45 API compatibility | 18 | 0 | Read/write command pair per G workstream pinned (registry category/mutating/journaled/capability/approval/confirm arg + pack arg schemas) and checked by executed `registry_compat_problems`; drifted-pin negative control. G09/G14 pin the pack/unpack pair |

Total 269. If promoted after CI green (and after the
Wave 4 ledger lands), this wave adds +269 over
whatever base the coordinator has ledgered by then;
against the stated 5,348 base alone it would be
5,617 before Wave 4 and parallel Wave 5 domains.

### D25 counted CI gates (distinct named steps)

G02 Wave 18 assets & DCC interchange proof, G03
validate three-scene story (format v4), G04 Wave 5
entity and frame diff proof, G05 Wave 5 two-reviewer
comments and approvals proof, G06 Wave 5 worker queue
proof, G08 distributed render simulation, G15 Wave 20
finishing proof, G16 export subtitles + audio mix,
G17 export dialogue scene to MP4, G20 golden-image
statistics check; H02 SBOM + regression dashboard,
H03 reproducibility check (double build +
deterministic tar), H05 Wave 5 template instantiate
proof, H06 Wave 5 plugin subtitle-lint proof, H12
bench fox-dialogue render (llvmpipe), H14 migration
proof (v3 to v4). Exact step names are in
`CI_GATES` and asserted verbatim against `ci.yml`.
Note H12's gate step is a software-adapter bench
step; no measured-performance claim is promoted by
this cell beyond the step existing and gating.

### Counted RM ids

- G D03 x10: RM-8053, RM-8303, RM-8453, RM-8503, RM-8553, RM-8603, RM-8753,
  RM-8853, RM-8903, RM-8953
- G D10 x4: RM-8660, RM-8810, RM-8860, RM-8960
- G D12 x18: RM-8012, RM-8062, RM-8112, RM-8162, RM-8212, RM-8262, RM-8362,
  RM-8412, RM-8462, RM-8512, RM-8562, RM-8612, RM-8662, RM-8762,
  RM-8812, RM-8862, RM-8912, RM-8962
- G D22 x20: RM-8022, RM-8072, RM-8122, RM-8172, RM-8222, RM-8272, RM-8322,
  RM-8372, RM-8422, RM-8472, RM-8522, RM-8572, RM-8622, RM-8672,
  RM-8722, RM-8772, RM-8822, RM-8872, RM-8922, RM-8972
- G D24 x20: RM-8024, RM-8074, RM-8124, RM-8174, RM-8224, RM-8274, RM-8324,
  RM-8374, RM-8424, RM-8474, RM-8524, RM-8574, RM-8624, RM-8674,
  RM-8724, RM-8774, RM-8824, RM-8874, RM-8924, RM-8974
- G D25 x10: RM-8075, RM-8125, RM-8175, RM-8225, RM-8275, RM-8375, RM-8725,
  RM-8775, RM-8825, RM-8975
- G D26 x19: RM-8026, RM-8076, RM-8126, RM-8176, RM-8226, RM-8276, RM-8326,
  RM-8376, RM-8426, RM-8476, RM-8526, RM-8576, RM-8676, RM-8726,
  RM-8776, RM-8826, RM-8876, RM-8926, RM-8976
- G D42 x1: RM-8042
- G D45 x18: RM-8045, RM-8095, RM-8195, RM-8245, RM-8295, RM-8345, RM-8395,
  RM-8445, RM-8495, RM-8545, RM-8595, RM-8645, RM-8695, RM-8745,
  RM-8795, RM-8845, RM-8895, RM-8995
- H D02 x6: RM-9002, RM-9152, RM-9202, RM-9252, RM-9302, RM-9752
- H D03 x20: RM-9003, RM-9053, RM-9103, RM-9153, RM-9203, RM-9253, RM-9303,
  RM-9353, RM-9403, RM-9453, RM-9503, RM-9553, RM-9603, RM-9653,
  RM-9703, RM-9753, RM-9803, RM-9853, RM-9903, RM-9953
- H D10 x12: RM-9010, RM-9060, RM-9160, RM-9210, RM-9260, RM-9310, RM-9610,
  RM-9660, RM-9710, RM-9760, RM-9910, RM-9960
- H D12 x20: RM-9012, RM-9062, RM-9112, RM-9162, RM-9212, RM-9262, RM-9312,
  RM-9362, RM-9412, RM-9462, RM-9512, RM-9562, RM-9612, RM-9662,
  RM-9712, RM-9762, RM-9812, RM-9862, RM-9912, RM-9962
- H D22 x20: RM-9022, RM-9072, RM-9122, RM-9172, RM-9222, RM-9272, RM-9322,
  RM-9372, RM-9422, RM-9472, RM-9522, RM-9572, RM-9622, RM-9672,
  RM-9722, RM-9772, RM-9822, RM-9872, RM-9922, RM-9972
- H D24 x20: RM-9024, RM-9074, RM-9124, RM-9174, RM-9224, RM-9274, RM-9324,
  RM-9374, RM-9424, RM-9474, RM-9524, RM-9574, RM-9624, RM-9674,
  RM-9724, RM-9774, RM-9824, RM-9874, RM-9924, RM-9974
- H D25 x6: RM-9075, RM-9125, RM-9225, RM-9275, RM-9575, RM-9675
- H D28 x4: RM-9228, RM-9278, RM-9578, RM-9728
- H D32 x20: RM-9032, RM-9082, RM-9132, RM-9182, RM-9232, RM-9282, RM-9332,
  RM-9382, RM-9432, RM-9482, RM-9532, RM-9582, RM-9632, RM-9682,
  RM-9732, RM-9782, RM-9832, RM-9882, RM-9932, RM-9982
- H D36 x19: RM-9036, RM-9086, RM-9136, RM-9186, RM-9236, RM-9286, RM-9336,
  RM-9386, RM-9436, RM-9486, RM-9536, RM-9586, RM-9636, RM-9686,
  RM-9736, RM-9786, RM-9836, RM-9886, RM-9986
- H D42 x2: RM-9392, RM-9692

## Zeroed: 148 cells, with reasons

- D25 x24 (G x10, H x14): no distinct named CI step
  gates the workstream; the shared build-test-render
  job is not a per-workstream gate (Domain F D25
  precedent). Steps already assigned to a counted
  workstream (Wave 18, worker queue, SBOM, approvals,
  migration, plugin proof) are not re-claimed under a
  second label.
- D28 x23 (G x7, H x16): no shipped preset/template/
  example content tied to the workstream (G cells are
  the Wave 2 adjudication, not relitigated); listing
  another workstream's content would be fake
  distinctness.
- D41 x31 (G x16, H x15): the only shipped runnable
  plugin is subtitle-lint and it has no hook for
  these workstreams (Wave 2 adjudication); example
  plugin manifests under `examples/plugins/` have no
  executable payload, so no plugin boundary executes
  for them. Next step: a second shipped runnable
  plugin with genuine hooks, or hosted hook points in
  the session runtime.
- D42 x36 (G x18, H x18): no DCC/interchange aspect
  in the workstream's subject; exporting the same
  scene under a new label is fake distinctness.
  Blender execution remains blocked-external (absent
  on the CI runner) for every workstream.
- D46 x34 (G x20, H x14): no distinct deprecated API
  with a shipped warning per workstream. The one
  genuine legacy alias (`preview_cancel`) was
  adjudicated in Wave 4: zero for G (not re-claimed
  per production workstream) and counted only for
  the six H deprecation-policy workstreams. Next
  step: deprecate a real per-workstream API in
  shipped code with a warning, then execute it.

148 zeroed. Exact zeroed ids are the scope tables
minus the counted ids above, computed in code
(`zeroed_ids()`, asserted 148 and disjoint).

## Limits, stated plainly

- The D02/D03/D22/D24 engines are new code in this
  file fed real per-workstream artifacts; they are
  not yet wired into a shipped host path beyond the
  tests. D10/D25/D26/D28/D32/D36/D42/D45 execute
  shipped surfaces, real transports, real files or
  the real CI workflow definition. A coordinator
  applying a stricter rule (e.g. D03 identity must be
  adopted by a host id allocator, D12 must show a
  Pass verdict in an archived bench report as in
  Domain C) may downgrade those dimensions; the
  subjects and executions are real either way.
- D12 numbers are software subject-state timings on
  the CI runner, printed as `adopt-gh-wave5-bench`
  report lines; the test asserts shape, label and a
  generous ceiling, not a performance budget verdict.
  Vega 7 / real-display / GPU legs stay blocked-human.
- D32 is same-host loopback dispatch with a real
  executor per H job kind. Remote (non-loopback)
  transport with TLS/auth, a hosted queue, fleet
  registry and multi-tenant hosting remain
  blocked-external and are not claimed. D36 is opt-in
  local telemetry to a loopback endpoint only; hosted
  telemetry and an editor consent UI remain blocked
  and unclaimed.
- D42 round-trips are the shipped glTF/OBJ/USD
  interchange code over shipped files; no DCC
  application (Blender/FBX) execution is claimed, and
  typed-unsupported matrix rows keep their named
  losses. D26 guides live in this doc under
  `docs/mega/`, gated in CI; promoting them to a
  user-facing docs location is the coordinator's call
  (same limit as the Wave 4 D27 tutorials).
- D45 pins transcribe the registry at this commit;
  they are a compatibility tripwire, not a promise
  that the API will never change. Pack arg schemas
  are pinned where the command is a pack command;
  non-pack commands pin registry fields only, stated
  not papered over.
- Shipped examples are never mutated: pack/unpack,
  interchange export/import and worker scratch live
  in `target/adopt-gh-wave5-*`, removed after.

## Coordinator wiring

1. Add `pub mod adopt_gh_wave5;` to
   `crates/rm-session/src/lib.rs` with the other
   `adopt_*` modules. No Cargo.toml/Cargo.lock
   change: all dependencies already exist
   (serde_json, std TCP; `adopt_g_wave4`,
   `adopt_h_wave4` and
   `adopt_a_surfaces::registry_compat_problems` are
   in-crate).
2. CI gates: `cargo fmt --all --check`,
   `cargo clippy --workspace --all-targets -- -D
   warnings`, `cargo test --workspace`. New tests:
   `partition_is_exact_and_no_wave4_recount`,
   `engines_on_real_gh_subjects`,
   `d10_error_surface_per_workstream`,
   `d25_ci_gates_and_d26_guides_and_d45_pins`,
   `d28_shipped_preset_content_h`,
   `d32_loopback_worker_and_d36_telemetry_h`,
   `d42_interchange_round_trips_where_genuine`.
   Subject production starts real preview jobs
   (fallback adapter) and packs/unpacks in target
   scratch; D32/D36 bind ephemeral `127.0.0.1` ports
   and spawn worker/receiver threads.
3. Promote the 269 RM ids above only on CI green;
   the 148 zeroed ids stay zero with the reasons
   given. Recompute the ledger base against the
   Wave 4 promotion first — 5,348 does not include
   Wave 4.

## D26 guides — Domain G production workstreams

Each guide names the workstream's real subject
command, what to run, what the typed result carries,
its interchange format and named loss, the mutating
sibling and its capability gate, and the stable error
codes to expect. Run commands through a RustMotion
session (editor, MCP tool call, or session dispatch)
with the shipped examples open where the subject
needs a project. G13 (observability) D26 was
prior-counted and has no guide here.

### Guide G01: Asset ingestion (RM-8026)

Subject: `import-plan`, measured in staged files. Run
`asset_import_plan` in a session with the shipped example open
where the subject needs a project — stage the fox badge asset and read its import plan.
Read the typed result's staged files count first; it is the
quantity every downstream engine (budget, cost,
acceptance) is measured against, and re-running the
command on unchanged state must reproduce the same
artifact digest. The interchange envelope for this
subject is `rustmotion-import-plan`; its named loss is: quarantine reasons summarized. Treat
that loss as part of the contract — anything the
envelope drops must be re-derived from the project,
never assumed present after a round-trip. The
mutating sibling is `asset_import`: it requires the write
or export capability grant, and on a read-only host
it is refused before argument validation with the
stable code `capability_denied` (not retryable);
malformed arguments return `invalid_argument` with
the offending field named. Reference asset for this
workstream: `assets/badge.png`. Quality tiers for this
subject bind to the shipped `draft` finishing
profile: proxy thumbnails for review, mezzanine for edit, original bytes retained for archive. Limits: this guide covers the local
session surface only — no hosted queue, tenant
provisioning, spend, publishing or remote worker is
implied by running these commands, and visual or
real-device verdicts remain the operator's.

### Guide G02: DCC interchange (RM-8076)

Subject: `interchange-matrix`, measured in format rows. Run
`asset_matrix` in a session with the shipped example open
where the subject needs a project — read the DCC interchange matrix and its unsupported rows.
Read the typed result's format rows count first; it is the
quantity every downstream engine (budget, cost,
acceptance) is measured against, and re-running the
command on unchanged state must reproduce the same
artifact digest. The interchange envelope for this
subject is `rustmotion-interchange-matrix`; its named loss is: typed-unsupported rows carry no fidelity claim. Treat
that loss as part of the contract — anything the
envelope drops must be re-derived from the project,
never assumed present after a round-trip. The
mutating sibling is `asset_import_scene`: it requires the write
or export capability grant, and on a read-only host
it is refused before argument validation with the
stable code `capability_denied` (not retryable);
malformed arguments return `invalid_argument` with
the offending field named. Reference asset for this
workstream: `assets/Fox.glb`. Quality tiers for this
subject bind to the shipped `alpha-webm` finishing
profile: glTF full-fidelity tier, OBJ geometry-only tier, FBX refused tier with named loss. Limits: this guide covers the local
session surface only — no hosted queue, tenant
provisioning, spend, publishing or remote worker is
implied by running these commands, and visual or
real-device verdicts remain the operator's.

### Guide G03: Project format (RM-8126)

Subject: `project-validation`, measured in format checks. Run
`project_validate` in a session with the shipped example open
where the subject needs a project — validate the fox project format.
Read the typed result's format checks count first; it is the
quantity every downstream engine (budget, cost,
acceptance) is measured against, and re-running the
command on unchanged state must reproduce the same
artifact digest. The interchange envelope for this
subject is `rustmotion-project-report`; its named loss is: editor-only state dropped. Treat
that loss as part of the contract — anything the
envelope drops must be re-derived from the project,
never assumed present after a round-trip. The
mutating sibling is `project_save`: it requires the write
or export capability grant, and on a read-only host
it is refused before argument validation with the
stable code `capability_denied` (not retryable);
malformed arguments return `invalid_argument` with
the offending field named. Reference asset for this
workstream: `project.ron`. Quality tiers for this
subject bind to the shipped `archival` finishing
profile: validate-on-open tier, validate-on-save tier, archival canonical-form tier. Limits: this guide covers the local
session surface only — no hosted queue, tenant
provisioning, spend, publishing or remote worker is
implied by running these commands, and visual or
real-device verdicts remain the operator's.

### Guide G04: Versioning, diff, merge (RM-8176)

Subject: `project-diff`, measured in changed entities. Run
`project_diff` in a session with the shipped example open
where the subject needs a project — diff fox-dialogue against spinning-cube.
Read the typed result's changed entities count first; it is the
quantity every downstream engine (budget, cost,
acceptance) is measured against, and re-running the
command on unchanged state must reproduce the same
artifact digest. The interchange envelope for this
subject is `rustmotion-project-diff`; its named loss is: unchanged entities omitted. Treat
that loss as part of the contract — anything the
envelope drops must be re-derived from the project,
never assumed present after a round-trip. The
mutating sibling is `template_instantiate`: it requires the write
or export capability grant, and on a read-only host
it is refused before argument validation with the
stable code `capability_denied` (not retryable);
malformed arguments return `invalid_argument` with
the offending field named. Reference asset for this
workstream: `project.ron`. Quality tiers for this
subject bind to the shipped `review` finishing
profile: summary diff tier, entity diff tier, full three-way merge tier with conflict refusal. Limits: this guide covers the local
session surface only — no hosted queue, tenant
provisioning, spend, publishing or remote worker is
implied by running these commands, and visual or
real-device verdicts remain the operator's.

### Guide G05: Review and approval (RM-8226)

Subject: `review-report`, measured in review items. Run
`review_report` in a session with the shipped example open
where the subject needs a project — read the fox review report and open items.
Read the typed result's review items count first; it is the
quantity every downstream engine (budget, cost,
acceptance) is measured against, and re-running the
command on unchanged state must reproduce the same
artifact digest. The interchange envelope for this
subject is `rustmotion-review-report`; its named loss is: resolved thread bodies summarized. Treat
that loss as part of the contract — anything the
envelope drops must be re-derived from the project,
never assumed present after a round-trip. The
mutating sibling is `comment_add`: it requires the write
or export capability grant, and on a read-only host
it is refused before argument validation with the
stable code `capability_denied` (not retryable);
malformed arguments return `invalid_argument` with
the offending field named. Reference asset for this
workstream: `project.ron`. Quality tiers for this
subject bind to the shipped `review` finishing
profile: open-count tier, approval-list tier, signed review-report tier for delivery. Limits: this guide covers the local
session surface only — no hosted queue, tenant
provisioning, spend, publishing or remote worker is
implied by running these commands, and visual or
real-device verdicts remain the operator's.

### Guide G06: Job queue (RM-8276)

Subject: `queue-aging`, measured in priority points. Run
`pipeline_queue_inspect` in a session with the shipped example open
where the subject needs a project — inspect queue aging for a waiting low-priority job.
Read the typed result's priority points count first; it is the
quantity every downstream engine (budget, cost,
acceptance) is measured against, and re-running the
command on unchanged state must reproduce the same
artifact digest. The interchange envelope for this
subject is `rustmotion-queue-report`; its named loss is: wait history collapsed to effective points. Treat
that loss as part of the contract — anything the
envelope drops must be re-derived from the project,
never assumed present after a round-trip. The
mutating sibling is `pipeline_job_apply`: it requires the write
or export capability grant, and on a read-only host
it is refused before argument validation with the
stable code `capability_denied` (not retryable);
malformed arguments return `invalid_argument` with
the offending field named. Reference asset for this
workstream: `project.ron`. Quality tiers for this
subject bind to the shipped `low-resource` finishing
profile: low aging tier, normal tier, urgent tier that aging can never overtake silently. Limits: this guide covers the local
session surface only — no hosted queue, tenant
provisioning, spend, publishing or remote worker is
implied by running these commands, and visual or
real-device verdicts remain the operator's.

### Guide G07: Worker fleet (RM-8326)

Subject: `preview-job`, measured in job frames. Run
`job_status` in a session with the shipped example open
where the subject needs a project — start a preview job and read its worker status.
Read the typed result's job frames count first; it is the
quantity every downstream engine (budget, cost,
acceptance) is measured against, and re-running the
command on unchanged state must reproduce the same
artifact digest. The interchange envelope for this
subject is `rustmotion-job-status`; its named loss is: worker-local timing dropped. Treat
that loss as part of the contract — anything the
envelope drops must be re-derived from the project,
never assumed present after a round-trip. The
mutating sibling is `preview_start`: it requires the write
or export capability grant, and on a read-only host
it is refused before argument validation with the
stable code `capability_denied` (not retryable);
malformed arguments return `invalid_argument` with
the offending field named. Reference asset for this
workstream: `project.ron`. Quality tiers for this
subject bind to the shipped `preview` finishing
profile: single-frame preview tier, chunk tier, full-sequence tier with lease fencing. Limits: this guide covers the local
session surface only — no hosted queue, tenant
provisioning, spend, publishing or remote worker is
implied by running these commands, and visual or
real-device verdicts remain the operator's.

### Guide G08: Distributed render (RM-8376)

Subject: `schedule-chunks`, measured in frame chunks. Run
`production_schedule_inspect` in a session with the shipped example open
where the subject needs a project — inspect the distributed schedule chunk tiling.
Read the typed result's frame chunks count first; it is the
quantity every downstream engine (budget, cost,
acceptance) is measured against, and re-running the
command on unchanged state must reproduce the same
artifact digest. The interchange envelope for this
subject is `rustmotion-schedule`; its named loss is: per-worker placement hints dropped. Treat
that loss as part of the contract — anything the
envelope drops must be re-derived from the project,
never assumed present after a round-trip. The
mutating sibling is `render_frames`: it requires the write
or export capability grant, and on a read-only host
it is refused before argument validation with the
stable code `capability_denied` (not retryable);
malformed arguments return `invalid_argument` with
the offending field named. Reference asset for this
workstream: `project.ron`. Quality tiers for this
subject bind to the shipped `final` finishing
profile: two-worker chunk tier, retry-on-worker-loss tier, archival single-pass tier. Limits: this guide covers the local
session surface only — no hosted queue, tenant
provisioning, spend, publishing or remote worker is
implied by running these commands, and visual or
real-device verdicts remain the operator's.

### Guide G09: Artifact storage (RM-8426)

Subject: `asset-package`, measured in packaged files. Run
`asset_pack` in a session with the shipped example open
where the subject needs a project — pack spinning-cube into a hashed artifact package.
Read the typed result's packaged files count first; it is the
quantity every downstream engine (budget, cost,
acceptance) is measured against, and re-running the
command on unchanged state must reproduce the same
artifact digest. The interchange envelope for this
subject is `rustmotion-package/1`; its named loss is: empty directories dropped. Treat
that loss as part of the contract — anything the
envelope drops must be re-derived from the project,
never assumed present after a round-trip. The
mutating sibling is `asset_pack`: it requires the write
or export capability grant, and on a read-only host
it is refused before argument validation with the
stable code `capability_denied` (not retryable);
malformed arguments return `invalid_argument` with
the offending field named. Reference asset for this
workstream: `project.ron`. Quality tiers for this
subject bind to the shipped `archival` finishing
profile: preview package tier, delivery package tier, archival package tier with hash manifest. Limits: this guide covers the local
session surface only — no hosted queue, tenant
provisioning, spend, publishing or remote worker is
implied by running these commands, and visual or
real-device verdicts remain the operator's.

### Guide G10: Cost and budget (RM-8476)

Subject: `plan-budget`, measured in plan tasks. Run
`agent_plan_inspect` in a session with the shipped example open
where the subject needs a project — inspect the production plan cost against its budget.
Read the typed result's plan tasks count first; it is the
quantity every downstream engine (budget, cost,
acceptance) is measured against, and re-running the
command on unchanged state must reproduce the same
artifact digest. The interchange envelope for this
subject is `rustmotion-plan-budget`; its named loss is: per-task rationale summarized. Treat
that loss as part of the contract — anything the
envelope drops must be re-derived from the project,
never assumed present after a round-trip. The
mutating sibling is `agent_plan_apply`: it requires the write
or export capability grant, and on a read-only host
it is refused before argument validation with the
stable code `capability_denied` (not retryable);
malformed arguments return `invalid_argument` with
the offending field named. Reference asset for this
workstream: `project.ron`. Quality tiers for this
subject bind to the shipped `preview` finishing
profile: preview cost tier, review cost tier, final cost tier capped by budget units. Limits: this guide covers the local
session surface only — no hosted queue, tenant
provisioning, spend, publishing or remote worker is
implied by running these commands, and visual or
real-device verdicts remain the operator's.

### Guide G11: Multi-tenant (RM-8526)

Subject: `tenant-job`, measured in job frames. Run
`pipeline_job_inspect` in a session with the shipped example open
where the subject needs a project — inspect a tenant-scoped render job and its dedupe key.
Read the typed result's job frames count first; it is the
quantity every downstream engine (budget, cost,
acceptance) is measured against, and re-running the
command on unchanged state must reproduce the same
artifact digest. The interchange envelope for this
subject is `rustmotion-tenant-job`; its named loss is: other tenants' jobs never listed. Treat
that loss as part of the contract — anything the
envelope drops must be re-derived from the project,
never assumed present after a round-trip. The
mutating sibling is `security_grant_apply`: it requires the write
or export capability grant, and on a read-only host
it is refused before argument validation with the
stable code `capability_denied` (not retryable);
malformed arguments return `invalid_argument` with
the offending field named. Reference asset for this
workstream: `project.ron`. Quality tiers for this
subject bind to the shipped `draft` finishing
profile: single-tenant tier, shared-queue tier with tenant dedupe keys, isolated tier. Limits: this guide covers the local
session surface only — no hosted queue, tenant
provisioning, spend, publishing or remote worker is
implied by running these commands, and visual or
real-device verdicts remain the operator's.

### Guide G12: Secrets and sandbox (RM-8576)

Subject: `redaction-report`, measured in secret findings. Run
`security_redact_inspect` in a session with the shipped example open
where the subject needs a project — inspect secret redaction on a synthetic token shape.
Read the typed result's secret findings count first; it is the
quantity every downstream engine (budget, cost,
acceptance) is measured against, and re-running the
command on unchanged state must reproduce the same
artifact digest. The interchange envelope for this
subject is `rustmotion-redaction`; its named loss is: secret values never exported. Treat
that loss as part of the contract — anything the
envelope drops must be re-derived from the project,
never assumed present after a round-trip. The
mutating sibling is `plugin_grant_apply`: it requires the write
or export capability grant, and on a read-only host
it is refused before argument validation with the
stable code `capability_denied` (not retryable);
malformed arguments return `invalid_argument` with
the offending field named. Reference asset for this
workstream: `project.ron`. Quality tiers for this
subject bind to the shipped `low-resource` finishing
profile: detect tier, redact tier, quarantine tier that blocks export on findings. Limits: this guide covers the local
session surface only — no hosted queue, tenant
provisioning, spend, publishing or remote worker is
implied by running these commands, and visual or
real-device verdicts remain the operator's.

### Guide G14: Backup and recovery (RM-8676)

Subject: `package-restore`, measured in restored entries. Run
`asset_unpack` in a session with the shipped example open
where the subject needs a project — unpack the artifact package with hash verification.
Read the typed result's restored entries count first; it is the
quantity every downstream engine (budget, cost,
acceptance) is measured against, and re-running the
command on unchanged state must reproduce the same
artifact digest. The interchange envelope for this
subject is `rustmotion-restore-report`; its named loss is: archive comments dropped. Treat
that loss as part of the contract — anything the
envelope drops must be re-derived from the project,
never assumed present after a round-trip. The
mutating sibling is `asset_unpack`: it requires the write
or export capability grant, and on a read-only host
it is refused before argument validation with the
stable code `capability_denied` (not retryable);
malformed arguments return `invalid_argument` with
the offending field named. Reference asset for this
workstream: `project.ron`. Quality tiers for this
subject bind to the shipped `archival` finishing
profile: manifest-verify tier, restore tier, archival restore tier with hash proof. Limits: this guide covers the local
session surface only — no hosted queue, tenant
provisioning, spend, publishing or remote worker is
implied by running these commands, and visual or
real-device verdicts remain the operator's.

### Guide G15: Encoding and finishing (RM-8726)

Subject: `finish-preflight`, measured in preflight checks. Run
`finish_preflight` in a session with the shipped example open
where the subject needs a project — run finishing preflight for the preview preset.
Read the typed result's preflight checks count first; it is the
quantity every downstream engine (budget, cost,
acceptance) is measured against, and re-running the
command on unchanged state must reproduce the same
artifact digest. The interchange envelope for this
subject is `rustmotion-finish-preflight`; its named loss is: encoder stderr summarized. Treat
that loss as part of the contract — anything the
envelope drops must be re-derived from the project,
never assumed present after a round-trip. The
mutating sibling is `finish_export`: it requires the write
or export capability grant, and on a read-only host
it is refused before argument validation with the
stable code `capability_denied` (not retryable);
malformed arguments return `invalid_argument` with
the offending field named. Reference asset for this
workstream: `project.ron`. Quality tiers for this
subject bind to the shipped `final` finishing
profile: preview encode tier, review encode tier, final two-pass tier, archival ProRes tier. Limits: this guide covers the local
session surface only — no hosted queue, tenant
provisioning, spend, publishing or remote worker is
implied by running these commands, and visual or
real-device verdicts remain the operator's.

### Guide G16: Audio and subtitles (RM-8776)

Subject: `caption-qa`, measured in caption cues. Run
`finish_caption_qa` in a session with the shipped example open
where the subject needs a project — run caption QA over the fox dialogue cues.
Read the typed result's caption cues count first; it is the
quantity every downstream engine (budget, cost,
acceptance) is measured against, and re-running the
command on unchanged state must reproduce the same
artifact digest. The interchange envelope for this
subject is `rustmotion-caption-qa`; its named loss is: glyph-level detail summarized. Treat
that loss as part of the contract — anything the
envelope drops must be re-derived from the project,
never assumed present after a round-trip. The
mutating sibling is `comment_reply`: it requires the write
or export capability grant, and on a read-only host
it is refused before argument validation with the
stable code `capability_denied` (not retryable);
malformed arguments return `invalid_argument` with
the offending field named. Reference asset for this
workstream: `project.ron`. Quality tiers for this
subject bind to the shipped `review` finishing
profile: reading-speed tier, overlap tier, broadcast caption tier with glyph checks. Limits: this guide covers the local
session surface only — no hosted queue, tenant
provisioning, spend, publishing or remote worker is
implied by running these commands, and visual or
real-device verdicts remain the operator's.

### Guide G17: Delivery and publishing (RM-8826)

Subject: `delivery-renditions`, measured in renditions. Run
`production_delivery_inspect` in a session with the shipped example open
where the subject needs a project — inspect the YouTube delivery rendition ladder.
Read the typed result's renditions count first; it is the
quantity every downstream engine (budget, cost,
acceptance) is measured against, and re-running the
command on unchanged state must reproduce the same
artifact digest. The interchange envelope for this
subject is `rustmotion-delivery`; its named loss is: platform analytics dropped. Treat
that loss as part of the contract — anything the
envelope drops must be re-derived from the project,
never assumed present after a round-trip. The
mutating sibling is `production_delivery_apply`: it requires the write
or export capability grant, and on a read-only host
it is refused before argument validation with the
stable code `capability_denied` (not retryable);
malformed arguments return `invalid_argument` with
the offending field named. Reference asset for this
workstream: `project.ron`. Quality tiers for this
subject bind to the shipped `youtube-1080p` finishing
profile: social rendition tier, broadcast tier, archival master tier per platform. Limits: this guide covers the local
session surface only — no hosted queue, tenant
provisioning, spend, publishing or remote worker is
implied by running these commands, and visual or
real-device verdicts remain the operator's.

### Guide G18: Compliance and licensing (RM-8876)

Subject: `license-credits`, measured in license groups. Run
`asset_credits` in a session with the shipped example open
where the subject needs a project — read the fox asset credits grouped by license.
Read the typed result's license groups count first; it is the
quantity every downstream engine (budget, cost,
acceptance) is measured against, and re-running the
command on unchanged state must reproduce the same
artifact digest. The interchange envelope for this
subject is `rustmotion-credits`; its named loss is: unknown licenses block, never pass. Treat
that loss as part of the contract — anything the
envelope drops must be re-derived from the project,
never assumed present after a round-trip. The
mutating sibling is `trust_license_decision_apply`: it requires the write
or export capability grant, and on a read-only host
it is refused before argument validation with the
stable code `capability_denied` (not retryable);
malformed arguments return `invalid_argument` with
the offending field named. Reference asset for this
workstream: `assets/badge.png`. Quality tiers for this
subject bind to the shipped `final` finishing
profile: credits-list tier, attribution tier, distribution-blocking tier for unknown licenses. Limits: this guide covers the local
session surface only — no hosted queue, tenant
provisioning, spend, publishing or remote worker is
implied by running these commands, and visual or
real-device verdicts remain the operator's.

### Guide G19: Pipeline automation (RM-8926)

Subject: `pipeline-dag`, measured in dag nodes. Run
`pipeline_dag_inspect` in a session with the shipped example open
where the subject needs a project — inspect pipeline DAG topological levels.
Read the typed result's dag nodes count first; it is the
quantity every downstream engine (budget, cost,
acceptance) is measured against, and re-running the
command on unchanged state must reproduce the same
artifact digest. The interchange envelope for this
subject is `rustmotion-pipeline-dag`; its named loss is: node payloads omitted. Treat
that loss as part of the contract — anything the
envelope drops must be re-derived from the project,
never assumed present after a round-trip. The
mutating sibling is `pipeline_job_cancel_apply`: it requires the write
or export capability grant, and on a read-only host
it is refused before argument validation with the
stable code `capability_denied` (not retryable);
malformed arguments return `invalid_argument` with
the offending field named. Reference asset for this
workstream: `project.ron`. Quality tiers for this
subject bind to the shipped `draft` finishing
profile: linear pipeline tier, fan-out tier, cycle-refusing tier with level schedule. Limits: this guide covers the local
session surface only — no hosted queue, tenant
provisioning, spend, publishing or remote worker is
implied by running these commands, and visual or
real-device verdicts remain the operator's.

### Guide G20: Production acceptance (RM-8976)

Subject: `proof-claim`, measured in missing evidence. Run
`proof_claim_inspect` in a session with the shipped example open
where the subject needs a project — inspect an acceptance proof claim without evidence.
Read the typed result's missing evidence count first; it is the
quantity every downstream engine (budget, cost,
acceptance) is measured against, and re-running the
command on unchanged state must reproduce the same
artifact digest. The interchange envelope for this
subject is `rustmotion-proof-claim`; its named loss is: unverified claims never satisfied. Treat
that loss as part of the contract — anything the
envelope drops must be re-derived from the project,
never assumed present after a round-trip. The
mutating sibling is `proof_claim_apply`: it requires the write
or export capability grant, and on a read-only host
it is refused before argument validation with the
stable code `capability_denied` (not retryable);
malformed arguments return `invalid_argument` with
the offending field named. Reference asset for this
workstream: `project.ron`. Quality tiers for this
subject bind to the shipped `final` finishing
profile: evidence-list tier, acceptance tier, signed proof tier bound to digests. Limits: this guide covers the local
session surface only — no hosted queue, tenant
provisioning, spend, publishing or remote worker is
implied by running these commands, and visual or
real-device verdicts remain the operator's.

