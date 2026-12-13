# 3D production acceptance demo (RM-1998; Plan 3 D48/D49)

One end-to-end scenario that demonstrates the engine: RMScript
builds a scene, a rigged character performs, subtitles (EN/BN)
burn in, MP4 exports with loudnorm+chapters, web bundle exports,
and every artifact carries a manifest. This page is the script;
running it in CI and recording the run is the proof. Until that
run is recorded in `PROGRAM_STATUS.md`, RM-1998 is specified, not
closed.

## Inputs (all in-repo)
- `examples/scripts/fox-story.rms` — 3-scene Bangla project
  (47 edits, one atomic batch; CI-proven Waves 7-8).
- `projects/examples/fox-dialogue` — dialogue/audio/subtitle/MP4
  path (CI-proven).
- `projects/examples/character-walk` — GLB rig/clips + inspect.
- `projects/examples/web-showcase` — web export path (Wave 19).

## Script
```sh
# 1. Script builds the project (atomic batch, validated)
rustmotion script check examples/scripts/fox-story.rms
rustmotion script run examples/scripts/fox-story.rms   # per CLI_REFERENCE surface

# 2. Rig inspection evidence
rustmotion inspect projects/examples/character-walk/assets/Fox.glb

# 3. Render + verify exact frames
rustmotion render projects/examples/fox-dialogue \
  --frames 0-89 --output output/acceptance
rustmotion verify-frames output/acceptance \
  --expect-count 90 --width 640 --height 360

# 4. Production export: MP4 + subtitles + mix
rustmotion export projects/examples/fox-dialogue \
  --output output/acceptance.mp4 --quality standard
rustmotion subtitles projects/examples/fox-dialogue \
  --format srt --output output/acceptance.srt
rustmotion mix projects/examples/fox-dialogue \
  --output output/acceptance.wav

# 5. Web export (per docs/WEB.md export-web surface)
# 6. Collect manifests: render-manifest.json, plan/manifest
#    hashes, ffprobe report, adapter identity.
```
Exact flags follow `docs/CLI_REFERENCE.md`; if a command above
drifts from the reference, the reference wins and this page gets
fixed in the same PR (doc-check RM-1972).

## Acceptance criteria
- [ ] Script run: project validates, edit count reported, VM and
      interpreter agree where both run (Wave 8 differential).
- [ ] Stills human-inspected: character posed correctly, Bangla
      conjuncts shaped, no tofu, framing sane.
- [ ] MP4 ffprobe-validated: h264+aac+mov_text, duration exact,
      loudnorm measured vs target reported, chapters present.
- [ ] Web bundle loads in headless Chrome WebGL2 tier, caption
      shaped; fallback tier stated.
- [ ] Manifest bundle: source commit, adapter, frame hashes/
      counts, asset hashes — verification instructions included.
- [ ] Limits stated in the demo report: llvmpipe CI rendering,
      Vega 7 / real-display unverified, placeholder audio is not
      voice acting.

## Demo report template
Version/commit, CI run id, commands run, artifact hashes,
stills inspected by whom, criteria checklist, known limits.
Rendered frames are CI artifacts / chat zip — never committed.
