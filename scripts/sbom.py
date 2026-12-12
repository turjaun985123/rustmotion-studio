#!/usr/bin/env python3
"""Generate a CycloneDX 1.5 JSON SBOM for RustMotion Studio.

Sources (all optional except the root Cargo.lock):
  * Cargo.lock                      (workspace + CLI/MCP crates)
  * editor/src-tauri/Cargo.lock     (Tauri shell crates, if present)
  * editor/package-lock.json        (editor npm packages, if present)

No third-party dependencies: Cargo.lock entries are parsed with a
regex over [[package]] blocks, package-lock.json with json.

Output is deterministic for identical inputs: components are
deduplicated by package URL, sorted by purl, and JSON keys are
sorted. The only timestamp ever emitted is metadata.timestamp,
taken from SOURCE_DATE_EPOCH when set (reproducible-builds
convention); otherwise it is omitted entirely. The serial number
is a UUIDv5 derived from the component list, so identical inputs
produce a byte-identical SBOM.

Usage:
    python3 scripts/sbom.py --output assets/sbom.cdx.json
    SOURCE_DATE_EPOCH=1700000000 python3 scripts/sbom.py -o sbom.json
"""

from __future__ import annotations

import argparse
import base64
import binascii
import datetime
import hashlib
import json
import os
import re
import sys
import uuid
from pathlib import Path
from urllib.parse import quote

TOOL_NAME = "rustmotion-sbom.py"
TOOL_VERSION = "1.0.0"

_PACKAGE_BLOCK = re.compile(r"\[\[package\]\](.*?)(?=\n\[\[package\]\]|\Z)", re.S)
_FIELD = re.compile(r'^(\w[\w-]*)\s*=\s*"([^"]*)"', re.M)
_SPDX_ID = re.compile(r"^[A-Za-z0-9][A-Za-z0-9.+-]*$")


def parse_cargo_lock(path: Path, source_label: str) -> list[dict]:
    """Return CycloneDX components for every [[package]] in a lockfile."""
    text = path.read_text(encoding="utf-8")
    components = []
    for block in _PACKAGE_BLOCK.findall(text):
        fields = dict(_FIELD.findall(block))
        name = fields.get("name")
        version = fields.get("version")
        if not name or not version:
            continue
        purl = f"pkg:cargo/{quote(name, safe='-._')}@{quote(version, safe='-.+_')}"
        component: dict = {
            "type": "library",
            "bom-ref": purl,
            "name": name,
            "version": version,
            "purl": purl,
            "properties": [
                {"name": "rustmotion:source-file", "value": source_label},
            ],
        }
        checksum = fields.get("checksum")
        if checksum and re.fullmatch(r"[0-9a-fA-F]{64}", checksum):
            component["hashes"] = [{"alg": "SHA-256", "content": checksum.lower()}]
        if "source" not in fields:
            # No registry source: a workspace/path crate of this repo.
            component["properties"].append(
                {"name": "rustmotion:workspace-crate", "value": "true"}
            )
        components.append(component)
    return components


def _npm_name_from_path(pkg_path: str) -> str | None:
    """'node_modules/a/node_modules/@scope/b' -> '@scope/b'."""
    marker = "node_modules/"
    idx = pkg_path.rfind(marker)
    if idx < 0:
        return None
    name = pkg_path[idx + len(marker):].strip("/")
    return name or None


def _npm_purl(name: str, version: str) -> str:
    if name.startswith("@") and "/" in name:
        scope, _, rest = name[1:].partition("/")
        return (
            f"pkg:npm/%40{quote(scope, safe='-._')}/"
            f"{quote(rest, safe='-._')}@{quote(version, safe='-.+_')}"
        )
    return f"pkg:npm/{quote(name, safe='-._')}@{quote(version, safe='-.+_')}"


def parse_package_lock(path: Path, source_label: str) -> list[dict]:
    """Return CycloneDX components for an npm package-lock.json (v2/v3)."""
    data = json.loads(path.read_text(encoding="utf-8"))
    packages = data.get("packages")
    if not isinstance(packages, dict):
        # lockfileVersion 1 has only the nested "dependencies" tree;
        # we do not guess at it.
        raise ValueError(
            f"{path}: no 'packages' map (lockfileVersion "
            f"{data.get('lockfileVersion')}); regenerate with npm >= 7"
        )
    components = []
    for pkg_path in sorted(packages):
        if pkg_path == "":
            continue  # the editor itself; it is the SBOM subject
        info = packages[pkg_path]
        if not isinstance(info, dict):
            continue
        name = info.get("name") or _npm_name_from_path(pkg_path)
        version = info.get("version")
        if not name or not version:
            continue
        purl = _npm_purl(name, version)
        component: dict = {
            "type": "library",
            "bom-ref": purl,
            "name": name,
            "version": version,
            "purl": purl,
            "properties": [
                {"name": "rustmotion:source-file", "value": source_label},
            ],
        }
        if info.get("dev"):
            component["scope"] = "optional"
            component["properties"].append(
                {"name": "rustmotion:npm-dev", "value": "true"}
            )
        integrity = info.get("integrity", "")
        if isinstance(integrity, str) and integrity.startswith("sha512-"):
            try:
                digest = base64.b64decode(integrity[len("sha512-"):], validate=True)
                component["hashes"] = [
                    {"alg": "SHA-512", "content": binascii.hexlify(digest).decode()}
                ]
            except (binascii.Error, ValueError):
                pass  # malformed integrity: omit rather than invent a hash
        license_value = info.get("license")
        if isinstance(license_value, str) and license_value:
            if _SPDX_ID.match(license_value):
                component["licenses"] = [{"license": {"id": license_value}}]
            else:
                component["licenses"] = [{"expression": license_value}]
        components.append(component)
    return components


