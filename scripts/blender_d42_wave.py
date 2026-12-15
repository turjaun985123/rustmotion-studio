"""Host driver: per-workstream Blender D42 round-trips (G/H).

For every subject in scripts/blender_d42_table.py (36 cells):
  Blender builds the subject scene (blender_d42_subject.py)
  -> shipped scripts/blender_bridge.py exports GLB
  -> RustMotion CLI asset inspect / import-scene / validate /
     asset convert (GLB + OBJ), stats asserted against the
     Blender-side stats exactly
  -> bridge imports the converted GLB back into Blender,
     scripts/blender_verify_import.py asserts mesh/triangle
     counts exactly
  -> digest-bound proof JSON per cell (spec digest, GLB and
     converted-GLB SHA-256, both sides' stats, assertions).

Also asserts the 36 subjects are pairwise distinct (spec
digest, object-name set, measured geometry signature) so no
cell is another cell relabelled, and that redaction canaries
never appear in exported GLB bytes.

Usage (CI blender-dcc job):
    python3 scripts/blender_d42_wave.py \
        --blender /opt/blender/blender \
        --cli ./target/release/rustmotion \
        --out output/blender-d42 \
        --proof output/blender-dcc/proof/d42

Exit 0 only when every subject passes every assertion.
Proof dir receives JSON/logs only; .blend/.glb stay in --out
(never committed, never uploaded).
"""

import argparse
import hashlib
import json
import os
import pathlib
import struct
import subprocess
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from blender_d42_table import SUBJECTS  # noqa: E402

ROOT = pathlib.Path(__file__).resolve().parent.parent


def sha256_bytes(data):
    return hashlib.sha256(data).hexdigest()


def spec_digest(spec):
    canonical = json.dumps(spec, sort_keys=True, default=str)
    return sha256_bytes(canonical.encode("utf-8"))


def glb_json(path):
    data = pathlib.Path(path).read_bytes()
    magic, _version, _length = struct.unpack("<III", data[:12])
    assert magic == 0x46546C67, "not a GLB"
    chunk_len, chunk_type = struct.unpack("<II", data[12:20])
    assert chunk_type == 0x4E4F534A, "first GLB chunk is not JSON"
    return json.loads(data[20:20 + chunk_len])


def run(cmd, env=None, log_lines=None):
    full_env = dict(os.environ)
    if env:
        full_env.update(env)
    proc = subprocess.run(
        cmd, cwd=ROOT, env=full_env, capture_output=True,
        text=True, timeout=600)
    if log_lines is not None:
        log_lines.append(f"$ {' '.join(str(c) for c in cmd)}")
        log_lines.append(proc.stdout)
        log_lines.append(proc.stderr)
    if proc.returncode != 0:
        raise AssertionError(
            f"command failed ({proc.returncode}): {cmd}\n"
            f"{proc.stdout[-3000:]}\n{proc.stderr[-3000:]}")
    return proc.stdout


def last_json(text):
    lines = [line for line in text.splitlines() if line.strip()]
    return json.loads(lines[-1])


