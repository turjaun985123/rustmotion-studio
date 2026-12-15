# 10,000-Item Upgrade Program — Status Ledger

The program lives in `analysis/` (Plan 1: RM-0001..1000,
Plan 2: RM-1001..2000, Plan 3: RM-2001..10000). Execution
order follows `analysis/08-execution-plan.md`. Waves roll
automatically under the user's standing order; each wave ends
with a CI gate, a manifest/proof, and an honest limitation
list. An item counts as done only when it is implemented and
tested in CI — this ledger never inflates.

**Total: 9,774 / 10,000 items closed.**

## Wave log

| Wave | Scope | Gate | Verdict |
| --- | --- | --- | --- |
| 1 | Phase 0 baseline + Phase 1 agent-controlled studio MVP: `rm-session` control plane + `rm-mcp` stdio server | CI green both jobs + MCP conformance test green | **GREEN** — CI run 49003924426 on `c4479e0`, both jobs; 98 core Rust tests (6 rm-session + 3 rm-mcp + 1 conformance new) + 17 vitest; MCP smoke step pass. Two fix rounds preceded it (borrow errors, clippy needless-?) |
| 3 | Phase 3 production render quality: PBR, shadows, post, profiles, parallel render, codecs/loudnorm/chapters | CI green both jobs + showcase stills inspected + sequential=parallel frame-stats | **GREEN** — CI run 49012081113 on `c968f0d`, both jobs; 123 Rust tests + 44 vitest; showcase MP4 5.00s h264+aac+mov_text loudnorm measured −19.79 LUFS→−14 target, HEVC encode proven, chapters Morning/Forest/Sunset, golden hamming 0 (legacy path unchanged), bench llvmpipe 0.38s/315.79fps/129MiB vs Phase 6 0.37s/324fps/127MiB. Eleven fix rounds preceded it |
| 4 | Phase 4 editor that humans choose: typed store, palette, frame-cache viewport, asset browser, keyframe curves, markers/regions, autosave/recovery/recent, EN/BN UI | CI green both jobs + editor screenshot inspected | **GREEN** — CI run 49014067167 on `7613975`, both jobs; 135 Rust tests + 80 vitest; screenshot inspected (asset browser, curve panel, markers, safe guides, Bangla intact, no overflow). One fix round (Vec3::is_finite visibility) |
| 6 | Phase 6 scale & trust: authenticated HTTP MCP, journal recovery, error registry, SBOM/provenance, compat fixtures, dashboard | CI green both jobs + HTTP conformance + compat fixtures + soak + reproducibility | **GREEN** — CI run 49018167575 on `e448370`, both jobs; 174 Rust tests + 95 vitest; binaries bit-identical across rebuild, deterministic tarball identical, SBOM 629 components, soak 200 cycles 0 errors. One fix round (HttpError Debug). Completes Plan 1 phases |
| 5 | Phase 5 collaboration & ecosystem: comments/review/approvals, entity+frame diff, templates, capability-scoped plugins, worker queue with leases | CI green both jobs + two-reviewer proof + template renders + plugin denial + lease-retry assemble | **GREEN** — CI run 49016486502 on `616219b`, both jobs; 151 Rust tests + 95 vitest; editor screenshot inspected (comments panel, Bangla comment+reply, review-mode badge, Diff/Templates/Plugins tabs, no overflow). One fix round (clippy redundant closures); editor job was green on first push |
| 7 | Plan 2 RMScript language core: rm-script lexer/parser/interpreter, scene builtins over typed edits, CLI/MCP/editor surfaces | CI green both jobs + script-built example renders/exports + error-span tests | **GREEN** — CI run 49022691235 on `9dcc8eb`, both jobs; 191 Rust tests + 102 vitest; fox-story.rms builds 3-scene Bangla project (47 edits, one atomic batch), MP4 8.00s h264+aac+mov_text, stills inspected. Five fix rounds preceded it |
| 8 | Plan 2 RMScript runtime/tooling: bytecode VM + differential tests, capabilities/limits, debugger, profiler, REPL, LSP, packages | CI green both jobs + debugger/LSP/REPL/profile/package scripted proofs | **GREEN** — CI run 49030092150 on `4fe5f07`, both jobs; 225 Rust tests + 102 vitest; VM edits byte-identical to interpreter on fox-story (47 edits), packaged fox story applied+validated, LSP proof OK. Fifteen fix rounds preceded it |
| 9 | Plan 2 3D scene graph & world model: explicit nodes, prefabs/scene refs, bounds/picking/spatial queries, renderer/editor/session/MCP/RMScript surfaces | CI green both jobs + golden unchanged + scene-graph showcase render/export + world query/pick proof + editor screenshot inspected | **GREEN** — CI run 49039251784 on `6bcb898`, both jobs; 242 Rust tests + 114 vitest; showcase stage 26 authored/40 evaluated, pick hits expanded prefab bulb, MP4 5.00s 640x360 h264, stills + editor screenshot inspected (scene graph tree visible; prefab bulbs render as thin slivers under post scale). Fourteen fix rounds preceded it |
| 10 | Plan 2 renderer, WebGPU & Three.js parity: render graph/contract, adapter scoring, instancing/LOD/culling/cascades, rm-web wasm tier, parity fixtures + migration bridge + product demo | CI green all three jobs (incl. wasm) + parity stills/product demo inspected + bench/hash determinism | **GREEN** — CI run 49049591090 on `d6c2990`, all three jobs; 268 Rust tests + 114 vitest; bench llvmpipe small-legacy 2.26ms, medium-100-advanced 31.69ms, instanced-500 27.53ms/6 draws, instanced-2000 29.39ms/6 draws, hashes stable + parallel=sequential; product/parity/fox stills + editor screenshot inspected (hero pale without IBL — Wave 11). Thirteen fix rounds + two visual fix rounds preceded it |
| 11 | Plan 2 materials, lighting & post: material schema v2 + instances/presets, texture slots/sampler/UV validation, clearcoat/sheen/transmission/subsurface/iridescence, graph IR, physical units/Kelvin/area lights/mixer, IBL/SH/probes, shadow quality, auto-exposure/grading/LUT, bloom tiers/DOF/velocity motion blur/SSAO/SSR/lens, compositor stack, debug views/pass outputs/A-B/thumbnails/metrics, session/MCP/RMScript/CLI/editor surfaces, material-studio showcase | CI green all three jobs + showcase stills/MP4/pass outputs/thumbnails inspected + golden unchanged | **GREEN** — CI run 49059052891 on `f472fcd`, all three jobs; 316 Rust tests passed across workspace suites + 121 vitest; material-studio MP4 3.00s 960x540 h264 (ffprobe), metrics variants=18 overdraw=0.012 shadow_draws=20 triangles=6182 (llvmpipe software rendering), bench medium-100-advanced 50.48ms, instanced-2000 48.35ms/12 draws; stills/thumbnails/normals pass/editor screenshot inspected (gold metallic no longer pale; glass reads transparent; Bangla conjuncts correct; flaws: dotted artifact on gold sphere, emissive cube near-black, ceramic occluded, glass thumbnail pale). Seventeen fix rounds preceded it |
| 12 | Plan 2 animation, curves, timeline & state machines: unified typed tracks/tangents/infinity, layers/clips/NLA strips, blend trees, state machines, constraints/drivers/procedural, shots, session/MCP/RMScript/CLI/editor surfaces, animation-showcase | CI green all three jobs + showcase stills/MP4 inspected + pose-hash determinism + golden unchanged | **GREEN** — CI run 49063880431 on `15fbc81`, all three jobs; 305 Rust tests in core unit-test step (28 bridge incl. ignored in editor job) + 154 vitest; animation-showcase MP4 12.00s 960x540 h264 (ffprobe, 4 streams), states Survey/Walk/Run/Walk/Survey verified at frames 30/75/120/165/210/255/330, state-change events exact, pose-hash byte-identical across repeated runs; stills + editor screenshot inspected (Survey standing, Run gallop, transition poses continuous no pops, Bangla conjuncts correct, Animation tab default with layers/curves). Six fix rounds preceded it |
| 13 | Plan 2 rigging engine & skinning: versioned rig model, roles/profiles, LBS+DQ skinning, weights, limits, constraints, IK (two-bone/FABRIK/CCD/foot-plant/hand), retargeting, builder/auto-rig, health, pose library, sockets, facial/correctives, spring bones, LODs, session/MCP/RMScript/CLI/editor surfaces, rig-showcase | CI green all three jobs + showcase stills/MP4 inspected + golden unchanged | **GREEN** — CI run 49075815305 on `48aa085`, all three jobs; 332 Rust tests in core unit-test step (was 305) + 159 vitest (was 154); rig-showcase MP4 10.00s 960x540 h264+aac+mov_text (ffprobe, 4 streams), foot-plant errors 1.22/~0 model units, paw-reach error ~0, DQ vs LBS max delta 0.091 mean 0.011 (llvmpipe software rendering), retarget Walk 30 frames mapped >=14 roles height_ratio 0.008 (template metres vs fox model units); stills + editor screenshot inspected (hind feet on uneven rocks, Bangla conjuncts correct, Rig tab default with bone tree; flaws: reaching paw/lantern visually merge at chest, orb sits at ear height not paw, body slope from Survey+plants, weight view mostly blue). Fourteen fix rounds + one visual fix round preceded it |
| 14 | Plan 2 character animation & facial: acting layer (locomotion/blend spaces/root motion, character state, gestures, anchors, prop attachment, facial/viseme lip-sync Bangla+English, eye/head tracking, emotion/dialogue blocking, crowd variation, LODs, compression, clip library, retarget profiles, beats/notes, variants/localization), renderer integration, session/MCP/RMScript/CLI/editor surfaces, character-showcase | CI green all three jobs + showcase stills/MP4 inspected + golden unchanged | **GREEN** — CI run 49085209314 on `6510b74`, all three jobs (first green 49083989876 on `221633e`, then one visual fix round); 339 Rust tests in core job (was 332) + 184 vitest (was 159); character-showcase MP4 12.00s 960x540 h264 (ffprobe, 4 streams), root offset walk-in 1.51 -> walk-out 3.10, speaking 126 frames, visemes aa/mbp/s/l/ee/ch/kg/r/td seen, eye-contact 126/126, jaw max 0.85, compression 180->55 keys max error 0.0196, evaluate determinism cmp-verified; stills + editor screenshot inspected (walk-in, speaking explain gesture with mouth/eye overlay, lantern held at paw walking out, crowd background, Bangla conjuncts + karaoke correct, Character tab default populated; flaws: scarf reads as teal tag on flank, crowd row merges behind hero, face overlay follows root not head bob). Ten fix rounds preceded it |
| 15 | Plan 2 physics, cloth, hair, particles & simulation: XPBD-style deterministic solver (spatial-hash broadphase, narrowphase, islands, sleeping, CCD), rigid bodies/colliders/joints/force fields/triggers, ragdoll + blend recovery, verlet cloth/hair, soft body, seeded particles, destruction, terrain, cache bake/replay + keyframe bake, debug overlays, metrics/preflight/presets/limits, session/MCP/RMScript/CLI/editor surfaces, sim-showcase | CI green all three jobs + showcase stills/MP4 inspected + determinism fixtures byte-identical + golden unchanged | **GREEN** — CI run 49095173561 on `a625d4b`, all three jobs (first green 49093800720 on `1aa8c3a`, then one visual fix round: ragdoll visible at animated pose, wind localized to flag, ball damped); 351 Rust tests in core job (was 339) + 193 vitest (was 184); sim-showcase MP4 12.00s 960x540 h264 (ffprobe), 23 bodies/7 joints/2 emitters, particles@150 96 contacts 44 primitives 198, crate stack rests 0.25/0.75/1.25, ragdoll head y 1.50 -> 0.15 -> 1.48 (fall + recovery), bake 361 frames replay hash-identical, workers=4 hash equal, stale-cache replay rejected, manifest simulation_hash matches; stills + editor screenshot inspected (stack stable, cloth flag billows, particle title burst, wall fracture chunks scattered, ragdoll standing/fallen/recovered, Bangla conjuncts + karaoke correct, Simulation tab present; flaws: ragdoll bones render as boxes, hair tassels subtle, jelly reads as plain sphere). Nine fix rounds preceded it |
| 16 | Plan 2 editor viewport & direct manipulation: viewport camera/gizmos/snapping/picking/selection/overlays/bookmarks/snapshots, session viewport tools, editor overlay + panel | CI green all three jobs + screenshot + MCP blocking proof + golden unchanged | **GREEN** — CI run 49103681622 on `393557e`, all three jobs; 357 Rust + 253 vitest; frame-streaming honestly labeled, not embedded GPU. Four fix rounds preceded it |
| 17 | Plan 2 editor workflows: cockpit (layout presets/zones, themes/RTL/font-scale, palette recents/favorites/context suggestions, context menus, undo history jump, render queue, agent feed + approvals, project search + smart collections, batch dry-run, health/errors, cheat sheet/rebind, onboarding), shared 180-command registry (session/MCP), journal completeness (80 journaled, all commands classified), script hot reload | CI green all three jobs + screenshot inspected + golden unchanged | **GREEN** — CI run 49106086854 on `65ffdf7`, all three jobs (first push 33e955e red: const as_str + layout preset duplicate panel, one fix round); 365 Rust core tests (was 357) + 298 vitest (was 253, +45 workflows); screenshot inspected (Cockpit default tab, layout presets + dock zones, theme selector, Bangla conjuncts intact, no overflow; flaws: cockpit cards below fold, tab bar wraps, HUD overlaps demo label) |
| 16 | Plan 2 editor viewport & direct manipulation: viewport camera/gizmo/selection math (TS), manipulation overlay + panel over frame-streaming preview (honestly not embedded GPU), session viewport_* commands with sidecar persistence, validated undoable multi-node transforms, picking/marquee/framing/bookmarks/snapshots/measure/stats/placement/presence/invariants, 13 MCP tools | CI green all three jobs + editor screenshot inspected + MCP blocking-exercise proof + golden unchanged | **GREEN** — CI run 49102314896 on `14e6e88`, all three jobs; 357 Rust tests in core job (was 351) + 253 vitest (was 193, +60 viewport); blocking proof over real MCP binary: frame-all (26 authored/40 expanded nodes), frame-selected + NDC pick hit `rm-node-6d58cf32a98fc8a4`, marquee 6 nodes, snapped ground transform + undo, bookmark add/apply, snapshot A/B identical-metadata compare, measure 1.0, ground placement (0,0,-1.25), presence 9 events, sidecar written and project.ron hash unchanged; editor screenshot inspected (HUD, grid, gizmo axis, node boxes, Viewport tab default with camera/gizmo panel, Bangla intact, no overflow; flaws: node boxes subtle, HUD overlaps demo label). Four fix rounds preceded it |
| 18 | Plan 2 assets, DCC interchange & pipeline: content-addressed asset model, staged import/dedupe/conflict/quarantine, glTF/GLB import+export (animated morph weights), OBJ/STL/PLY/USDA/SVG/Lottie subsets, typed-unsupported FBX/Alembic/USDZ, texture/audio/font/video probes + derivatives, relink/replace/deps/credits/preflight/usage, deterministic pack/unpack, remote file/http, CLI asset suite, 14 session/MCP commands (registry 194), RMScript asset builtins, editor import wizard | CI green all three jobs + interchange round-trip fixtures + stills/screenshot inspected + golden unchanged | **GREEN** — CI run 49115782073 on `927e4a8`, all three jobs; 414 Rust tests + 329 vitest; fox GLB round-trip stats equal (nodes/meshes/materials/skins/animations/triangles), OBJ/USDA/fox import stills 640x360 inspected (Bangla conjuncts correct; flaws: OBJ crate + fox render grey — texture bytes referenced by name, not embedded), editor screenshot import wizard visible; mp3/ogg/flac decode-proven, KTX2 9 mip levels, mesh proxy 1728->290 vertices, relink score-100 applied, pack/unpack 5 files hash-verified. Eight fix rounds preceded it |
| 2 | Phase 2 project format v4 + multi-scene: scene/sequence container, stable UIDs, groups, hashed assets, migration, cross-scene transitions, editor scene UI | CI green both jobs + 3-scene MP4 + migration golden proof + MCP conformance | **GREEN** — CI run 49007101654 on `88116d3`, both jobs; 107 Rust tests + 38 vitest; three-scene-story MP4 11.00s h264+aac+mov_text, distributed multi-scene MP4 11.00s, fox-dialogue v3→v4 migration frame hamming 0 vs golden. Five fix rounds preceded it (Copy/uid, sha2 hex, slide slice, clippy, conformance discard) |

| 19 | Plan 2 web runtime, WASM & embedding: deterministic rm-web evaluation core (ABI v2 raw JSON bridge, zero-import wasm), JS host WebGPU/WebGL2/Canvas2D tiers, player + embed/postMessage/React/Vue/Svelte examples, asset fetch/cache/hash, CLI export-web bundle + web tools, session/MCP web commands (registry 197), editor Web panel, Three.js converter, docs/WEB.md | CI green all three jobs + headless Chrome browser proof inspected + determinism + golden unchanged | **GREEN** — CI run 49126899893 on `f10d77d`, all three jobs; 422 Rust test results across jobs + 333 vitest + 12 node web tests; browser proof tier **webgl2** (SwiftShader; WebGPU not claimed), self-test ok (load/seek/parameter-hash-change/captions-off), Bangla subtitle "আমি স্কুলে যাচ্ছি, বন্ধু!" shaped correctly with bundled Noto Sans Bengali, screenshot inspected (orange cube, blue sphere, yellow pillar, ground, title, caption), frame-stats stddev ~57/57/50; bundle 4,960,832 bytes (wasm 4,670,652). Thirteen fix rounds preceded it (clippy, journal count, wasm-bindgen imports via wgpu removed, frame hash, CDP proof driver, overlay-canvas black cover) |

| 20 | Plan 2 production rendering, audio, subtitles & finishing: 19 delivery profiles/social presets, frame/shot/scene ranges + per-output camera, PNG/EXR sequences, H.264/HEVC/AV1/VP9/ProRes with CRF/bitrate/keyframe/color/HDR-metadata/alpha/two-pass, dialogue/music/effects buses + ducking/EQ/comp/ceiling, BS.1770-style loudness + audio QA + stems, burn-in + soft tracks (ISO639-2 language/default/forced), ASS karaoke, caption QA, proof manifests, contact sheets, review packages, batch queue + resume, output verification, finish CLI, session/MCP finish_* (registry 204), RMScript builtins, editor Finishing panel | CI green all three jobs + batch/alpha/stems/soft-sub ffprobe proof + contact sheet/screenshot inspected + golden unchanged | **GREEN** — CI run 49138604054 on `c4803cd`, all three jobs; 436 Rust test results across jobs + 338 vitest + 12 node web tests; fox-dialogue batch youtube-1080p/reels-9x16/square-1x1 (range 0-59) h264+aac+mov_text(ben,default), loudness readback -14.0 LUFS / -6.37 dBTP, batch re-run skipped-verified; alpha ProRes yuva444p12le MOV + VP9 WebM alpha_mode=1; HDR HEVC bt2020/smpte2084/yuv420p10le (metadata over SDR frames); full-range preview 12.00s with ben+eng soft tracks; stems dialogue/music/effects, ducked 11.18s, mix QA -20.71 LUFS vs FFmpeg -20.72; EXR sequence probe codec exr; review package tar 9 entries incl. manifest/credits/contact-sheet; contact sheet + editor screenshot inspected (Bangla conjuncts স্কুলে/বিশ্বাস correct, karaoke highlight moves, Finishing tab default; flaws: alpha content mostly opaque scene geometry, fox small in frame, finishing panel below fold). Nine fix rounds preceded it |

