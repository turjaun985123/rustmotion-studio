# Adoption Wave 3, Domain C — template-fed engines fed real render state

Base: main `8e700a8`, counted 4,123/10,000. Scope: the
315 template-fed zeroed cells in `docs/mega/fix-c-audit.md`
(D08/D14/D16/D17/D18/D19/D31/D33/D37/D38/D39/D40/D43/D44/
D48 ×20, D13 ×15) plus D27/D28/D41/D45/D46 ×20 and D12
×16 software (C09/C10 prior-counted Phase G, C19/C20
hardware-blocked). In-scope pool 440 cells, partitioned in
code (`counted_ids_partition_against_in_scope_pool`):
**262 counted, 178 zero** — pending wiring + CI green on
the exact commit; nothing here is verified until then.
D12 ×16 is additionally conditional on a Pass verdict in
the archived CI bench report (below), so the unconditional
claim is 246 and the conditional total 262.

Files (new only):

- `crates/rm-session/src/adopt_c_wave3.rs` — subjects,
  engines, D45 pins, counted/zeroed tables, tests.
  Placed in `rm-session`, not `rm-render`: subjects are
  session dispatch outputs and D14/D28/D41 execute through
  the session/plugin hosts `rm-render` cannot reach.
- This doc (includes the D27 tutorial).

## Subjects (the anti-template evidence)

Each workstream's subject is the typed output of its
distinct real `COMMAND_REGISTRY` command from Wave 1
(`adopt_c_surfaces::SURFACE_CASES`; its per-workstream
typed checks run again here) dispatched on a shipped
example: scene-graph-showcase (C01/C02/C08/C09/C10/C20),
material-studio (C04–C07/C11/C14), sim-showcase
(C16/C17), fox-dialogue (C18), authored pack-inspect
values (C03 Fox.glb, C12 webgpu tier, C13 webgl2 contract,
C15 key-light colour, C19 playback budget). Output is
flattened to sorted `path = leaf` entries (array indices
kept, so node/pass/light identity survives) with a SHA-256
over the canonical form. Command, entries and hash are
asserted distinct across all 20 workstreams; every engine
below operates on those entries, never on catalog strings
or an amount map.

## Counted: 262 cells (246 + 16 conditional D12)

Full ×20 dimensions (RM-40xx..49xx step 50 per dimension,
exact ids in `COUNTED_IDS_C3`):

- **D08 import/export ×20** — versioned JSON manifest of
  the real subject entries with content hash and named
  losses (live jobs/selection/playhead dropped, stated);
  import re-canonicalizes and rejects tampering.
- **D14 security/capability ×20** — not a model: the
  subject command is dispatched under a read-only
  `Capabilities` grant; read-class commands succeed with
  their typed check, write-class (C07 `light_mixer_set`,
  C08 `viewport_frame`, C14 `post_stack_set`, C16
  `sim_emitter_set`) are denied `capability_denied` by the
  real dispatch path.
- **D16 observability ×20** — content-free metrics
  namespaced by the real command (entries, numeric count,
  bytes, numeric magnitude, per-section counts) plus an
  ok/degraded status line carrying the subject hash.
- **D18 undo/recovery ×20** — checksummed journal over
  subject canonical states: edit, undo to the exact
  original, redo, serialize/restore, torn-write checksum
  rejection.
- **D19 collaboration/diff ×20** — diff and 3-way merge
  over real entries; disjoint edits merge, both sides
  touching the same entry is a named conflict.
- **D33 cache/streaming ×20** — versioned content cache
  keyed by subject hash (stale version is a miss) and
  bounded-chunk streaming that reassembles byte-identical.
- **D43 asset pipeline ×20** — subject bound to a real
  referenced asset from the shipped `asset_list` inventory
  of its project (no-project subjects bind to their nearest
  shipped example); inventory SHA-256/size verified against
  the actual file bytes; relink by content hash.
- **D44 data privacy ×20** — minimized summary (counts +
  hash, no string leaf leaks), redacted canonical state
  (numeric magnitudes kept, string identity hash-tokened),
  retention expiry.
