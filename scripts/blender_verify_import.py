"""Verify a glTF import inside Blender (D42 DCC round-trip CI job).

Run after scripts/blender_bridge.py in the same Blender invocation:
    RUSTMOTION_ACTION=import RUSTMOTION_GLB=<roundtrip.glb> \
    blender --background --python scripts/blender_bridge.py \
        --python scripts/blender_verify_import.py -- <stats.json>

Counts what actually arrived in the Blender scene (mesh objects,
loop triangles, cameras, lights, armatures, actions), writes it as
JSON, and fails (exit 1) when the scene is empty or when the
RM_EXPECT_MESHES / RM_EXPECT_TRIANGLES environment variables are set
and do not match exactly.

Source meshes are the RM_-prefixed objects from the fixture.
Blender's glTF importer additionally creates a helper Icosphere
mesh object (observed on 4.2.23: 80 triangles, not present in the
source GLB — RustMotion's own reimport counts 3 meshes). Helpers
are reported by name in the stats, never silently merged into the
source counts, and any helper that is not an Icosphere fails.
"""

import json
import os
import sys

try:
    import bpy
except ImportError:  # pragma: no cover - outside Blender
    print("blender_verify_import: run inside Blender (bpy not available)")
    sys.exit(2)


def main():
    argv = sys.argv[sys.argv.index("--") + 1 :] if "--" in sys.argv else []
    stats_path = argv[0] if argv else ""

    scene = bpy.context.scene
    all_meshes = [o for o in scene.objects if o.type == "MESH"]
    mesh_objects = [o for o in all_meshes if o.name.startswith("RM_")]
    helpers = [o for o in all_meshes if not o.name.startswith("RM_")]
    triangles = 0
    per_mesh = {}
    for obj in mesh_objects:
        obj.data.calc_loop_triangles()
        count = len(obj.data.loop_triangles)
        per_mesh[obj.name] = count
        triangles += count
    helper_triangles = {}
    for obj in helpers:
        obj.data.calc_loop_triangles()
        helper_triangles[obj.name] = len(obj.data.loop_triangles)
    stats = {
        "blender_version": bpy.app.version_string,
        "objects": sorted(o.name for o in scene.objects),
        "mesh_objects": len(mesh_objects),
        "triangles": triangles,
        "triangles_per_mesh": per_mesh,
        "helper_mesh_objects": sorted(o.name for o in helpers),
        "helper_triangles": helper_triangles,
        "materials": len(bpy.data.materials),
        "cameras": sum(1 for o in scene.objects if o.type == "CAMERA"),
        "lights": sum(1 for o in scene.objects if o.type == "LIGHT"),
        "armatures": sum(1 for o in scene.objects if o.type == "ARMATURE"),
        "actions": sorted(a.name for a in bpy.data.actions),
    }
    if stats_path:
        with open(stats_path, "w", encoding="utf-8") as handle:
            json.dump(stats, handle, indent=2, sort_keys=True)
    print(f"RM_VERIFY {json.dumps(stats, sort_keys=True)}")

    failures = []
    unexpected = [
        name
        for name in stats["helper_mesh_objects"]
        if not name.startswith("Icosphere")
    ]
    if unexpected:
        failures.append(f"unexpected helper mesh objects: {unexpected}")
    if stats["mesh_objects"] == 0:
        failures.append("no mesh objects imported")
    if stats["triangles"] == 0:
        failures.append("no triangles imported")
    for env, key in (
        ("RM_EXPECT_MESHES", "mesh_objects"),
        ("RM_EXPECT_TRIANGLES", "triangles"),
    ):
        expected = os.environ.get(env, "")
        if expected and int(expected) != stats[key]:
            failures.append(f"{key}: expected {expected}, got {stats[key]}")
    if failures:
        print("RM_VERIFY FAILED: " + "; ".join(failures))
        sys.exit(1)
    print("RM_VERIFY OK")


if __name__ == "__main__":
    main()
