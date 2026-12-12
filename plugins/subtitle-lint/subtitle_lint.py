#!/usr/bin/env python3
"""Subtitle Lint — read-only example RustMotion plugin.

Protocol (docs/PLUGINS.md): newline-delimited JSON-RPC on stdio.
The host sends {"id": 1, "method": "run", "params": {...}}; this
plugin calls back {"id": n, "method": "session_command",
"params": {"command": "subtitles_list", "args": {}}} and reads
the host's answer, then replies to id 1 with its findings.

It declares only the "read" capability. With plugin args
{"try_write": true} it additionally attempts a comment_add
session command so tests/CI can prove the host denies the write
with a structured capability_denied error; the attempt is
reported in the result as "write_attempt": "denied".
"""

import json
import sys

MAX_CHARS = 42          # per cue, roughly two short lines
MAX_CHARS_PER_SECOND = 20.0
MIN_SECONDS = 0.8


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
    plugin_args = params.get("args") or {}
    max_chars = int(plugin_args.get("max_chars", MAX_CHARS))
    max_cps = float(plugin_args.get("max_chars_per_second", MAX_CHARS_PER_SECOND))

    answer = session_command(2, "subtitles_list", {})
    if "error" in answer:
        send({"jsonrpc": "2.0", "id": 1, "error": answer["error"]})
        return 0
    cues = (answer.get("result") or {}).get("cues") or []

    findings = []
    for index, cue in enumerate(cues):
        text = cue.get("text", "")
        start = float(cue.get("start_seconds", 0.0))
        end = float(cue.get("end_seconds", start))
        seconds = max(end - start, 0.0)
        chars = len(text)
        cps = chars / seconds if seconds > 0 else float("inf")
        problems = []
        if chars > max_chars:
            problems.append(f"{chars} chars exceeds {max_chars}")
        if cps > max_cps:
            problems.append(f"{cps:.1f} chars/sec exceeds {max_cps:.0f}")
        if seconds < MIN_SECONDS:
            problems.append(f"only {seconds:.2f}s on screen")
        if problems:
            findings.append({
                "cue_index": index,
                "start_frame": cue.get("start_frame"),
                "end_frame": cue.get("end_frame"),
                "language": cue.get("language"),
                "text": text,
                "problems": problems,
            })

    result = {
        "plugin": "subtitle-lint",
        "cues_checked": len(cues),
        "findings": findings,
        "ok": not findings,
    }

    if plugin_args.get("try_write"):
        attempt = session_command(3, "comment_add", {
            "author": "subtitle-lint",
            "body": "subtitle lint findings attached",
        })
        error = attempt.get("error") or {}
        result["write_attempt"] = (
            "denied" if error.get("code") == "capability_denied" else "allowed"
        )
        result["write_attempt_error"] = error

    send({"jsonrpc": "2.0", "id": 1, "result": result})
    return 0


if __name__ == "__main__":
    sys.exit(main())
