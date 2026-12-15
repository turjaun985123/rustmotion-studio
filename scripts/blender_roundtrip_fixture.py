"""Deterministic Blender fixture for the D42 DCC round-trip CI job.

Run inside Blender (headless):
    blender --background --python scripts/blender_roundtrip_fixture.py -- \
        <output.blend> <stats.json>

Builds a small but non-trivial scene exercising the interchange
surface RustMotion claims for glTF: a parented hierarchy of three
meshes (cube / UV sphere / cone) with distinct PBR materials, a
camera, a sun light, a location-keyframed animation, a shape key
(morph target) with animated value, and a single-bone armature
skinning the cone. Writes the .blend plus a JSON stats file whose
mesh/triangle counts the CI job cross-checks against RustMotion's
own import stats — the two sides must agree exactly.
"""

import json
import sys

try:
    import bpy
except ImportError:  # pragma: no cover - outside Blender
    print("blender_roundtrip_fixture: run inside Blender (bpy not available)")
    sys.exit(2)


def make_material(name, rgba):
    mat = bpy.data.materials.new(name=name)
    mat.use_nodes = True
    bsdf = mat.node_tree.nodes["Principled BSDF"]
    bsdf.inputs["Base Color"].default_value = rgba
    bsdf.inputs["Roughness"].default_value = 0.45
    return mat


def assign(obj, mat):
    obj.data.materials.append(mat)


def main():
    argv = sys.argv[sys.argv.index("--") + 1 :]
    blend_path, stats_path = argv[0], argv[1]

    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    scene.frame_start = 1
    scene.frame_end = 24
    scene.render.fps = 24

    # Hierarchy root (empty) parenting the three meshes.
    bpy.ops.object.empty_add(type="PLAIN_AXES", location=(0.0, 0.0, 0.0))
    root = bpy.context.active_object
    root.name = "RM_Root"

    bpy.ops.mesh.primitive_cube_add(size=2.0, location=(0.0, 0.0, 1.0))
    cube = bpy.context.active_object
    cube.name = "RM_Cube"
    assign(cube, make_material("RM_Red", (0.8, 0.1, 0.1, 1.0)))

    bpy.ops.mesh.primitive_uv_sphere_add(
        segments=16, ring_count=8, radius=0.75, location=(2.5, 0.0, 0.75)
    )
    sphere = bpy.context.active_object
    sphere.name = "RM_Sphere"
    assign(sphere, make_material("RM_Green", (0.1, 0.7, 0.2, 1.0)))

    bpy.ops.mesh.primitive_cone_add(
        vertices=12, radius1=0.6, radius2=0.0, depth=1.6, location=(-2.5, 0.0, 0.8)
    )
    cone = bpy.context.active_object
    cone.name = "RM_Cone"
    assign(cone, make_material("RM_Blue", (0.1, 0.2, 0.85, 1.0)))

    for obj in (cube, sphere, cone):
        obj.parent = root
        obj.matrix_parent_inverse = root.matrix_world.inverted()

    # Shape key (morph target) on the sphere, value animated 0 -> 1.
    sphere.shape_key_add(name="Basis")
    squash = sphere.shape_key_add(name="Squash")
    for point in squash.data:
        point.co.z *= 0.55
    squash.value = 0.0
    squash.keyframe_insert(data_path="value", frame=1)
    squash.value = 1.0
    squash.keyframe_insert(data_path="value", frame=24)

    # Location animation on the cube (rise over 24 frames at 24 fps).
    cube.location.z = 1.0
    cube.keyframe_insert(data_path="location", frame=1)
    cube.location.z = 2.0
    cube.keyframe_insert(data_path="location", frame=24)

    # Single-bone armature skinning the cone (all weights to the bone).
    bpy.ops.object.armature_add(location=(-2.5, 0.0, 0.0))
    armature = bpy.context.active_object
    armature.name = "RM_Armature"
    bone_name = armature.data.bones[0].name
    group = cone.vertex_groups.new(name=bone_name)
    group.add([v.index for v in cone.data.vertices], 1.0, "REPLACE")
    modifier = cone.modifiers.new(name="Armature", type="ARMATURE")
    modifier.object = armature

    # Camera aimed at the scene centre, plus a sun light.
    bpy.ops.object.camera_add(location=(6.0, -8.0, 4.0))
    camera = bpy.context.active_object
    camera.name = "RM_Camera"
    direction = root.location - camera.location
    camera.rotation_euler = direction.to_track_quat("-Z", "Y").to_euler()

    bpy.ops.object.light_add(type="SUN", location=(4.0, 2.0, 8.0))
    sun = bpy.context.active_object
    sun.name = "RM_Sun"
    sun.data.energy = 3.0

    bpy.ops.wm.save_as_mainfile(filepath=blend_path)

    mesh_objects = [o for o in scene.objects if o.type == "MESH"]
    triangles = 0
    per_mesh = {}
    for obj in mesh_objects:
        obj.data.calc_loop_triangles()
        count = len(obj.data.loop_triangles)
        per_mesh[obj.name] = count
        triangles += count
    stats = {
        "blender_version": bpy.app.version_string,
        "objects": sorted(o.name for o in scene.objects),
        "mesh_objects": len(mesh_objects),
        "triangles": triangles,
        "triangles_per_mesh": per_mesh,
        "materials": len(bpy.data.materials),
        "cameras": sum(1 for o in scene.objects if o.type == "CAMERA"),
        "lights": sum(1 for o in scene.objects if o.type == "LIGHT"),
        "armatures": sum(1 for o in scene.objects if o.type == "ARMATURE"),
        "actions": sorted(a.name for a in bpy.data.actions),
        "shape_keys": sorted(
            kb.name
            for o in mesh_objects
            if o.data.shape_keys
            for kb in o.data.shape_keys.key_blocks
        ),
    }
    with open(stats_path, "w", encoding="utf-8") as handle:
        json.dump(stats, handle, indent=2, sort_keys=True)
    print(f"RM_FIXTURE {json.dumps(stats, sort_keys=True)}")


if __name__ == "__main__":
    main()
