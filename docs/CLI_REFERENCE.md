# CLI reference

`rustmotion` is the headless command-line interface. Run it as the
installed release binary, or from a clone as
`cargo run --release -p rm-cli -- <command>`. `rustmotion --help`
and `rustmotion <command> --help` print the same surface described
here; `rustmotion --version` prints the version.

## Output and exit codes

All status output is **one JSON object per line** on stdout, each
with an `event` field (`project.valid`, `render.start`,
`render.complete`, `export.complete`, …), so CI and AI agents can
parse it reliably. Errors are one JSON object on stderr:
`{"event":"error","code":N,"message":"…"}`.

| Exit code | Meaning |
| --- | --- |
| 0 | Success |
| 2 | Usage / validation (bad flags, invalid project, unknown clip, invalid governance values, bad plan) |
| 3 | Render / GPU failure (no Vulkan adapter, device errors) |
| 4 | I/O failure (cannot read/write files) |
| 5 | Output verification failure (`verify-frames`, chunk assembly refusal, exported MP4 failed ffprobe validation) |
| 6 | Encode failure (FFmpeg/ffprobe missing or failed) |

Two exceptions to JSON-lines: `subtitles --output -` prints the
subtitle text itself to stdout, and `plan --github-matrix` prints
only the GitHub Actions matrix JSON (workflows capture it
directly). The plan file is still written in that mode.

Project arguments accept a project directory or a `project.ron`
file path.

## Commands

### `new <dir>`

Scaffold a new project directory with a working example scene
(ground plane + keyframed cube, format v2). The directory must not
already contain files. The scaffold is validated before it is
written. Event: `project.created`.

### `validate <project>`

Parse and fully validate: field ranges, ids, tracks, actions,
camera track, version gating, v4 scene/sequence structure and
asset SHA-256 inventory — and open referenced assets (GLB
clips checked by name, overlay images/font opened, audio decoded).
Event: `project.valid` with project summary counts, including
authored node and prefab counts. See
[PROJECT_FORMAT.md](PROJECT_FORMAT.md) and
[WORLD_MODEL.md](WORLD_MODEL.md).

### `migrate <project> [--output FILE] [--dry-run]`

Migrate a v1/v2/v3 project to format v4: wrap the scene,
assign stable uids, build the hashed asset inventory. Atomic
write with read-back verification; `--dry-run` reports only.
Event: `project.migrated`. See
[PROJECT_FORMAT.md](PROJECT_FORMAT.md).

### `render <project> --frames A-B --output DIR`

Render an inclusive frame range (`--frames 0-59`, or a single
frame `--frames 7`) to `frame_XXXXXX.png` files in `DIR`, plus
`render-manifest.json` (project SHA-256, frame range, resolution,
fps, characters, adapter, effective resource limits, frame list).

- `--width N` / `--height N` — override project resolution.
- `--force-fallback-adapter` — require the software (lavapipe)
  adapter; CI proof mode.
- `--parallel N` — frame-parallel workers (bounded by governance
  `--workers`); output identical to sequential rendering.
- `--render-profile preview|standard|film` — render quality
  profile override (see [RENDERING.md](RENDERING.md)).
- Governance flags (below).

Events: `render.start` (includes adapter + `resources`),
`render.complete`.

### `preview <project> --output FILE.png [--frame N]`

Render one frame (default frame 0) at project resolution to a
single PNG, compositing and subtitle burn-in included.
`--force-fallback-adapter` and governance flags apply.
Event: `preview.complete`.

### `inspect <model.glb|.gltf>`

Print the asset manifest as JSON: joint names, animation clips
with durations, mesh/material/texture counts, vertex/triangle
counts, rest-pose bounds. This is how you (or an agent) learn clip
names before authoring actions. Event: `model.inspect` with a
`report` object. Unsupported glTF features are typed errors
(exit 2).

### `export <project> --output FILE.mp4`

Render all frames, mix audio, encode MP4 via FFmpeg (H.264
libx264/yuv420p/faststart, AAC 48 kHz stereo, optional `mov_text`
soft subtitles), ffprobe-validate before success. Requires
`ffmpeg` and `ffprobe` on `PATH` (missing → exit 6).

- `--quality draft|standard|high` (default `standard`) — CRF
  28/20/16, x264 preset veryfast/medium/slow, AAC 96k/160k/256k.
- `--frames-dir DIR` — keep frames/mix/subtitles in `DIR`
  (implies keep; default is a temp dir removed after encoding).
- `--keep-frames` — keep the temp frame directory.
- `--no-soft-subtitles` — skip the `mov_text` track; burned-in
  subtitles are unaffected.
- `--codec h264|hevc|av1` — video codec (typed error if ffmpeg
  lacks the encoder).
- `--loudnorm` — two-pass loudness normalization to −14 LUFS;
  measured values are reported in `export.complete`.
