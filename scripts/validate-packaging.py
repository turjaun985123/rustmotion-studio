#!/usr/bin/env python3
"""Validate package-manager manifests locally (RM-0987 /
RM-1977 manifests only; registry publishing is external
and unclaimed). Checks required fields and that every
manifest agrees on the workspace version."""
import pathlib, re, sys

root = pathlib.Path(__file__).resolve().parent.parent
cargo = (root / "Cargo.toml").read_text()
version = re.search(r'\[workspace\.package\][^\[]*^version = "([^"]+)"', cargo, re.M).group(1)
errors = []

def check(path, needles):
    text = (root / path).read_text()
    for needle in needles:
        if needle not in text:
            errors.append(f"{path}: missing {needle!r}")
    return text

brew = check("packaging/homebrew/rustmotion.rb",
             ["class Rustmotion < Formula", 'license "MIT"', "def install", "test do"])
if f'version "{version}"' not in brew:
    errors.append("homebrew formula version != workspace version")
if not re.search(r'sha256 "[0-9a-f]{64}"', brew):
    errors.append("homebrew sha256 not 64 hex")

winget = check("packaging/winget/turjaun985123.RustMotion.yaml",
               ["PackageIdentifier:", "PackageName:", "License: MIT", "ManifestType:"])
if f"PackageVersion: {version}" not in winget:
    errors.append("winget version != workspace version")
if not re.search(r'InstallerSha256: "[0-9a-f]{64}"', winget):
    errors.append("winget InstallerSha256 not 64 hex")

check("packaging/debian/control",
      ["Source: rustmotion", "Package: rustmotion", "Description:"])
check("Dockerfile", ["FROM rust:", "cargo build --release --locked -p rm-cli",
                     'ENTRYPOINT ["rustmotion"]', "USER rustmotion"])

if errors:
    print("packaging validation FAILED:")
    [print(" -", e) for e in errors]
    sys.exit(1)
print(f"packaging manifests OK (version {version})")
