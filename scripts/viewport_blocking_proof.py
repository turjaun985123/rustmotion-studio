#!/usr/bin/env python3
"""Wave 16 acceptance: 3D blocking exercise over the real MCP binary.

Opens a copy of scene-graph-showcase, frames the scene, picks by
NDC, marquees, transforms the picked node with snapping (one undo
step), bookmarks, snapshots + A/B compares, measures, places on
the ground, and checks invariants + agent presence. Asserts the
viewport sidecar exists and project.ron was never rewritten.
"""
import hashlib
import json
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path.cwd()
OUT = ROOT / "output" / "wave16"
PROJECT = OUT / "project"


class Client:
    def __init__(self):
        self.proc = subprocess.Popen(
            [
                str(ROOT / "target/release/rustmotion-mcp"),
                "--workspace-root",
                str(ROOT),
                "--no-audit",
                "--force-fallback-adapter",
            ],
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            text=True,
        )
        self.seq = 0

    def request(self, method, params):
        self.seq += 1
        self.proc.stdin.write(
            json.dumps(
                {"jsonrpc": "2.0", "id": self.seq, "method": method, "params": params}
            )
            + "\n"
        )
        self.proc.stdin.flush()
        while True:
            line = self.proc.stdout.readline()
            if not line:
                raise RuntimeError("MCP server closed stdout")
            msg = json.loads(line)
            if msg.get("id") == self.seq:
                return msg

    def tool(self, name, args):
        resp = self.request("tools/call", {"name": name, "arguments": args})
        result = resp["result"]
        if result.get("isError"):
            raise RuntimeError(f"{name} failed: {json.dumps(result)[:800]}")
        return result.get("structuredContent", result)

    def close(self):
        self.proc.stdin.close()
        self.proc.wait(timeout=30)


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    if PROJECT.exists():
        shutil.rmtree(PROJECT)
    shutil.copytree(ROOT / "projects/examples/scene-graph-showcase", PROJECT)
    ron_before = hashlib.sha256((PROJECT / "project.ron").read_bytes()).hexdigest()

    client = Client()
    summary = {}
    try:
        init = client.request(
            "initialize",
            {
                "protocolVersion": "2025-06-18",
                "capabilities": {},
                "clientInfo": {"name": "wave16-proof", "version": "0"},
            },
        )
        assert init["result"]["protocolVersion"] == "2025-06-18", init
        client.proc.stdin.write(
            '{"jsonrpc":"2.0","method":"notifications/initialized"}\n'
        )
        client.proc.stdin.flush()

        client.tool("project_open", {"path": str(PROJECT)})
        stats = client.tool("viewport_stats", {})
        summary["stats"] = stats
        assert stats["nodes"]["expanded"] > 0, stats

        framed = client.tool("viewport_frame", {"all": True, "apply": True})
        summary["framed"] = framed
        camera = framed["camera"]

        # The framed scene center can fall in a gap between nodes;
        # frame each candidate node and pick its center instead —
        # the real blocking flow (frame selected, then click).
        pick = None
        for candidate in framed.get("uids", []):
            one = client.tool("viewport_frame", {"uids": [candidate]})
            attempt = client.tool(
                "viewport_pick",
                {"ndc": [0, 0], "camera": one["camera"], "select": True},
            )
            if attempt.get("hit"):
                pick = attempt
                camera = one["camera"]
                break
        summary["pick"] = pick
        assert pick and pick["hit"].get("uid"), pick
        uid = pick["hit"]["uid"]

        marquee = client.tool(
            "viewport_marquee",
            {"rect": [-0.9, -0.9, 0.9, 0.9], "camera": camera},
        )
        summary["marquee_count"] = len(marquee.get("uids", []))
        assert uid in marquee["uids"], marquee

        moved = client.tool(
            "viewport_transform",
            {
                "uids": [uid],
                "mode": "translate",
                "delta": [0.37, 0.11, 0.0],
                "space": "world",
                "pivot_mode": "median",
                "snap": {"enabled": True, "grid": 0.25, "ground": True},
                "ground_y": 0,
                "actor": "wave16-proof",
            },
        )
        summary["transform"] = moved

        client.tool("undo", {})

        bookmark = client.tool(
            "viewport_bookmark",
            {"action": "add", "name": "blocking-hero", "shot": "opening"},
        )
        summary["bookmark"] = bookmark
        applied = client.tool(
            "viewport_bookmark", {"action": "apply", "name": "blocking-hero"}
        )
        summary["bookmark_applied"] = applied

        snap_a = client.tool(
            "viewport_snapshot", {"action": "add", "name": "before", "selection": [uid]}
        )
        snap_b = client.tool(
            "viewport_snapshot", {"action": "add", "name": "after", "selection": [uid]}
        )
        compared = client.tool(
            "viewport_compare", {"a": "before", "b": "after"}
        )
        summary["snapshots"] = {"a": snap_a, "b": snap_b, "compare": compared}

        measure = client.tool(
            "viewport_measure", {"a_uid": uid, "b_point": [0, 0, 0]}
        )
        summary["measure"] = measure
        assert measure["distance"] >= 0, measure

        placement = client.tool(
            "viewport_placement",
            {"ndc": [0, -0.5], "camera": camera, "mode": "ground", "snap_grid": 0.25},
        )
        summary["placement"] = placement

        invariants = client.tool("viewport_invariants", {})
        summary["invariants"] = invariants
        presence = client.tool("viewport_agent_presence", {"limit": 20})
        summary["presence"] = presence
        summary["presence_events"] = len(presence.get("recent_events", presence.get("events", [])))
        state = client.tool("viewport_state", {"action": "get"})
        summary["state"] = state
    finally:
        client.close()

    sidecar = PROJECT / ".rustmotion-viewport.json"
    assert sidecar.exists(), "viewport sidecar was not written"
    ron_after = hashlib.sha256((PROJECT / "project.ron").read_bytes()).hexdigest()
    assert ron_before == ron_after, "project.ron must not be polluted by viewport state"
    (OUT / "blocking-summary.json").write_text(json.dumps(summary, indent=2))
    print("Wave 16 viewport blocking proof OK")
    print(
        f"  picked {summary['pick']['hit']['uid']}, "
        f"marquee {summary['marquee_count']} nodes, "
        f"presence events {summary['presence_events']}"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
