#!/usr/bin/env python3
"""Track native + WASM binary sizes against checked-in budgets (RM-1840).

Measures built artifacts, compares each against its ceiling in
scripts/binary-size-budget.json, prints a JSON report, and exits
non-zero when a measured artifact is over budget (or a required
artifact is missing). Missing artifacts are reported as "missing"
and only fail with --require, so the same script runs in the
web-wasm CI job (wasm present, native release absent) and in a
full native build.

History: --record appends the measured sizes to the budget file's
"history" list with a caller-supplied label/commit. Sizes are only
ever recorded from real files on disk; nothing is estimated.

Usage:
  python3 scripts/binary-sizes.py [--require NAME ...]
                                  [--artifact NAME=PATH ...]
                                  [--record --label TEXT --commit SHA]
  python3 scripts/binary-sizes.py --self-test
"""

import argparse
import json
import os
import sys
import tempfile

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
BUDGET_PATH = os.path.join(ROOT, "scripts", "binary-size-budget.json")


def load_budget(path=BUDGET_PATH):
    with open(path, encoding="utf-8") as handle:
        return json.load(handle)


def measure(budget, overrides=None, root=ROOT):
    """Return a report dict; pure over (budget, filesystem)."""
    overrides = overrides or {}
    artifacts = {}
    ok = True
    for name, spec in sorted(budget["artifacts"].items()):
        path = overrides.get(name) or os.path.join(root, spec["path"])
        ceiling = spec["max_bytes"]
        if not os.path.isfile(path):
            artifacts[name] = {
                "path": spec["path"],
                "status": "missing",
                "bytes": None,
                "max_bytes": ceiling,
            }
            continue
        size = os.path.getsize(path)
        status = "ok" if size <= ceiling else "over_budget"
        if status != "ok":
            ok = False
        artifacts[name] = {
            "path": spec["path"],
            "status": status,
            "bytes": size,
            "max_bytes": ceiling,
            "headroom_bytes": ceiling - size,
        }
    return {"ok": ok, "artifacts": artifacts}


def record_history(budget, report, label, commit):
    entry = {"label": label, "commit": commit, "sizes": {}}
    for name, artifact in sorted(report["artifacts"].items()):
        if artifact["bytes"] is not None:
            entry["sizes"][name] = artifact["bytes"]
    budget.setdefault("history", []).append(entry)
    return entry


def self_test():
    budget = {
        "artifacts": {
            "small": {"path": "small.bin", "max_bytes": 10},
            "big": {"path": "big.bin", "max_bytes": 4},
            "absent": {"path": "absent.bin", "max_bytes": 100},
        },
        "history": [],
    }
    with tempfile.TemporaryDirectory() as tmp:
        with open(os.path.join(tmp, "small.bin"), "wb") as handle:
            handle.write(b"12345")
        with open(os.path.join(tmp, "big.bin"), "wb") as handle:
            handle.write(b"123456789")
        report = measure(budget, root=tmp)
        assert report["artifacts"]["small"]["status"] == "ok", report
        assert report["artifacts"]["small"]["bytes"] == 5, report
        assert report["artifacts"]["small"]["headroom_bytes"] == 5, report
        assert report["artifacts"]["big"]["status"] == "over_budget", report
        assert report["artifacts"]["absent"]["status"] == "missing", report
        assert report["ok"] is False, report
        entry = record_history(budget, report, "self-test", "deadbee")
        assert entry["sizes"] == {"big": 9, "small": 5}, entry
        assert budget["history"][-1] is entry
        # Override path wins over the budget path.
        with open(os.path.join(tmp, "tiny.bin"), "wb") as handle:
            handle.write(b"123")
        report = measure(
            budget, overrides={"big": os.path.join(tmp, "tiny.bin")}, root=tmp
        )
        assert report["artifacts"]["big"]["status"] == "ok", report
        assert report["artifacts"]["big"]["bytes"] == 3, report
    print("binary-sizes self-test: ok")
    return 0


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--self-test", action="store_true")
    parser.add_argument("--require", action="append", default=[])
    parser.add_argument("--artifact", action="append", default=[],
                        help="NAME=PATH override for one artifact")
    parser.add_argument("--record", action="store_true",
                        help="append measured sizes to budget history")
    parser.add_argument("--label", default="")
    parser.add_argument("--commit", default="")
    args = parser.parse_args(argv)

    if args.self_test:
        return self_test()

    budget = load_budget()
    overrides = {}
    for item in args.artifact:
        name, sep, path = item.partition("=")
        if not sep:
            parser.error("--artifact expects NAME=PATH")
        overrides[name] = path
    report = measure(budget, overrides=overrides)
    for name in args.require:
        artifact = report["artifacts"].get(name)
        if artifact is None or artifact["status"] == "missing":
            report["ok"] = False
            print(f"required artifact '{name}' is missing", file=sys.stderr)
    if args.record:
        if not args.label:
            parser.error("--record needs --label")
        record_history(budget, report, args.label, args.commit)
        with open(BUDGET_PATH, "w", encoding="utf-8") as handle:
            json.dump(budget, handle, indent=2)
            handle.write("\n")
    print(json.dumps(report, indent=2, sort_keys=True))
    return 0 if report["ok"] else 1


if __name__ == "__main__":
    sys.exit(main())
