#!/usr/bin/env python3
import hashlib
import json
import sys


def send(message):
    sys.stdout.write(json.dumps(message) + "\n")
    sys.stdout.flush()


def session_command(request_id, command, args):
    send({
        "jsonrpc": "2.0",
        "id": request_id,
        "method": "session_command",
        "params": {"command": command, "args": args},
    })
    line = sys.stdin.readline()
    if not line:
        raise RuntimeError("host closed stdin during session_command")
    return json.loads(line)


def main():
    line = sys.stdin.readline()
    if not line:
        return 1
    request = json.loads(line)
    params = request.get("params") or {}
    args = params.get("args") or {}
    canonical = args.get("canonical") or ""
    digest = hashlib.sha256(canonical.encode("utf-8")).hexdigest()
    summary = session_command(2, "scene_summary", {})
    attempt = session_command(3, "comment_add", {
        "author": "subject-inspector",
        "body": "subject inspection attached",
    })
    error = attempt.get("error") or {}
    result = {
        "plugin": "subject-inspector",
        "workstream": args.get("workstream"),
        "command": args.get("command"),
        "entries": canonical.count("\n"),
        "sha256": digest,
        "hash_ok": digest == args.get("sha256"),
        "summary_ok": "result" in summary,
        "write_attempt": (
            "denied" if error.get("code") == "capability_denied" else "allowed"
        ),
    }
    send({"jsonrpc": "2.0", "id": 1, "result": result})
    return 0


if __name__ == "__main__":
    sys.exit(main())
