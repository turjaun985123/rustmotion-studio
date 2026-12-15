"""RustMotion <-> Blender bridge (Wave 18, RM-1620).

Run inside Blender:
    blender --background --python scripts/blender_bridge.py

Environment:
    RUSTMOTION_MANIFEST  path to a bridge manifest JSON
                         (rustmotion asset export + manifest)
    RUSTMOTION_ACTION    import (default) | export
    RUSTMOTION_OUTPUT    GLB output path for export
    RUSTMOTION_CLEAR_SCENE  1 = empty the scene before import
                         (deterministic automation/CI round-trips;
                         default keeps the current scene, normal
                         DCC behaviour)

The bridge is deliberately thin: glTF is the interchange
format, the manifest carries units/up-axis/stats so both
sides agree. Export carries custom properties as glTF node
extras (export_extras=True), so scene-borne metadata
(workstream identity, per-part props) survives the exchange.
Executed headlessly in CI by the blender-dcc job (pinned Blender tarball): fixture scene -> bridge export
-> RustMotion import/convert -> bridge import back, with
mesh/triangle counts asserted on both sides. The manifest
contract is additionally tested in Rust.
"""

import json
import os
import sys

try:
    import bpy
except ImportError:  # pragma: no cover - outside Blender
    print("blender_bridge: run inside Blender (bpy not available)")
    sys.exit(2)


def load_manifest():
    path = os.environ.get("RUSTMOTION_MANIFEST", "")
    if not path:
        return {}
    with open(path, "r", encoding="utf-8") as handle:
        return json.load(handle)


def do_import(manifest):
    glb = manifest.get("glb") or os.environ.get("RUSTMOTION_GLB", "")
    if not glb:
        raise SystemExit("manifest has no 'glb' path and RUSTMOTION_GLB is unset")
    if os.environ.get("RUSTMOTION_CLEAR_SCENE") == "1":
        bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=glb)
    print(f"rustmotion bridge: imported {glb}")


def do_export(manifest):
    output = os.environ.get("RUSTMOTION_OUTPUT") or manifest.get("glb") or "scene.glb"
    bpy.ops.export_scene.gltf(
        filepath=output,
        export_format="GLB",
        export_animations=True,
        export_skins=True,
        export_morph=True,
        # Dense morph accessors: RustMotion rejects glTF sparse
        # accessors with a typed error telling the DCC side to
        # bake them, so the shipped bridge bakes by default.
        export_try_sparse_sk=False,
        export_cameras=True,
        export_lights=True,
        export_extras=True,
        export_yup=True,
    )
    print(f"rustmotion bridge: exported {output}")


def main():
    manifest = load_manifest()
    action = os.environ.get("RUSTMOTION_ACTION", "import")
    if action == "export":
        do_export(manifest)
    else:
        do_import(manifest)


if __name__ == "__main__":
    main()