## Wave 1 — items closed (41)

Workstream 01 (live agent control & MCP), evidence:
`crates/rm-session`, `crates/rm-mcp`,
`crates/rm-mcp/tests/conformance.rs`, `docs/MCP.md`.

- RM-0001 `rm-mcp` crate + `rustmotion-mcp` binary (also `rustmotion mcp`)
- RM-0002 stdio JSON-RPC, newline-delimited
- RM-0003 `initialize` handshake + capabilities, honest version negotiation
- RM-0004 `tools/list` with versioned input schemas (`x-schema-version`)
- RM-0005 `tools/call` structured success/error results
- RM-0006 MCP resources (state / RON / timeline / validation)
- RM-0007 session model (project, dirty, undo/redo, playhead, selection)
- RM-0008 `project_open` (directory or `.ron`)
- RM-0009 `project_create` with non-empty-directory refusal
- RM-0010 `project_state` summary + full modes
- RM-0011 `project_validate` structural + asset diagnostics
- RM-0012 `edit_apply` on the typed `Edit` contract
- RM-0013 `edit_apply_batch` atomic, one undo step
- RM-0014 `undo` with history depth exposed
- RM-0015 `redo`, cleared on new edits
- RM-0016 `project_save` atomic write + read-back verification
- RM-0017 `project_save_as` with explicit `copy_assets` policy
- RM-0018 `preview_frame` MCP image block + metadata
- RM-0019 cancellable async preview job (`preview_start`)
- RM-0020 `preview_cancel` / `job_cancel` cooperative semantics
- RM-0021 `render_frames` job with manifest
- RM-0022 `export_mp4` async job (quality, keep-frames)
- RM-0023 `job_status` stage/frame/total/elapsed
- RM-0024 `rustmotion/job_*` notifications, monotonic sequence
- RM-0025 structured error codes, hints, details
- RM-0026 workspace-root allowlist on every file operation
- RM-0027 append-only audit log (args SHA-256 + outcome)
- RM-0028 read/write/export capability scopes
- RM-0029 `selection_set` with existence validation
- RM-0030 `playhead_set` validated frame seeking
- RM-0031 `scene_summary`
- RM-0032 `timeline_summary` with overlap warnings
- RM-0033 `asset_list` type/existence/size/SHA-256
- RM-0034 `asset_inspect` GLB manifest
- RM-0035 `examples_list`
- RM-0036 `subtitles_export` SRT/VTT/JSON
- RM-0037 `audio_mix` deterministic WAV
- RM-0041 MCP conformance client driving all three examples
- RM-0042 MCP conformance + smoke job in CI
- RM-0044 resource templates (`resources/templates/list`)
- RM-0046 multiple named sessions in one process

Partially advanced, **not** counted: RM-0038 audio analysis
(peak/RMS/clipping + RMS dBFS shipped; true BS.1770 loudness
not yet), RM-0039/RM-0040 loopback editor bridge (session
layer is the prerequisite; transport not built), RM-0043
schema versioning (version field shipped; deprecation metadata
not yet), RM-0045 lifecycle (clean EOF shutdown + close;
stale-session cleanup not yet), RM-0047 session journals
(audit log shipped; crash-recovery replay not yet), RM-0048
approval gates (overwrite/discard confirmation shipped;
destructive/external actions beyond that not yet).

Phase 0 baseline: this ledger, ADR-001/002/004 accepted in
`analysis/09-decision-log.md`, limitations inventoried in
README + DEVELOPMENT_STATUS. Real-GPU / real-display hardware
matrix remains the user's verdict to record.


## Wave 2 — items closed (9)

Workstream 03 (project model & format), evidence:
`crates/rm-core`, `crates/rm-compositor`, `crates/rm-editor-bridge`,
`projects/examples/three-scene-story`, `docs/PROJECT_FORMAT.md`,
CI steps for three-scene export/distributed/migration proof.

- RM-0101 stable deterministic UIDs on scenes/objects/tracks/
  characters/actions/audio/dialogue/cues/layers/transitions/
  groups/assets; preserved on save; `byUid` edit addressing
- RM-0102 scenes + sequences with overlap transitions; v1–v3
  single-scene files load/render unchanged (compatibility adapter
  = materialized scene view)
- RM-0103 nested groups with composed transforms, inherited
  visibility, locks, cycle/unknown-parent validation
- RM-0104 explicit asset inventory with stable IDs, canonical
  paths, SHA-256 verified on validate (mismatch/missing named)
- RM-0105 schema-version negotiation: newer-than-supported
  rejected with upgrade error, older migrated explicitly
- RM-0106 stepwise v1→v2→v3→v4 migration (`rustmotion migrate`,
  dry-run, atomic write + read-back); one-scene downgrade,
  multi-scene downgrade refused
- RM-0113 atomic writes for migration and editor save
  (temp file + rename)
- RM-0115 canonical asset paths, traversal/absolute rejection
- RM-0148 migration fixtures (v1/v2/v3 examples + inline RON)
  with round-trip tests; CI golden proof hamming 0

Partially advanced, **not** counted: RM-0111 validation command
(structural/referential/semantic errors shipped; stable error
codes not yet), RM-0124 nested sequences (one-level container
only), RM-0107 unknown-field preservation (not implemented),
RM-0138 provenance manifest (render manifests predate Wave 2;
no model/tool/policy provenance yet).

Limits: transition overlap must be shorter than both
neighbouring scenes; same character id across scenes must use
the same asset; editor demo is single-scene v4 (multi-scene
editing proven via bridge/session/MCP tests + CI screenshot of
the scene UI); real-GPU Vega 7 and real-display verdicts remain
the user's.

## Wave 3 — items closed (4, honest partials not counted)

Evidence: `crates/rm-render/src/advanced.rs`,
`projects/examples/render-quality-showcase`, `docs/RENDERING.md`,
CI showcase/codec/chapter steps.

- RM-0201 versioned material schema shared by renderer/editor/session/import
- RM-0212 directional + point + spot + ambient/hemisphere lighting model
- RM-0224 bloom threshold/intensity/radius, multi-pass blur
- RM-0250 visual-quality invariants documented; unsupported combos typed errors

Implemented but **not counted** (item text not fully met):
RM-0202 PBR (no normal-map input), RM-0211 alpha modes (no
premultiplied), RM-0214 shadow mapping (no cascades; directional
only), RM-0221 tone mapping (no white-point), RM-0222 grading
(no temperature/tint), RM-0227 vignette only of its four effects,
RM-0230 fixed-order effect stack, RM-0249 showcase frame-stats
equality but no committed golden set for the new effects,
RM-0416 loudnorm (peak normalization is the mix limiter, not a
separate labeled operation). Also shipped without a roadmap ID
claim: render profiles, frame-parallel rendering, persistent GPU
resources, HEVC/AV1 codec choice, chapter metadata.

Limits: no IBL/normal maps/clearcoat/transmission; point/spot
shadows deferred; transparency sorts per-object; preview profile
resolution scale applies in the advanced path; real-GPU Vega 7
and real-display verdicts remain the user's.


## Wave 4 — items closed (13, honest partials not counted)

Evidence: `editor/src/store.ts`, `commands.ts`, `curves.ts`,
`preview.ts`, `panels.tsx`, `i18n.ts`; rm-core Marker/Region;
bridge asset/autosave/recovery/recent API; `docs/EDITOR.md`;
CI editor screenshot artifact inspected.

- RM-0552 every editor mutation an undoable typed command with
  human-readable summaries (store dispatch + activity log)
- RM-0553 command palette (fuzzy, Ctrl/Cmd+K) for scene/render/
  asset/navigation actions
- RM-0565 curve editor on the same animation model as CLI/MCP
  (`setTrackKeys` edit, easing incl. Bezier handles)
- RM-0570 visible autosave/recovery/save-state indicators
- RM-0580 command history / read-only activity log
- RM-0600 command model documented in docs/EDITOR.md
- RM-0607 deterministic playback: play/pause/step/loop/in-out
- RM-0609 dropped-frame + measured-fps indicators
- RM-0612 safe-area/framing overlays, independently toggleable
- RM-0621 preview cancellation/supersession (stale responses
  dropped, request coalescing)
- RM-0622 frame stepping with exact timecode/frame display
- RM-0623 loop-region audition (regions + loop playback)
- RM-0640 stale-preview indicator instead of silent old frames

Implemented but **not counted**: RM-0551 (store shares the Edit
contract, not a live rm-session transport in the UI), RM-0555/
0556 selection consistency/multi-select, RM-0561 asset browser
(no thumbnails/tags/favorites), RM-0562 import staging, RM-0563
OS drag/drop (Tauri path-dependent), RM-0564 timeline (no
multi-select), RM-0568 dashboard (recent+recovery, no templates),
RM-0571 recovery side-by-side, RM-0572/0575 accessibility/RTL,
RM-0576 error panel (no stable codes yet), RM-0594 test IDs,
RM-0619 preview cache (frame+profile+revision keys, no digest),
RM-0624 playhead sync (no audio waveform). Also shipped without
a roadmap claim: markers become export chapters, save-as copies
assets, lights/fog/post inspector, EN/BN toggle.

Limits: rendered-frame preview, not an embedded GPU viewport;
preview latency, real-display interaction and real-GPU verdicts
remain the user's on their PC.

## Wave 5 — items closed (15, honest partials not counted)

Evidence: `crates/rm-collab`, `crates/rm-distributed/src/queue.rs`,
`templates/`, `plugins/subtitle-lint`, editor comments/diff/
templates/plugins panels, CI wave5-collaboration-proof artifact
(two-reviewer review report, diff, plugin log, queue proof).

- RM-0903 comment threads: replies, resolution, @mentions, assignment
- RM-0904 review mode locks creative controls, allows navigation/comments
- RM-0906 requested-change approval state (not inferred from silence)
- RM-0912 semantic entity diff (UID-first, field-level changes)
- RM-0937 agent tools for comments + approval via session/MCP
- RM-0066 `rustmotion template list` / `instantiate`
- RM-0952 plugin manifest (id, version, api_version, capabilities, entry)
- RM-0954 plugin isolation boundary: subprocess + capability gate +
  timeout/kill, documented honestly (not an OS sandbox)
- RM-0955 local plugin registry (discover, enable/disable persisted)
- RM-0654 lease-based chunk assignment (atomic claim, expiry)
- RM-0655 idempotent chunk commits keyed by manifest digest
- RM-0656 bounded retries with backoff + attempt ceiling
- RM-0657 worker heartbeats, lease renewal, stale-worker reassignment
- RM-0690 local multi-process worker mode (file queue, no cloud needed)
- RM-0700 exactly-once commit vs at-least-once execution documented

Partially advanced, **not** counted: RM-0901 (no asset-record
anchor), RM-0902 (no camera/region annotation), RM-0905 (approvals
per scope, not bound to export artifacts), RM-0913 (diff list +
frame-block diff, no timeline highlighting), RM-0944 (diff tests
only), RM-0117 (3 of 5 template kinds), RM-0951 (no asset adapters
or render hooks), RM-0953 (enable/disable only), RM-0653 (no
capacity/health model), RM-0659 (digest + assemble verification,
no per-chunk dimension check at commit), RM-0687 (queue CLI only,
no editor/MCP queue tools).

Limits: sidecar comments are last-writer-wins (no concurrent-edit
merge); plugins are subprocess+capability gate, not OS-sandboxed;
worker queue is file-based/local-first (no network transport);
lease expiry is clock-based; real-GPU Vega 7 and real-display
editor verdicts remain the user's.

## Wave 6 — items closed (20, honest partials not counted)

Evidence: `crates/rm-mcp/src/http.rs` + `tests/http_conformance.rs`,
`crates/rm-session/src/journal.rs` + `error_codes.rs`,
`tests/fixtures/format-v{1,2,3,4}`, `scripts/sbom.py`,
`scripts/dashboard.py`, release workflow attestation steps,
CI wave6-trust-proof artifact.

- RM-0047 session journal + crash-recovery replay (opt-in, allowlisted)
- RM-0111 stable validation/error codes (26-code registry, docs-synced test)
- RM-0576 editor-facing stable error codes (same registry)
- RM-0751 error taxonomy with retryability metadata
- RM-0761 soak test (200 cycles CI, RSS reported, 0 errors)
- RM-0762 crash-recovery tests (journal replay, corrupt-line handling)
- RM-0763 migration tests for every published schema v1-v4
- RM-0765 curated fixture library with usage notes
- RM-0778 compatibility matrix (docs/COMPATIBILITY.md)
- RM-0783 dependency pinning + reproducible lockfile policy
- RM-0800 tested-in-CI vs real-hardware vs unverified documented
- RM-0810 authenticated scoped MCP access (bearer, fail-closed)
- RM-0811 loopback default, explicit --allow-remote opt-in
- RM-0812 Origin/DNS-rebinding guard on HTTP transport
- RM-0815 session revocation (DELETE /mcp) + idle reap
- RM-0818 SBOM for every release (CycloneDX, 629 components in CI)
- RM-0820 build provenance attestation + reproducible-release checks
  (CI double-build bit-identical; deterministic tarball hard-asserted)
- RM-0832 rate + request-size limits on HTTP MCP
- RM-0958 extension API versioning policy (plugin api_version, deprecation)
- RM-0981 semver for app/format/plugin/MCP with compatibility notes

Partially advanced, **not** counted: RM-0039 editor loopback bridge
(HTTP transport exists; editor UI not wired to it), RM-0759 property
tests (parse+edit; curves/hashing not yet), RM-0760 fuzz (seeded
mutation corpus, no cargo-fuzz targets), RM-0817 signed artifacts
(attestation wired in release workflow; first tagged release is the
proof — v0.2.0 prepared in CHANGELOG, not tagged), RM-0816 audit
(pre-existing; journal is separate), RM-0799 scorecard (dashboard
trend only).

Limits: HTTP is plain (TLS via reverse proxy), no SSE push/OAuth;
journal append-after-success (not WAL), single-writer, contains
project content; SBOM is lockfile-level; attestation unproven until
a tag release runs; real-GPU Vega 7 + real-display verdicts remain
the user's. Plan 1 phases complete.

## Wave 7 — items closed (15)

Plan 2 workstream 02 (RMScript language core), evidence:
`crates/rm-script`, `examples/scripts/fox-story.rms`,
`docs/RMSCRIPT.md`, session `script_run`, MCP tool, editor
Script panel, CI RMScript example step.

- RM-1051 RMScript specification (docs/RMSCRIPT.md: syntax,
  semantics, determinism, compatibility)
- RM-1052 Unicode-aware lexer, precise spans, stable token kinds
- RM-1054 editor-inspectable AST, stable node IDs + source ranges
- RM-1055 doc comments + spans preserved to function values
- RM-1056 comment/identifier/keyword rules readable for Bangla
  (Bangla identifiers + strings tested)
- RM-1059 multiline strings, escapes, interpolation, formatting
- RM-1060 nullable/optional values (`null`, `?.`, `??`)
- RM-1069 closures with deterministic capture-by-value
- RM-1075 structured error values (kind/span/snippet/suggestion)
- RM-1077 optional chaining + required-value diagnostics
- RM-1079 blocks, conditionals, loops, early returns, scoping
- RM-1085 seeded random with stream separation + reproducibility
  tests (`random(seed, index)`, `noise1`)
- RM-1086 math library: interpolation, easing, noise, geometry,
  angle wrapping helpers
- RM-1095 material/light/camera APIs with capability-aware
  validation (host write capability gates applying edits)
- RM-1100 formatter, linter, and language tests (`script
  fmt/lint/check`, 14 rm-script tests)

Partially advanced, **not** counted: RM-1053 parser recovery
(span diagnostics + suggestions, no error recovery), RM-1057
literals (duration/angle literal; vec3/quat/color constructors),
RM-1058 unit types (duration/angle; no frame/length types),
RM-1061 vectors (no matrices), RM-1062 quaternions (slerp, no
coordinate metadata), RM-1063 color (alpha, no color-space tag),
RM-1064 records (no component definitions), RM-1065 collections
(list/record, no sets), RM-1068 functions (untyped params),
RM-1078 mutability (let/assign only), RM-1087 formatting (no
locale), RM-1088 collection utilities (map/filter/fold/sort; no
group), RM-1089 JSON (no schema validation), RM-1092 transform
APIs (no parent/world-space), RM-1093 animation APIs (clips +
keyframes; no state machines).

Limits: tree-walking interpreter (no bytecode VM yet — Wave 8),
call depth 64 for stack safety, queries see pre-run project
state, editor demo mode cannot execute scripts (desktop only),
title text layer in the example clips at the left edge (layer
position defaults), real-GPU Vega 7 + real-display verdicts
remain the user's.


## Wave 8 — items closed (18)

Plan 2 workstream 03 (RMScript runtime, debugger & tooling),
evidence: `crates/rm-script/src/{vm,debug,repl,analysis,package}.rs`,
session `script_*` commands, MCP tools, CLI `script
debug/profile/repl/lsp/package/test/doc`, `examples/packages`,
`examples/registry`, CI Wave 8 proof step + artifact.

- RM-1101 AST compiled to bytecode chunks with source-span map
  (`script compile` disassembly)
- RM-1102 deterministic VM, bounded operand stack / estimated
  heap / instruction budgets; differential corpus + generated
  programs + fox-story edits identical to interpreter
- RM-1106 sandbox by default: no filesystem/network/process/env
  builtins exist
- RM-1107 explicit read/write/export/query capability grants,
  header directives can only narrow host grants
- RM-1108 per-script instruction, memory, stack, wall-clock
  limits via header/session/MCP/CLI, usage in audit + results
- RM-1111 debugger breakpoints by line + queryable session state
  (session/MCP/CLI, scripted CI proof)
- RM-1112 step in/over/out, continue, pause-at-start
- RM-1114 call stacks with spans and module identity
- RM-1118 package manifests, semver, lockfile, SHA-256 checksums
- RM-1119 dependency resolution rejecting cycles and
  incompatible engine versions
- RM-1120 local directory registry (offline)
- RM-1122 stdio LSP: diagnostics, completion, hover,
  definition, references, document symbols (scripted CI proof)
- RM-1132 language 1.0 / stdlib 1.0 / bytecode v1 versioned
  independently, compatibility rules documented
- RM-1141 no wall-clock/random ambient access; seeded
  random/noise only
- RM-1145 script packaging with dependency manifests, hashes,
  capability declarations; capability-union checked at import
- RM-1146 CLI check/format/test/run/profile/package (+debug,
  repl, lsp, doc)
- RM-1147 CI script checks, deterministic fixtures, capability
  denial proof
- RM-1148 agent-facing diagnostics/compile/execution/profile
  tools over session + MCP

Partially advanced, **not** counted: RM-1105 memory accounting
(estimated cumulative allocation, no GC), RM-1113 watch
(general expressions; no transform/channel/rig value views),
RM-1115 profiler (functions/lines/builtins; no renderer
calls), RM-1117 REPL (capability-scoped, but CLI REPL runs
against NullHost, not an open project session), RM-1121 doc
generator (builtin docs + symbols; no typed-API extraction),
RM-1124 diagnostics (stable codes/spans/suggestions; related
notes/fixes thin), RM-1125 formatter (exists; comment
preservation not specifically proven), RM-1128 test harness
(assert files; no scene fixtures/clocks), RM-1131 fuzzing
(seeded mutation for parser/compiler/VM/interpreter; no
serialization/capability-boundary fuzz), RM-1142 error traces
(spans/functions; not scene entity/frame/command), RM-1144
source spans (bytecode span map; no generated-script maps),
RM-1150 cookbook (scene/animation/production; no rigging
example yet).

