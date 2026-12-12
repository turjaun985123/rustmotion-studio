# Plan 1 — 1,000-Upgrade Roadmap Index

The roadmap is split into 20 workstreams of 50 items each. IDs are stable and globally unique.

## Priority legend

- **P0** — required for the agent-controlled studio MVP.
- **P1** — required for production usefulness.
- **P2** — strong differentiator or scale improvement.
- **P3** — ecosystem, polish, or long-horizon research.

## Effort legend

- **S** — days.
- **M** — 1–3 weeks.
- **L** — 1–2 months.
- **H** — 1–3 months of high-complexity or cross-cutting work requiring design and prototyping.
- **XL** — multi-month or research-heavy.

## Completion status

All 20 workstreams are authored. A static integrity check confirmed 1,000 bullet items, 50 per file, with unique contiguous IDs from `RM-0001` through `RM-1000`. No build, test, render, or application run was used to verify this documentation set.

## Workstreams

| Range | Workstream | File |
| --- | --- | --- |
| RM-0001–RM-0050 | Live agent control and MCP | `roadmap/01-live-agent-control-mcp.md` |
| RM-0051–RM-0100 | CLI, SDK, and automation | `roadmap/02-cli-sdk-automation.md` |
| RM-0101–RM-0150 | Project model and format v4 | `roadmap/03-project-model-format.md` |
| RM-0151–RM-0200 | Scene graph and 3D renderer | `roadmap/04-scene-graph-renderer.md` |
| RM-0201–RM-0250 | Materials, lighting, and post-processing | `roadmap/05-materials-lighting-post.md` |
| RM-0251–RM-0300 | Animation and simulation | `roadmap/06-animation-simulation.md` |
| RM-0301–RM-0350 | Characters and rigging | `roadmap/07-characters-rigging.md` |
| RM-0351–RM-0400 | Camera and cinematography | `roadmap/08-camera-cinematography.md` |
| RM-0401–RM-0450 | Audio and music | `roadmap/09-audio-music.md` |
| RM-0451–RM-0500 | Subtitles and localization | `roadmap/10-subtitles-localization.md` |
| RM-0501–RM-0550 | Compositing and motion graphics | `roadmap/11-compositing-motion-graphics.md` |
| RM-0551–RM-0600 | Editor and user experience | `roadmap/12-editor-ux.md` |
| RM-0601–RM-0650 | Preview, playback, and live viewport | `roadmap/13-preview-playback.md` |
| RM-0651–RM-0700 | Distributed and cloud rendering | `roadmap/14-distributed-cloud.md` |
| RM-0701–RM-0750 | Performance and GPU | `roadmap/15-performance-gpu.md` |
| RM-0751–RM-0800 | Reliability, testing, and QA | `roadmap/16-reliability-testing.md` |
| RM-0801–RM-0850 | Security, governance, and compliance | `roadmap/17-security-governance.md` |
| RM-0851–RM-0900 | Asset pipeline and content | `roadmap/18-asset-pipeline-content.md` |
| RM-0901–RM-0950 | Collaboration, versioning, and project ops | `roadmap/19-collaboration-versioning.md` |
| RM-0951–RM-1000 | Ecosystem, packaging, docs, and community | `roadmap/20-ecosystem-packaging-docs.md` |

## How to use

1. Read `08-execution-plan.md` first.
2. Pick the current phase.
3. Pull only items that fit the phase gate.
4. Every completed item needs a test, demo, or manifest proof.
5. Do not start a P2/P3 item while a P0 gate is red.

## Continue to Plan 2

The 3D engine, RMScript, editor, rigging, web-runtime, and production-engine program continues in `../plan-2/README.md`, with items `RM-1001` through `RM-2000`.

## Continue to Plan 3

The 8,000-cell completeness matrix continues in `../plan-3/README.md`, with items `RM-2001` through `RM-10000`.
