# Blender D42 per-workstream wave — audit

Branch `wave/blender-d42` from origin/main fae665e.
Ledger untouched; coordinator integrates counting.
Evidence run: CI 49462287771, commit 66258da — blender-dcc
job success: existing fixture proof unchanged and **36/36
subjects passed** every assertion, pairwise-distinctness
failures []. Proof artifact `blender-dcc-proof` carries
`d42/d42-summary.json` + per-cell proof JSON/logs (spec
digest, GLB + converted-GLB SHA-256, both sides' stats,
every check). Web + Editor jobs also success on that run;
the main build job was superseded by this doc-only commit
(cancelled after the blender-dcc verdict was read from the
artifact) and re-verified on the final HEAD run.
Fix round 1 (CI 49460991713, 17/36): driver compared action
names against stats.animations dicts (18 cells); G03 cube
morph exported glTF sparse accessors, which RustMotion
typed-rejects ("bake sparse accessors in the DCC exporter")
— shipped bridge now exports dense morphs
(`export_try_sparse_sk=False`) alongside extras.

## What was built

- `scripts/blender_d42_table.py` — data table: one genuinely
  distinct Blender subject per remaining G/H D42 cell (36),
  each the scene-borne artifact of its workstream: distinct
  geometry composition, object/material names, custom
  properties, timeline markers, and animation/morph/armature/
  camera/light where the workstream has that aspect.
- `scripts/blender_d42_subject.py` — parameterized Blender
  builder (one script, table-driven; no copy-paste scenes).
  Applies redactions (G12/H17 secret/PII custom properties
  removed before save/export; key names recorded, values
  never in stats).