Limits: interpreter retained as semantic reference
(`--engine interpreter`); heap accounting is an estimate, not
live-heap measurement; package registry is local-directory
only (no network/signing/publishing); debug-apply is one atomic
batch but not journal-replayable as a debug session; LSP
position conversion is best-effort UTF-16/scalar; no hot
reload, scheduler/tasks, WASM, type checker, or editor
debugger UI yet; real-GPU Vega 7 + real-display verdicts
remain the user's.

## Wave 9 — items closed (29)

Plan 2 workstream 04 (3D scene graph & world model), evidence:
`crates/rm-core/src/world.rs`, rm-core project integration,
`crates/rm-render` node draw planning/rendering,
`crates/rm-editor-bridge/src/world.rs`,
`crates/rm-session/src/world.rs`, `crates/rm-mcp`,
`crates/rm-script` node builtins/queries, `crates/rm-collab`
semantic diff, editor hierarchy/inspector/demo data,
`projects/examples/scene-graph-showcase`, `docs/WORLD_MODEL.md`,
CI Wave 9 showcase/world-query/pick/render/export step and
`wave9-scene-graph-proof` artifact. Gate: CI run 49039251784
on `6bcb898`, both jobs green, 242 Rust tests + 114 vitest.
These 29 items bring the ledger to 164 / 10,000.

- RM-1152 explicit node kinds: group, mesh, camera, light, rig,
  character, particle, audio, overlay, plus text, sprite,
  curve, environment, terrain, physics, scene-ref, and
  prefab-instance kinds
- RM-1153 stable node UIDs and deterministic sibling ordering
  `(order, name, uid)`; parent names normalize to UIDs on save
- RM-1154 parent-child transforms, cycle/orphan/depth validation,
  deterministic DFS evaluation with explicit stack
- RM-1155 local, parent-relative, world, and camera-view
  transform conversion helpers
- RM-1156 column-major Mat4 compose/decompose/inverse with
  tolerance-aware shear/singularity rejection and pivot support
- RM-1157 group nodes with pivot, transform, visibility, flags,
  tags, metadata, and render-layer controls
- RM-1158 scene layers as queryable strings with render-layer
  filtering (`active_layers`) and editor/query organization
- RM-1159 tags and string metadata on every node, queryable by
  session/MCP/RMScript/CLI/editor filter
- RM-1160 typed component model: renderable, animatable,
  physics, audio, and script components; unknown kinds rejected,
  duplicates validated
- RM-1161 prefab definitions/instances with transform,
  visibility, render-enabled, color, and tag overrides;
  declared dependencies, nested instances, cycle detection
- RM-1163 independent visible/selectable/locked/render-enabled
  flags with inherited effective state during evaluation
- RM-1164 node selection scoped to session/editor state, not
  persisted as project truth
- RM-1166 uniform-grid spatial index for AABB, radius/proximity,
  and ray-candidate queries, tested against brute force
- RM-1167 bounds picking with stable evaluated/source/template
  UIDs, distance, point, normal, kind, and sorted hits
- RM-1168 camera entities with fov/projection, near/far clipping,
  exposure, active flag, look-at, and shot metadata; active
  camera drives the base render camera
- RM-1169 directional, point, spot, area, and ambient light
  nodes merged into effective renderer lights (area approximated
  as point, stated in docs)
- RM-1183 deterministic world serialization: canonical node
  order, stable references, prefabs sorted by id, empty world
  fields omitted for legacy RON compatibility
- RM-1184 validation for duplicate UIDs/names, broken parent/
  prefab/scene/asset references, cycles, invalid transforms and
  payload ranges, orphan nodes, and stable `world_*` error codes
- RM-1185 semantic diffs for node/prefab added, removed,
  changed, and reparented entities, including component/material
  field changes
- RM-1186 every world mutation is a typed editor-bridge edit,
  undoable/audited/journaled through the session command layer
- RM-1190 unit tests for transform math, hierarchy order,
  validation codes, prefab expansion/overrides, flags/layers/
  tags/bounds/picking/spatial index, camera/debug/snapshot,
  curve/particle determinism, bridge/session/script/collab/
  renderer/editor mirrors
- RM-1192 stress fixture: 64-deep chain plus 50 roots × 99 mesh
  children, deterministic snapshot hash, timing printed
- RM-1194 deterministic scene snapshots with SHA-256 hash for
  review/regression comparison
- RM-1195 agent tools to create, move, group, tag, hide, lock,
  delete, duplicate, reparent, and otherwise mutate nodes safely
  through session/MCP, plus RMScript node builtins
- RM-1196 prefab diagnostics: unused definitions, undeclared
  nested/asset dependencies, instance summary, and validation
  diagnostics for unknown/duplicate override targets
- RM-1197 scene-reference transform/time-offset override rules
  documented, validated, and queryable without flattening the
  referenced scene
- RM-1198 world-model docs with coordinate conventions,
  transform order, node/component/prefab semantics, invariants,
  migration, and honest limits (`docs/WORLD_MODEL.md`)
- RM-1199 scene-schema migration support: additive v4 world
  fields, single-scene migration moves nodes/active layers into
  the wrapped scene, prefabs stay global, downgrade refuses to
  drop world data
- RM-1200 world-mutation invariants defined in docs and tested:
  identity, parent resolution, acyclicity, finite transforms,
  payload ranges, reference integrity, deterministic save,
  validation-before-commit, rejected edits leave state untouched

Partially advanced, **not** counted: RM-1151 (scenes/sequences
and camera shot metadata exist; shots and reusable production
documents are not first-class), RM-1162 (scene-reference nodes
validate/query but the referenced scene is not rendered or
composited through the node), RM-1165 (local/world bounds and
recompute-on-evaluation invalidation ship; deformation-aware
bounds do not), RM-1170 (mesh geometry/material/shadow flags
render; skin/morph are validated data, not deformation),
RM-1171 (curve length/sample helpers; no camera-rail playback),
RM-1172 (text node data/bounds; no 2D/3D text layout/render),
RM-1173 (sprite/billboard data/bounds; no textured billboard
render), RM-1174 (audio node spatial data; no mix/dialogue-marker
runtime), RM-1175 (rig link data; no skeleton/skinned-mesh/
animation/IK solver), RM-1176 (particle seed/count/bounds and
deterministic positions; no particle render pass), RM-1177
(physics bodies/colliders validated; no joints or simulation),
RM-1178 (environment sky/fog/wind data; no IBL or render effect),
RM-1179 (terrain footprint plane renders; no heightfield or foot
contact), RM-1180 (no scene streaming/activation ranges),
RM-1181 (no scene inheritance), RM-1182 (legacy + node + prefab
composition renders; overlay/effect node rendering incomplete),
RM-1187 (agent queries by ID/tag/kind/name/layer/parent/subtree/
proximity/bounds ship; material/rig-specific filters do not),
RM-1188 (node/draw/triangle estimates ship; bones/memory do
not), RM-1189 (debug bounds/origins/lights/camera data ship;
bones/colliders do not), RM-1191 (showcase renders in CI; no
committed golden statistics for the new scene yet), RM-1193
(evaluation counters ship; dedicated world-query counters do
not).

Limits: bounds picking only, not mesh-triangle picking; camera
exposure is stored/validated but does not drive grading; area
lights are approximated as point lights and renderer point/spot
caps apply; text/sprite/particle/audio/rig/physics/environment/
overlay/curve nodes are mainly data/query/bounds surfaces;
editor reparenting uses a parent selector, not drag-reparent,
and prefab instances are not expanded in the editor tree;
real-GPU Vega 7 and real-display editor verdicts remain the
user's. CI proof is lavapipe/headless Chrome unless the recorded
gate says otherwise.

## Wave 10 — items closed (35)

Plan 2 workstream 05 (renderer, WebGPU & Three.js parity),
evidence: `crates/rm-core/src/render_graph.rs`,
`crates/rm-render` (advanced/parity), `crates/rm-web`,
`crates/rm-cli/src/wave10.rs`, session/MCP renderer tools,
RMScript instanced/look/camera builtins,
`examples/scripts/product-scene.rms`,
`examples/three/product-scene.json`, `docs/RENDERING.md`,
CI Wave 10 renderer proof step + `wave10-renderer-proof`
artifact + wasm job. Gate: CI run 49049591090 on `d6c2990`,
all three jobs green (build/test/render, editor, wasm),
268 Rust tests + 114 vitest. These 35 items bring the ledger
to 199 / 10,000.

- RM-1201 explicit render graph: shadow/opaque/alpha-tested/
  transparent/post/composite/readback passes with inputs,
  outputs, dependencies, transient lifetimes, aliasing plan
- RM-1202 adapter enumeration, scoring, explicit selection
  (flags/env), typed no-match error
- RM-1205 device-loss detection, typed error, restart
  recovery; CI simulated-loss drill hash-identical
- RM-1206 bounded per-frame encoding (draw bound enforced)
  and deterministic pass/submission order
- RM-1208 texture upload with mip chains, sampler settings,
  format/size validation
- RM-1210 pipeline variant cache keyed by samples/transparency/
  sidedness/premultiplication
- RM-1213 MSAA options with named fallbacks (8→4, 2→4 on HDR)
- RM-1214 HDR target, tone mapping at composite boundary
- RM-1215 explicit sRGB/linear conversion, documented + tested
- RM-1216 depth test/write rules and transparent ordering
- RM-1218 frustum/distance/layer/visibility culling with
  per-reason diagnostics (CI fixture culls offscreen item)
- RM-1219 stable sorting opaque/alpha-tested/transparent/overlay
- RM-1220 instanced mesh node, per-instance transform+color,
  one draw (bench: 2001 instances, 6 draw calls)
- RM-1221 LOD thresholds with hysteresis
- RM-1223 directional shadow cascades 1–4 (atlas)
- RM-1224 transparency modes, premultiplied alpha, sorting
  diagnostics
- RM-1226 frame readback/PNG through the final renderer
- RM-1228 limit-aware fallbacks (resolution/MSAA/shadow) with
  named diagnostics notes
- RM-1229 capability report via CLI + session/MCP
- RM-1230 headless rendering (CI llvmpipe)
- RM-1233 Three.js parity fixture suite with stills,
  frame-stats, hashes in CI
- RM-1234 migration bridge for documented Three.js JSON subset,
  typed `three_unsupported` errors outside it
- RM-1235 bounds/ray picking parity (Wave 9 + ray-from-NDC)
- RM-1236 animation/skinning parity (Fox Survey still)
- RM-1238 material/texture parity fixtures + color tests
- RM-1239 perspective + orthographic camera parity
- RM-1240 light/shadow parity fixture + documented differences
- RM-1241 bench suite in CI artifact (llvmpipe labeled, RSS
  measured)
- RM-1242 deterministic frame hashes, repeat + parallel=
  sequential proven in CI
- RM-1245 graph visualization text/JSON + pass diagnostics
- RM-1246 regression tests for culling/sorting/shadows/
  transparency/readback
- RM-1247 renderer docs (`docs/RENDERING.md`)
- RM-1248 native/WebGPU/WebGL2 compatibility matrix
- RM-1249 product-scene RMScript demo rendered + inspected
- RM-1250 renderer contract rejecting unsupported combinations
  with typed errors

Partially advanced, **not** counted: RM-1203 (rm-web compiles/
links for wasm32 with wgpu WebGPU in CI; no browser runtime
render proven), RM-1204 (WebGL2 tier specified + contract-
enforced; no GL renderer), RM-1207 (vertex/index/uniform/
instance buffer pool; storage/staging not pooled), RM-1209
(render targets/depth/resize; no stencil attachment),
RM-1211/RM-1212 (bind-group validation and uniform packing
helpers tested; not wired into executor), RM-1217 (stencil
not implemented), RM-1222 (coarse occlusion helper/diagnostics;
not a final-frame gate), RM-1225 (post graph nodes; DOF is
blur-mix and motion blur directional smear approximations),
RM-1227 (frame pacing helper; web presentation unproven),
RM-1231/RM-1232 (canvas/worker descriptors + protocol tested;
no browser presentation), RM-1237 (static glTF morph blending;
animated morph weights unsupported), RM-1243 (shader diagnostic
extraction with pass context; not wired to wgpu compilation
info), RM-1244 (hot-reload decision helper; no live reload).

Limits: CI rendering is llvmpipe software Vulkan; real-GPU
Vega 7 verdict remains the user's. Metallic hero reads pale
without IBL/environment (Wave 11). Bench instanced-500 and
instanced-2000 hashes match because extra instances fall
outside the framed view; instance counts and draw calls are
reported separately. Graph scene classes execute in one GPU
scene pass in graph order (documented, not one pass per node).


## Wave 11 — items closed (38)

Workstream 06 (materials, lighting & post-processing,
RM-1251..1300), evidence: `crates/rm-core/src/materials.rs`
(schema/validation/presets/graph/post math + unit tests),
advanced MRT renderer in `crates/rm-render/src/advanced.rs`,
session/MCP/RMScript/CLI/editor surfaces, CI Wave 11 material
studio proof step + `wave11-material-studio-proof` artifact
(stills, MP4 + ffprobe, 7 pass outputs, thumbnails, metrics),
showcase `projects/examples/material-studio`. Cumulative
237 / 10,000.

- RM-1251 versioned material schema v2 shared by native,
  wasm-compiled core, editor, session/MCP, RMScript, CLI;
  additive serde defaults keep v1-v4 projects unchanged
- RM-1252 validated metallic-roughness PBR (typed range and
  combination errors, no silent clamping)
- RM-1253 material instances with parameter overrides over
  named materials or `preset:<name>`
- RM-1254 texture assets with sampler, UV tiling/offset/
  rotation/channel metadata
- RM-1255 wrap/filter/mip/anisotropy/comparison sampler
  controls applied in GPU sampler creation
- RM-1256 texture color-space and alpha-semantics validation
  before rendering
- RM-1257 UV channel selection with typed `missing_uv_channel`
  diagnostics
- RM-1258 normal mapping with derivative tangent fallback
- RM-1259 ambient-occlusion texture support plus SSAO
  screen-space fallback
- RM-1260 clearcoat (product/automotive/stylized)
- RM-1261 sheen for fabric/soft surfaces
- RM-1264 subsurface/translucency approximation (wrap +
  back-scatter) for skin/wax
- RM-1265 iridescence thin-film tint, deterministic
- RM-1266 opaque/cutout/blend/premultiplied alpha modes with
  documented sorting/depth-write rules
- RM-1267 double-sided rendering with normal flip
- RM-1271 physically meaningful light units (legacy/physical
  lux/candela/nits with documented scales)
- RM-1273 color temperature Kelvin->RGB, exposure, lighting
  presets
- RM-1274 IBL with equirect map loading, rotation/intensity/
  background controls, prefiltered mips, SH irradiance
- RM-1275 spherical-harmonics irradiance and baked light
  probes (first-probe SH fallback)
- RM-1276 cascaded shadow maps with bias, PCF filtering,
  map-size/quality controls
- RM-1279 light mixer: labels, groups, solo, mute, shadow
  toggles across session/MCP/editor
- RM-1280 exposure with deterministic auto-exposure metering
  and lock states
- RM-1281 tone mapping with white-point and highlight-rolloff
  controls (legacy curves preserved at white point 0)
- RM-1282 grading: lift/gamma/gain/temperature/tint/
  saturation/contrast
- RM-1283 .cube LUT import with strict validation and
  compositor-order application
- RM-1284 bloom threshold/intensity/radius with quality tiers
  (Medium = Wave 3 chain)
- RM-1287 SSAO with sample budget and fallback behavior
- RM-1288 SSR approximation with documented environment/black
  fallback
- RM-1289 vignette, seeded grain, chromatic aberration, lens
  distortion
- RM-1290 compositor effect stack with stable ordering,
  enable/bypass, duplicate rejection
- RM-1291 pass outputs: beauty/depth/normals/alpha/shadow
  mask/object ID/velocity (CI artifact)
- RM-1292 A/B frame comparison (mean/max diff, changed
  pixels, PSNR, threshold)
- RM-1293 material thumbnails through the real engine
- RM-1294 environment presets: studio/daylight/night/product/
  stylized (procedural, labeled)
- RM-1295 debug views: normals/UV/material channels/lights/
  shadow mask/depth/alpha/object ID/velocity/environment
- RM-1297 performance metrics: shader variants, overdraw
  estimate, shadow draw calls, triangles
- RM-1298 agent tools to inspect/set/validate materials,
  lights, post (session + MCP + RMScript + CLI)
- RM-1300 visual invariants documented in `docs/RENDERING.md`;
  unsupported combinations rejected with typed errors

Partially advanced, **not** counted: RM-1262 (anisotropy is
highlight narrowing, not full anisotropic GGX), RM-1263
(transmission refracts the environment + alpha; no scene-color
transmission pass), RM-1268 (graph IR/WGSL generation + CPU
constant evaluation; texture/Fresnel WGSL not injected into
the scene shader), RM-1269 (shader validation is lexical/
structural; full type checking remains wgpu/naga), RM-1270
(variant cache key/metrics tested; renderer pipelines keyed
by state tuple, not yet the cache type), RM-1272 (area lights
are closest-point approximation, not LTC; point/spot/area
shadow maps rejected typed, only directional cascades render
shadows), RM-1277 (contact grounding via PCSS-lite + SSAO; no
dedicated contact pass), RM-1278 (soft PCSS filtering; no
per-light performance budgets), RM-1285 (depth DOF + focus
pull; bokeh blades modeled/validated, Gaussian kernel not
polygonal), RM-1286 (velocity motion blur from previous-frame
transforms; no deformation vectors), RM-1296 (existing golden
stats unchanged + Wave 11 CI stat assertions; no dedicated
material golden fixture file), RM-1299 (preset library across
CLI/session/editor/showcase; not in project templates).

Limits: CI rendering is llvmpipe software Vulkan; real-GPU
Vega 7 and real-display verdicts remain the user's. IBL
prefilter is a deterministic CPU box-filter mip chain, not
GGX importance sampling. Environment maps are PNG equirect
(no Radiance .hdr). Pass outputs are debug-view re-renders,
not single MRT readback. Visual inspection flaws: dotted
artifact on the gold sphere, emissive grid cube near-black,
ceramic sphere occluded by the cube, glass thumbnail pale,
double-sided glass shows a back-face ghost sphere. Editor
preset table is a TypeScript mirror; Rust is authoritative.
RMScript `set_environment`/`set_post` are whole-look edits
(same semantics as `set_look`). Vignette lives in the lens
stage; bypassing Lens removes it.

## Wave 12 — items closed (31)

Workstream 07 (animation, curves, timeline & state machines,
RM-1301..1350), evidence: `crates/rm-animation/src/unified.rs`
(model + evaluation + unit tests), `crates/rm-core/src/animation.rs`
(property-path application, pose plans, ducking, timeline ops,
diff/export), `crates/rm-character` pose-plan blending,
session/MCP/RMScript/CLI/editor surfaces, CI Wave 12 animation
showcase proof step + `wave12-animation-showcase-proof`
artifact (stills, MP4 + ffprobe, evaluate/events/pose-hash/
bake/export/glTF-import JSON), showcase
`projects/examples/animation-showcase`, `docs/ANIMATION.md`.
Cumulative 268 / 10,000.

- RM-1301 unified animation model for scenes, nodes, objects,
  characters, materials, lights, camera, look, background,
  effects (additive `animation` field, empty skipped in RON)
- RM-1302 scalar/vec3/quaternion/color/bool/discrete tracks
- RM-1303 keyframes with stable IDs, times, interpolation,
  tangent metadata (handles + handle times)
- RM-1306 curve editor model: multi-track selection,
  normalization, zoom-independent transforms (editor
  `animation.ts`, unit-tested)