def merge_components(groups: list[list[dict]]) -> list[dict]:
    """Deduplicate by purl, merging source-file properties; sort by purl."""
    by_purl: dict[str, dict] = {}
    for group in groups:
        for component in group:
            existing = by_purl.get(component["purl"])
            if existing is None:
                by_purl[component["purl"]] = component
                continue
            known = {
                (p["name"], p["value"]) for p in existing.get("properties", [])
            }
            for prop in component.get("properties", []):
                if (prop["name"], prop["value"]) not in known:
                    existing.setdefault("properties", []).append(prop)
            if "hashes" not in existing and "hashes" in component:
                existing["hashes"] = component["hashes"]
    merged = [by_purl[purl] for purl in sorted(by_purl)]
    for component in merged:
        if "properties" in component:
            component["properties"].sort(key=lambda p: (p["name"], p["value"]))
    return merged


def workspace_version(root: Path) -> str:
    cargo_toml = root / "Cargo.toml"
    if cargo_toml.is_file():
        text = cargo_toml.read_text(encoding="utf-8")
        section = re.search(
            r"\[workspace\.package\](.*?)(?=\n\[|\Z)", text, re.S
        )
        scope = section.group(1) if section else text
        match = re.search(r'^version\s*=\s*"([^"]+)"', scope, re.M)
        if match:
            return match.group(1)
    return "0.0.0"


def build_sbom(root: Path) -> dict:
    groups: list[list[dict]] = []
    root_lock = root / "Cargo.lock"
    if not root_lock.is_file():
        raise FileNotFoundError(f"{root_lock} not found")
    groups.append(parse_cargo_lock(root_lock, "Cargo.lock"))

    tauri_lock = root / "editor" / "src-tauri" / "Cargo.lock"
    if tauri_lock.is_file():
        groups.append(
            parse_cargo_lock(tauri_lock, "editor/src-tauri/Cargo.lock")
        )

    package_lock = root / "editor" / "package-lock.json"
    if package_lock.is_file():
        groups.append(
            parse_package_lock(package_lock, "editor/package-lock.json")
        )

    components = merge_components(groups)
    canonical = json.dumps(components, sort_keys=True, separators=(",", ":"))
    serial = uuid.uuid5(
        uuid.NAMESPACE_URL,
        "rustmotion-studio-sbom:" + hashlib.sha256(canonical.encode()).hexdigest(),
    )

    metadata: dict = {
        "tools": [
            {
                "vendor": "RustMotion Studio",
                "name": TOOL_NAME,
                "version": TOOL_VERSION,
            }
        ],
        "component": {
            "type": "application",
            "bom-ref": "rustmotion-studio",
            "name": "rustmotion-studio",
            "version": workspace_version(root),
        },
    }
    epoch = os.environ.get("SOURCE_DATE_EPOCH", "").strip()
    if epoch:
        try:
            moment = datetime.datetime.fromtimestamp(
                int(epoch), tz=datetime.timezone.utc
            )
        except (ValueError, OverflowError, OSError) as exc:
            raise ValueError(f"invalid SOURCE_DATE_EPOCH {epoch!r}: {exc}") from exc
        metadata["timestamp"] = moment.strftime("%Y-%m-%dT%H:%M:%SZ")

    return {
        "bomFormat": "CycloneDX",
        "specVersion": "1.5",
        "serialNumber": f"urn:uuid:{serial}",
        "version": 1,
        "metadata": metadata,
        "components": components,
    }


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument(
        "--output", "-o", required=True, help="path for sbom.cdx.json"
    )
    parser.add_argument(
        "--root",
        default=str(Path(__file__).resolve().parent.parent),
        help="repository root (default: parent of scripts/)",
    )
    args = parser.parse_args(argv)

    root = Path(args.root).resolve()
    try:
        sbom = build_sbom(root)
    except (OSError, ValueError, json.JSONDecodeError) as exc:
        print(f"sbom.py: error: {exc}", file=sys.stderr)
        return 1

    output = Path(args.output)
    output.parent.mkdir(parents=True, exist_ok=True)
    output.write_text(
        json.dumps(sbom, indent=2, sort_keys=True) + "\n", encoding="utf-8"
    )
    print(
        f"sbom.py: wrote {output} "
        f"({len(sbom['components'])} components, CycloneDX 1.5)"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