- `scripts/blender_d42_wave.py` — host driver. Per cell:
  Blender build -> shipped `blender_bridge.py` export
  (now `export_extras=True`, custom properties -> glTF node
  extras) -> RustMotion `asset inspect` / `import-scene` /
  `validate` / `asset convert` GLB+OBJ with exact
  mesh/triangle/material/camera/light/skin/morph agreement
  vs Blender stats -> bridge import of converted GLB back
  into Blender, `blender_verify_import.py` exact counts ->
  digest-bound proof JSON per cell (spec digest, GLB +
  converted SHA-256, both sides' stats, every assertion)
  under `output/blender-dcc/proof/d42/` in the existing
  `blender-dcc-proof` artifact. No .blend/.glb/frames
  committed or uploaded.
- Driver also asserts pairwise distinctness across all 36:
  spec digest, object-name set, measured geometry signature
  (kind + triangles + scale per part). Redaction canaries
  asserted absent from exported and converted GLB bytes.
- Existing fixture round-trip proof in `blender-dcc` job
  unchanged.

## Cells claimed (36, CI-proven; counting is the coordinator's)

G03 RM-8142 versioned-format-scene; G04 RM-8192
branch-merge-scene; G05 RM-8242 review-annotation-scene;
G06 RM-8292 queue-lane-chunk-markers; G07 RM-8342
worker-fleet-ring; G08 RM-8392 chunk-tile-assembly;
G09 RM-8442 content-addressed-vault; G10 RM-8492
budget-bar-scene; G11 RM-8542 tenant-pod-isolation;
G12 RM-8592 redacted-sandbox-scene; G13 RM-8642
telemetry-beacon-scene; G14 RM-8692 primary-replica-restore;
G15 RM-8742 finishing-slate-ladder; G16 RM-8792
waveform-caption-scene; G17 RM-8842 delivery-package-scene;
G18 RM-8892 credits-license-scene; G19 RM-8942
pipeline-dag-scene; G20 RM-8992 acceptance-gate-scene;
H01 RM-9042 capability-boundary-scene; H02 RM-9092
provenance-chain-scene; H03 RM-9142 release-train-scene;
H04 RM-9192 doc-pages-scene; H05 RM-9242 template-rig-scene
(armature + morph); H06 RM-9292 plugin-host-modules;
H07 RM-9342 marketplace-stall-scene; H09 RM-9442
council-ring-scene; H10 RM-9492 support-bundle-scene;
H11 RM-9542 license-tier-scene; H12 RM-9592
benchmark-showcase-scene; H13 RM-9642 compat-matrix-grid;
H15 RM-9742 exercise-steps-scene; H16 RM-9792
caption-safe-rtl-scene; H17 RM-9842
minimization-funnel-scene; H18 RM-9892 incident-timeline-scene;
H19 RM-9942 adoption-funnel-scene; H20 RM-9992
horizon-probes-scene.

Already counted, not re-claimed: G01 RM-8042, G02 RM-8092
(prior-counted cell unnamed in wave docs; identified in
`production-cells.md`), H08 RM-9392, H14 RM-9692.
F16 RM-7792 / F18 RM-7892 unchanged blocked-external.

Per-cell measured evidence (meshes/triangles/materials/
cameras/lights agreed exactly Blender vs RustMotion vs
Blender re-import; checks = assertions passed per cell):

| WS | Cell | Subject | Meshes | Tris | Mats | Cam | Lights | Checks |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| G03 | RM-8142 | versioned-format-scene | 4 | 94 | 4 | 1 | 1 | 29 |
| G04 | RM-8192 | branch-merge-scene | 4 | 498 | 4 | 1 | 0 | 28 |
| G05 | RM-8242 | review-annotation-scene | 4 | 572 | 4 | 1 | 0 | 26 |
| G06 | RM-8292 | queue-lane-chunk-markers | 5 | 60 | 5 | 0 | 0 | 29 |
| G07 | RM-8342 | worker-fleet-ring | 5 | 192 | 5 | 0 | 1 | 30 |
| G08 | RM-8392 | chunk-tile-assembly | 5 | 336 | 5 | 1 | 0 | 30 |
| G09 | RM-8442 | content-addressed-vault | 4 | 48 | 4 | 0 | 1 | 28 |
| G10 | RM-8492 | budget-bar-scene | 4 | 48 | 4 | 1 | 0 | 29 |
| G11 | RM-8542 | tenant-pod-isolation | 4 | 142 | 4 | 0 | 1 | 27 |
| G12 | RM-8592 | redacted-sandbox-scene | 4 | 356 | 4 | 1 | 0 | 28 |
| G13 | RM-8642 | telemetry-beacon-scene | 4 | 296 | 4 | 0 | 1 | 26 |
| G14 | RM-8692 | primary-replica-restore | 4 | 312 | 4 | 1 | 0 | 26 |
| G15 | RM-8742 | finishing-slate-ladder | 5 | 124 | 5 | 1 | 1 | 27 |
| G16 | RM-8792 | waveform-caption-scene | 6 | 72 | 6 | 0 | 0 | 31 |
| G17 | RM-8842 | delivery-package-scene | 4 | 100 | 4 | 1 | 0 | 26 |
| G18 | RM-8892 | credits-license-scene | 4 | 868 | 4 | 0 | 1 | 26 |
| G19 | RM-8942 | pipeline-dag-scene | 6 | 1096 | 6 | 1 | 0 | 30 |
| G20 | RM-8992 | acceptance-gate-scene | 4 | 116 | 4 | 1 | 1 | 27 |
| H01 | RM-9042 | capability-boundary-scene | 5 | 120 | 5 | 1 | 0 | 26 |
| H02 | RM-9092 | provenance-chain-scene | 4 | 1050 | 4 | 0 | 1 | 27 |
| H03 | RM-9142 | release-train-scene | 4 | 50 | 4 | 0 | 0 | 27 |
| H04 | RM-9192 | doc-pages-scene | 4 | 46 | 4 | 1 | 0 | 24 |
| H05 | RM-9242 | template-rig-scene | 4 | 410 | 4 | 1 | 1 | 26 |
| H06 | RM-9292 | plugin-host-modules | 4 | 88 | 4 | 0 | 0 | 29 |
| H07 | RM-9342 | marketplace-stall-scene | 5 | 290 | 5 | 1 | 1 | 31 |
| H09 | RM-9442 | council-ring-scene | 5 | 272 | 5 | 0 | 0 | 26 |
| H10 | RM-9492 | support-bundle-scene | 3 | 294 | 3 | 0 | 1 | 24 |
| H11 | RM-9542 | license-tier-scene | 4 | 48 | 4 | 1 | 0 | 25 |
| H12 | RM-9592 | benchmark-showcase-scene | 7 | 2206 | 7 | 1 | 1 | 29 |
| H13 | RM-9642 | compat-matrix-grid | 8 | 194 | 8 | 1 | 0 | 35 |
| H15 | RM-9742 | exercise-steps-scene | 5 | 60 | 5 | 0 | 0 | 30 |
| H16 | RM-9792 | caption-safe-rtl-scene | 4 | 324 | 4 | 1 | 0 | 28 |
| H17 | RM-9842 | minimization-funnel-scene | 4 | 528 | 4 | 1 | 0 | 28 |
| H18 | RM-9892 | incident-timeline-scene | 6 | 422 | 6 | 0 | 1 | 27 |
| H19 | RM-9942 | adoption-funnel-scene | 4 | 68 | 4 | 1 | 0 | 29 |
| H20 | RM-9992 | horizon-probes-scene | 4 | 1036 | 4 | 1 | 1 | 29 |

Per-cell subject rationale is in the table and copied into
each proof JSON. Weakest DCC aspects, flagged for the
coordinator's ruling rather than hidden: H09 governance,
H19 adoption metrics, H20 research, G10 cost — their
subjects are the workstream's visualization/review scenes
exchanged with metadata; if the coordinator rules those have
no genuine DCC aspect, claim 0 for them (32 claimed) without
affecting the rest. All other subjects are production/
trust artifacts that are authored, reviewed or delivered
through a DCC.

## Limits

- Stats/metadata-level proof only; visual quality of the
  subjects was not judged (human verdict if ever claimed).
- glTF only via the shipped bridge; FBX/Alembic/USDZ/.blend
  remain typed-unsupported in RustMotion. OBJ conversion
  losses recorded per cell (`convert_obj_dropped`).
- Custom properties are asserted in the Blender-exported
  GLB extras (root cell/subject + every per-part prop, 36/36).
  RustMotion's converted GLB does **not** preserve extras
  (`converted_glb_extras_preserved` false 36/36) — a named
  loss on the RustMotion re-export leg, recorded per cell,
  not hidden. Geometry/material/camera/light/skin/morph
  counts do survive conversion exactly (asserted).
- Timeline markers are Blender-side scene data recorded in
  stats; glTF has no marker channel, so they do not cross.
- Blender importer helper Icosphere reported by the verify
  script, never counted as source geometry (fixture
  precedent).
- No hosted service, signing, tagging or marketplace claim.