- RM-1307 easing presets (17) + curve assets
- RM-1308 layers replace/add/multiply/mask, weight/mute/solo
- RM-1309 additive layers + additive joint overlays
  (breathing/secondary/procedural overlays)
- RM-1310 named clips with ranges, loop modes, events, owner
- RM-1311 1D blend trees, weights sum to 1, deterministic
- RM-1312 state machines with conditions + inspectable
  runtime state (pose plan, segments, evaluate queries)
- RM-1313 transition interruption rules, blend duration,
  state-change events
- RM-1314 cue events (authored, clip, strip-placed,
  state-change) with range queries
- RM-1316 root-motion extraction/application controls
  (extract, XZ/Y/rotation) in renderer
- RM-1317 constraints parent/position/rotation/scale/aim/
  look-at applied after tracks
- RM-1318 drivers: speed, distance, audio level, parameter,
  script value with scale/offset/clamp
- RM-1319 procedural noise/wiggle/spring/damped, seeded and
  frame-exact
- RM-1322 shot ranges + camera assignment inside sequences
- RM-1324 strip time-remapping (ramps, reverse playback)
- RM-1326 sampling with explicit rate + tolerance
- RM-1328 glTF clip import to unified tracks (CLI
  `anim import-gltf`, CI-proven on Fox Walk)
- RM-1329 animation JSON export/import with metadata + diff
- RM-1332 subtitle/dialogue timing sync (showcase Bangla
  dialogue + karaoke words over state-machine motion)
- RM-1337 timeline zoom, fit-range, playhead-follow (editor)
- RM-1341 agent queries: tracks/clips/evaluated values/state/
  events/pose hashes at a frame (session/MCP/CLI/RMScript)
- RM-1342 agent commands: track/clip/strip/state-machine/
  parameter/event CRUD + timeline ops via typed edits
- RM-1343 semantic animation diff (layers/clips/machines/
  parameters/events)
- RM-1344 tests for interpolation, tangents, infinity,
  blending, looping, retiming, state machines, export
- RM-1346 dense-keyframe performance smoke (10,000 keys)
- RM-1347 event debugging + animation diagnostics with stable
  codes (`anim events/validate`, session state)
- RM-1348 `docs/ANIMATION.md` semantics + evaluation order
- RM-1350 `ANIMATION_INVARIANTS` + structural validation

Partially advanced, **not** counted: RM-1304 (stepped/linear/
cubic/bezier native + editor mirror + wasm compile; browser
runtime playback not proven), RM-1305 (bezier handles +
broken/aligned/auto/flat in model/eval/editor math; panel
dragging not wired to edits), RM-1315 (markers/regions exist;
loop points/named anchors not modeled), RM-1320 (camera/
effects/script-cue tracks + existing audio/subtitle timeline;
no unified video track), RM-1321 (nested sequences modeled
with local-frame mapping; not render-wired), RM-1323 (shot
transition kinds modeled/reported; compositor transition
rendering not implemented), RM-1325 (retiming + ripple/roll/
slip; slip has no source-window offset, audio sync not
proven), RM-1327 (bake + comparison diff; reversible source
link not stored), RM-1330 (loop value/velocity/quaternion
report; audio continuity not checked), RM-1331 (frame-accurate
cues + ducking; sample-accurate sync not claimed), RM-1333
(RMScript animation builtins/queries; event callbacks/hooks
not implemented), RM-1334 (editor mirror + native frame-exact;
web runtime determinism compile-only), RM-1335 (no selective
scrub invalidation), RM-1336 (active shot + playhead in
Animation panel; selection sync partial), RM-1338 (snapping
helpers tested; no timeline snap indicator), RM-1339
(multi-select/batch edit pure functions tested; not wired),
RM-1340 (no animation thumbnails/pose previews), RM-1345
(pose-hash tests + CI determinism; no golden fixture file),
RM-1349 (showcase is 12s, not the 30s acceptance scene).

Limits: CI rendering is llvmpipe software Vulkan; real-GPU
Vega 7 and real-display verdicts remain the user's. Editor
Animation panel is read-mostly (visibility toggles work;
key/tangent dragging not wired). State-machine simulation is
O(frame) per evaluation — deterministic but not cached.
Node-sourced drivers/constraints read authored node transform
+ unified values (full node evaluation would recurse).
Visual inspection: Survey standing pose, Walk/Run gait,
transition frames continuous with no pops, additive head-look
present, lantern cycle glow + beacon strip pulse visible,
sign follows fox via look-at constraint, Bangla conjuncts
(স্কুলে/বিশ্বাস) correct; frame 330 is darkened by the authored
fade-out. Golden statistics unchanged.

## Wave 13 — items closed (44)

Workstream 08 (rigging engine & skinning, RM-1351..1400),
evidence: `crates/rm-core/src/rig.rs` (model, solvers,
templates, health/diff/export + unit tests),
`crates/rm-character/src/rigging.rs` (glTF->rig, evaluation,
skinning options), renderer socket/weight-view integration,
session/MCP/RMScript/CLI/editor surfaces, CI Wave 13 rig
showcase proof step + `wave13-rig-showcase-proof` artifact
(stills incl. LBS/DQ/weight-view, MP4 + ffprobe,
inspect/validate/evaluate/pose/retarget/weights/compare-skin
JSON), showcase `projects/examples/rig-showcase`,
`docs/RIGGING.md`, `examples/scripts/rig-fox.rms`.
Cumulative 312 / 10,000.

- RM-1351 versioned rig model (schema v1, additive `rigs`
  field; older projects serialize/render unchanged)
- RM-1352 stable bone IDs, hierarchy validation
  (cycles/orphans/duplicate IDs+names, bounded untrusted input)
- RM-1353 local/parent/world/bind transform spaces
- RM-1354 bind-pose capture/reset/delta
- RM-1355 naming profiles (Mixamo/Blender/Maya/fox `b_*_NN`)
  with role-detection confidence
- RM-1356 humanoid profile (required roles + coverage score)
- RM-1357 optional finger/toe/tail/wing/hair/accessory roles
- RM-1358 deterministic LBS, normalized weights (golden
  statistics unchanged)
- RM-1359 dual-quaternion skinning option (rigid; joint scale
  dropped, documented)
- RM-1360 weight validation (unweighted/excessive/zero/
  negative/non-normalized, broken bind matrices)
- RM-1361 joint limits (axis min/max, stiffness overshoot
  softening) + all six rotation orders, analytic decomposition
- RM-1362 parent/point/orient/aim/scale constraints, explicit
  order, cycle detection
- RM-1363 two-bone IK with pole vectors + stretch limits
- RM-1365 foot planting + ground alignment (uneven rocks in
  showcase, errors 1.22/~0 model units in CI)
- RM-1366 hand IK targets + grip poses (paw reach error ~0)
- RM-1367 retargeting by role, proportion scaling, root-motion
  handling (CI: Walk -> quadruped template, 30 frames)
- RM-1368 rig-builder graph (biped/quadruped/chain templates +
  bone/socket/IK/spring nodes, cycle rejection)
- RM-1370 rig health report (hierarchy/weights/profile/
  diagnostics, score)
- RM-1371 weight visualization (heat ramp in renderer + editor)
  + WeightSet exchange format, prune/normalize tools
- RM-1372 pose libraries (save/apply/blend, timed envelopes,
  SVG thumbnails)
- RM-1373 attachment sockets (lantern follows paw socket;
  position-only drive, documented)
- RM-1374 facial channels (jaw/viseme/expression tracks,
  morph + bone driving, viseme weights)
- RM-1375 corrective blend shapes (pose-driven morph weights;
  fox has no morphs, proven in unit tests not showcase)
- RM-1377 rig LODs (simplify + reparent + weight remap)
- RM-1379 clip validation against rig bones/ranges
- RM-1380 glTF skeleton/weights/morphs/clips import to rig
  (`rig inspect --from-asset`, CI-proven on Fox)
- RM-1381 normalized rig export with documented conventions
- RM-1382 agent query tools (bones/bind/world/health:
  session/MCP/CLI/RMScript)
- RM-1383 agent commands (pose/IK/weight/rig CRUD via typed
  journaled edits)
- RM-1384 debug overlay data (segments/axes/limits/sockets/
  IK targets/constraint lines)
- RM-1385 unit tests (matrices, skinning, constraints,
  retargeting, IK, limits, orders)
- RM-1386 golden rigs (humanoid/quadruped/prop templates)
- RM-1387 performance tests (deformation cost smoke, 100k skins)
- RM-1388 untrusted rig bounds + validation (4,096 bones cap)
- RM-1389 `docs/RIGGING.md` authoring/import/validation/export
- RM-1390 tutorial (docs + `examples/scripts/rig-fox.rms`,
  CI-run dry-run)
- RM-1391 pose-and-retarget acceptance scene (two fox
  proportions, pose transfer, CI retarget report)
- RM-1393 rig diffing (core diff + collab project diff entity)
- RM-1394 rig versioning + migration (schema v0->v1)
- RM-1396 constraint evaluation-order diagnostics
- RM-1397 skinning cache invalidation digests (mesh/bone/weight)
- RM-1398 export verification (round-trip bone/weight totals)
- RM-1399 reusable humanoid template (limits/IK/sockets/facial/
  starter poses)
- RM-1400 `RIG_INVARIANTS` documented + validation-tested

Partially advanced, **not** counted: RM-1364 (FABRIK/CCD
multi-joint proven; full-body is multi-chain + root-shift
approximation, not a global optimizer), RM-1369 (auto-rig is
bounds/landmark heuristic with confidence, not mesh analysis),
RM-1376 (deterministic spring bones for hair/tail/accessory;
no cloth simulation), RM-1378 (ragdoll capsule generation +
recovery envelope; no physics simulation — workstream 10),
RM-1392 (health diagnostics in project validation + CI
preflight step; render path itself does not run rig preflight),
RM-1395 (editor Rig inspector with search/selection; selection
not synced to viewport).

Limits: CI rendering is llvmpipe software Vulkan; real-GPU
Vega 7 and real-display verdicts remain the user's. IK targets
and ground heights are model space. Sockets drive object
position only. Spring-bone history uses the base pose.
Authored rigs may omit rest transforms (asset rest fallback).
Tail FABRIK error stays ~17 model units in the showcase
because spring bones re-aim the tail after IK — visible as
secondary motion, recorded honestly.
Visual inspection: hind feet planted on uneven rocks without
sliding across frames 30-270, small fox walk natural, no
skinning collapse at joints, DQ vs LBS stills near-identical
at this pose (numeric delta in CI), weight view heat-colors
the front leg, Bangla conjuncts (স্কুলে/বিশ্বাস/ক্ষমা) correct
with karaoke highlight, editor Rig tab default with populated
bone tree/roles/limits/weight ramp, no overflow. Flaws:
reaching paw and lantern cube visually merge at the chest,
orb sits at ear height rather than at the paw, main fox body
slopes from Survey pose plus planted hind feet, rocks read
pale under orb light. Golden statistics unchanged.

## Wave 14 — items closed (40)

Workstream 09 (character animation, IK, retargeting &
facial, RM-1401..1450), evidence:
`crates/rm-core/src/acting.rs` (model, evaluation, visemes,
crowd, compression, health/export + unit tests), renderer
acting integration in `crates/rm-render/src/lib.rs`
(transform, facial injection, prop grip blend, face objects,
crowd instances, contact shadow), bridge typed edits,
session/MCP/RMScript/CLI/editor surfaces, CI Wave 14
character showcase proof step +
`wave14-character-showcase-proof` artifact (stills, MP4 +
ffprobe, inspect/health/lipsync/evaluate/compress/export
JSON), showcase `projects/examples/character-showcase`,
`docs/CHARACTER.md`, `examples/scripts/character-fox.rms`.
Cumulative 352 / 10,000.

- RM-1401 locomotion clip set (idle/walk/run/turn/stop,
  state from speed + turn rate)
- RM-1402 character state machine (movement/gesture/
  dialogue/interaction dimensions, live state reported)
- RM-1403 blend spaces by speed/direction/emotion/intensity
  (1D/2D inverse-distance, weights sum to 1)
- RM-1404 root motion in-place/world/extracted modes
  (integrated root offset, CI 1.51 -> 3.10)
- RM-1406 arm/hand IK gesture targets (rig hand chains +
  additive gesture bones, paw-reach in showcase)
- RM-1407 reusable gesture clips (point/explain/wave/think/
  pickup, clip or procedural, envelopes)
- RM-1409 prop attachment (socket, grip pose, attach/detach
  events, parent-switch blend, grip offset/rotation)
- RM-1410 facial blend-shape channels (validated ranges,
  defaults, morph + bone fallback, expression presets)
- RM-1411 viseme mapping from phonemes/subtitle timing
  (Bangla conjunct-aware + English, word timings)
- RM-1412 lip-sync from explicit timing (viseme keys) and
  text; audio-energy keys as authored fallback
- RM-1413 eye tracking + look-at coordination (target or
  camera, head/eye weights, gaze reported)
- RM-1414 blink + saccade procedural layers (seeded,
  deterministic, unit-tested)
- RM-1415 micro-expression/emotion layers (timed blends,
  seeded micro intensity, dialogue emotion presets)
- RM-1416 dialogue timing tracks (cue -> viseme/expression/
  gesture automatically, editable, dialogue_block command)
- RM-1417 crowd animation (per-instance phase/speed/color/
  heading/LOD variation, phase-shifted pose rendering)
- RM-1420 retarget profiles (locomotion/upper-body/gesture/
  facial categories, role weights; transfer is Wave 13)
- RM-1423 pose libraries + acting beats (Wave 13 pose
  library consumed; beats authored/reported)
- RM-1424 story-beat markers (entrance/exit/turn/emphasis/
  pickup/look, events at exact frames)
- RM-1425 camera-aware acting targets (look-at-camera,
  camera-mark anchor, eye-contact diagnostics)
- RM-1428 subtitle-driven gesture/viseme timing hooks
- RM-1429 agent inspection (state/pose/clips/visemes/IK/
  props/crowd: session/MCP/CLI/RMScript/editor)
- RM-1430 agent commands (profile/gesture/dialogue blocking
  via typed journaled edits)
- RM-1431 validation (missing bones/objects/sockets/grips,
  facial ranges, blend/locomotion ranges, stable codes)
- RM-1432 tests (locomotion, blend, Bangla/English visemes,
  blink/saccade determinism, gestures, props, crowd,
  compression bound, validation, export round-trip)
- RM-1433 golden character scene (character-showcase:
  dialogue + locomotion + prop interaction, CI stills)
- RM-1435 `docs/CHARACTER.md` (model, evaluation order,
  lip-sync, crowd, compression, surfaces, limits)
- RM-1436 speaking-explainer tutorial (docs + social preset
  + script example, CI-run)
- RM-1437 acceptance scene (walks in, speaks Bangla with
  lip-sync + gesture + eye look-at-camera, picks up lantern,
  walks out; crowd background; MP4 + stills inspected)
- RM-1438 facial/viseme health checks in preflight
  (`character health`: coverage, jaw max, eye-contact ratio)
- RM-1439 jaw/mouth sync diagnostics (`character lipsync`
  sequence + per-frame jaw/blink/eye-contact)
- RM-1440 eye-contact/head-aim validation (126/126 speaking
  frames in showcase health)
- RM-1441 social-media character preset (eye-to-lens,
  auto gesture/viseme, contact shadow)
- RM-1442 character variants (shared rig/clips, tint +
  proportion + accessories)
- RM-1443 accessory/hair secondary-motion hooks (object
  sway + spring bones)
- RM-1444 contact-shadow/ground-contact controls (radius/
  opacity/height, rendered disc following root)
- RM-1446 localized dialogue/gesture variants (per-language
  emotion/gesture/subtitle style, one rig)
- RM-1447 character regression fixtures (CI showcase proof
  step + artifact in the release gate)
- RM-1448 two-character dialogue template (mutual look-at,
  alternating beats, auto viseme/gesture)
- RM-1449 agent-readable acting notes/scene intent metadata
- RM-1450 `ACTING_INVARIANTS` documented + validation-tested

Partially advanced, **not** counted: RM-1405 (foot-plant
chains + slope ground keys proven at stop; retargeted-motion
foot correction not proven), RM-1408 (anchors authored +
interaction state; no anchor solver/nearest reporting),
RM-1418 (LOD levels/distances + crowd low scale/no-rig +
facial toggle; no mesh LOD), RM-1419 (scalar-track key
reduction + quantization with measured error 0.0196; not
clip-level compression), RM-1421/RM-1422 (acting import/
export + clip-library metadata; compatibility/sampling
reports are health/validate, not pack reports), RM-1426
(performance-capture cleanup data path; no mocap hardware),
RM-1427 (audio-energy authored keys + confidence; no audio
analysis), RM-1434 (crowd 2000-instance smoke; no
bones/morphs/facial perf suite), RM-1445 (acting export
validation; skinning/morph pack validation is Wave 13
weights, not a pack gate).

Limits: the fox asset has no morph targets — showcase mouth/
eye motion is bone jaw/head + procedural face-overlay
objects; morph driving is unit-tested, not showcase-proven.
Face overlays follow root offset, not head bob. Gestures are
procedural approximations. Crowd shares hero asset/materials
(tint/scale/phase/LOD variation only). Root-offset
integration and health scans are O(frame). Editor facial
sliders are local preview, not saved edits. CI rendering is
llvmpipe software Vulkan; real-GPU Vega 7 and real-display
verdicts remain the user's.
Visual inspection: walk-in gait on path, speaking frame with
raised explain paw + red mouth overlay + eye dot + head
turned to camera, lantern held at paw walking out, crowd
foxes smaller behind, contact shadow under hero, Bangla
conjuncts (স্কুলে/বিশ্বাস/লণ্ঠনটা) correct with karaoke
highlight, editor Character tab default with profile/
locomotion/blend-space populated, no overflow. Flaws: scarf
reads as a teal tag on the flank, crowd row merges behind
the hero, sign board occludes mid-frame, face overlay is
small at this camera distance. Golden statistics unchanged.

## Wave 15 — items closed (49)

Workstream 10 (physics, cloth, hair, particles &
simulation, RM-1451..1500), evidence:
`crates/rm-core/src/sim.rs` (model, XPBD-style solver,
cloth/hair/soft/particles, cache/bake/replay, invariants +
12 unit tests incl. dense stress), renderer integration in
`crates/rm-render/src/lib.rs` (body transforms + dynamic
primitives), bridge typed edits, session/MCP/RMScript/CLI/
editor surfaces, CI Wave 15 simulation showcase proof step
+ `wave15-simulation-showcase-proof` artifact (stills, MP4
+ ffprobe, inspect/health/metrics/evaluate/bake JSON),
showcase `projects/examples/sim-showcase`,
`docs/SIMULATION.md`, `examples/scripts/sim-fox.rms`.
Cumulative 401 / 10,000.

- RM-1451 simulation model (bodies/colliders/joints/forces/
  triggers/cloth/hair/soft/emitters/destruction/terrain/
  ragdolls/cache ownership, additive format fields)
- RM-1452 dynamic/kinematic/static rigid bodies (mass,
  inertia, velocity, damping, layers, start frame, impulse)
- RM-1453 sphere/box/capsule/plane/convex/mesh colliders
  with approximation reports (convex/mesh = oriented bounds
  box, volume ratio reported; exact mesh-mesh not claimed)
- RM-1454 spatial-hash broadphase, sorted deterministic pairs
- RM-1455 narrowphase (sphere/box/capsule/plane pairs,
  box-box SAT + support-face manifold, terrain contacts)
- RM-1456 iterative positional solver (configurable
  iterations/substeps, slop, friction clamp, budgets)
- RM-1457 fixed-timestep simulation + render interpolation,
  frame-exact seek from t=0/cache