- **D48 acceptance demo ×20** — end-to-end scenario per
  workstream: export → import → cache → journal edit/undo
  → metrics, final hash equal to the original subject.
- **D27 tutorial ×20** — the tutorial below is the
  user-runnable artifact (open shipped example, run the
  workstream command, verify the typed result);
  `d27_tutorial_steps_execute_per_workstream` executes
  exactly those steps in CI. Adjudication note: steps run
  through session dispatch, the same surface the MCP/CLI
  hosts expose; if the coordinator requires the literal
  CLI transcript executed, these 20 move back to zero.
- **D45 API compatibility ×20** — two real registry
  commands pinned per workstream (subject + sibling, pack
  arg schemas where they exist), checked by the executed
  `adopt_a_surfaces::registry_compat_problems` with a
  drifted-pin negative control.

Partial dimensions:

- **D13 memory budget ×15** (all except prior-counted
  C05/C09/C10/C11/C19) — bounded LRU resident set over the
  subject's real entries at 75% of their actual byte size;
  budget enforced on every allocation, oversize entries
  refused, touch protects, free releases.
- **D28 template/preset ×10** — C01 dialogue-scene
  template, C04 nine shipped material presets, C06
  golden-hour lighting preset applied, C08 product framing
  preset (fit changes), C11 shipped pass-output preset
  names, C14 shipped debug-view preset names, C17 daylight
  environment preset applied, C18 bangla-lesson template,
  C19 shipped perf profiles, C20 whole 6-template catalog
  validates.
- **D41 plugin boundary ×1** — C18 only: shipped
  subtitle-lint plugin through the real `plugin_run`
  subprocess host on fox-dialogue cues (lenient passes,
  strict fails on real cues).
- **D12 performance ×16 conditional** (C01–C08, C11–C18)
  — 60 measured CPU samples per workstream (5 warmup) of
  subject-state processing (canonicalize + hash + diff),
  judged by the shipped `write_c_judge_perf` against the
  catalog budget, provenance-labelled
  `software cpu=<RM_BENCH_CPU> commit=<GITHUB_SHA>
  workload=subject-state:<command> project=<example>`.
  The test asserts shape/software-label/countable form and
  prints `adopt-c-wave3-bench …` report lines; it does not
  assert Pass (runner load must not flake the gate, Phase G
  shape). These 16 count only where the archived CI bench
  report (env identity set, `--nocapture`) shows
  `verdict=Pass`; a Fail counts zero and is reported, never
  retried into a Pass by shrinking the workload. This is
  CPU subject-state processing, never GPU/render-frame
  performance; C19/C20 stay hardware-blocked (software
  samples rejected in code, asserted).

## Zero: 178 cells

Exact ids + reasons in `ZEROED_C3`. Summary:

