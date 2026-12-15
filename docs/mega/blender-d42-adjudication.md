# Blender D42 CI attempt — adjudication (prep/blender-ci)

Branch `prep/blender-ci`. Ledger/main untouched; the
coordinator integrates and rules. This doc states what the
new CI evidence proves and, honestly, which of the 38
remaining D42 cells it does and does not close.

## What was built

New `blender-dcc` job in `.github/workflows/ci.yml`:

- Installs pinned official Blender **4.2.23 LTS**
  (`blender-4.2.23-linux-x64.tar.xz` from
  download.blender.org, tarball cached via actions/cache,
  SHA-256 recorded in the proof artifact; version asserted).
- `scripts/blender_roundtrip_fixture.py` builds a
  deterministic scene headlessly: `RM_Root` empty parenting
  cube / UV sphere / cone, three distinct PBR materials,
  camera, sun light, location-keyframed cube animation
  (24 frames @ 24 fps), an animated shape key (morph) on
  the sphere, and a single-bone armature skinning the cone.
- The shipped `scripts/blender_bridge.py` exports it to GLB
  (bridge now also exports cameras/lights; opt-in
  `RUSTMOTION_CLEAR_SCENE=1` empties the scene before import
  for deterministic automation).
- RustMotion CLI: `asset inspect`, `asset import-scene`,
  `validate` on the imported project, `asset convert` to
  GLB and to OBJ, with assertions (below).
- The bridge imports the converted GLB back into Blender;
  `scripts/blender_verify_import.py` asserts the source
  mesh/triangle counts exactly and reports importer helper
  objects by name.
- Proof artifact `blender-dcc-proof`: logs and stats JSON
  only. No .blend/.glb/frames committed or uploaded.

## Measured round-trip (CI run 49453624373, commit af3f525)

Blender side (fixture): 3 mesh objects, 258 loop triangles
(cube 12, sphere 224, cone 22), 3 materials, 1 camera,
1 light, 1 armature, shape keys Basis+Squash.

RustMotion side (`asset import-scene` stats): nodes 8,
meshes 3, triangles **258 (exact agreement)**, vertices
552, materials 3, cameras 1, lights 1, skins 1,
morph_targets 1, animations 2 (`RM_CubeAction`, `KeyAction`,
1.0 s each), warnings []. `asset inspect`: glb / full.
Imported project validates. `asset convert` GLB:
verification.verified = true, no differences. Convert OBJ:
verified = true with honest `unsupported_dropped`
(nodes/cameras/lights/skins/animations/morph_targets).

Back in Blender: 3 source meshes, 258 triangles exact;
cameras 1, lights 1, materials 3, armatures 1, actions 2.
One importer helper: Blender's glTF importer creates an
`Icosphere` mesh object (80 triangles) that is not in the
source GLB (RustMotion reimports exactly 3 meshes); the
verify script reports it by name and fails on any other
helper. Not hidden, not counted as source geometry.

Fix rounds: run 49451317916 (import-back counted Blender's
default scene: 5 meshes/350 tris → bridge clear-scene
opt-in), run 49452468466 (helper Icosphere: 4 meshes/338
tris → explicit helper accounting). Superseded runs were
cancelled after their blender-dcc verdicts were read from
the proof artifacts.

## Adjudication of the 38 remaining D42 cells

Remaining pool (`remaining-pool-wave7.md`): D42 x38 =
F2 + G18 + H18.

- **F2 — RM-7792 (F16 WebXR), RM-7892 (F18 live
  streaming): NOT closed.** Their subjects are XR/streaming;
  Blender execution does not supply an XR device or a
  streaming transport. Unchanged blocked-external.
- **G18** (RM-8092..8992 step 50, excluding RM-8042/G01
  counted Wave 5 and one prior-counted cell the wave docs
  do not name) and **H18** (RM-9042..9942 step 50,
  excluding RM-9392/H08 and RM-9692/H14 counted Wave 5):
  **0 auto-closed by this job alone.**

Reasoning, per the Wave 5 GH precedent
(`adopt-gh-wave5.md`): those cells were zeroed on two
grounds — (1) "no DCC/interchange aspect in the
workstream's subject; exporting the same scene under a new
label is fake distinctness", and (2) "Blender execution
remains blocked-external (absent on the CI runner) for
every workstream". This job removes ground (2) completely
and permanently: Blender now executes on the runner, the
shipped bridge runs in both directions, and stats agree
exactly. It does not remove ground (1): one fixture scene
is one subject, and stamping it across 36 production/cloud
(G) and trust/ecosystem (H) workstreams would be exactly
the fake distinctness the precedent forbids.

What this changes for the coordinator:

1. D42's class moves from (c) external-service to
   CI-closable-with-real-subject: each G/H cell can now be
   closed by a follow-up wave that runs a genuinely
   per-workstream DCC subject through this job's machinery
   (e.g. the workstream's own scene/asset exported from
   Blender and imported, digest-bound), the same shape E/F
   used for their counted D42 cells in Wave 5 — now with a
   real external DCC in the loop instead of
   shipped-exporter-to-shipped-importer.
2. If the coordinator instead rules that D42's dimension
   requirement is "external DCC round-trip executed in CI"
   per workstream with the fixture as the shared subject,
   that is a counting-rule change, not something this
   branch claims. Under the rule as written and precedented,
   the honest count from this branch is **+0 cells, one
   blocker class eliminated**.

No DCC support is overstated: FBX/Alembic/USDZ/.blend
remain typed-unsupported in RustMotion; the bridge is
glTF-only; the importer helper Icosphere and OBJ format
losses are reported, not hidden. Visual/animation quality
of the round-tripped scene was not judged (stats-level
proof only) — that remains a human verdict if ever claimed.