- RM-1459 gravity, linear/angular damping, friction,
  restitution, sleeping controls
- RM-1460 CCD swept-sphere TOI for fast bodies (showcase
  ball at -13 u/s lands in trigger zone, no tunneling)
- RM-1461 fixed/hinge/ball/spring joints, breakable
  (force estimate + joint_break event)
- RM-1462 distance + angular constraints
- RM-1463 ragdoll from rig bones + blend-to-animation
  recovery (head y 1.50 -> 0.15 -> 1.48 in showcase)
- RM-1464 verlet cloth (pins, shear, wind, collision,
  coarse self-collision, cache via bake)
- RM-1465 hair guide strands (verlet chains, bounded by
  authored roots + preflight memory budget)
- RM-1466 soft-body squash sphere approximation
- RM-1467 particles (rate/burst, lifetime, gravity/drag,
  size/color curves, plane/terrain collision, instanced
  primitives)
- RM-1468 deterministic particle ordering + per-emitter
  seeded RNG (repeat evaluate byte-identical in CI)
- RM-1469 destruction (pre-fractured chunks held until
  trigger frame, seeded impulses, wall fracture in CI)
- RM-1470 wind/turbulence/attractor/vortex force fields
  (radius falloff, affects bodies + soft systems)
- RM-1471 terrain heightfield (bilinear height/normal,
  ground_query, terrain contacts)
- RM-1472 trigger volumes + events (enter/exit) exposed
  via evaluate/session/RMScript
- RM-1473 collision layers/masks
- RM-1474 islands (union-find) + sleeping/waking
- RM-1475 deterministic multithreading (islands on scoped
  threads, merge in island order; workers=4 hash equal)
- RM-1476 simulation cache keyed by canonical hash of
  scene/forces/seeds/settings; edit invalidates
- RM-1477 bake-to-cache (361 frames) + bake-to-keyframes
- RM-1478 deterministic replay from cache (hash-identical;
  stale cache rejected with typed error)
- RM-1479 debug overlays (collider edges, contacts,
  velocities, force fields; island ids in body state)
- RM-1480 metrics (bodies/pairs/contacts/islands/
  particles/cloth/hair/memory/max penetration/kinetic)
- RM-1481 unit tests (rest, stack, pendulum/break, CCD,
  ragdoll, triggers/terrain/destruction, limits)
- RM-1482 determinism fixtures (repeat + parallel=sequential
  + cache replay byte-identical, unit + CI)
- RM-1483 stress test (121 bodies, 4000-particle burst,
  bounded, finite, no tunneling, workers hash equal)
- RM-1484 agent inspection + force explanation
  (sim_state/inspect/evaluate/metrics/explain/ground)
- RM-1485 agent commands (typed edits for bodies/joints/
  emitters/system; bake/replay/export/import)
- RM-1486 timeline + render manifest integration
  (simulation_hash in manifest, CI-verified equal)
- RM-1487 export/import bake metadata (round-trip hash
  equal in CI)
- RM-1488 `docs/SIMULATION.md` (scope, determinism
  contract, budgets, limits)
- RM-1489 quality presets Preview/Review/Final/LowResource
  (substeps/iterations/particle-cap scaling, CI-checked)
- RM-1490 low-resource profile (128 bodies / 4000 particles
  preflight caps, typed errors)
- RM-1491 hard limits (bodies/particles/pairs/steps/memory,
  typed SimError::Limit)
- RM-1492 validation (unsupported combos, unstable rigs,
  duplicate ids, downgrade refusal)
- RM-1493 native/web compatibility report (compile-proven
  wasm tier; browser runtime not claimed)
- RM-1494 falling-prop acceptance (CCD ball + crate stack,
  deterministic replay in CI)
- RM-1495 cloth-and-character acceptance (flag + fox +
  ragdoll, cached bake/replay)
- RM-1496 particle title-effect acceptance (seeded burst
  under Bangla title)
- RM-1497 editor Simulation panel + debug-overlay toggle +
  session debugging commands
- RM-1498 preflight budgets in health/metrics (standard +
  low-resource, CI-checked)
- RM-1499 migration (schema version, migrate(), v4
  top-level rejection, v3 downgrade refusal)
- RM-1500 `SIM_INVARIANTS` documented + validation-tested

Partially advanced, **not** counted: RM-1458 (determinism
proven across runs/caches/workers on one CI machine;
cross-machine byte-identity unproven — f32 solver, no
second-machine fixture yet).

Limits: convex/mesh colliders are bounds-box approximations
(reports provided, no exact mesh-mesh); cloth
self-collision is coarse; hair is guide strands only, no
render interpolation; ragdoll bones render as boxes (no
skinned-mesh ragdoll); soft body is a squash sphere, not
FEM; renderer re-simulates from frame 0 per rendered frame
(cache seek exists, render path does not consume it yet);
browser simulation is compile-proven only. CI rendering is
llvmpipe software Vulkan; real-GPU Vega 7 and real-display
verdicts remain the user's.
Visual inspection: crate stack stable at 0.25/0.75/1.25
across frames 45-350, cloth flag billows in localized wind,
particle burst under Bangla title (পদার্থবিদ্যার খেলা),
wall intact at 45 and fractured/scattered by 280, ragdoll
figure standing at 45, fallen by 200, recovered standing
by 280-350, CCD ball stays in frame, jelly sphere, gem and
rock landed, pendulum bob swinging, Bangla conjuncts
(বাক্সগুলো/বিশ্বাস/স্কুলে) correct with karaoke highlight,
editor Simulation tab present. Flaws: ragdoll reads as
block figure, hair tassels barely visible, platform slab
floats mid-air by design (kinematic). Golden statistics
unchanged.

## Wave 16 — items closed (40)

Workstream 11 (editor viewport & direct manipulation),
evidence: `editor/src/viewport.ts` + `viewport.test.ts`
(60 tests), `editor/src/viewportPanel.tsx` overlay/panel,
`crates/rm-session/src/viewport.rs` (6 tests), 13 MCP
`viewport_*` tools, `docs/VIEWPORT.md`, CI blocking proof
`scripts/viewport_blocking_proof.py`. Honest scope: the
preview remains frame streaming with a manipulation
overlay — not an embedded GPU viewport.

- RM-1501 viewport architecture consumes session state, never forks scene model
- RM-1502 orbit/pan/zoom/dolly/zoom-to-cursor camera controls
- RM-1503 perspective/orthographic with blended smooth switching
- RM-1504 frame-selected/frame-all/focus/bookmark commands
- RM-1505 pivot modes median/active/origin/cursor
- RM-1506 translate/rotate/scale gizmos, world/local/parent spaces, tested drag math
- RM-1507 grid/angle/vertex/surface/frame snapping
- RM-1508 numeric transform entry + copy/paste with validation
- RM-1509 click/shift-click/marquee/region/filtered selection
- RM-1510 stable-ID picking (TS + session ray bounds) with selection feedback
- RM-1511 isolate/hide/show/lock/solo
- RM-1518 safe-area/aspect overlays
- RM-1519 grid/origin/axes/measurement helpers
- RM-1520 deterministic playback/scrubbing helpers synced to playhead
- RM-1521 playhead/selection/camera/timeline sync across panels
- RM-1523 high-DPI pointer mapping (DPR-invariant) + backing-store sizing
- RM-1524 keyboard-first navigation, configurable shortcuts with conflict rejection
- RM-1525 pen/touch gesture classification without degrading desktop precision
- RM-1526 performance overlay (frame ms/fps/draws/memory, budget flag)
- RM-1527 scene statistics (nodes/triangles/bones/textures/particles)
- RM-1528 selection highlighting descriptor (outline/occlusion alpha) + overlay boxes
- RM-1529 focus modes hiding unrelated overlays
- RM-1530 agent-presence indicators (session events + overlay flash)
- RM-1531 preview-quality controls blocking/animation/lighting/final
- RM-1532 camera bookmarks + shot-specific restoration
- RM-1533 viewport snapshots with metadata + state hash
- RM-1534 A/B comparison (metadata + frame-stats/phash deltas)
- RM-1535 validated undoable selection transforms via session (one undo step, locked rejected)
- RM-1536 drag-and-drop placement query (ground/surface) + drop placement math
- RM-1537 surface placement + ground snapping
- RM-1538 camera framing helpers (character/product/closeup/wide presets)
- RM-1539 viewport tests camera/picking/selection/gizmos (60 TS + 6 Rust)
- RM-1542 viewport documentation with controls + coordinate conventions
- RM-1543 first-run viewport tour
- RM-1544 3D blocking acceptance (TS exercise + CI MCP proof)
- RM-1545 error states for unsupported features, viewport never blanks
- RM-1546 configurable background/grid/lighting preview
- RM-1547 measurement tools distance/angle/bounds
- RM-1548 region-of-interest preview descriptor + crop
- RM-1549 viewport state persistence in sidecar, project.ron untouched (hash-proven)
- RM-1550 viewport invariants + performance budgets, validated live

Partial, NOT counted: RM-1512..1517 viewport/debug modes
are descriptors + existing renderer passes; the streamed
preview frame does not re-render in wireframe/debug modes.
RM-1522 multi-view is layout data + selector, no quad
rendering. RM-1540 screenshot artifact exists, no golden
comparison. RM-1541 budgets/invariants exist, no dense-scene
performance test. Limits: gizmo pointer-drag on overlay
handles is math-tested but not wired to pointer events
(panel numeric apply + click picking are wired); overlay
node bounds are authored-bounds approximations; multi-object
editor apply is sequential edits (session transform is one
undo step); CI is llvmpipe/headless Chrome; real-GPU Vega 7
and real-display Tauri verdicts remain the user's. Golden
statistics unchanged.

## Wave 17 — items closed (24)

Workstream 12 (editor workflows beyond Three.js editor),
evidence: `editor/src/workflows.ts` + `workflows.test.ts`
(45 tests), Cockpit panel in `editor/src/panels.tsx`,
`crates/rm-session/src/registry.rs` (180-command shared
registry, `command_registry` session/MCP tool), journal
completeness in `crates/rm-session/src/journal.rs`
(80 journaled / 100 excluded-with-reason, test-enforced
partition of every dispatch command), `script_reload` in
`crates/rm-session/src/scripting.rs`, docs/EDITOR.md Wave 17.

- RM-1553 command palette search + recents + favorites +
  context-aware suggestions (ranked, persisted)
- RM-1555 scene-graph panel hierarchy/search/filters/
  visibility/locking (Wave 9, audited)
- RM-1558 timeline tracks/clips/keyframes/markers/snapping
- RM-1559 curve editor multi-channel + tangent editing
- RM-1561 rig inspector skeleton/weights/constraints/IK/pose
- RM-1564 script hot reload with state preservation + reset
  (`script_reload`: atomic batch replace, failure restores
  previous batch, stale conflict + reset behavior)
- RM-1565 command-based undo/redo across panels (+ history
  panel with jump-to-state)
- RM-1566 autosave, recovery snapshots, save-state indicators
  (journal now covers viewport + simulation mutations)
- RM-1569 saved filters + smart collections
- RM-1571 context menus generated from the command registry
- RM-1576 onboarding tour/checklist (viewport, timeline,
  rigging, render workflow steps)
- RM-1578 themes dark/light/high-contrast, contrast-validated
  tokens, scalable font/UI tokens
- RM-1579 editor localization EN/Bangla + RTL layout support
- RM-1581 agent activity feed, active selection, job
  visibility (render queue + agent presence)
- RM-1583 review mode comments/annotations/approval states
- RM-1585 render queue + job center progress/logs/cancel
- RM-1586 structured error panel codes/hints/copyable
  diagnostics
- RM-1590 stable test IDs + semantic roles on critical
  controls
- RM-1591 UI workflow tests selection/undo/save/import/render
  submission (vitest suites)
- RM-1592 viewport/editor performance overlays + budgets
- RM-1593 editor documentation for the production workflow
- RM-1596 consistent selection semantics across viewport,
  outliner, timeline, rig panels (shared store selection)
- RM-1597 command history + activity log for agent/human edits
- RM-1600 editor invariants: every dispatch command classified
  journaled/excluded-with-reason (test-enforced), UI mutations
  flow through the typed command store, dispatch-log invariant
  audit flags UI-only mutations

Partial, NOT counted: RM-1551 store is typed/command-based but
editor handlers are bridge/demo, not live rm-session transport;
RM-1552 registry shared by palette/menus/MCP but not every
button is registry-generated; RM-1554 shortcut rebind persists
+ cheat sheet, live keyboard handler still hardcoded;
RM-1556 inspector broad but not schema-generated; RM-1557 asset
browser lacks thumbnails/tags/favorites; RM-1560 material graph
model/IR exists, no graph editor UI; RM-1562 RMScript LSP exists
(Wave 8), editor panel has no completion/go-to-definition;
RM-1563 REPL is CLI, editor console is run/output only;
RM-1567 recovery banner without side-by-side comparison;
RM-1568 search covers entities/comments, not parameters/scripts;
RM-1570 batch dry-run wired, apply descriptor pure only;
RM-1572 drag/drop assets only (not scenes/presets/packages);
RM-1573 clipboard/instance/replace model pure, duplicate wired;
RM-1574 prefab override diff pure, no prefab editing mode;
RM-1575 layout presets/zones/persistence/reset real, side panels
do not physically re-dock; RM-1577 a11y helpers/labels/reduced
motion, full keyboard navigation unproven; RM-1580 plugin panels
declarative example only, no plugin code executes; RM-1582
approval flow + registry approval metadata, expensive/final
actions not UI-gated (project_save_as overwrite + render_frames
overwrite lack confirm — ruling owed); RM-1584 diff without merge
resolution; RM-1587 progress for preview/render, not
import/thumbnail; RM-1588 health view lacks script diagnostics
source; RM-1589 templates exist, not 3D/rigging/social starters;
RM-1594 onboarding steps, no full tutorials; RM-1595 no 30-second
editor acceptance workflow; RM-1598 snapshot A/B + review states,
no saved comparison history; RM-1599 time-to-task metrics pure
only. Limits: cockpit cards below the fold in the default
screenshot, tab bar wraps to two rows, Bangla covers cockpit
headings/buttons (longer body copy English), CI llvmpipe/headless
Chrome; Vega 7 real-GPU + real-display Tauri verdicts remain the
user's. Golden statistics unchanged.

## Wave 18 — items closed (32)

Workstream 13 (assets, DCC interchange & pipeline,
RM-1601..1650), evidence: `crates/rm-core/src/assets.rs`,
`crates/rm-session/src/wave18.rs`, `crates/rm-cli/src/wave18.rs`,
`editor/src/assetsPanel.tsx`, `docs/ASSETS.md`,
`projects/examples/interchange-showcase/`, CI step
"Wave 18 assets & DCC interchange proof" + artifact
`wave18-assets-proof`, run 49115782073 on `927e4a8`.

- RM-1601 content-addressed asset model (metadata v2, hashes,
  provenance, invariants)
- RM-1602 staged import pipeline (plan/execute, conflict
  reporting, atomic commit, quarantine)
- RM-1603 glTF/GLB import (meshes/materials/cameras/lights/
  skins/morphs incl. animated weights)
- RM-1604 OBJ import + MTL, explicit limitations
- RM-1607 image import validation (PNG/JPEG/WebP/GIF/BMP/KTX2)
- RM-1608 audio import validation + decode proof mp3/ogg/flac/wav
- RM-1609 font import (family/style/coverage/license, Bangla
  virama + shaping readiness)
- RM-1612 dedupe by digest preserving names/usage
- RM-1613 relinking by hash/basename/stem with explicit choice
- RM-1614 metadata extract/edit (units/orientation/author/
  license/source)
- RM-1617 geometry/normals/materials/joints validation
- RM-1618 skin/morph/animation binding validation
- RM-1619 material convention mapping to internal PBR + warnings
- RM-1620 unit/handedness/up-axis normalization
- RM-1623 glTF/GLB export (scene/materials/rigs/animations)
- RM-1627 dependency tracking across scenes/materials/fonts/audio
- RM-1628 portable packing (deterministic tar, hash-verified
  unpack, traversal/zip-slip/bomb limits)
- RM-1629 provenance records for imported/transformed assets
- RM-1630 license/attribution -> credits manifest + markdown
- RM-1631 quarantine malformed/suspicious assets with reports
- RM-1633 agent tools inspect/import/relink/report (14 session +
  MCP commands, RMScript builtins, CLI suite)
- RM-1634 replace assets preserving references (confirm-gated)
- RM-1635 import/export tests with CC0 licensed fixtures
- RM-1637 seeded parser fuzz (GLB/OBJ/USDA/WAV/STL/unpack)
- RM-1639 path traversal / zip-slip / decompression-bomb guards
- RM-1640 format documentation + interchange matrix
  (docs/ASSETS.md)
- RM-1642 Blender quick-start + bridge script/manifest contract
- RM-1643 glTF character acceptance (fox round-trip stats equal,
  import still inspected)
- RM-1645 missing/broken-reference preflight
- RM-1646 usage/unreferenced reports, never auto-delete
- RM-1648 scene export verification vs source counts
  (format-aware, dropped features reported)
- RM-1650 asset identity/transformation/license/deletion
  invariants (test-enforced)

Partial, NOT counted: RM-1605 FBX typed-unsupported with
converter guidance (no provider); RM-1606 USDA text subset only
(no USDZ/binary crate, no skin/morph/animation beyond translate);
RM-1610 video probe + proxy recommendation, no proxy encode;
RM-1611 hierarchy preserved in metadata/GLB, not native scene
nodes; RM-1615 thumbnails/proxies, no contact sheets, mesh
thumbnail is hash color-card; RM-1616 KTX2 uncompressed RGBA8 +
mips, no Basis/ASTC; RM-1621 Blender bridge script not executed
in CI (no Blender on runner); RM-1622 other DCC guidance docs
only; RM-1624 deterministic tar pack, not USDZ/web package;
RM-1625 texture derivative bake only; RM-1626 variants model +
selection, no generated LOD/resolution variants; RM-1632 remote
file/http only (https typed-unsupported), resume best-effort;
RM-1636 round-trip stats, no golden files; RM-1638 no large-scene
performance test; RM-1641 metadata migration only, no derivative
cache migration; RM-1644 product scene via USDA fixture only;
RM-1647 editor previews not engine-rendered; RM-1649 changelog +
docs, no per-release compatibility matrix. Limits: texture image
bytes referenced by name in glTF export (fox/crate render grey),
character geometry not embedded in project export, tar paths
<=100 chars, pose-plan path does not blend morph weights, editor
wizard onImport not live-wired to session, CI llvmpipe; Vega 7
real-GPU + real-display Tauri verdicts remain the user's. Golden
statistics unchanged.

## Wave 19 — items closed (31)

Workstream 14 (web runtime/embedding), evidence: `crates/rm-web`
(runtime + ABI v2), `web/` package, CLI `export-web`/`web`,
session/MCP web commands, editor Web panel, `docs/WEB.md`,
CI web-runtime job with CDP headless-Chrome proof.