- D17 ×20 — no mounted a11y surface or screen-reader
  verdict (user's); label packs alone were zeroed in fix-C.
- D31 ×20 — `write_c_domain` reference math is still not
  adopted into the renderer runtime; real-display verdict
  is the user's.
- D37 ×20 — no real run cost measured; a formula over
  subject size would be profile-pin.
- D38 ×20 — approval quorum is not consulted in any
  command path.
- D39 ×20 — the D18 journal here is undo/recovery, not a
  backup/restore surface; none executed.
- D40 ×20 — lease/CAS over subject keys would be
  template-fed; no concurrent writer executed.
- D46 ×20 — no shipped API is deprecated and no shipped
  deprecation warning exists to execute (same finding as
  Waves 2 E/F); manufacturing one would be invented surface.
- D28 ×10, D41 ×19 — no shipped preset/template content
  or genuine plugin hook point tied to those workstreams;
  subtitle-lint is the only runnable plugin.
- D13 ×5 and D12 C09/C10 — prior-counted (Phase F/G), not
  recounted. D12 C19/C20 — blocked-human hardware.

## D27 tutorial — inspect every render workstream on shipped examples

Prerequisite: a session host (editor, MCP, or CLI) with
the repo as workspace root. For each row: open the project
(`project_open {"path": …}`; skip where "—"), run the
command with the Wave 1 args in
`crates/rm-session/src/adopt_c_surfaces.rs`
(`SURFACE_CASES`), and verify the typed result named.

| WS | Project | Command | Verify |
| --- | --- | --- | --- |
| C01 Scene graph | scene-graph-showcase | `scene_nodes` | >10 evaluated nodes incl. `orb` |
| C02 Transforms | scene-graph-showcase | `node_world_transform` | `orb` 4×4 world matrix |
| C03 Geometry | — | `asset_inspect` Fox.glb | meshes/triangles/vertices > 0 |
| C04 Materials | material-studio | `material_inspect` | hero-metal roughness 0.14 |
| C05 Textures | material-studio | `visual_validate` | valid, 5 textures |
| C06 Lighting | material-studio | `light_mixer` | `key` + `softbox` lights |
| C07 Shadows | material-studio | `light_mixer_set` | key `cast_shadow` toggles |
| C08 Cameras | scene-graph-showcase | `viewport_frame` | fit distance > 0 for `orb` |
| C09 Culling/LOD | scene-graph-showcase | `viewport_marquee` | mesh hits > 0 |
| C10 Instancing | scene-graph-showcase | `viewport_stats` | draw-call/triangle estimates |
| C11 Render graph | material-studio | `render_graph` | >3 declared passes |
| C12 WebGPU | — | `web_capabilities` | tier `webgpu` |
| C13 WebGL2 | — | `renderer_contract` | ok, backend `WebGl2` |
| C14 Post | material-studio | `post_stack_set` | Ssao/Bloom/Grading order |
| C15 Color | — | `render_pack_color_inspect` | ACES, luminance, in gamut |
| C16 Particles | sim-showcase | `sim_emitter_set` | emitter recorded in `sim_state` |
| C17 Environment | sim-showcase | `sim_ground` | ground query at origin |
| C18 Text/overlays | fox-dialogue | `finish_caption_qa` | caption cues > 0 |
| C19 Perf/memory | — | `perf_frame_budget_inspect` | budget, `measured: false` |
| C20 Verification | scene-graph-showcase | `scene_snapshot` | 64-hex SHA-256 snapshot |

Mutating rows (C07/C14/C16) edit in-memory session state
only; example projects on disk are never saved.

## Wiring (coordinator)

1. `crates/rm-session/src/lib.rs`: `pub mod
   adopt_c_wave3;` (with the other `adopt_*` modules).
   No Cargo.toml/Cargo.lock change: `rm-render`, `sha2`,
   `serde_json` are already dependencies.
2. CI: `cargo fmt --all --check`, `cargo clippy
   --workspace --all-targets --locked -- -D warnings`,
   `cargo test --workspace --locked`. D41 spawns `python3`
   for subtitle-lint, same as existing plugin tests.
3. D12 counting leg: CI step sets `RM_BENCH_CPU` from
   `/proc/cpuinfo`, relies on `GITHUB_SHA`, runs the
   `d12_measured_software_samples_shape` test with
   `--nocapture`, archives the `adopt-c-wave3-bench`
   lines; promote only Pass workstreams.
4. No local builds/tests were run by this writer (CI-only
   law); all counting is conditional on green CI on the
   exact commit.

## Honest limits

- No GPU rendering, frame, or visual-quality claim:
  subjects are session state, declared graph, budgets and
  file inspection on shipped examples. C19 numbers are
  budget data labelled `measured: false`; D12 numbers are
  CPU subject-state processing labelled software.
- Engines here are adopted onto real subjects and executed
  in CI; they are not yet enforced inside the live render
  command path (memory tracker, cache, journal are
  subject-state engines, not renderer allocators). D14 and
  D41 are the exceptions: real dispatch/plugin enforcement.
- D17/D31/D37–D40/D46 and the D28/D41 remainders stay zero
  for the reasons above; D50 owners, D23 table goldens and
  D12 C19/C20 hardware remain blocked-human as in fix-C.
