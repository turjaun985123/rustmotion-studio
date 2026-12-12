# Headless rendering

RustMotion renders without a display: wgpu offscreen rendering to
PNG frames, then FFmpeg for MP4. The same commands run on a
workstation, a server, or CI. This page covers the adapter story,
the local pipeline, distributed chunk rendering, and the honest
limits of GitHub Actions.

## Adapters: GPU or software, always labeled

The renderer reports the adapter it used — name, backend, device
type — in every log line and manifest. It never silently
substitutes a different rendering path:

- With a real GPU Vulkan driver (e.g. Mesa RADV), frames render
  on the GPU.
- With only Mesa lavapipe installed, frames render on the CPU
  (llvmpipe software Vulkan). Correct output, slower.
- With no Vulkan adapter at all, rendering fails loudly with
  exit code 3. There is no GL fallback on Linux — Vulkan only,
  by design, so pixels never quietly change path.
- `--force-fallback-adapter` *requires* the software adapter.
  CI uses it so the proof never depends on a physical GPU, and
  chunk manifests record the software adapter so software frames
  never masquerade as GPU output.

Honest status: phases 1–5 are CI-proven on llvmpipe. That proves
correctness of the pipeline, not GPU performance. Real-GPU
rendering (the maintainer's Vega 7) is unverified at v0.1.0 —
expect it to work through the same wgpu/Vulkan path, but no
benchmark or pixel claim is made for it yet.

## Local pipeline

```sh
# Frame sequence + manifest
rustmotion render projects/examples/fox-dialogue \
  --frames 0-359 --output output/fox-dialogue
rustmotion verify-frames output/fox-dialogue \
  --expect-count 360 --width 640 --height 360

# Or straight to MP4 (needs ffmpeg/ffprobe)
rustmotion export projects/examples/fox-dialogue \
  --output output/fox-dialogue.mp4 --quality standard
```

Frames stream to disk one at a time — one frame in flight — so a
long video never accumulates in RAM. On a ~6–8 GiB machine use
the low-resource profile:

```sh
rustmotion export my-film --output my-film.mp4 --profile low-resource
```

That caps resolution at 1280×720, sets a 1536 MiB memory budget
(renders whose estimated frame working set exceeds half the
budget are rejected up front, exit 2), and bounds FFmpeg to 2
encoder threads. See governance in
[CLI_REFERENCE.md](CLI_REFERENCE.md).

Determinism is what makes all of this safe: evaluation is a pure
function of frame number, so any frame renders identically alone,
in sequence, or in a chunk on another machine.

## Distributed rendering (plan / render-chunk / assemble)

For long projects, split the frame range into chunks that
independent jobs render in parallel, then verify everything
before encoding:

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

- The plan seals the project file's SHA-256, frame range,
  resolution, fps, quality, and chunk tiling under a `plan_hash`.
  Editing the project or the plan afterwards is detectable;
  `render-chunk` and `assemble` refuse on hash mismatch.
- Each chunk manifest pins the plan hash, project hash, rendering
  adapter, and every frame's size + SHA-256.
- `assemble` verifies before encoding: every chunk present
  exactly once, ranges tiling the plan with no gaps/overlaps,
  hashes matching, every frame file present with recorded size,
  hash, and PNG dimensions. Refusals name the exact chunk/frame
  and exit 5.
- Hard cap: 64 chunks. `--workers` records the recommended max
  concurrent chunk jobs; your scheduler (shell loop, CI matrix)
  is what actually parallelizes.

## GitHub Actions: proof/preview, not a render farm

The repo's CI (`.github/workflows/ci.yml`) builds, lints, tests,
and headless-renders the example projects on lavapipe on every
push, verifying frames and uploading them as short-retention
artifacts. The dispatch-only
[`.github/workflows/render-video.yml`](../.github/workflows/render-video.yml)
runs the plan → chunk matrix → assemble pipeline for this repo's
own examples. Full details: [GITHUB_ACTIONS.md](GITHUB_ACTIONS.md).

Read this before pointing it at your own films: **GitHub Actions
is not a production render farm.** Hosted runners have no GPU,
per-job time limits, artifact quotas, and account-wide
concurrency limits; using them as free general-purpose compute
for unrelated video production risks the account under GitHub's
acceptable-use policy. The 64-chunk cap, dispatch-only trigger,
read-only token, and no-secrets rule are deliberate guardrails.

Production rendering belongs on your own GPU machine, where
`rustmotion export` — or the same plan/render-chunk/assemble
commands across your own machines or self-hosted runners — does
the same job without those limits. If you need GPU rendering in
CI, use a paid GPU runner or a self-hosted runner on your own
hardware and drop `--force-fallback-adapter`.

## Verifying output

- `verify-frames` — count, dimensions, non-blank, motion.
- `frame-stats <png>` — golden-image statistics (dimensions,
  per-channel mean/stddev, 8×8 block hash) compared in CI
  against `tests/golden/stats.json` with tolerances.
- `export`/`assemble` ffprobe-validate the MP4 (codec,
  resolution, fps, duration, audio) before reporting success;
  validation failures exit 5 with the failures listed.
- Manifests (`render-manifest.json`, `chunk-manifest.json`,
  `plan.json`) record hashes and adapters for every frame set.