- RM-1651 shared web runtime architecture (one evaluation core)
- RM-1652 core compiled to WASM, deterministic frame hash
- RM-1653 raw-ABI bindings, stable ownership, structured errors
- RM-1654 JavaScript API (load/play/pause/seek/parameter/dispose)
- RM-1657 WebGL2 fallback (browser-proven in CI, tier webgl2)
- RM-1658 canvas sizing/DPI/visibility/resize
- RM-1661 fetch policy, CORS handling, diagnostics
- RM-1663 IndexedDB/memory cache, versioned keys, LRU eviction
- RM-1664 standalone player (controls/seek/captions/fullscreen)
- RM-1665 embed API (HTML/React/Vue/Svelte/plain JS examples)
- RM-1666 iframe postMessage controls + origin checks
- RM-1668 deep links (frame/captions)
- RM-1669 manifest/asset hash verification in browser
- RM-1670 capability detection (tier/features/limits)
- RM-1671 mobile/low-power quality controls
- RM-1672 touch orbit + responsive player
- RM-1673 keyboard/screen-reader accessibility
- RM-1674 CSP guidance + safe defaults in bundle `_headers`
- RM-1680 Three.js migration bridge (subset, skipped reported)
- RM-1681 scene/manifest web export (`export-web`)
- RM-1682 runtime configuration (quality/camera/captions/base)
- RM-1684 browser debug hooks (state/stats/errors)
- RM-1686 runtime tests (Rust + node + browser self-test)
- RM-1687 capability/performance matrix (docs/WEB.md)
- RM-1690 web runtime documentation + limitations
- RM-1691 product/character/captioned examples
- RM-1692 static-hosting/object-storage deployment guidance
- RM-1693 CDN cache headers + manifest versioning
- RM-1694 untrusted-scene security guidance
- RM-1698 embed code generator (CLI/session/JS)
- RM-1700 exact native-vs-web difference matrix

Partial, NOT counted: RM-1655 TS declarations handwritten, not
generated/compile-checked in CI; RM-1656 WebGPU renderer
implemented but CI browser tier was webgl2 — WebGPU pixels not
yet proven; RM-1659 worker/OffscreenCanvas implemented, not
CI-proven; RM-1660 asset bytes fetched/verified/cached
host-side, not consumed by draw list; RM-1662 streaming/range
best-effort; RM-1667 editor Web panel + iframe preview, no
in-editor wasm session/editing; RM-1675 auth token plumbing
only; RM-1676 telemetry opt-in hooks only; RM-1677/1678/1679
framework wrappers are examples, not compile-checked;
RM-1683 hot reload ETag polling only; RM-1685 no source maps;
RM-1688 frame-stats gate, no committed golden web render;
RM-1689 no real-device tests; RM-1695 showcase demo, not a
Three.js replacement acceptance; RM-1696 no native/WebGPU/
WebGL2 comparison demo; RM-1697 manifest-verified player
partial; RM-1699 migration guide is a docs section. Limits:
flat-shaded draw list (no PBR/shadows/post), character meshes
are placement proxies, no web audio, wasm 4.67 MB, CI Chrome
has no WebGPU adapter (SwiftShader WebGL2); Vega 7 real-GPU +
real-display Tauri verdicts remain the user's. Golden
statistics unchanged.

## Wave 20 — items closed (42)

Workstream 15 (production rendering/AV), evidence:
`crates/rm-encoding/src/finishing.rs`,
`crates/rm-audio/src/finishing.rs`, `crates/rm-cli/src/wave20.rs`,
`crates/rm-session/src/wave20.rs`, editor Finishing panel,
`docs/FINISHING.md`, CI Wave 20 finishing proof step +
`wave20-finishing-proof` artifact.

- RM-1701 preview/draft/review/final/archival profiles
- RM-1702 frame/shot/scene export ranges
- RM-1703 per-output camera + shot selection
- RM-1704 PNG + EXR (uncompressed half-float subset) sequences + sidecars
- RM-1705 FFmpeg MP4 encode, ffprobe-verified
- RM-1706 H.264/HEVC/AV1/VP9/ProRes codec profiles
- RM-1707 bitrate/CRF/keyframe/pixel-format controls
- RM-1708 color space/transfer/bit-depth validation
- RM-1710 alpha ProRes 4444 MOV + VP9 WebM (alpha_mode)
- RM-1711 dialogue/music/effects mix, ducking, loudnorm targets
- RM-1712 audio validation (clipping/silence/DC/layout/rate)
- RM-1713 subtitle burn-in, exact bundled font stack, glyph gate
- RM-1714 soft mux language/default/forced (ISO 639-2)
- RM-1715 proof manifest (hashes/settings/versions)
- RM-1716 contact sheets + review/mobile proxy presets
- RM-1717 review package (video/captions/credits/notes/manifest)
- RM-1718 batch presets x languages queue
- RM-1719 social presets 9:16/1:1/16:9/4K
- RM-1720 caption QA (CPS/overlap/line/safe-area/glyphs)
- RM-1721 audio QA (loudness/true-peak/silence/DC)
- RM-1722 output verification (probe + full decode + loudness readback)
- RM-1724 resumable batch/frames (hash-verified skip/reuse)
- RM-1725 web/broadcast/archive/mobile encoding profiles
- RM-1726 chapters + cue (subtitle track) metadata
- RM-1727 title/author/copyright/description metadata
- RM-1728 credits from asset authorship/license metadata
- RM-1729 render report in manifest/package
- RM-1732 progress/stage events (preflight/measure/encode/probe)
- RM-1733 per-stage performance metrics
- RM-1734 measurable quality presets
- RM-1735 range/codec/audio/subtitle-timing tests
- RM-1737 loudness/channel regression tests
- RM-1738 subtitle shaping/layout regression (conjunct gate)
- RM-1739 manifest/package/batch-resume verification tests
- RM-1740 finishing documentation + codec differences
- RM-1741 production templates (demo/dialogue/social)
- RM-1742 complete short acceptance export (full-range, audio+captions)
- RM-1743 low-resource preset
- RM-1746 YouTube/Reels/TikTok/Shorts/podcast presets
- RM-1747 manifest-verified publishing package
- RM-1748 plain-language unsupported-combination reasons
- RM-1749 delivery approval metadata + session audit trail
- RM-1750 production-output invariants + proof requirements

Partial, NOT counted: RM-1745 preflight checks camera/font/audio/caption/output but rig/material issue lists are empty; RM-1709 HDR is BT.2020+PQ/HLG metadata +
10-bit encode over SDR-rendered frames (no HDR scene luminance
or device proof); RM-1723 distributed finishing composes via
frame-sequence `finish encode` + existing queue/assemble, no
worker-queue submission from batch; RM-1730 atomic encode +
batch partial marking, disk-full/encoder-crash not simulated;
RM-1731 cooperative cancel at frame boundaries, encode phase
not interruptible; RM-1736 frame hashes/manifests, no committed
golden A/V fixture set; RM-1744 session job API local, remote
HTTP finishing not explicitly proven. Limits: two-pass
H.264/VP9 bitrate-based only; mono/stereo only; linear
resampling; true-peak/loudness estimators cross-checked vs
FFmpeg; EXR subset; alpha content depends on transparent
background (scene geometry opaque); llvmpipe software
rendering in CI; Vega 7 + real-display verdicts remain the
user's. Golden statistics unchanged.

## Phase B — mega write-all integration (724 cells newly counted)

Phase A wrote all remaining code first (branch `mega-write-all`,
202 new files, 75,043 insertions over Wave 20 main `4fb8d17`).
Phase B wired every module into its crate `lib.rs` (rm-core
perf/verify/render_pack/sim_pack/trust/proof/partial; rm-session
agent/security/surface/partial; rm-render perf/pack; rm-script,
rm-animation, rm-character, rm-web, rm-encoding, rm-audio,
rm-compositor pack; rm-distributed pipeline; rm-collab collab),
added `crates/rm-plugin` as a workspace member (standalone
`[workspace]` table removed, workspace inheritance), wired
`web/test/pack-web.test.mjs` into the CI web job (editor
pack/partial vitest files are picked up by the default vitest
include), and updated the exact template-list tests for the
three new templates (bangla-lesson, product-scene, social-clip;
6 total). Nineteen fix rounds followed (fmt, clippy, compile,
unit tests — domain by domain); no CI gate was loosened and no
golden changed. **GREEN — CI run 49153876407 on `3ad28f6`, all
three jobs** (core build/test/render, editor Tauri+React,
web wasm); 1,272 Rust test results passed in the core job,
410 vitest, 20 node web tests. Merged to main as `4afccf0`.

### Counting method (conservative)

Newly counted: **724 Plan 3 cells**, exactly the explicit
claimed totals in the Phase A cell maps whose claimed
dimensions are model/schema/validation/determinism/unit-test/
documentation dimensions (D01/D02/D03/D09/D10/D11/D13–D21/D24/
D26/D28/D33/D37/D38/D40/D41/D43/D44 class) now satisfied by
wired code with CI-green tests: agent (domain A) 183, rig/
animation/sim (domain D) 172, script (domain B) 92, pipeline
(domain G) 119, production (domain G remainder) 74, trust
(domain H) 84. 570 + 724 = **1,294 / 10,000**.

Counted as **zero** in this round, deliberately: Plan 2
WS16–20 whole items RM-1751..2000 (code-exists + CI-tested
models/docs for all five workstreams, but surface/execution
wiring — session/MCP/CLI/editor registration, transports,
persistence, actuators — remains, so items stay partial);
editor (E), web (F), render (C), perf, security, plugin and
product cell maps without explicit claimed totals or with
docs/spec-only status; surfaces pack (1,600 descriptor cells,
model_only by its own law — descriptor is not a surface);
proof pack scope (1,440 cells); partials pack (model evidence
for earlier partials). Their code is merged and CI-tested;
promotion needs the wiring/proof each map names.

### Remaining / blocked

- Surface wiring D04–D08/D26–D30: session commands, RMScript
  builtins, editor panels (App.tsx), MCP tools, CLI subcommands
  and web surfaces for the new packs; descriptor-to-surface
  promotion per `docs/mega/surfaces-cells.md`.
- Execution wiring: pipeline transports/persistence/worker
  processes, plugin sandbox enforcement (WASM/OS confinement)
  and host execution, perf instrumentation hooks and measured
  baselines, render-pack consumption by the GPU renderer.
