#!/usr/bin/env python3
"""Regression-trend dashboard for the 10,000-item program.

Reads docs/dashboard/trend.json (one entry per closed wave:
wave, ci_run, rust_tests, vitest, items_closed) and renders a
static docs/dashboard/index.html — inline CSS, no JavaScript, no
external resources, so it can be opened from disk or committed
as-is.

Usage:
    # Regenerate index.html from trend.json
    python3 scripts/dashboard.py

    # Record a newly closed wave, then regenerate. An entry for
    # an existing wave replaces it (idempotent CI re-runs).
    python3 scripts/dashboard.py --append-json \
        '{"wave": 6, "ci_run": 49020000000, "rust_tests": 160,
          "vitest": 100, "items_closed": 90}'

CI wiring (when to append, and with which numbers) is owned by
the workflow, not this script; the script only validates shape.
"""

from __future__ import annotations

import argparse
import html
import json
import sys
from pathlib import Path

REQUIRED_FIELDS = ("wave", "ci_run", "rust_tests", "vitest", "items_closed")
BAR_FIELDS = (
    ("rust_tests", "Rust tests"),
    ("vitest", "Vitest"),
    ("items_closed", "Items closed (cumulative)"),
)


def validate_entry(entry: object, origin: str) -> dict:
    if not isinstance(entry, dict):
        raise ValueError(f"{origin}: entry must be a JSON object")
    clean: dict = {}
    for field in REQUIRED_FIELDS:
        if field not in entry:
            raise ValueError(f"{origin}: missing required field {field!r}")
        value = entry[field]
        if isinstance(value, bool) or not isinstance(value, int):
            raise ValueError(f"{origin}: field {field!r} must be an integer")
        if value < 0:
            raise ValueError(f"{origin}: field {field!r} must be >= 0")
        clean[field] = value
    if clean["wave"] < 1:
        raise ValueError(f"{origin}: wave must be >= 1")
    # Preserve any extra fields (e.g. a note) without depending on them.
    for key, value in entry.items():
        clean.setdefault(key, value)
    return clean


def load_trend(path: Path) -> list[dict]:
    if not path.is_file():
        return []
    data = json.loads(path.read_text(encoding="utf-8"))
    if isinstance(data, dict):
        data = data.get("entries", [])
    if not isinstance(data, list):
        raise ValueError(f"{path}: expected a JSON list of entries")
    entries = [
        validate_entry(entry, f"{path}[{index}]")
        for index, entry in enumerate(data)
    ]
    entries.sort(key=lambda e: e["wave"])
    return entries


def save_trend(path: Path, entries: list[dict]) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    ordered = sorted(entries, key=lambda e: e["wave"])
    path.write_text(
        json.dumps(ordered, indent=2, sort_keys=True) + "\n", encoding="utf-8"
    )


def _delta(current: int, previous: int | None) -> str:
    if previous is None:
        return "—"
    diff = current - previous
    return f"+{diff}" if diff > 0 else str(diff)