- `--render-profile preview|standard|film`, `--force-fallback-adapter`,
  governance flags. Multi-scene projects get chapter metadata
  from scene boundaries.

Events: `export.start` (adapter, ffmpeg version, audio stats,
resources), `export.complete` (probe report,
`validation_failures`). Audio is decoded/mixed before rendering,
so a missing voice file fails fast. See [EXPORT.md](EXPORT.md).

### `subtitles <project> --output FILE|-`

Export subtitle cues (from dialogue + explicit cues).
`--format srt|vtt|json` (default `srt`). SRT/VTT carry text and
millisecond timestamps; JSON also preserves language and word
timings. `--output -` prints to stdout. Event:
`subtitles.complete`.

### `mix <project> --output FILE.wav`

Mix the audio timeline to a 48 kHz stereo WAV, exactly
`round(duration_frames / fps * 48000)` sample frames. Event:
`mix.complete` with `stats` (pre/post-limiter peak, RMS,
limited-sample count). See [AUDIO.md](AUDIO.md).

### `plan <project> --output plan.json`

Plan a distributed render: split the frame range into chunks and
write an immutable, hash-sealed `plan.json` (project path +
SHA-256, frame range, resolution, fps, quality, chunk tiling,
`plan_hash`).

- `--chunk-size N` (default 60) or `--chunk-count N` (balanced
  chunks; conflicts with `--chunk-size`). Hard cap: 64 chunks.
- `--frames A-B` — plan a sub-range (default: whole project).
- `--quality draft|standard|high` (default `standard`, recorded
  in the plan; validated now, not at assembly).
- `--width N` / `--height N` — resolution overrides recorded in
  the plan.
- `--github-matrix` — print only the Actions matrix JSON.

Event: `plan.created`. See [GITHUB_ACTIONS.md](GITHUB_ACTIONS.md).

### `render-chunk <project> --plan plan.json --chunk I --output DIR`

