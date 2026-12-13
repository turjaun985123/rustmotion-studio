# Showcases & benchmark honesty (RM-1957..RM-1960, RM-1991)

A showcase is a runnable artifact + its proof, not a screenshot
with adjectives. Each entry: what to run, what it proves, what it
does not prove.

## 3D showcase scene (RM-1957)
Run: `projects/examples/render-quality-showcase` and
`material-studio` (validate, render, verify per tutorial).
Proves: PBR direct-light, directional PCF shadows, fog, tonemap,
bloom/vignette, render profiles on llvmpipe in CI (Wave 3).
Does not prove: GPU performance, IBL/normal-map/clearcoat quality
(not implemented; README limitations), real-display appearance.
Known artifact on record: Wave 11 dotted gold-sphere / near-black
emissive cube — do not use those stills as quality evidence until
the ledger records the fix.

## Rigged-character showcase (RM-1958)
Run: `character-walk`, `character-showcase`, `rig-showcase`;
`rustmotion inspect` the GLB first (joints/clips/meshes JSON).
Proves: skeletal clips, crossfade/speed/loop/root-motion,
deterministic CPU skinning (<=4 joints/vertex), base-color
textures, alpha-mask. Facial performance is limited to what the
ledger records per wave — morph targets are typed load errors,
never silent wrong rendering.

## Browser showcase (RM-1959)
Run: `web-showcase` + `docs/WEB.md` embed instructions.
Proves: WASM core, headless-Chrome WebGL2 tier in CI (Wave 19),
Bangla caption shaping in browser, ~5 MB export-web bundle.
WebGPU tier and real-browser/device behaviour: only as far as
`docs/WEB.md` capability tiers state; anything beyond is
unverified. Embed code must carry the fallback tier note — a
blank canvas on WebGL2-only hardware is a bug, not a tier.

## Agent/MCP showcase (RM-1960)
Run: `skills/rustmotion-control/` control loop against
`rustmotion-mcp` (stdio) or `rustmotion mcp --workspace-root`;
build `examples/scripts/fox-story.rms` via `script_run`, preview,
export. Proves: typed edits in one atomic batch, validation after
mutation, preview image blocks, audit log, workspace scope
(conformance-tested Wave 1; script path Wave 7-8).
Does not prove: autonomy quality of any particular agent model.

## Benchmark showcase vs Three.js-style scenes (RM-1991)
Rules, non-negotiable:
- No "better/faster than Three.js" claim without a reproducible
  benchmark in-repo: same scene semantics, same resolution, named
  hardware/adapter, frame-time distribution (not a single fps
  number), and the exact commands to reproduce.
- CI llvmpipe numbers measure software rendering; they may be
  published only labelled as such (e.g. Wave 3 bench: llvmpipe
  0.38s/315.79fps/129MiB on its fixture) and never compared
  against GPU numbers from another engine.
- Tradeoff table (qualitative, honest): RustMotion = deterministic
  exact-frame offline render, proof manifests, agent control,
  Bangla-first subtitles; Three.js = mature real-time ecosystem,
  instant browser iteration, vast asset/plugin library. Migration
  mapping: `docs/WEB.md` Three.js migration section.
- Vega 7 (maintainer GPU) numbers: **unverified — none published**
  until measured on that machine and recorded in the ledger.

## Showcase maintenance
Every release: re-render showcase stills in CI, human-inspect the
contact sheet, update this page's "proves" lines from the ledger,
delete claims whose proof expired. Rendered frames are never
committed to git; deliver as CI artifacts / chat zip.