def render_html(entries: list[dict]) -> str:
    esc = html.escape
    rows = []
    for index, entry in enumerate(entries):
        prev = entries[index - 1] if index else None
        rows.append(
            "<tr>"
            f"<td>{entry['wave']}</td>"
            f"<td>{entry['ci_run']}</td>"
            f"<td>{entry['rust_tests']} "
            f"<span class='delta'>({_delta(entry['rust_tests'], prev['rust_tests'] if prev else None)})</span></td>"
            f"<td>{entry['vitest']} "
            f"<span class='delta'>({_delta(entry['vitest'], prev['vitest'] if prev else None)})</span></td>"
            f"<td>{entry['items_closed']} / 10000 "
            f"<span class='delta'>({_delta(entry['items_closed'], prev['items_closed'] if prev else None)})</span></td>"
            "</tr>"
        )

    charts = []
    for field, label in BAR_FIELDS:
        peak = max((e[field] for e in entries), default=0) or 1
        bars = []
        for entry in entries:
            width = max(1, round(100 * entry[field] / peak))
            bars.append(
                "<div class='bar-row'>"
                f"<span class='bar-label'>W{entry['wave']}</span>"
                "<span class='bar-track'>"
                f"<span class='bar' style='width:{width}%'></span>"
                "</span>"
                f"<span class='bar-value'>{entry[field]}</span>"
                "</div>"
            )
        charts.append(
            f"<section><h2>{esc(label)}</h2>{''.join(bars)}</section>"
        )

    latest = entries[-1] if entries else None
    summary = (
        f"Latest: wave {latest['wave']} (CI run {latest['ci_run']}) — "
        f"{latest['rust_tests']} Rust tests, {latest['vitest']} vitest, "
        f"{latest['items_closed']}/10000 items closed."
        if latest
        else "No waves recorded yet."
    )

    return f"""<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>RustMotion Studio — regression dashboard</title>
<style>
  :root {{ color-scheme: light dark; }}
  body {{ font-family: system-ui, sans-serif; margin: 2rem auto;
          max-width: 56rem; padding: 0 1rem; line-height: 1.45; }}
  table {{ border-collapse: collapse; width: 100%; margin: 1rem 0 2rem; }}
  th, td {{ border: 1px solid #8886; padding: 0.4rem 0.6rem;
            text-align: right; }}
  th:first-child, td:first-child {{ text-align: left; }}
  .delta {{ opacity: 0.65; font-size: 0.85em; }}
  .bar-row {{ display: flex; align-items: center; gap: 0.5rem;
              margin: 0.25rem 0; }}
  .bar-label {{ width: 2.5rem; text-align: right; }}
  .bar-track {{ flex: 1; height: 1rem; background: #8883;
                border-radius: 0.2rem; overflow: hidden; }}
  .bar {{ display: block; height: 100%; background: #4a7dd4; }}
  .bar-value {{ width: 4rem; }}
  footer {{ opacity: 0.7; font-size: 0.9em; margin-top: 2rem; }}
</style>
</head>
<body>
<h1>RustMotion Studio — regression dashboard</h1>
<p>{esc(summary)}</p>
<table>
<thead><tr><th>Wave</th><th>CI run</th><th>Rust tests</th>
<th>Vitest</th><th>Items closed</th></tr></thead>
<tbody>
{chr(10).join(rows)}
</tbody>
</table>
{chr(10).join(charts)}
<footer>Generated by scripts/dashboard.py from
docs/dashboard/trend.json. Test counts are CI-verified totals at
each wave's closing run; items_closed is cumulative against the
10,000-item program (PROGRAM_STATUS.md).</footer>
</body>
</html>
"""


def main(argv: list[str] | None = None) -> int:
    root = Path(__file__).resolve().parent.parent
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument(
        "--trend",
        default=str(root / "docs" / "dashboard" / "trend.json"),
        help="trend JSON path (default: docs/dashboard/trend.json)",
    )
    parser.add_argument(
        "--output",
        default=str(root / "docs" / "dashboard" / "index.html"),
        help="HTML output path (default: docs/dashboard/index.html)",
    )
    parser.add_argument(
        "--append-json",
        metavar="JSON",
        help="one entry as a JSON object; replaces any entry for "
        "the same wave, then regenerates the dashboard",
    )
    args = parser.parse_args(argv)

    trend_path = Path(args.trend)
    try:
        entries = load_trend(trend_path)
        if args.append_json:
            entry = validate_entry(json.loads(args.append_json), "--append-json")
            entries = [e for e in entries if e["wave"] != entry["wave"]]
            entries.append(entry)
            entries.sort(key=lambda e: e["wave"])
            save_trend(trend_path, entries)
    except (OSError, ValueError, json.JSONDecodeError) as exc:
        print(f"dashboard.py: error: {exc}", file=sys.stderr)
        return 1

    output = Path(args.output)
    output.parent.mkdir(parents=True, exist_ok=True)
    output.write_text(render_html(entries), encoding="utf-8")
    print(
        f"dashboard.py: wrote {output} ({len(entries)} wave(s) from {trend_path})"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
