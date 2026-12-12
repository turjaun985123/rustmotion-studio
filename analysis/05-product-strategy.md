# Product Strategy: What Would Make This Unbelievable

## Position

RustMotion Studio should own this sentence:

> “Describe it, let an agent build it, render it deterministically, and prove the result.”

That is different from Blender (artist-first), After Effects (GUI-first), Remotion (React-first), Motion Canvas (code-first 2D), and Manim (math/explainer-first). RustMotion’s wedge is a **Rust engine + agent control plane + verifiable artifacts + Bangla-capable text**.

## The five “unbelievable” experiences

### 1. Live agent directing

An agent opens the project in the editor, sees the timeline and current frame, applies edits, renders a preview, critiques it, iterates, undoes, and exports — all through MCP, while the human watches the same session update live.

### 2. Proof-carrying renders

Every output has a manifest: project hash, plan hash, asset hashes, adapter identity, frame hashes, encoder version, and validation report. A render can be reproduced and audited, not just viewed.

### 3. One-command film from a prompt file

`rustmotion build film.rm` reads a high-level screenplay/timeline, generates scenes, assets, captions, and audio cue points, renders, validates, and produces a review package. The agent can revise any layer without rebuilding the world.

### 4. Bangla-first motion graphics

Real conjunct shaping, karaoke word timing, bilingual subtitles, font fallback, and RTL-ready text. This is a real underserved niche and a credible regional advantage.

### 5. Local-first, cloud-optional

A modest laptop can preview and render with the low-resource profile. A GPU workstation or CI matrix can scale chunks. The same project and manifests work everywhere.

## Target users

1. AI coding-agent users who want video output from code.
2. Solo creators making explainers, shorts, and social clips.
3. Bangla/English educators and localizers.
4. CI teams that need reproducible visual artifacts.
5. Technical artists who prefer files over GUI state.

## Non-goals for the next 12 months

- A full Blender competitor.
- A real-time game engine.
- A hosted multi-tenant SaaS with billing.
- A general NLE for hand-edited footage.
- A plugin marketplace before the core command API is stable.

## Strategy pillars

1. **Agent control first** — MCP and command/event parity before visual polish.
2. **Determinism as a feature** — every new subsystem must be reproducible.
3. **Trust through manifests** — outputs carry evidence.
4. **Small-machine usability** — low-resource profile is a first-class target.
5. **Localization advantage** — Bangla and complex scripts are not afterthoughts.
6. **Composability** — every capability is a command, usable by CLI, UI, and agent.

## Success metrics

- Time from `rustmotion new` to first verified MP4.
- Agent task success rate without human file edits.
- Preview latency at 720p and 1080p.
- Render minutes per output minute on CPU and GPU.
- Percentage of roadmap items covered by automated proof.
- Crash-free editor sessions.
- Number of reusable templates and community projects.