- Real-device/external proof (user's): Vega 7 real-GPU render
  and performance numbers, real-display Tauri editor verdict,
  WebGPU pixels, XR/mobile/thermal, screen-reader pass.
- External services: signing keys/first tagged release (no
  release tagged in Phase B), marketplace/registry, CDN/hosted
  services, DCC bridges (Blender absent on runner), encoders
  for KTX2/Basis/ASTC.
- Product promotion: README rewrite, root SECURITY/CODE_OF_
  CONDUCT/issue templates, installer/container/package-manager
  channels, doc-check CI automation.

## Phase C — surface + execution wiring integration (265 surface instances newly counted)

Four writer branches off main `8d75bbe` (new files only)
merged into `mega-phase-c` (`c500ab6`), then wired
centrally (`564f949` + four fix rounds): 53 pack commands
(`cmdpack_*`) registered in `COMMAND_REGISTRY` (204 -> 257
commands, 82 -> 95 journaled) with dispatch arms,
capability gates from each `PackSpec`, confirm gates in the
handlers, and applied effect plans recorded in session
state (`pack_records`; dry runs and inspect commands record
nothing, dry-run applies are not journaled); the same specs
generate the MCP tools (`rm-mcp::tool_definitions` extended,
1:1 with the registry) and the CLI surface (`rustmotion
pack list` / `pack <kebab path|snake_name> [--args json]
[--dry-run] [--json] [--read-only]`, a generic runner over
the generated descriptors, exit 2 on validation). 69
RMScript pack builtins registered (`builtin_pack_*`;
writer claimed 68, CI counted 69 and the docs were
corrected): bound in interpreter/VM environments via
`all_builtin_names()`, dispatched by `call_builtin`
fallthrough, recognised by analysis/lint/completions/docs.
25 web pack commands dispatched through
`WebRuntime::handle` fallthrough with TS mirror exports
(`@rustmotion/web/register-pack-commands`,
`./register-pack-player`) and a node test wired into CI;
the `pack_api::KNOWN_COMMANDS` mismatch was reconciled to
the eight live bridge commands (player-level
seek/play/pause are not bridge commands) and `CommandGate`
now also accepts pack commands. 12 editor pack panels
mounted in a new Packs bottom tab: Tauri mode wires
`onDispatch` through a new `pack_command` Tauri command
into an rm-session manager (faithful translations only —
pipeline cancel and RMScript run/dry-run; other panel
actions report honestly instead of faking a mutation),
browser demo keeps panels as labelled read-only previews.
Eight exec decision cores wired into their crates
(`exec_transport/journal/worker`, `exec_host/sandbox`,
`exec_perf/product`, `exec_gpu_plan`). Product promotion:
root `SECURITY.md`, `CODE_OF_CONDUCT.md`,
`.github/ISSUE_TEMPLATE/{bug_report,feature_request}.md`
and `.github/pull_request_template.md` promoted from
`docs/mega/product-community-governance.md`, gated by a CI
test against `exec_product` required sections.
**GREEN — CI run 49163068914 on `7ae73f5`, all three jobs**
(core build/test/render, editor Tauri+React, web wasm);
1,374 Rust test results in the core job, 28 editor-bridge,
425 vitest, 24 node web tests. Four fix rounds preceded it
(pack dispatch `Option` transpose, `checked_div`,
TrustPanel comment mapping, clippy bool-assert, catalog
count 68 -> 69); no gate loosened, golden unchanged.

### Counting method (conservative, surface instances)

Newly counted: **265 surface instances**, each wired and
CI-tested on the green run above, in dimensions Phase B
counted as zero (no double count with its 724):

| Surface | Instances | Evidence |
| --- | ---: | --- |
| D04 session commands | 53 | registry rows + dispatch arms + handler tests; registry/dispatch/journal parity tests |
| D07 MCP tools | 53 | generated from the same specs; MCP/registry 1:1 test |
| D29 CLI | 53 | descriptors resolvable by kebab path and snake name; runner resolution test |
| D06 editor panels | 12 | mounted in App.tsx Packs tab; SSR panel tests + typecheck/vitest/build/screenshot in editor job |
| D05 RMScript builtins | 69 | catalog validation + script-level call test (interpreter; VM env seeded identically) |
| D04/D30 web commands | 25 | runtime-handle dispatch test for every catalog entry; TS mirror node tests |

1,294 + 265 = **1,559 / 10,000**. These are surface
instances, not whole-workstream closure: a command/panel/
builtin existing and dispatching does not close its
workstream's other dimensions, and the surfaces pack's
1,600 descriptor cells remain `model_only` except where a
real surface above now exists.

Counted as **zero** in this round, deliberately: the eight
exec decision cores (transport/journal/worker/plugin
host+sandbox/perf hooks/GPU plan/product gate — wired and
unit-tested, but no socket listener, journal file writer,
worker process, WASM/OS confinement, measured baseline, or
wgpu plan consumer exists yet); product root files
(promoted and gate-tested, but README rewrite, channels
and doc-check automation remain); Plan 2 WS16–20 whole
items RM-1751..2000 (still partial); per-workstream richer
surfaces beyond the inspect/apply floor; panel actions
without a faithful session-command translation.

### Remaining / blocked

- Execution hosts: pipeline socket/pipe transport +
  journal file host + worker process, plugin WASM runtime
  / OS confinement (subprocess/native is an API gate, not
  an OS sandbox), perf hooks in eval/render loops + wgpu
  timestamp queries, GPU renderer consuming `exec_gpu_plan`.
- Effect-plan actuators: pack applies record validated
  plans in session state; domain execution (delivery
  scheduling, grants, layout, facial pose, quality) still
  lands per pack. Panel dispatch translations beyond
  pipeline-cancel/script-run.
- Real-device/external proof (user's): Vega 7 real-GPU
  render and performance numbers, real-display Tauri
  editor verdict (incl. the new Packs tab), WebGPU pixels,
  XR/mobile/thermal, screen-reader pass.
- External services: signing keys/first tagged release (no
  release tagged in Phase C), marketplace/registry, CDN/
  hosted services, DCC bridges (Blender absent on runner),
  encoders for KTX2/Basis/ASTC.
- Product promotion remainder: README rewrite,
  installer/container/package-manager channels, doc-check
  CI automation beyond the promotion-gate test.

## Phase D — execution hosts + actuators integration (22 execution instances newly counted)

Four writer branches off main `8cdb630` (new files only)
merged into `mega-phase-d`, then wired centrally: all 27
new modules declared in their crate `lib.rs` files
(rm-distributed `host_transport/journal/worker`, rm-plugin
`host_declarative/host_subprocess`, rm-session
`actuator_*` + `deep_*`, rm-core `host_bench/golden/
perf_hooks` + `deep_*`, rm-render
`host_gpu_consumer/render_hooks/timestamp`). Session
actuation is live: `Session` owns `pack_state`
(`actuator_common::PackState`, reset on project
open/create/close, exposed in `state_json`); a non-dry-run
pack apply now plans actuation against typed state, applies
project edits through the editor bridge first, and only
then commits state and records the plan for audit. A
blocked actuation (unknown job, stale plugin state,
unrepresentable AgX/Neutral tone mapper, project-bound op
with no project open) is a structured error — nothing
recorded, nothing mutated; a duplicate replay actuates and
records nothing; pipeline enqueue-after-cancel remains the
retry path. `App.tsx` pack dispatch now goes through
`panelDispatch.translatePanelAction` (13-row table: 2
faithful + 3 context + 8 blocked) with only real shell
context (project name/duration/fps) and a real confirmation
dialog for production delivery; pipeline-retry and plugin
enable/disable block with `missing_context` in this shell
(no job-spec source; the plugin list's enabled boolean
cannot distinguish lifecycle states) instead of inventing
arguments. New CLI surface `rustmotion host`
(`check`/`journal-check`/`golden-judge`/`bench-judge`)
binds the transport/worker/journal hosts and the
bench/golden judges; CI gained a Phase D step running
`host check` (real loopback round-trip, worker loop,
journal append/sync/replay), `golden-judge` over the three
measured frame-stats (golden values unchanged, inline
Python check kept), and `bench-judge` proving the hardware
gate (`accept-3d-production` on llvmpipe evidence =
`awaiting_hardware`, never a pass, never a number).
**GREEN — CI run 49172360704 on `7a8e09d`, all three jobs**
(core build/test/render, editor Tauri+React, web wasm);
1,485 Rust test results in the core job, 28 editor-bridge,
435 vitest, 24 node web tests. Eight fix rounds preceded
it (fmt diffs applied from CI logs, `check_observability`
import, clippy type-complexity/bool-assert/unused-imports/
large-enum-variant boxing, deep_schema cycle-test key
order); no gate loosened, golden unchanged. Merged to main
as `d176911`.

### Counting method (conservative, execution instances; deep pack audited to zero)

Newly counted: **22 execution instances**, each wired and
CI-tested on the green run above, in areas Phase C counted
as zero (no double count with its 265 or Phase B's 724):

| Instance | Count | Evidence |
| --- | ---: | --- |
| Actuator execution (16 mutating pack commands) | 16 | plan/commit/undo against typed `PackState`; coverage test actuates all 16 from real handler records and undoes to default; session dispatch commit path live |
| Execution hosts | 5 | loopback transport, journal file, worker loop, declarative plugin host, subprocess plugin host (API gate) — real socket/file/subprocess I/O in tests; transport/worker/journal also exercised by `host check` in CI |
| Panel dispatch newly wired in App | 1 | production social-preset delivery via translator + real confirmation + project context (pipeline-cancel/script-run were Phase C; retry/plugin translations exist and are tested but block in this shell for missing context, so they count zero) |

1,559 + 22 = **1,581 / 10,000**. These are execution
instances, not whole-workstream or dimension-cell closure.

**Deep pack audit — 0 of 4,085 counted, deliberately.**
`mega/d-deep` claims 4,085 model-evidence cells (31
dimensions x 160 workstreams, prior-claimed excluded)
where a generic dimension engine passes a canonical
conformance input. Audited against the required proof in
`analysis/plan-3/00-dimensions.md`, that evidence is
circular per cell: the canonical input is generated from
the same domain profile the checker validates against, so
the loop proves each engine accepts its own canonical
record and rejects its negative cases — engine
self-consistency, not a workstream's outcome paragraph
(D01), versioned schema (D02), measured performance budget
(D12: ceilings, no measurement), accessibility surface
(D17), distributed surface (D32), backup writer (D39), or
any other dimension's required proof for that workstream.
No cell in the 4,085 is promoted. The engines are merged,
wired and CI-tested as infrastructure for future
per-workstream evidence; promotion needs real
workstream-specific inputs, hosts, measurements and
verdicts, cell by cell.

Counted as **zero** in this round, deliberately: the deep
pack's 4,085 claimed cells (above); perf hooks / GPU-plan
consumer / timestamp plan (wired adapters/judges with unit
tests, but no eval/render-loop call sites with a real
clock, no wgpu `QuerySet` creation/readback, no wgpu
submission consuming the plan yet); bench/golden judges
beyond the CI gate instances already existing (goldens
themselves were counted in earlier phases; hardware
baselines remain `AwaitingHardware`); Plan 2 WS16-20 whole
items RM-1751..2000 (hosts/actuators advance them, items
stay partial); WASM plugin runtime and OS confinement
(not built; subprocess remains an API gate, not a
sandbox).

### Remaining / blocked

- Host bindings: a `JobSource` over transport + journal,
  worker CLI/session/MCP surfaces beyond `host check`,
  parallel multi-slot worker execution, snapshot writer,
  remote (non-loopback) transport with TLS/auth (explicitly
  not this transport), plugin WASM runtime / OS
  confinement, editor consumption of declarative panels.
- Actuator consumers: pipeline worker leasing `Queued`
  pack jobs, delivery encoder executing chunk plans,
  server-config enforcement of security grants,
  plugin/script sandbox enforcement, renderer consumption
  of facial poses and perf/web-quality settings, editor
  consumption of layout, pack-undo surface (machinery
  tested, no registry/MCP command yet), `ToneMapping`
  AgX/Neutral variants, authored facial-pose project field.
- Panel context sources: pipeline job specs by id and
  plugin lifecycle states in the editor shell (retry and
  plugin enable/disable block until then); panel payloads
  for the 8 blocked actions.
- Perf execution: hooks in eval/render loops with a real
  clock, wgpu timestamp query creation/readback, GPU
  submission consuming `exec_gpu_plan`, measured bench
  samples fed to the judge (per-frame, not aggregates),
  per-workstream golden producers beyond the 3 live frames.
- Deep promotion: per-workstream evidence for the 4,085
  model-claimed cells (real inputs/hosts/measurements),
  plus D04-D08/D21-D30/D47-D50 dimensions.
- Real-device/external proof (user's): Vega 7 real-GPU
  render and performance numbers, real-display Tauri editor
  verdict (incl. Packs tab + panel dispatch status text),
  WebGPU pixels, XR/mobile/thermal, screen-reader pass.
- External services: signing keys/first tagged release (no
  release tagged in Phase D), marketplace/registry, CDN/
  hosted services, DCC bridges (Blender absent on runner),
  encoders for KTX2/Basis/ASTC.
- Product promotion remainder: README rewrite,
  installer/container/package-manager channels, doc-check
  CI automation beyond the promotion-gate test.

## Phase E — per-workstream evidence + host bindings integration (387 cells + 7 instances newly counted)

Four writer branches off main `0487a33` merged into
`mega-phase-e` (`beb1e9f`), then wired centrally: evidence
modules declared in rm-session (`evidence_ab_catalog/
validate`), rm-render (`evidence_cd_render/perf_golden`),
rm-animation (`evidence_cd_rig`), rm-web
(`evidence_ef_catalog/context`) and binding consumers in
rm-distributed (`bind_coordinator/job_source`) and
rm-session (`bind_worker_lease/delivery_encoder/
grant_enforcement`). Integrator audit tests verify in CI
that every C+D D02/D09 path+symbol and D26 doc resolves in
the tree, every E+F D26 doc exists, and every A+B D27 claim
is runnable-flagged with real registry-command/builtin refs
(the A+B validators check commands, builtins, error codes
and schema versions against the live host bindings).
`App.tsx` now caches the last `pack_state` from pack_command
outcomes and feeds `buildPanelDispatchContext` into panel
dispatch, so pipeline retry and plugin enable/disable
translate from real session state (grant-first plugins with
lifecycle null still block honestly). `rustmotion host
check` gained a bindings exercise: coordinator +
`TransportJobSource` over a real loopback Connection pair
with real journal files on both sides driving `WorkerHost`
claim -> execute -> report (2 jobs), plus the session
bindings over a real `PackState` (lease book
lease/heartbeat/finish, delivery chunk-plan execution,
grant enforcement + check side); the encoder/enforcer are
recording injected IO — no codec ran, no server config was
written, and the host-check JSON says so.
**GREEN — CI run 49179755710 on `abfee5e`, all three jobs**
(core build/test/render, editor Tauri+React, web wasm);
1,552 Rust test results in the core job, 28 editor-bridge,
450 vitest, 24 node web tests. Five fix rounds preceded it
(fmt from CI log + EF thin fields, clippy chars_next_cmp,
test-helper shadowing + is_multiple_of, fmt, host-check
grant capability); no gate loosened, golden unchanged.
Fast-forwarded to main as `abfee5e`.

### Counting method (conservative; claims audited vs 00-dimensions proof + prior counted)

Newly counted: **394** = 387 dimension cells + 7 execution/
panel instances, each wired and CI-tested on the green run
above, no double count with Phase B's 724, Phase C's 265 or
Phase D's 22:

| Slice | Counted | Basis |
| --- | ---: | --- |
| A+B evidence (165 claimed) | 125 cells | D01 19, D02 7, D03 24, D09 20, D10 4, D26 17, D27 34; prior Phase B dims excluded by validator-enforced disjointness; D27 counted only where runnable refs verified against live registry/builtins in CI |
| C+D evidence (360 described) | 154 cells | D01/D02/D03/D09/D10/D26 only: C 120 (render counted zero in Phase B) + D 34 (120 minus 86 already counted in Phase B's rig 172) |
| E+F evidence (320 described) | 108 cells | D01 40 + D26 40 (doc paths CI-verified) + D02 28 (schema names that are real code symbols; 12 catalog-only schema names excluded) |
| Binding consumers | 5 instances | coordinator, transport job source, session lease book, delivery encoder execution, grant enforcement — exercised in `host check` |
| Panel dispatch newly wired | 2 instances | pipeline retry + plugin enable/disable via cached pack_state context (Phase D counted production delivery only) |

1,581 + 394 = **1,975 / 10,000**. Remaining: 8,025.

Counted as **zero** in this round, deliberately: D50
ownership in all four packs (160 cells — owner is a named
role + runbook, not a named person; `00-dimensions.md`
requires a named owner, so D50 stays partial until the
human names owners); D12 performance in C+D (40 cells —
labelled `ModelNotMeasured` cost model, no measurement;
hardware numbers remain the user's Vega 7 PC / real
browsers); C+D D27 tutorials (40 — step data against real
symbols, not executed walkthroughs) and E+F D27 (40 — not
click-tested in the shipped UI); E+F D06 editor surface /
D30 web surface / D17 accessibility (120 — surface/a11y
contracts described per workstream, but not every surface
is wired and no screen-reader/real-display verdict exists;
Phase C's 12 panels + 25 web commands already counted the
real surfaces); C+D golden producers (specs only, D23 not
claimed) and perf-loop judge (no measured samples fed);
the 93 C+D cells overlapping Phase B's rig claims and the
12 E+F catalog-only D02 schemas above; Plan 2 WS16-20
whole items RM-1751..2000 (still partial).

### Remaining / blocked

- Named D50 owners (human decision) + runbook drills;
  D12 measured samples (per-frame, real hardware);
  D23 golden producers run + fixtures judged; D27
  tutorials executed end to end (C+D steps, E+F click
  tests); E+F D06/D30 surface wiring per workstream +
  D17 screen-reader pass.
- Binding consumers beyond host check: worker CLI/session/
  MCP surfaces, delivery through the real rm-encoding
  finishing encoder, grant enforcement against a real
  server-config host, `PackJobStatus` leased/completed
  variants, coordinator table rebuild from journal replay,
  remote (non-loopback) transport with TLS/auth, plugin
  WASM runtime / OS confinement (subprocess stays an API
  gate), parallel multi-slot worker pool, snapshot writer.
- Panel context: pack_state is cached only after a
  mutating apply in the same editor session; a state fetch
  on shell start and a `failed` job status from a worker
  host would make retry reachable earlier.
- Real-device/external proof (user's): Vega 7 real-GPU
  render and performance numbers, real-display Tauri
  editor verdict (incl. Packs tab + panel dispatch),
  WebGPU pixels, XR/mobile/thermal, screen-reader pass.
- External services: signing keys/first tagged release
  (no release tagged in Phase E), marketplace/registry,
  CDN/hosted services, DCC bridges (Blender absent on
  runner), encoders for KTX2/Basis/ASTC.
- Product promotion remainder: README rewrite,
  installer/container/package-manager channels, doc-check
  CI automation beyond the promotion-gate test.

## Phase F — remaining-dimension evidence + real hosts integration (595 cells + 45 instances newly counted)

Four writer branches off main `38dd7bb` merged into
`mega-phase-f` (`a68a26c`), then wired centrally: evidence
modules declared in rm-session (`evidence2_ab_catalog/
validate`), rm-render (`evidence2_cd_render/sim`),
rm-animation (`evidence2_cd_rig`), rm-web
(`evidence2_ef_catalog/surface`) and real-host modules in
rm-session (`bind2_encoder_adapter/pack_job_status/
server_config`) and rm-distributed
(`bind2_journal_rebuild/worker_cli`). `EfSurfacePanel`
mounted in the App Packs tab renders all 40 E+F
`resolveSurface` plans live (panel/readonly/blocked with
typed code + fallback, ARIA role + EN/BN label, lang/dir,
keyboard contract, reduced-motion duration; SSR-tested EN
Tauri + BN browser). `rustmotion host check` gained a
bind2 exercise: real FFmpeg chunk encode through
`FinishingChunkEncoder::real` (2 preview chunks, 6,634
bytes, libx264 receipts), server-config enforcement over a
real config file (enforce 3 grant sets, reload + check,
revoke + deny), coordinator rebuild from a real journal
file (submit/cancel, reopen, strict rebuild, seed fresh
coordinator, claim), pack-job status overlay over a real
lease book, and the worker CLI arm spawned as
`rustmotion host worker run` against a loopback
coordinator (top-level `worker` is the Wave 5 queue
surface, so the arm lives under `host`; remote
coordinators refused, executor is echo — no render job
claimed). **GREEN — CI run 49189065442 on `5b53743`, all
three jobs** (core build/test/render, editor Tauri+React,
web wasm); 1,602 Rust test results in the core job, 28
editor-bridge, 465 vitest, 24 node web tests. Five fix
rounds preceded it (fmt from CI logs, EF catalog double
commas + F04 BN label, worker-arm collision, clippy
derive-Default/field-reassign, WorkerCliError mapping);
no gate loosened, golden unchanged. Fast-forwarded to
main as `5b53743`.

### Counting method (conservative; claims audited vs 00-dimensions proof + prior counted)

Newly counted: **640** = 595 dimension cells + 45 mounted/
execution instances, each wired and CI-tested on the green
run above, no double count with Phase B's 724, Phase C's
265, Phase D's 22 or Phase E's 394:

| Slice | Counted | Basis |
| --- | ---: | --- |
| A+B evidence (285 claimed) | 277 cells | Remaining dims D08/D11/D13–D16/D18–D20/D22/D24/D25/D28/D31/D33–D35/D37–D46/D48/D49 with live-validated path+symbol refs, registry commands and builtins; prior Phase B dims validator-disjoint, Phase E dims outside the slice |
| C+D evidence (132 claimed, range 121–132) | 118 cells | C 82 + D 36: D11/D21/D25 for C, D23 non-table golden producers executed in CI (40 producers, deterministic), D13/D34/D35 extras, D25 for D; adjudicated below the writer range |
| E+F evidence (200 claimed) | 200 cells | D03/D09/D10/D11/D21 x40: concrete per-workstream rows (panel/refs/EN+BN label/fallback/keyboard) with identity, validation, EF2_* taxonomy, determinism hash and unit tests in TS + Rust mirror |
| E+F surface mounting | 40 instances | One mounted `resolveSurface` plan per E+F workstream in the shipped Packs tab (D06/D17/D30 jointly per surface), not 120 cells |
| Real hosts (G+H) | 5 instances | Finishing encoder adapter (real FFmpeg), server-config enforcer (persisted file), journal rebuild + seed, pack-job status overlay, worker CLI arm (spawned run) — exercised in `host check` |

1,975 + 640 = **2,615 / 10,000**. Remaining: 7,385.

Counted as **zero** in this round, deliberately: A+B D17
accessibility (5 — refs are Unicode-safety tests, not a
mounted accessibility surface; D06/D17/D30 count only
mounted instances) and A+B D23 golden fixtures (3 — cited
tests are not golden fixtures); C+D table-only D23 (8 —
image/frame goldens awaiting human/hardware verdict) and
C+D D12 performance (6 — no measured per-frame samples
were fed to the judge in CI, synthetic vectors are not
measurements, and 3 overlap Phase B cost-model claims;
hardware numbers remain the user's Vega 7 PC); E+F
D06/D17/D30 as 120 dimension cells (40 mounted instances
counted instead; screen-reader/real-display verdicts are
the user's); G+H 37 cell evidences as dimension cells
(5 execution instances counted instead, 27 overlap prior
claims); D50 ownership (still role + runbook, not a named
person); Plan 2 WS16–20 whole items RM-1751..2000 (still
partial).

### Remaining / blocked

- Named D50 owners (human decision) + runbook drills;
  measured D12 samples fed to the C+D judge (per-frame,
  real hardware for C19/C20); table-only D23 image/frame
  goldens judged; D27 tutorials executed end to end.
- Host adoption beyond host check: `PackJobStatus2`
  inside `PackJobState`, `Coordinator::restore` for
  leased/completed/cancelled jobs, worker render-job
  executor kind, live drain signal channel, remote
  (non-loopback) transport with TLS/auth, plugin WASM
  runtime / OS confinement (subprocess stays an API
  gate), parallel multi-slot worker pool, snapshot
  writer, chunk concatenation/audio slicing.
- Real-device/external proof (user's): Vega 7 real-GPU
  render and performance numbers, real-display Tauri
  editor verdict (incl. Packs tab + E+F surface panel),
  WebGPU pixels, XR/mobile/thermal, screen-reader pass.
- External services: signing keys/first tagged release
  (no release tagged in Phase F), marketplace/registry,
  CDN/hosted services, DCC bridges (Blender absent on
  runner), encoders for KTX2/Basis/ASTC.
- Product promotion remainder: README rewrite,
  installer/container/package-manager channels, doc-check
  CI automation beyond the promotion-gate test.

## Phase G — adoption hosts, golden recording, cell-grade surfaces (302 newly counted)

Four writer branches off main `0503e37` merged into
`mega-phase-g`, then wired centrally: A+B seeded-envelope
models (`evidence3_ab_*` in rm-session), C+D golden
recording + measured bench (`evidence3_cd_golden/bench`
in rm-render, `evidence3_cd_rig` in rm-animation), E+F
cell-grade + remaining tranche (`evidence3_ef_*` in
rm-web, TS mirrors in editor), G+H adoption
(`bind3_pack_job_adoption/ws16_20_catalog` in
rm-session, `bind3_coordinator_restore/worker_executors/
worker_drain` in rm-distributed). `rustmotion host check`
gained three exercises: bind3 (pack-job adoption from a
real `PackState` and `LeaseBook` — completed, leased and
cancelled rows adopted, leased row finished through the
book; coordinator restore from a real journal file with
queued/leased/completed/cancelled surviving restart,
restored holder reporting and the queued job claiming;
`encode_chunk` executor dispatch whose handler ran the
real FFmpeg finishing encoder, 2,483 bytes; live drain
signal file obeyed), cd3 (all 40 golden producers
recorded into versioned manifests at the CI commit,
serialize/parse/judge Match, 8 table-only records
labelled; measured software bench samples, warmup 5 /
measured 60, for the three new-claim D12 cases — all
Pass with ready provenance on AMD EPYC 7763, p95
0.013/0.163/0.283 ms, RSS 16 MiB, software-labelled, not
GPU performance), and ab3 (A+B validators, live host
bindings and tutorial execution for all 40 workstreams,
0 issues). `EfSurfacePanel` now also mounts the 120
separated D06/D17/D30 cell-grade records, the D16 status
snapshot and 40 per-workstream D34 low-resource plans.
**GREEN — CI run 49199966425 on `e4b501d`, all three
jobs** (core build/test/render, editor Tauri+React, web
wasm); 1,668 Rust test results in the core job, 28
editor-bridge, 480 vitest, 24 node web tests. Six fix
rounds preceded it (fmt from CI log + F07 progressbar
role allowlist, fmt, clippy Default, clippy unused
import, clippy doc-continuation/clone_on_copy, bench
hardware-adapter rejection); no gate loosened, golden
statistics unchanged. Fast-forwarded to main as
`e4b501d`.

### Counting method (conservative; generic-envelope claims audited to zero)

Newly counted: **302**, each wired and CI-tested on the
green run above, no double count with prior phases:

| Slice | Counted | Basis |
| --- | ---: | --- |
| A+B evidence (851 claimed) | 0 | Generic seeded envelope: one model set seeded with workstream id/title/host command; golden hash is of the seed, tutorial steps are generic, host command is resolved but never executed. Circular per cell like the Phase D deep pack (0 of 4,085); machinery merged and CI-tested as infrastructure only |
| C+D evidence (240 claimed, range 121–240) | 121 cells | Floor of the writer range: D22 integration x40 (produce/record/serialize/parse/judge over each workstream's real producer row, host-check archived), D24 property sweeps x38 (seeded manifest sweeps over real rows; D04/D13 prior-counted excluded), D49 proof artifact x40 (recorded manifests + report lines archived in host-check JSON at the CI commit), D12 x3 (C09/C10/D18 measured Pass with ready provenance, above) |
| E+F D06/D17/D30 (120 claimed) | +80 net | Separated per-dimension records (component/editable/matrix; ARIA role/EN+BN label/dir/keyboard; tier matrix/fallback/typed codes) mounted in the Packs tab; the 40 Phase F joint instances are retired, never counted on top |
| E+F remaining tranche (320 claimed) | 80 cells | D24 x40 (seeded property sweep over the real surface resolver with per-workstream coverage) + D34 x40 (per-workstream named low-resource loss plans, mounted in the panel) |
| G+H adoption | 4 instances | Adoption book finish, journal restore report/claim, real-FFmpeg encode executor, drain signal — exercised in `host check` |
| Plan 2 WS16–20 whole items | 17 items | Ready-candidates re-checked row by row against wired CI-tested code/docs in main: RM-1754, RM-1764, RM-1792, RM-1795, RM-1857, RM-1858, RM-1869, RM-1885, RM-1895, RM-1902, RM-1903, RM-1950, RM-1956, RM-1975, RM-1984, RM-1985, RM-1987 |

2,615 + 302 = **2,917 / 10,000**. Remaining: 7,083.

Counted as **zero** in this round, deliberately: all 851
A+B seeded-envelope cells (above; D32/D36/D42/D47 were
already unclaimed there); C+D D15 provenance x40 and D20
migration x39 (manifest-generic, not per-workstream
proof) and D27 tutorials x40 (generic
produce/record/judge steps, not new-user walkthroughs —
Phase E/F precedent); table-only D23 x8 (table hash
recorded, image/frame verdict still human/hardware);
C19/C20 hardware D12 (Vega 7 PC / real browsers); E+F
D13/D15/D16/D20/D36/D44 x40 each (240 — bounded-cache,
provenance-chain, snapshot, evidence-migration,
telemetry-gate and privacy logic are generic models with
per-workstream profile constants, not enforced or
executed on the real surface; D36 has no transport, as
in A+B); G+H cell evidences as dimension cells (overlap
prior claims; 4 execution instances counted instead);
WS16–20 remainder (102 partial, 115 model/docs, 16
blocked, each gap named in `docs/mega/g-gh-evidence.md`);
D50 ownership (still role + runbook, not a named
person).

### Remaining / blocked

- Per-workstream A+B evidence with real inputs/hosts/
  measurements for the 851 envelope-claimed cells (plus
  D32 distributed dispatch, D36 telemetry transport,
  D42 DCC exchange, D47 release proof); named D50
  owners; table-only D23 image/frame goldens judged;
  D27 tutorials executed end to end.
- Host adoption beyond host check: `PackJobStatus2`
  inside the live `PackJobState`, `Coordinator::restore`
  as the live coordinator's storage, real `render_chunk`
  handler registration + `--executor` selection, drain
  poll in the worker loop, remote (non-loopback)
  transport with TLS/auth, plugin WASM runtime / OS
  confinement, parallel multi-slot worker pool, snapshot
  writer, chunk concatenation/audio slicing.
- E+F enforcement: D13 cache bounds, D15 provenance,
  D20 migration, D36 telemetry and D44 redaction wired
  into the real surface before those cells count.
- Real-device/external proof (user's): Vega 7 real-GPU
  render and performance numbers, real-display Tauri
  editor verdict (incl. Packs tab cell records),
  WebGPU pixels, XR/mobile/thermal, screen-reader pass.
- External services: signing keys/first tagged release
  (no release tagged in Phase G), marketplace/registry,
  CDN/hosted services, DCC bridges (Blender absent on
  runner), encoders for KTX2/Basis/ASTC.
- Product promotion remainder: README rewrite,
  installer/container/package-manager channels, doc-check
  CI automation beyond the promotion-gate test.

## Fix phase Domain A — Agentic Studio RM-2001..3000 (330 newly counted)

User order 2026-12-14: CI on, domain by domain. Merged
`mega/w-a` (348 written) + `mega/h-a` (220 claimed) into
`fix/domain-a`, wired `proof_a_*` + `write_a_*` +
`domain_a_registry` into rm-session. **GREEN — CI run
49230607813 on `3b368e7`, all three jobs** (core, editor,
web); 2,040 core Rust tests (+372), 28 editor-bridge,
480 vitest, 24 node web. Two fix rounds (clippy; proof
pins). Fast-forwarded to main as `3b368e7`. Audit:
`docs/mega/fix-a-audit.md`.

Newly counted: **330** of 568 candidates (h-a 198/220,
w-a 132/348), Phase G precedent applied. Zeroed:
external-surface D30/D32/D36/D47/D50 x20 each + D42 x18
(local models, no real surface); invented-surface w-a
D29/D45/D46/D41/D28/D20/D17; h-a D17 x10, D27 x5,
D35 x4, D34 x2, D43 x1. Blocked-human: D50 named
owners; blocked-external: browser host, worker
transport, telemetry sender, DCC exchange, signing/tag.
Counted w-a engines are CI-tested but not yet enforced
in the live session command path.

2,917 + 330 = **3,247 / 10,000**. Remaining: 6,753.

## Fix phase Domain B — RMScript RM-3001..4000 (214 newly counted)

Merged `mega/w-b` (330 written) + `mega/h-b` (282
claimed) into `fix/domain-b`, wired 9 modules +
`domain_b_registry` into rm-script. **GREEN — CI run
49235458468 on `323f348`, all three jobs**; 2,072 core
Rust tests (+32), 28 editor-bridge, 480 vitest, 24 node
web. Two fix rounds (clippy; B06 elbow pin + real LSP
mid-character Bangla byte-offset panic fixed with
regression test). Fast-forwarded to main as `323f348`.
Audit: `docs/mega/fix-b-audit.md`. Domain A ledger
confirmatory CI 49233301665 also success.

Newly counted: **214** (h-b 208/282, w-b 6/330).
Partition: prior 368 + claimed 282 + written 330 +
D50 open 20 = 1,000. Decisive audit finding: w-b
engines are fed template strings, not real subjects —
generic envelope per Phase G precedent, counted only
where a real surface executes (6 cells). Zeroed 398.
Blocked-human: D50 named owners; blocked-external:
browser host, worker transport, telemetry, DCC,
signing/tag.

3,247 + 214 = **3,461 / 10,000**. Remaining: 6,539.

## Fix phase Domain C — 3D/Render RM-4001..5000 (75 newly counted)

Merged `mega/w-c` (676 written) + whole `mega/h-cdef`
into `fix/domain-c`; wired write_c_* (rm-core/rm-render),
proof_cdef_cd (rm-render), proof_cdef_enforce (rm-web +
editor TS), `domain_c_registry`. D/E/F h-cdef slices
landed wired but UNCOUNTED pending their audits.
**GREEN — CI run 49240379859 on `67fdbae`, all three
jobs**; 2,128 core Rust (+56), 488 vitest (+8), 28
editor-bridge, 24 node web. Two clippy fix rounds.
Fast-forwarded to main as `67fdbae`. Audit:
`docs/mega/fix-c-audit.md`.

Newly counted: **75** of 736 candidates (h-cdef C
D15x20+D20x20=40, D27 zero; w-c D34x17+D35x18=35).
Partition: prior 264 + claimed 60 + written 676 =
1,000. Decisive finding: w-c session commands are 60
invented names over generic template state — zeroed
like w-b. Zeroed 661. Blocked-human 30: D50x20, D12
C19/C20 hardware, D23 table-only x8.

3,461 + 75 = **3,536 / 10,000**. Remaining: 6,464.

## Fix phase Domain D — Rig/Anim/Sim RM-5001..6000 (58 newly counted)

Merged `mega/w-d` (699 written) into `fix/domain-d`;
wired 20 write_d_* modules (rm-character/animation/
core) + `domain_d_registry`. h-cdef D slice (32
claimed) already wired from Domain C, entirely inside
the 699 — deduplicated. **GREEN — CI run 49247410640
on `a54fbea`, all three jobs**; 2,390 core Rust tests
(incl. 260 write_d). Four fix rounds (compile, clippy,
IK probe, tier monotonicity). Fast-forwarded to main.
Audit: `docs/mega/fix-d-audit.md`.

Newly counted: **58** (h-cdef D15x11 + D20x10;
w-d D34x19 + D35x18). Partition: prior 301 + written
699 = 1,000. w-d is one template over invented record
state — zeroed like w-b/w-c except dimension-true
plans. Zeroed 641. Blocked: D50 owners, external
surfaces, D12 hardware legs.

3,536 + 58 = **3,594 / 10,000**. Remaining: 6,406.

## Fix phase Domain E — Editor/HCI RM-6001..7000 (60 newly counted)

Merged `mega/w-e` (640 written) into `fix/domain-e`;
mounted h-cdef `SurfaceGate` in the live EfSurfacePanel
(Packs tab) — answering the Phase G objection — plus
`domainERegistry` partition enforcement. **GREEN — CI
run 49252130545 on `71446be`, all three jobs, first
push**; 519 vitest (+31), 2,389 core Rust, 28
editor-bridge. Fast-forwarded to main. Audit:
`docs/mega/fix-e-audit.md`.

Partition corrected: prior-full 240 (12 dims, not 18)
+ h-cdef E 100 + D16x20 + w-e 640 = 1,000; 14 prior
D02 cells inside w-e never recounted. Newly counted:
**60**, all h-cdef E after adoption (D13x20 memory
admission, D15x20 provenance, D44x20 redaction;
D20/D36 zero). w-e counted 0/640 — pure judges over
one profile catalog, invented surfaces, D35 single
template. Zeroed 686.

3,594 + 60 = **3,654 / 10,000**. Remaining: 6,346.

## Fix phase Domain F — Web/XR RM-7001..8000 (60 newly counted)

Merged `mega/w-f` (760 written) into `fix/domain-f`;
wired write_f_* into rm-web + registry, web node test
added to CI list. **GREEN — CI run 49257959839 on
`a5b61fa`, all three jobs**; 2,423 Rust unit tests,
519 vitest, 27 node web. Two fix rounds (fmt, clippy).
Fast-forwarded to main. Audit: `docs/mega/fix-f-audit.md`.

Partition: prior-full 240 + written 760 = 1,000;
h-cdef F claim (100) inside the 760; 14 prior D02
never recounted. Newly counted: **60** (h-cdef F
D13/D15/D44 x20 under live SurfaceGate mount; D20/D36
zero, E precedent). w-f outside h-cdef 0/660 —
invented surfaces + generic models. Zeroed 686.
Blocked: D50 owners, D12/D23/D31 hardware/image,
WebXR device, telemetry transport, DCC, release.

3,654 + 60 = **3,714 / 10,000**. Remaining: 6,286.

## Fix phase Domain G — Production/Cloud RM-8001..9000 (47 newly counted)

Merged `mega/w-g` (807 written) + `mega/h-gh` bind4
into `fix/domain-g`; wired write_g/bind4 + domain_g
registry. Genuine host adoption: `host worker run`
drain-poll + `--executor`, real render_chunk loopback
dispatch, signal drain, LiveCoordinator journal
storage, Session adopted pack state. **GREEN — CI run
49267522440 on `bd8757a`, all three jobs**; 2,509 core
Rust, 519 vitest, 27 node web. Five fix rounds (incl.
real WorkerHost double-count bug). Fast-forwarded to
main. Audit: `docs/mega/fix-g-audit.md`. H slice of
h-gh wired-uncounted for Domain H.

Newly counted: **47** = G cells 39 (D01x20 + D34x19)
+ WS16 items 4 (RM-1751/1756/1774/1800; WS17 0/50)
+ execution instances 4. Partition: prior 193 +
written 807 = 1,000. Zeroed 768 G cells.

3,714 + 47 = **3,761 / 10,000**. Remaining: 6,239.

## Fix phase Domain H — Trust/Ecosystem RM-9001..10000 (55 newly counted, FINAL domain)

Merged `mega/w-h` (1,000 written incl. prior claims)
into `fix/domain-h`; wired write_h_* (rm-core/rm-plugin)
+ domain_h registry (SBOM from real Cargo.lock in
host check). **GREEN — CI run 49276221583 on
`6856f26`, all three jobs**; 2,549 core Rust (+40),
519 vitest, 27 node web. Three fix rounds (fmt,
clippy, genuine budget-boundary bug). Fast-forwarded
to main; no tag taken (v0.2.0 = user's decision).
Audit: `docs/mega/fix-h-audit.md`.

Partition: prior 84 + candidates 916 = 1,000; h-gh H
slice zero cells (adoption already counted in G).
Newly counted: **55** = H cells 52 (D01x15 authored
scope, D26x17 real docs, D34x20 authored fallback
plans) + WS18 items 3 (RM-1873/1888/1894). Zeroed
864 H cells.

3,761 + 55 = **3,816 / 10,000**. Remaining: 6,184.

## Fix phase complete — remaining work

All domains A-H integrated, wired, CI-green, audited:
A330 B214 C75 D58 E60 F60 G47 H55 = 899 newly counted
this phase (2,917 -> 3,816). Every cell's code exists
and is CI-tested; the 6,184 remaining need adoption,
not more model writing: real-subject replacement for
template engines, surface wiring (session/RMScript/
MCP/editor/CLI/web) + live-path enforcement, named
D50 owners/drills, external transports/services
(telemetry, marketplace, DCC, signing/tagged release,
hosting), measured D12 + table D23 verdicts, and
real-device proof on user hardware (Vega 7, display,
browser, a11y/RTL). Main green; golden unchanged
through Domain H.

## Adoption Wave 1 — surfaces A-D

CI run 49298699080 success on 598af4e, all three jobs;
golden unchanged. Real surfaces executed per workstream:
A41 (D29 CLI/D45 registry pin/D41 plugin/D28 templates),
B83 (D04/D07/D29/D05/D02/D03/D10; RM-3705/3805/3779
trimmed by coordinator), C91 (D04/D07/D29/D05/D06),
D92 (D04/D07/D29/D05/D06). Newly counted: **307**.
3,816 + 307 = **4,123 / 10,000**. Remaining: 5,877.
Audits: docs/mega/adopt-{a,b,c,d}-wave1.md; map:
docs/mega/adoption-map.md. Also fixed: script integral
numbers deserialize into u32 edit fields.

## Adoption Wave 2 — surfaces E-H

CI run 49310719887 success on 7e8d594, all three jobs;
golden unchanged. E112 F93 G103 (incl RM-1780) H85
(H10 D29 host-check trimmed: loopback timeout in-process).
Newly counted: **393**. 4,123 + 393 = **4,516 / 10,000**.
Remaining: 5,484. Audits: docs/mega/adopt-{e,f,g,h}-wave2.md.

## Adoption Wave 3 — real-subject engines A-D

CI run 49326345129 success on cdbe4ec, all three jobs;
golden unchanged. A52 B167 C246 (16 conditional D12
trimmed: no archived bench report) D367. Newly counted:
**832**. 4,516 + 832 = **5,348 / 10,000**. Remaining:
4,652. Audits: docs/mega/adopt-{a,b,c,d}-wave3.md.
Live-path fixes: central capability gate in dispatch,
diff_merge full-map conflict bug.

## Adoption Wave 4 — real-subject engines E-H

CI run 49338645302 success on 559ecff, all three jobs;
golden unchanged. E340 F296 G360 H381. Newly counted:
**1,377**. 5,348 + 1,377 = **6,725 / 10,000**.
Remaining: 3,275. Audits: docs/mega/adopt-{e,f,g,h}-wave4.md.

## Adoption Wave 5 — leftovers A-H

CI run 49346940279 success on 10980c1, all three jobs;
golden unchanged. AB119 CD213 EF222 GH269 (D32 loopback,
D36 consent telemetry, D42 round-trips, D41 hooks, D12
software samples, D02/D03/D10/D22/D24/D25/D26/D28/D45).
Newly counted: **823**. 6,725 + 823 = **7,548 / 10,000**.
Remaining: 2,452. Audits: docs/mega/adopt-{ab,cd,ef,gh}-wave5.md.

## Adoption Wave 6 — D50 owners/drills + remaining surfaces

CI run 49355347326 success on 4837930, all three jobs;
golden unchanged. D50 role-owner+drill 155, surfaces 338
(D17 mounted EN/BN 102, D25 named CI gates 60, D28 31,
D30 40, D41 hooks, D46). Newly counted: **493**.
7,548 + 493 = **8,041 / 10,000**. Remaining: 1,959.
Audits: docs/mega/adopt-{d50,surfaces}-wave6.md.
Note: D50 counted as named ROLE owner + executed drill;
named-person reading remains user's to overrule.

## Adoption Wave 7 — final A-H sweep

CI run 49360119693 success on 3a24ff4, all three jobs;
golden unchanged. Firm 92 (C D37-D40, G D11/D09) +
conditional 120 (D30 C/D/G/H, D31 C/H, same adjudication
as Wave 6). Newly counted: **212**. 8,041 + 212 =
**8,253 / 10,000**. Remaining: 1,747 (A-H 526:
blocked-human 304, external 42, shared-surface-first
180; RM-1..2000 1,221). Pool: docs/mega/remaining-pool-wave7.md.

## Adoption Wave 8 — Plan1/2 sweep + shared surfaces

CI run 49365776167 success on 4e3f0ce, all three jobs;
golden unchanged. Plan 1+2 sweep 501 (484 firm + 17
new-engine; source-verified class flagged) + shared
surfaces 149 (D05/D04/D07/D06/D28/D29/D35/D45/D46;
module-executed, live wiring instructions in doc).
Newly counted: **650**. 8,253 + 650 = **8,903 / 10,000**.
Remaining: 1,097. Ledger-unit discrepancy (189
instance units) documented in adopt-plan12-wave8.md.

## Adoption Wave 9 — Plan1/2 shared pool + A-H remainder

CI run 49385795126 success on 523e045, all three jobs;
golden unchanged. Plan1/2 (a') 754 (569 engine + 185
surface, surface trimmable wholesale) + A-H 31
(D20 x19, H D09 x6, H D21 x6). Newly counted: **785**.
8,903 + 785 = **9,688 / 10,000**. Remaining: 312
ledger units. Enumerated remaining: Plan1/2 155
(blocked 64, external 70, shared 21) + A-H 346
(blocked 304, external 42); 189 instance-unit
discrepancy documented in adopt-plan12-wave8.md.
All remaining are blocked-human/external/shared-file
product work — no CI-closable cells left.

## Final product-work wave — shared-file pool

CI run 49406602819 success on `d8a0a1f`, all three jobs;
golden unchanged. The 21 zeroed-shared Plan 1/2 items
closed (build verb, rm-sdk, GPU timestamps, shader
hot-reload, multi-camera, compositor parity, encoder
preview, perf breakdown, device benchmark, CPU/GPU
comparison, vuln policy, README x3, RMScript WASM,
canvas/offscreen, video import, browser editor, binary
sizes, WASM budgets, WASM plugins) + Wave 8 shared-surface
live wiring steps 2-8 (already counted, now live).
Newly counted: **21**. 9,688 + 21 = **9,709 / 10,000**.
Remaining: 291 ledger units; enumerated Plan 1/2 134
(blocked 64, external 70) + A-H 346 (blocked 304,
external 42); 189 instance-unit discrepancy documented.
Audit: docs/mega/final-product-wave.md. Everything left
needs user decisions, hardware verdicts, or external
services — no CI-closable cells remain.

## Local-first external substitutes wave

CI run 49462231903 success on 9d2bbfe, all five jobs
(incl. new local-first-dist Docker/packaging job);
golden unchanged. 33 Plan 1/2 external items closed in
honest local/loopback form (D32/D36 precedent: real
execution, loopback/local only, non-loopback refused,
limit stated): telemetry/crash 4, object storage 7
(S3-shaped multipart locally, not AWS/SigV4),
marketplace/local-index 8, streaming/share/webhook/API
8, offline docs/distribution 6. Unclaimed: RM-0987,
RM-1977 (registry publishing), RM-1988 (partner marks).
Newly counted: **33**. 9,709 + 33 = **9,742 / 10,000**.
Remaining: 258 ledger units. Audit:
docs/mega/local-first-wave.md. Tag/signing deferred by
user 2026-12-15; Blender D42 per-workstream wave in
progress on wave/blender-d42.

## Blender D42 per-workstream wave

CI run 49463491224 success on 571752e, all jobs;
blender-dcc job ran 36/36 distinct per-workstream
subjects (G03-G20, H01-H07/H09-H13/H15-H20) through
real Blender 4.2.23 headless: bridge export, CLI
inspect/import/validate/convert, import back, exact
stats agreement, digest-bound proof per cell, pairwise
distinctness asserted. Coordinator adjudication: 32
counted firm; weakest four (G10 RM-8492 cost, H09
RM-9442 governance, H19 RM-9942 adoption, H20 RM-9992
research — visualisation scenes, no genuine DCC aspect)
left unclaimed pending user ruling. F16/F18 D42 remain
blocked-external (XR/streaming). Named loss: RustMotion
converted GLB does not preserve glTF extras (0/36).
Newly counted: **32**. 9,742 + 32 = **9,774 / 10,000**.
Remaining: 226 ledger units. Audit:
docs/mega/blender-d42-wave.md.
