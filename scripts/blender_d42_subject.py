"""Build one per-workstream Blender D42 subject scene.

Run inside Blender (headless):
    blender --background --factory-startup \
        --python scripts/blender_d42_subject.py -- \
        <WS> <output.blend> <stats.json>

Subject specs live in scripts/blender_d42_table.py (data
table, one genuinely distinct scene per G/H workstream).
Builds the scene deterministically, applies the subject's
redactions (secret/PII custom properties removed before
save/export, key names recorded, values never written to
stats), saves the .blend and a stats JSON the host driver
(scripts/blender_d42_wave.py) cross-checks against
RustMotion's import stats and the Blender re-import.
"""

import json
import os
import sys

try:
    import bpy
except ImportError:  # pragma: no cover - outside Blender
    print("blender_d42_subject: run inside Blender (bpy not available)")
    sys.exit(2)

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from blender_d42_table import BY_WS  # noqa: E402

PALETTE = [
    (0.80, 0.25, 0.20, 1.0), (0.20, 0.65, 0.30, 1.0),
    (0.20, 0.40, 0.85, 1.0), (0.90, 0.70, 0.15, 1.0),
    (0.55, 0.30, 0.80, 1.0), (0.15, 0.75, 0.75, 1.0),
    (0.85, 0.45, 0.15, 1.0), (0.45, 0.55, 0.65, 1.0),
]


def make_material(name, rgba, rough, metal):
    mat = bpy.data.materials.new(name=name)
    mat.use_nodes = True
    bsdf = mat.node_tree.nodes["Principled BSDF"]
    bsdf.inputs["Base Color"].default_value = rgba
    bsdf.inputs["Roughness"].default_value = rough
    bsdf.inputs["Metallic"].default_value = metal
    return mat


def add_part(spec, part, index, root):
    kind, loc, params = part["kind"], tuple(part["loc"]), part["params"]
    if kind == "cube":
        bpy.ops.mesh.primitive_cube_add(size=2.0, location=loc)
    elif kind == "sphere":
        bpy.ops.mesh.primitive_uv_sphere_add(location=loc, **params)
    elif kind == "ico":
        bpy.ops.mesh.primitive_ico_sphere_add(location=loc, **params)
    elif kind == "cone":
        bpy.ops.mesh.primitive_cone_add(location=loc, **params)
    elif kind == "cylinder":
        bpy.ops.mesh.primitive_cylinder_add(location=loc, **params)
    elif kind == "torus":
        bpy.ops.mesh.primitive_torus_add(location=loc, **params)
    else:
        raise ValueError(f"unknown part kind {kind!r}")
    obj = bpy.context.active_object
    obj.name = f"RM_{spec['ws']}_{part['name']}"
    obj.scale = tuple(part["scale"])
    obj.rotation_euler = tuple(part["rot"])
    offset = int(spec["ws"][1:]) + (0 if spec["ws"][0] == "G" else 3)
    color = part["color"] or PALETTE[(index + offset) % len(PALETTE)]
    obj.data.materials.append(make_material(
        f"RM_{spec['ws']}_{part['name']}Mat", tuple(color),
        # Per-part roughness offset: materials stay distinct
        # even when palette colours repeat, so material counts
        # must agree exactly on both sides of the round-trip.
        min(0.95, part["rough"] + index * 0.013), part["metal"]))
    for key, value in part["props"].items():
        obj[key] = value
    obj.parent = root
    obj.matrix_parent_inverse = root.matrix_world.inverted()
    return obj