def check_subject(spec, args, proof_dir):
    ws = spec["ws"]
    work = pathlib.Path(args.out) / ws
    work.mkdir(parents=True, exist_ok=True)
    log = []
    checks = []

    def check(name, condition, detail=""):
        checks.append({"check": name, "ok": bool(condition),
                       "detail": str(detail)})
        if not condition:
            raise AssertionError(f"{ws} {name}: {detail}")

    blend = work / "subject.blend"
    blender_stats_path = work / "blender-stats.json"
    run([args.blender, "--background", "--factory-startup",
         "--python", "scripts/blender_d42_subject.py", "--",
         ws, str((ROOT / blend).resolve()),
         str((ROOT / blender_stats_path).resolve())], log_lines=log)
    blender_stats = json.loads(
        (ROOT / blender_stats_path).read_text(encoding="utf-8"))

    glb = work / "subject.glb"
    run([args.blender, "--background", "--factory-startup",
         str(blend), "--python", "scripts/blender_bridge.py"],
        env={"RUSTMOTION_ACTION": "export",
             "RUSTMOTION_OUTPUT": str((ROOT / glb).resolve())},
        log_lines=log)
    glb_bytes = (ROOT / glb).read_bytes()

    inspect = last_json(run(
        [args.cli, "asset", "inspect", str(glb)], log_lines=log))["report"]
    imported = last_json(run(
        [args.cli, "asset", "import-scene", str(glb),
         "--output", str(work / "project"),
         "--name", f"blender-d42-{ws.lower()}",
         "--license", "CC0-1.0"], log_lines=log))
    run([args.cli, "validate", str(work / "project")], log_lines=log)
    converted = work / "roundtrip.glb"
    convert = last_json(run(
        [args.cli, "asset", "convert", str(glb),
         "--output", str(converted)], log_lines=log))
    convert_obj = last_json(run(
        [args.cli, "asset", "convert", str(glb),
         "--output", str(work / "roundtrip.obj")], log_lines=log))
    converted_bytes = (ROOT / converted).read_bytes()

    verify_stats_path = work / "verify-import-stats.json"
    run([args.blender, "--background", "--factory-startup",
         "--python", "scripts/blender_bridge.py",
         "--python", "scripts/blender_verify_import.py", "--",
         str((ROOT / verify_stats_path).resolve())],
        env={"RUSTMOTION_ACTION": "import",
             "RUSTMOTION_CLEAR_SCENE": "1",
             "RUSTMOTION_GLB": str((ROOT / converted).resolve()),
             "RM_EXPECT_MESHES": str(blender_stats["mesh_objects"]),
             "RM_EXPECT_TRIANGLES": str(blender_stats["triangles"])},
        log_lines=log)
    verify_stats = json.loads(
        (ROOT / verify_stats_path).read_text(encoding="utf-8"))

    stats = imported["stats"]
    parts = len(spec["parts"])
    check("blender_meshes", blender_stats["mesh_objects"] == parts,
          blender_stats["mesh_objects"])
    check("blender_materials", blender_stats["materials"] == parts,
          blender_stats["materials"])
    check("inspect_glb_full",
          inspect["format"] == "glb" and inspect["support"] == "full",
          inspect)
    check("rm_meshes_exact", stats["meshes"] == parts, stats)
    check("rm_triangles_exact",
          stats["triangles"] == blender_stats["triangles"],
          (stats["triangles"], blender_stats["triangles"]))
    check("rm_materials_exact", stats["materials"] == parts, stats)
    check("rm_cameras_exact",
          stats["cameras"] == blender_stats["cameras"], stats)
    check("rm_lights_exact",
          stats["lights"] == blender_stats["lights"], stats)
    check("rm_skins", stats["skins"] == (1 if spec["armature"] else 0),
          stats)
    check("rm_morphs",
          stats["morph_targets"] == (1 if spec["shape_key"] else 0), stats)
    expected_actions = []
    if spec["animation"]:
        expected_actions.append(f"RM_{ws}_Action")
    if spec["shape_key"]:
        expected_actions.append("KeyAction")
    animation_names = [a["name"] if isinstance(a, dict) else a
                       for a in stats["animations"]]
    for action in expected_actions:
        check(f"rm_animation_{action}", action in animation_names,
              stats["animations"])
    check("convert_glb_verified",
          convert["verification"]["verified"] is True
          and convert["verification"]["differences"] == [], convert)
    check("convert_obj_verified",
          convert_obj["verification"]["verified"] is True, convert_obj)
    check("reimport_meshes_exact",
          verify_stats["mesh_objects"] == parts, verify_stats)
    check("reimport_triangles_exact",
          verify_stats["triangles"] == blender_stats["triangles"],
          verify_stats)
    check("reimport_materials_exact",
          verify_stats["materials"] == parts, verify_stats)
    check("reimport_cameras_exact",
          verify_stats["cameras"] == blender_stats["cameras"],
          verify_stats)
    check("reimport_lights_exact",
          verify_stats["lights"] == blender_stats["lights"], verify_stats)
    check("reimport_armatures_exact",
          verify_stats["armatures"] == blender_stats["armatures"],
          verify_stats)

    # Custom properties must reach the GLB as node extras
    # (bridge exports extras): workstream identity on the
    # root node, per-part props on their nodes.
    doc = glb_json(ROOT / glb)
    extras_by_node = {
        node.get("name"): node.get("extras", {})
        for node in doc.get("nodes", [])}
    root_extras = extras_by_node.get(f"RM_{ws}_Root", {})
    check("glb_extras_root_cell",
          root_extras.get("rm_cell") == spec["rm"], root_extras)
    check("glb_extras_root_subject",
          root_extras.get("rm_subject") == spec["subject"], root_extras)
    for part in spec["parts"]:
        node_extras = extras_by_node.get(f"RM_{ws}_{part['name']}", {})
        for key, value in part["props"].items():
            if any(key == r[1] and part["name"] == r[0]
                   for r in spec["redact"]):
                check(f"glb_extras_redacted_{part['name']}.{key}",
                      key not in node_extras, node_extras)
            else:
                check(f"glb_extras_{part['name']}.{key}",
                      node_extras.get(key) == value,
                      (node_extras, value))
    for _part, _key, canary in spec["redact"]:
        check("canary_absent_glb", canary.encode() not in glb_bytes)
        check("canary_absent_converted",
              canary.encode() not in converted_bytes)

    proof = {
        "ws": ws,
        "rm": spec["rm"],
        "title": spec["title"],
        "subject": spec["subject"],
        "rationale": spec["rationale"],
        "spec_digest_sha256": spec_digest(spec),
        "glb_sha256": sha256_bytes(glb_bytes),
        "converted_glb_sha256": sha256_bytes(converted_bytes),
        "converted_glb_extras_preserved":
            spec["rm"].encode() in converted_bytes,
        "blender_stats": blender_stats,
        "rustmotion_stats": stats,
        "convert_obj_dropped":
            convert_obj["verification"]["unsupported_dropped"],
        "reimport_stats": verify_stats,
        "geometry_signature": sorted(
            [part["kind"],
             blender_stats["triangles_per_mesh"][f"RM_{ws}_{part['name']}"],
             list(part["scale"])]
            for part in spec["parts"]),
        "checks": checks,
        "verdict": "pass",
    }
    (proof_dir / f"{ws}-{spec['rm']}.json").write_text(
        json.dumps(proof, indent=2, sort_keys=True), encoding="utf-8")
    (proof_dir / f"{ws}-{spec['rm']}.log").write_text(
        "\n".join(log), encoding="utf-8")
    print(f"D42 {ws} {spec['rm']} PASS meshes={parts} "
          f"triangles={blender_stats['triangles']} "
          f"checks={len(checks)}")
    return proof


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--blender", required=True)
    parser.add_argument("--cli", required=True)
    parser.add_argument("--out", required=True)
    parser.add_argument("--proof", required=True)
    parser.add_argument("--only", default="",
                        help="comma-separated workstreams (debug)")
    args = parser.parse_args()

    proof_dir = ROOT / args.proof
    proof_dir.mkdir(parents=True, exist_ok=True)
    (ROOT / args.out).mkdir(parents=True, exist_ok=True)

    subjects = SUBJECTS
    if args.only:
        wanted = set(args.only.split(","))
        subjects = [s for s in SUBJECTS if s["ws"] in wanted]

    proofs, failures = [], []
    for spec in subjects:
        try:
            proofs.append(check_subject(spec, args, proof_dir))
        except Exception as error:  # noqa: BLE001 - report all cells
            failures.append({"ws": spec["ws"], "rm": spec["rm"],
                             "error": str(error)})
            print(f"D42 {spec['ws']} {spec['rm']} FAIL: {error}")

    # Pairwise distinctness across every subject that ran:
    # no shared-fixture stamping, no relabelled geometry.
    distinct_failures = []
    for field, key in (
            ("spec_digest", lambda p: p["spec_digest_sha256"]),
            ("object_names",
             lambda p: tuple(p["blender_stats"]["objects"])),
            ("geometry_signature",
             lambda p: json.dumps(p["geometry_signature"]))):
        seen = {}
        for proof in proofs:
            value = key(proof)
            if value in seen:
                distinct_failures.append(
                    f"{field}: {proof['ws']} duplicates {seen[value]}")
            seen[value] = proof["ws"]

    summary = {
        "subjects_run": len(subjects),
        "passed": len(proofs),
        "failed": failures,
        "distinctness_failures": distinct_failures,
        "cells": [
            {"ws": p["ws"], "rm": p["rm"], "subject": p["subject"],
             "meshes": p["blender_stats"]["mesh_objects"],
             "triangles": p["blender_stats"]["triangles"],
             "materials": p["blender_stats"]["materials"],
             "cameras": p["blender_stats"]["cameras"],
             "lights": p["blender_stats"]["lights"],
             "animations": p["rustmotion_stats"]["animations"],
             "spec_digest_sha256": p["spec_digest_sha256"],
             "glb_sha256": p["glb_sha256"],
             "checks": len(p["checks"])}
            for p in proofs],
    }
    (proof_dir / "d42-summary.json").write_text(
        json.dumps(summary, indent=2, sort_keys=True), encoding="utf-8")
    print(json.dumps({k: summary[k] for k in
                      ("subjects_run", "passed", "failed",
                       "distinctness_failures")}, indent=2))
    if failures or distinct_failures or len(proofs) != len(subjects):
        sys.exit(1)
    print(f"D42 WAVE OK: {len(proofs)}/{len(subjects)} subjects")


if __name__ == "__main__":
    main()
