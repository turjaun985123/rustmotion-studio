# Distributed rendering with GitHub Actions

Phase 5 splits a project's frame range into chunks that
independent jobs render in parallel, then verifies every chunk
and frame before assembling the final MP4. The workflow is
[`.github/workflows/render-video.yml`](../.github/workflows/render-video.yml);
the logic lives in `crates/rm-distributed` and three CLI commands
(`plan`, `render-chunk`, `assemble`), so the same pipeline runs
locally or on any CI system.

## Acceptable use — read this first

GitHub Actions is for building, testing, and proving that this
project works. This workflow renders **this repository's own
example projects** as proof/preview. It is **not** a production
render farm: using hosted runners as free general-purpose compute
for unrelated video production risks the account under GitHub's
acceptable-use policy. Production rendering belongs on your own
GPU machine, where `rustmotion export` (or the same
plan/chunk/assemble commands across your own machines) does the
same job without limits. The 64-chunk cap in `rm-distributed` is
a deliberate guardrail, not a technical limit.

Standard hosted runners have no GPU. Chunk jobs force the Mesa
lavapipe software Vulkan adapter, and every chunk manifest
records the adapter that rendered it — software frames never
masquerade as GPU output. If you need GPU rendering in CI, use a
paid larger/GPU runner or a self-hosted runner on your own
hardware and drop `--force-fallback-adapter` in the render step.

## How it works

1. **Plan job** builds the CLI and runs `rustmotion plan`, which
   writes `plan.json`: project path, the project file's SHA-256,
   frame range, resolution, fps, quality, and the chunk tiling.
   The plan is sealed with a `plan_hash` (SHA-256 of its
   canonical JSON); editing the plan afterwards is detectable.
   The job outputs the chunk matrix as JSON.
2. **Render jobs** (one per chunk, `fail-fast: false`) each
   download the plan, render only their frame range headlessly,
   and upload `chunk-<i>-frames-<start>-<end>` containing the
   PNGs plus `chunk-manifest.json` (plan hash, project hash,
   adapter, and every frame's size + SHA-256).
3. **Assemble job** downloads the plan and all chunk artifacts,
   then `rustmotion assemble` verifies before encoding:
   every chunk present exactly once, ranges tiling the plan with
   no gaps/overlaps, plan/project hashes matching (frames from a
   different project version are rejected), and every frame file
   present with recorded size, hash, and PNG dimensions. Only
   then does it mix audio, embed soft subtitles, encode with
   FFmpeg, and ffprobe-validate the MP4. The final artifact
   (`rustmotion-final-mp4`) holds the MP4, a verification still,
   the probe report, the plan, and all chunk manifests.

## Dispatching

From the GitHub UI: **Actions → Render video (distributed) →
Run workflow**, then set inputs:

| Input | Default | Meaning |
| --- | --- | --- |
| `project` | `projects/examples/fox-dialogue` | Project directory in this repo |
| `chunk_size` | `60` | Frames per chunk job (64 chunks max) |
| `quality` | `standard` | draft / standard / high encode preset |
| `width` / `height` | blank | Resolution overrides (blank = project) |
| `retention_days` | `7` | Artifact retention |

From the CLI:

```sh
gh workflow run render-video.yml \
  -f project=projects/examples/fox-dialogue \
  -f chunk_size=60 \
  -f quality=standard
gh run watch --exit-status
gh run download --name rustmotion-final-mp4
```

## Chunk sizing

Each chunk job pays checkout + toolchain + CLI build (cached,
but still minutes) before rendering a frame. Guidance:

- **Proof/preview** (the intended use): 60–120 frames per chunk.
  The 360-frame fox-dialogue example at chunk size 60 is
  6 chunks × 60 frames.
- **Longer projects**: keep chunk render time well above job
  startup — chunk sizes of several hundred frames, and remember
  the 64-chunk cap means a 10,000-frame project needs
  `--chunk-size 157` or larger. The planner's error message
  names the minimum legal size.
- Software rendering speed depends on scene complexity; measure
  with `rustmotion render` locally before choosing.

## Retrying failed chunks

`fail-fast: false` means one chunk failing does not cancel its
siblings, and completed chunk artifacts persist for the run's
retention window. Use **Re-run failed jobs** on the workflow run:
only the failed chunk jobs (and assembly) re-run; successful
chunks are not re-rendered. Assembly still verifies everything,
so a stale or mixed artifact cannot slip through.

## Running the same pipeline locally

```sh
rustmotion plan projects/examples/fox-dialogue \
  --chunk-size 60 --output plan.json
for i in 0 1 2 3 4 5; do
  rustmotion render-chunk projects/examples/fox-dialogue \
    --plan plan.json --chunk $i --output chunks/chunk-$i
done
rustmotion assemble projects/examples/fox-dialogue \
  --plan plan.json --chunks chunks --output final.mp4
```

`--chunk-count N` plans exactly N balanced chunks instead of a
chunk size; `--frames A-B` plans a sub-range (assembly trims the
audio mix to the segment; soft subtitles are only embedded for
full-range plans starting at frame 0 — burned-in subtitles are
in the frames either way). `rustmotion plan --github-matrix`
prints only the Actions matrix JSON for custom workflows.

## Limits, honestly

- Hosted runners: 4 vCPU-class, no GPU, per-job time limits,
  artifact storage quotas, and account-wide concurrency limits
  apply. Public repositories get generous but not unlimited
  Actions usage.
- Every chunk job rebuilds the CLI (rust-cache softens this).
  A prebuilt-binary artifact from the plan job would cut startup
  further; not done yet.
- Frames travel as PNG artifacts. For very long projects that is
  gigabytes of artifact storage — another reason production
  rendering belongs on your own machine.
- The workflow is dispatch-only with `permissions: contents:
  read` and no secrets. It never runs untrusted PR code.