def main():
    argv = sys.argv[sys.argv.index("--") + 1:]
    ws, blend_path, stats_path = argv[0], argv[1], argv[2]
    spec = BY_WS[ws]

    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    scene.frame_start, scene.frame_end = spec["frames"]
    scene.render.fps = spec["fps"]
    for name, frame in spec["markers"]:
        scene.timeline_markers.new(name, frame=frame)

    bpy.ops.object.empty_add(type="PLAIN_AXES", location=(0.0, 0.0, 0.0))
    root = bpy.context.active_object
    root.name = f"RM_{ws}_Root"
    root["rm_workstream"] = ws
    root["rm_cell"] = spec["rm"]
    root["rm_subject"] = spec["subject"]

    objects = {}
    for index, part in enumerate(spec["parts"]):
        objects[part["name"]] = add_part(spec, part, index, root)

    # Redactions: remove secret/PII custom properties before
    # the scene is saved or exported. Only key names are
    # recorded; values never reach stats or the GLB.
    redacted_keys = []
    for part_name, key, _canary in spec["redact"]:
        obj = objects[part_name]
        if key in obj:
            del obj[key]
        redacted_keys.append(f"{part_name}.{key}")

    if spec["shape_key"]:
        obj = objects[spec["shape_key"]]
        obj.shape_key_add(name="Basis")
        morph = obj.shape_key_add(name=f"{ws}_Morph")
        for point in morph.data:
            point.co.z *= 0.55
        morph.value = 0.0
        morph.keyframe_insert(data_path="value", frame=spec["frames"][0])
        morph.value = 1.0
        morph.keyframe_insert(data_path="value", frame=spec["frames"][1])

    if spec["animation"]:
        anim = spec["animation"]
        obj = objects[anim["part"]]
        channel, axis = anim["channel"], anim["axis"]
        values = list(getattr(obj, channel))
        values[axis] = anim["from"]
        setattr(obj, channel, values)
        obj.keyframe_insert(data_path=channel, frame=spec["frames"][0])
        values = list(getattr(obj, channel))
        values[axis] = anim["to"]
        setattr(obj, channel, values)
        obj.keyframe_insert(data_path=channel, frame=spec["frames"][1])
        if obj.animation_data and obj.animation_data.action:
            obj.animation_data.action.name = f"RM_{ws}_Action"

    if spec["armature"]:
        target = objects[spec["armature"]]
        bpy.ops.object.armature_add(location=tuple(target.location))
        armature = bpy.context.active_object
        armature.name = f"RM_{ws}_Armature"
        bone_name = armature.data.bones[0].name
        group = target.vertex_groups.new(name=bone_name)
        group.add([v.index for v in target.data.vertices], 1.0, "REPLACE")
        modifier = target.modifiers.new(name="Armature", type="ARMATURE")
        modifier.object = armature

    if spec["camera"]:
        bpy.ops.object.camera_add(location=tuple(spec["camera"]))
        camera = bpy.context.active_object
        camera.name = f"RM_{ws}_Camera"
        direction = root.location - camera.location
        camera.rotation_euler = direction.to_track_quat("-Z", "Y").to_euler()

    if spec["light"]:
        light_type, loc, energy = spec["light"]
        bpy.ops.object.light_add(type=light_type, location=tuple(loc))
        light = bpy.context.active_object
        light.name = f"RM_{ws}_Light"
        light.data.energy = energy

    bpy.ops.wm.save_as_mainfile(filepath=blend_path)

    mesh_objects = [o for o in scene.objects if o.type == "MESH"]
    per_mesh = {}
    for obj in mesh_objects:
        obj.data.calc_loop_triangles()
        per_mesh[obj.name] = len(obj.data.loop_triangles)
    stats = {
        "ws": ws,
        "rm": spec["rm"],
        "subject": spec["subject"],
        "blender_version": bpy.app.version_string,
        "objects": sorted(o.name for o in scene.objects),
        "mesh_objects": len(mesh_objects),
        "triangles": sum(per_mesh.values()),
        "triangles_per_mesh": per_mesh,
        "materials": len(bpy.data.materials),
        "material_names": sorted(m.name for m in bpy.data.materials),
        "cameras": sum(1 for o in scene.objects if o.type == "CAMERA"),
        "lights": sum(1 for o in scene.objects if o.type == "LIGHT"),
        "armatures": sum(1 for o in scene.objects if o.type == "ARMATURE"),
        "actions": sorted(a.name for a in bpy.data.actions),
        "shape_keys": sorted(
            kb.name for o in mesh_objects if o.data.shape_keys
            for kb in o.data.shape_keys.key_blocks),
        "markers": sorted(m.name for m in scene.timeline_markers),
        "custom_properties": {
            o.name: {k: o[k] for k in o.keys()
                     if k not in ("_RNA_UI",)}
            for o in scene.objects if o.keys()
        },
        "redacted_keys": redacted_keys,
    }
    with open(stats_path, "w", encoding="utf-8") as handle:
        json.dump(stats, handle, indent=2, sort_keys=True)
    print(f"RM_D42_SUBJECT {ws} {json.dumps(stats, sort_keys=True)}")


if __name__ == "__main__":
    main()
