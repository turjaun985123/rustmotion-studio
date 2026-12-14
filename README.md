# RustMotion Studio

[![CI](https://github.com/turjaun985123/rustmotion-studio/actions/workflows/ci.yml/badge.svg)](https://github.com/turjaun985123/rustmotion-studio/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/turjaun985123/rustmotion-studio)](https://github.com/turjaun985123/rustmotion-studio/releases)

**Deterministic, agent-authorable 3D production with
proof-carrying output.**

RustMotion is a code-first 3D animation and video studio
built for a workflow where an AI agent (or a human who
thinks like one) authors the film: the scene is a
declarative RON document, edits are typed commands, renders
are a pure function of project data + frame + explicit
options, and every output carries the evidence needed to
verify it — project and asset hashes, render manifests,
ffprobe validation, golden-image statistics, and an audit
log of every command that touched the project.

No wall clock in the render path. No silent fallbacks:
unsupported formats, missing assets, and unverified output
are typed errors that name the problem. If RustMotion says
a build is green, it can show you why.

**Status: v0.1.0 released; 10,000-item program at
9,688 / 10,000 items closed — see
[PROGRAM_STATUS.md](PROGRAM_STATUS.md).** CI proof runs on
Mesa llvmpipe software Vulkan: it proves the pipeline is
correct, it is not a GPU performance claim. Real-GPU
rendering and real-display editor interaction remain the
maintainer's hardware verdict (see
[Limitations](#limitations-honestly)).

New here? Start with [docs/GETTING_STARTED.md](docs/GETTING_STARTED.md)
and [docs/INSTALLATION.md](docs/INSTALLATION.md). Release
assets (Linux x86_64 CLI tarball, editor `.deb`; AppImage
only if the CI bundle step attached one) are listed on the
[releases page](https://github.com/turjaun985123/rustmotion-studio/releases).

## The model

```text
  author                    direct                     prove
  ──────                    ──────                     ─────
  project.ron  ──┐
  RMScript     ──┤   typed commands (MCP / rm-sdk / CLI)
  editor       ──┴──▶  session: validate, edit, undo,
                       capability scope, audit log
                                │
                                ▼
                       build: validate → render → mix → encode
                                │
                                ▼
                       MP4 + render-manifest.json (hashes,
                       adapter, simulation hash) + ffprobe
                       validation + structured build report
```

Four surfaces drive the same session core, so an agent and
a human can work on the same project without forking the
model:

- **CLI** (`rustmotion`) — JSON-lines output, stable exit
  codes, headless rendering in CI.
- **MCP server** (`rustmotion-mcp`) — live agent control:
  typed edits, preview image blocks, async render/export
  jobs, workspace scope, audit log ([docs/MCP.md](docs/MCP.md)).
- **`rm-sdk`** — the same contract as a typed Rust library
  for in-process automation ([docs/SDK.md](docs/SDK.md)).
- **Editor** — Tauri 2 + React visual editor over the same
  typed edits; preview pixels are export pixels by design.

## Quick start (3D first)

```sh
# A spinning cube on a ground plane: validate, render, verify
cargo run --release -p rm-cli -- validate projects/examples/spinning-cube
cargo run --release -p rm-cli -- render projects/examples/spinning-cube \
  --frames 0-59 --output output/spinning-cube
cargo run --release -p rm-cli -- verify-frames output/spinning-cube \
  --expect-count 60 --width 640 --height 360

# A rigged glTF character: inspect the asset manifest, render the walk
cargo run --release -p rm-cli -- inspect projects/examples/character-walk/assets/Fox.glb
cargo run --release -p rm-cli -- render projects/examples/character-walk \
  --frames 0-89 --output output/character-walk

# One verb for the whole pipeline: validate → render → mix → encode,
# with a structured per-stage report and ffprobe verification
cargo run --release -p rm-cli -- build projects/examples/fox-dialogue \
  --output output/fox-dialogue.mp4 --quality standard

# Long timeline? Encoder-backed preview proxy, cached by content hash
cargo run --release -p rm-cli -- preview-proxy projects/examples/fox-dialogue \
  --output output/fox-preview.mp4

# Scaffold your own project
cargo run --release -p rm-cli -- new my-film
cargo run --release -p rm-cli -- preview my-film --frame 15 --output preview.png

# Distributed render — plan, render chunks, assemble (hash-sealed)
cargo run --release -p rm-cli -- plan projects/examples/fox-dialogue \
  --chunk-size 60 --output plan.json
cargo run --release -p rm-cli -- render-chunk projects/examples/fox-dialogue \
  --plan plan.json --chunk 0 --output chunks/chunk-0
# ... render chunks 1-5 the same way (or dispatch render-video.yml) ...
cargo run --release -p rm-cli -- assemble projects/examples/fox-dialogue \
  --plan plan.json --chunks chunks --output final.mp4

# Small machine (~6-8 GiB RAM): low-resource profile
cargo run --release -p rm-cli -- build projects/examples/fox-dialogue \
  --output output/fox-dialogue.mp4 --profile low-resource
```

With the release binary installed, replace
`cargo run --release -p rm-cli --` with `rustmotion`. Full
walkthrough: [docs/GETTING_STARTED.md](docs/GETTING_STARTED.md).

A Vulkan driver is required: a real GPU driver, or Mesa
lavapipe (`mesa-vulkan-drivers` on Debian/Ubuntu) for
software rendering. Pass `--force-fallback-adapter` to
require the software adapter — that is what CI does, so the
proof never depends on a physical GPU. FFmpeg + ffprobe are
required for `build`/`export`/`assemble`/`preview-proxy`.

All CLI status output is one JSON object per line. Exit
codes: 0 success, 2 usage/validation, 3 render/GPU failure,
4 I/O failure, 5 output verification failure, 6 encode
(FFmpeg) failure. Every command and flag:
[docs/CLI_REFERENCE.md](docs/CLI_REFERENCE.md); the build
pipeline, preview proxy, and video import:
[docs/PIPELINE.md](docs/PIPELINE.md).

### Driving it as an agent

```rust
use std::path::PathBuf;
use rm_sdk::{Client, SdkConfig};

let mut client = Client::connect(SdkConfig::new(PathBuf::from(".")))?;
let state = client.open_project("projects/examples/spinning-cube")?;
assert_eq!(state.project_name, "spinning-cube");
assert!(client.validate()?.valid);
```

Or over MCP stdio — see [docs/MCP.md](docs/MCP.md). Either
way, edits are typed, batches are atomic, undo is one step
per batch, and every command is audit-logged with its
argument hash.

## Proof-carrying output

Determinism is only useful if it is checkable:

- **Render manifest** — every render writes
  `render-manifest.json`: project SHA-256, simulation hash,
  adapter identity, resource limits, frame list.
- **Verified encodes** — `build`/`export` ffprobe the MP4
  and fail (exit 5) when codec, dimensions, fps, duration,
  or audio do not match the project. The structured build
  report attributes any failure to its stage.
- **Golden images** — `frame-stats` statistics (means,
  stddev, block hash) compared against
  `tests/golden/stats.json` in CI; no golden PNGs committed.
- **Hash-sealed distribution** — chunk plans carry the
  project hash; assembly refuses missing, duplicate, or
  mismatched chunks and frames.
- **Session audit** — every MCP/SDK command is logged with
  its argument SHA-256 and outcome; saves are read back and
  compared to the in-memory model before they count.
- **Honest adapters** — preview/render/export report which
  adapter rendered, so software-Vulkan proof is never
  dressed up as GPU performance.

## Feature matrix

Status is stated against CI evidence in
[PROGRAM_STATUS.md](PROGRAM_STATUS.md); "CI-proven" means
the showcase/example runs in GitHub Actions on llvmpipe and
its stills/MP4 were inspected.

| Feature | Status |
| --- | --- |
| Versioned RON project format (v1–v4, backward compatible; newer features rejected in older-version files), multi-scene sequences with transitions, stable UIDs, hashed assets | ✅ CI-proven |
| 3D scene graph: nodes, prefabs/scene refs, bounds/picking/spatial queries, groups, evaluated world model | ✅ CI-proven (Wave 9) |
| Headless wgpu rendering: PBR materials (clearcoat/sheen/transmission/subsurface/iridescence), IBL/SH/probes, directional shadows (PCF), point/spot/hemisphere/area lights, fog, ACES/Reinhard, bloom/DOF/motion blur/SSAO/SSR/lens post, render profiles ([docs/RENDERING.md](docs/RENDERING.md)) | ✅ CI-proven (Waves 3, 10, 11); transmission has no scene-color pass — see Limitations |
| Deterministic animation: typed tracks/tangents, layers/clips/NLA, blend trees, state machines, constraints/drivers, shots, pose-hash determinism | ✅ CI-proven (Wave 12) |
| Rigging & skinning: LBS+DQ skinning, IK (two-bone/FABRIK/CCD/foot-plant), retargeting, auto-rig, pose library, facial/correctives | ✅ CI-proven (Wave 13) |
| Character acting: locomotion/blend spaces, gestures, prop attachment, viseme lip-sync (Bangla + English), eye/head tracking, crowd variation | ✅ CI-proven (Wave 14) |
| Physics, cloth, hair, particles & simulation: XPBD-style deterministic solver, rigid bodies/joints/ragdoll, verlet cloth/hair, soft body, seeded particles, destruction, cache bake/replay with hash verification | ✅ CI-proven (Wave 15) |
| GLB/glTF characters: skeletal clips, action timeline with crossfade/speed/loop/root-motion, deterministic CPU skinning, textures, vertex colors, alpha modes | ✅ CI-proven |
| Camera: keyframed tracks, orbit/dolly/follow/tracking, deterministic seeded shake, per-output cameras | ✅ CI-proven |
| Audio: WAV/MP3/OGG/FLAC decode, deterministic 48 kHz stereo mix, buses + ducking/EQ/comp, loudness (BS.1770-style) + stems, soft limiter with reported peaks | ✅ CI-proven (Waves 3, 20; example audio is placeholder tones, not voice acting) |
| Subtitles: Bangla + English burn-in with real conjunct shaping (bundled OFL Noto fonts), karaoke, SRT/VTT/JSON/ASS, soft `mov_text` with language/default/forced | ✅ CI-proven, stills visually inspected |
| Compositing: text/rect/image/lower-third layers, fade/dissolve/slide/wipe/zoom transitions | ✅ CI-proven |
| Finishing: 19 delivery profiles/social presets, H.264/HEVC/AV1/VP9/ProRes, CRF/bitrate/keyframe/color/HDR-metadata/alpha/two-pass, batch queue + resume, review packages, proof manifests ([docs/FINISHING.md](docs/FINISHING.md)) | ✅ CI-proven (Wave 20) |
| `rustmotion build` validate→render→mix→encode with structured stage report; encoder-backed preview proxy with content-hash cache ([docs/PIPELINE.md](docs/PIPELINE.md)) | 🆕 Final wave — implemented, CI gate pending integration |
| Video import: ffprobe frame-rate metadata (exact rational), H.264 proxy + poster generation, asset registration | 🆕 Final wave — implemented, CI gate pending integration |
| Assets & DCC interchange: content-addressed model, staged import/dedupe/quarantine, glTF/GLB import+export, OBJ/STL/PLY/USDA/SVG/Lottie subsets, typed-unsupported FBX/Alembic/USDZ, relink/replace/deps/credits/preflight, deterministic pack/unpack ([docs/ASSETS.md](docs/ASSETS.md)) | ✅ CI-proven (Wave 18); OBJ/USDA imports render grey — texture bytes referenced by name, not embedded |
| RMScript: deterministic scene scripting with bytecode VM, debugger, profiler, REPL, LSP, packages (`rustmotion script run/check/fmt/lint`) ([docs/RMSCRIPT.md](docs/RMSCRIPT.md)) | ✅ CI-proven (Waves 7–8) |
| Live MCP control + `rm-sdk` typed client: session commands, typed edits, preview images, async jobs, workspace scope, capability scopes, audit log | ✅ MCP CI-proven (Wave 1); `rm-sdk` 🆕 final wave |
| Visual editor: Tauri 2 + React, hierarchy, inspector, multi-track timeline, keyframe curves, asset browser, comments/review, templates, plugins; EN/BN UI | ⚠️ Built + screenshotted in CI; real-display use unverified |
| Editor viewport: camera/gizmos/snapping/picking/selection/overlays/bookmarks over frame-streaming preview ([docs/VIEWPORT.md](docs/VIEWPORT.md)) | ✅ CI-proven (Wave 16) — frame-streaming by design, **not** an embedded GPU viewport |
| Collaboration: comment threads, review locks, approvals, entity diff, capability-scoped plugins, worker queue with leases | ✅ CI-proven (Wave 5) |
| Distributed rendering: `plan` / `render-chunk` / `assemble`, hash-sealed plans, verified assembly, `render-video.yml` matrix | ✅ Dispatch-proven in CI (proof/preview only) |
| Web runtime: deterministic wasm evaluation core, WebGPU/WebGL2/Canvas2D host tiers, embed/player examples ([docs/WEB.md](docs/WEB.md)) | ✅ CI-proven (Wave 19, WebGL2/SwiftShader tier; WebGPU not claimed) |
| Resource governance: `--profile standard\|low-resource`, `--workers`, `--memory-budget-mb`, env + `rustmotion.toml`, invalid values exit 2 | ✅ CI-proven |
| Dependency vulnerability gate: `cargo audit` on both lockfiles in CI + documented response policy ([SECURITY.md](SECURITY.md)) | ✅ In CI |
| Real-GPU rendering performance | ❓ Unverified (CI is software Vulkan) |

## Limitations, honestly

- **CI proof is software rendering.** Everything above is
  proven on Mesa llvmpipe in GitHub Actions. Real-GPU
  rendering (the maintainer's Vega 7) and real-display
  editor interaction are unverified; no GPU performance
  claims are made. Preview latency on real hardware is the
  user's verdict to record.
- **Editor preview is rendered frames, not an embedded GPU
  viewport.** That is deliberate (preview pixels equal
  export pixels), and the Wave 16 viewport is an
  interaction overlay on that stream — gizmos and picking
  are real, the pixels are frame-streamed.
- **Render partials.** Transmission refracts the
  environment + alpha (no scene-color transmission pass);
  the Wave 11 showcase stills show a dotted artifact on the
  gold sphere and a near-black emissive cube; transparency
  sorts per-object; shadows are directional-only. Draco /
  meshopt / sparse-accessor glTF remain typed load errors —
  never silent wrong rendering.
- **Simulation is deterministic, not a physics engine
  showcase.** Ragdoll bones render as boxes in the Wave 15
  stills, hair tassels are subtle, soft-body reads plain.
  The solver's contract is reproducibility (bake/replay
  hash-identical), not AAA fidelity.
- **GitHub Actions is proof/preview, not a production
  render farm.** Hosted runners have no GPU and
  acceptable-use limits; production rendering belongs on
  your own GPU machine. See
  [docs/GITHUB_ACTIONS.md](docs/GITHUB_ACTIONS.md).
- CPU skinning (≤4 joints/vertex); normals under
  non-uniform scale are approximate; camera follow tracks
  placement, not root motion; audio resampling is linear
  interpolation and >2-channel sources use the first two
  channels.
- Video import registers metadata + proxy + poster; it does
  not yet add video playback to the renderer/timeline.

## Non-goals

- **Not a general-purpose game engine.** No runtime
  gameplay loop, no networking stack, no asset store.
  RustMotion renders films deterministically; it does not
  ship interactive experiences (the web runtime is a
  player/preview tier, not a game runtime).
- **Not a Blender replacement.** DCC interchange is
  glTF-first with honest subsets; native `.blend`/FBX/
  Alembic authoring stays in the DCC, via bridges.
- **Not a cloud render service.** Distributed rendering is
  hash-sealed chunks you run on your own machines or CI
  proof jobs — no hosted farm, no accounts, no billing.
- **Not photoreal by claim.** Materials/lighting/post are
  measured against showcases and golden stats, not marketed
  as offline path tracing. Where the stills show flaws, the
  ledger says so.
- **No silent quality loss for speed.** Low-resource
  profiles, preview proxies, and draft encodes are explicit
  choices with stated geometry/quality — never a quiet
  downgrade of a master render.

## Documentation

- [docs/INSTALLATION.md](docs/INSTALLATION.md) — release
  assets, requirements, building from source
- [docs/GETTING_STARTED.md](docs/GETTING_STARTED.md) —
  clone → render → verify → MP4 → editor → your own project
- [docs/SCENE_AUTHORING.md](docs/SCENE_AUTHORING.md) —
  authoring scenes, characters, camera, audio, subtitles,
  layers
- [docs/PROJECT_FORMAT.md](docs/PROJECT_FORMAT.md) —
  `project.ron` v1–v4, compatibility rules, asset paths,
  validation
- [docs/CLI_REFERENCE.md](docs/CLI_REFERENCE.md) — every
  command, flag, exit code, resource governance
- [docs/PIPELINE.md](docs/PIPELINE.md) — `build` pipeline,
  preview proxy cache, video import
- [docs/SDK.md](docs/SDK.md) — `rm-sdk` typed automation
  client
- [docs/MCP.md](docs/MCP.md) — live agent control over MCP
- [docs/HEADLESS_RENDERING.md](docs/HEADLESS_RENDERING.md) —
  adapters, local pipeline, distributed chunks, CI limits
- [docs/TROUBLESHOOTING.md](docs/TROUBLESHOOTING.md) — no
  Vulkan adapter, missing FFmpeg, tofu, budget/cap
  refusals, editor deps
- [docs/CONTRIBUTING.md](docs/CONTRIBUTING.md) — CI
  verification law, golden-image procedure, asset licensing
- Topic guides: [ARCHITECTURE](docs/ARCHITECTURE.md),
  [WORLD_MODEL](docs/WORLD_MODEL.md),
  [RENDERING](docs/RENDERING.md),
  [ANIMATION](docs/ANIMATION.md),
  [CHARACTER_ANIMATION](docs/CHARACTER_ANIMATION.md),
  [RIGGING](docs/RIGGING.md),
  [SIMULATION](docs/SIMULATION.md),
  [CAMERA_SYSTEM](docs/CAMERA_SYSTEM.md),
  [AUDIO](docs/AUDIO.md), [SUBTITLES](docs/SUBTITLES.md),
  [ASSETS](docs/ASSETS.md), [EXPORT](docs/EXPORT.md),
  [FINISHING](docs/FINISHING.md), [EDITOR](docs/EDITOR.md),
  [VIEWPORT](docs/VIEWPORT.md), [WEB](docs/WEB.md),
  [RMSCRIPT](docs/RMSCRIPT.md),
  [COLLABORATION](docs/COLLABORATION.md),
  [PLUGINS](docs/PLUGINS.md), [TEMPLATES](docs/TEMPLATES.md),
  [WORKERS](docs/WORKERS.md),
  [ERROR_CODES](docs/ERROR_CODES.md),
  [GITHUB_ACTIONS](docs/GITHUB_ACTIONS.md)
- [CHANGELOG.md](CHANGELOG.md),
  [DEVELOPMENT_STATUS.md](DEVELOPMENT_STATUS.md),
  [PROGRAM_STATUS.md](PROGRAM_STATUS.md) (the 10,000-item
  ledger), [ROADMAP.md](ROADMAP.md), [SECURITY.md](SECURITY.md)

## Layout

| Crate | Responsibility |
| --- | --- |
| `crates/rm-core` | Versioned project/scene model, RON loading, validation, assets, simulation, video import, resource governance |
| `crates/rm-animation` | Deterministic keyframe evaluation and easing |
| `crates/rm-character` | glTF/GLB import, skeletal animation, CPU skinning |
| `crates/rm-render` | Headless wgpu offscreen renderer, PNG output |
| `crates/rm-audio` | Audio decode, deterministic mixing, WAV export |
| `crates/rm-compositor` | Overlay layers, subtitles, transitions, text shaping |
| `crates/rm-encoding` | FFmpeg encode (MP4/MOV/WebM) + ffprobe validation, finishing |
| `crates/rm-cli` | The `rustmotion` binary (validate/render/build/export/preview-proxy/…) |
| `crates/rm-editor-bridge` | Editor backend: open/edit/save/preview/export |
| `crates/rm-session` | Live control plane: sessions, typed commands, jobs, audit, capabilities |
| `crates/rm-mcp` | MCP stdio server for agent control |
| `crates/rm-sdk` | Typed Rust automation client over `rm-session` |
| `crates/rm-script` | RMScript language: lexer/parser/VM/debugger/LSP |
| `crates/rm-collab` | Comments, review, templates, plugins, worker queue |
| `crates/rm-distributed` | Render plans, chunk manifests, assembly verification |
| `crates/rm-web` | Web runtime evaluation core (wasm) |
| `crates/rm-plugin` | Plugin host |
| `editor/` | Tauri 2 + React visual editor (own Cargo workspace for the shell) |

## License

MIT — see [LICENSE](LICENSE). Bundled fonts are OFL;
example assets carry their own attribution (see each
example's `assets/LICENSE.md`).