Render chunk `I` of a plan and write `chunk-manifest.json`
(plan hash, project hash, adapter, every frame's size + SHA-256).
Refuses (exit 2) if the project file changed since planning.
`--force-fallback-adapter` and governance flags apply.
Events: `render_chunk.start`, `render_chunk.complete`.

### `assemble <project> --plan plan.json --chunks DIR --output FILE.mp4`

Verify rendered chunks against the plan, then assemble the MP4.
`DIR` holds one subdirectory per chunk (each with
`chunk-manifest.json`), as produced by `actions/download-artifact`
or the local loop in [GITHUB_ACTIONS.md](GITHUB_ACTIONS.md).
Verification refuses — before any encoding — missing/duplicate
chunks, tiling gaps/overlaps, mixed project versions, and corrupt
or wrong-sized frames, naming the exact chunk/frame (exit 5).
Requires FFmpeg/ffprobe (exit 6).

- `--quality draft|standard|high` (default: the plan's quality).
- `--frames-dir DIR` — keep collected frames (default temp,
  removed after encoding).
- `--no-soft-subtitles` — soft subtitles are only embedded for
  full-range plans starting at frame 0 anyway; burned-in
  subtitles are in the frames either way.
- Governance flags (workers bound FFmpeg threads).

Events: `assemble.verified` (per-chunk adapters),
`assemble.start`, `assemble.complete`.

### `frame-stats <file.png>`

Print golden-image statistics for one PNG as JSON: `width`,
`height`, per-channel `mean_rgb` and `stddev_rgb`, and an 8×8
block-average `block_hash`. CI compares these against
`tests/golden/stats.json` with tolerances — no golden PNGs are
committed. Event: `frame.stats`. See
[CONTRIBUTING.md](CONTRIBUTING.md) for the update procedure.

### `verify-frames <dir> --expect-count N --width W --height H`

Verify a `frame_*.png` sequence: count, every frame's dimensions,
non-blank content (min luminance stddev ≥ 2.0), and motion
(first vs mid frame mean abs diff ≥ 0.5). Event:
`verify_frames.report` with measured values and a `failures`
list; any failure exits 5.

### `world <project> [--scene N] [--frame F] [--tag T] [--kind K] [--name S] [--layer L] [--pick "ox,oy,oz,dx,dy,dz"] [--stats]`

Evaluate the Wave 9 scene graph for one scene/frame and print one
`project.world` JSON event: filtered evaluated nodes (UID, name,
kind, parent, depth, effective flags, tags, layers, world
position/bounds, renderable, source UID), total evaluated node
count, scene statistics, deterministic snapshot hash, prefab ids,
active layers, and optional bounds ray-pick hit/hits. Prefab
instances are expanded in the evaluation. `--stats` is accepted
for explicit proof scripts; statistics are always included. See
[WORLD_MODEL.md](WORLD_MODEL.md).

### `script run|check|fmt|lint <file.rms>`

RMScript (Wave 7, see [RMSCRIPT.md](RMSCRIPT.md)).
`script run <file> --project <dir> [--dry-run] [--save]` runs a
deterministic scene script through the session control plane:
scene builtins collect typed edits applied atomically as one
undo step, audit-logged; without `--project` edits are only
collected and reported. `check` parse-checks, `lint` reports
unknown function calls, `fmt [--write]` normalizes indentation.
Script errors exit 2 with line/column span and snippet.

## Resource governance

`render`, `preview`, `export`, `render-chunk`, and `assemble`
accept governance flags. Frame rendering itself is sequential by
design — one frame in flight, streamed to disk as PNG — so the
governed knobs are:

- `--profile standard|low-resource` — `low-resource` targets the
  ~6–8 GiB RAM class of machine: 2 workers, 1536 MiB memory
  budget, 1280×720 resolution cap. Exceeding the cap is an error
  with guidance, never a silent downscale. `standard` defaults:
  4 workers, 4096 MiB budget, no resolution cap.
- `--workers N` (1–64) — bounds parallel work that exists:
  FFmpeg encoder threads, and the recommended maximum number of
  distributed chunk jobs to run concurrently (recorded in logs
  and manifests; the workflow matrix is the scheduler). It is
  **not** frame parallelism.
- `--memory-budget-mb N` (128–65536) — a hard, checked budget.
  The estimated per-frame working set (24 bytes/pixel deliberate
  over-estimate: RGBA + depth + padded readback + compositor +
  PNG buffers) may use at most half the budget, leaving room for
  assets; a render that exceeds it is rejected before rendering
  starts.
- `--config PATH` — governance config file (default:
  `./rustmotion.toml` if present; an explicitly named file that
  does not exist is an error).

Precedence, highest first: **flags > environment > config file >
defaults**. Environment variables: `RUSTMOTION_PROFILE`,
`RUSTMOTION_WORKERS`, `RUSTMOTION_MEMORY_BUDGET_MB`. The config
file is simple `key = value` lines with `#` comments:

```toml
# rustmotion.toml
profile = "low-resource"
workers = 2
memory_budget_mb = 1536
```

Invalid values — unknown profile, workers outside 1–64, budget
outside 128–65536, unknown config keys, non-integer values — are
rejected with exit 2. Nothing is silently clamped or ignored.
The effective limits (including `frame_concurrency: 1`) are
printed in every render/export log line as `resources` and
recorded in `render-manifest.json`.

## Rig commands (Wave 13)

`rustmotion rig inspect|validate|evaluate|pose|retarget|template|build|export|import|weights|compare-skin`
— rig inspection (optionally `--from-asset`), validation with
health reports, frame evaluation (bone positions, IK errors,
pose hash), pose-library listing/blending, clip retargeting to
a template rig, template export, builder-graph construction,
normalized rig JSON export/import, skin-weight reports, and
LBS-vs-dual-quaternion comparison. JSON per line; validation
failures exit 2, I/O failures 4. See [RIGGING.md](RIGGING.md).

## Simulation commands (Wave 15)

`rustmotion sim inspect|validate|evaluate|metrics|bake|replay|explain|ground|export|import|preset|health`
— deterministic physics/cloth/hair/particles: summary with
collider approximation reports, frame evaluation (bodies,
events, metrics, state hash; `--workers N` proves parallel =
sequential), preflight budgets, hash-keyed cache bake/replay
(stale caches rejected), force explanation, terrain ground
queries, JSON export/import, quality presets, health. JSON per
line; validation failures exit 2. See
[SIMULATION.md](SIMULATION.md).

## Assets & interchange (Wave 18)

`rustmotion asset inspect|validate|import|convert|export|
import-scene|deps|licenses|preflight|usage|relink|replace|
pack|unpack|thumbnail|proxy|remote|matrix|font-subset`.
Staged import with dedupe/conflict/quarantine, glTF/OBJ/
USDA/STL conversion with reimport verification, credits,
deterministic packing. JSON per line; validation exit 2.
See [ASSETS.md](ASSETS.md).

## Web runtime (Wave 19)

`rustmotion export-web <project> --output <dir> --wasm
<rm_web.wasm>` writes a deployable static bundle (player page,
JS runtime, wasm core, project/assets, hash manifest,
`_headers`, embed snippet) and prints a size report.
`rustmotion web capabilities|embed-code|three-convert` reports
tiers, generates iframe embed code, and converts a Three.js
scene JSON subset to a project RON. See [WEB.md](WEB.md).

## Production finishing (Wave 20)

`rustmotion finish profiles|templates|export|encode|batch|
sequence|audio|caption-qa|subtitles|preflight|verify|
contact-sheet|package|explain`. Delivery presets, ranges
(`all|0-89|scene:1|shot:<id>`), per-output camera, codecs
(h264/hevc/av1/vp9/prores), alpha/HDR, loudness targets,
stems, caption QA, batch queue with resume, proof manifests,
review packages. See [FINISHING.md](FINISHING.md).
