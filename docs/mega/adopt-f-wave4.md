# Adoption Wave 4, Domain F — template-fed engines fed real web runtime state (296 of 420)

Scope: the 420 cells in 21 dimensions (D08/D14/D16/D18/
D19/D20/D22/D23/D25/D27/D31/D33/D35/D37/D38/D39/D40/
D43/D46/D48/D49 x F01..F20, Web/XR RM-7001..8000) that
`docs/mega/fix-f-audit.md` counted zero as template-fed
models, plus D20/D27/D35/D46 adjudicated where genuine.
Counted base at wave start: 4,516/10,000. Counting rule
unchanged: a cell counts only where the real subject/
surface executes in a CI test, distinct per workstream
within a dimension. **Newly counted: 296. Still zero:
124.** Nothing counts until the coordinator wires the
files and CI is green on the exact commit; no local
build/test was run (CI-only law), `cargo fmt` on the new
Rust file only. `PROGRAM_STATUS.md` is not edited here.

D30 is prior-counted (Phase G) and is **not** recounted:
the existing CI `web-wasm` job genuinely executes the
browser proof — builds `rm_web.wasm`, exports the
web-showcase bundle with `export-web`, serves it, drives
headless Chrome via `scripts/web-proof.mjs`, asserts the
self-test DOM result (`ok`, `parameterChangedHash`,
`captionsOff`, Bangla subtitle, reported tier) and
frame-stats structure on the screenshot. That proof
supports the player/runtime subjects below (F01/F04/
F05/F17 especially); no cell here claims WebGPU pixels,
XR, or real-device behaviour. F16 (WebXR) and F18 (live
streaming) have no genuine subject in this wave and stay
zero in all 21 dimensions (42 cells).

## Files (new only, no shared edits)

- `crates/rm-session/src/adopt_f_wave4.rs` — subject
  production, dimension engines, D20 migrations, D35
  tier plans, D27 tutorial table, counted/zeroed
  partition (296 + 124 = 420 asserted).
- `web/test/adopt-f-wave4.test.mjs` — JS leg executing
  shipped `web/src/rustmotion.js` / `player.js` helpers.
  **Coordinator must add it to the CI web job's explicit
  `node --test` file list** (`.github/workflows/ci.yml`,
  currently `web.test.mjs pack-web.test.mjs
  register-pack.test.mjs write-f.test.mjs
  adopt-f.test.mjs`); without that edit it does not
  execute in CI and the JS leg is unverified.
- This doc (including the D27 tutorial below).

## Subjects (distinct per workstream, executed)

Each subject is the typed output of a distinct shipped
execution, with units/quantity read from that output:
F01 `pack_negotiate_abi` + capabilities limits, F02
`pack_select_tier` (webgpu selection, not proof) +
`pack_drawing_buffer`, F03 webgl2 fallback chain +
capabilities, F04 `pack_public_api` inventory, F05
web-showcase evaluate frame 30 (Bangla subtitle,
overlays, hash) + deep-link format, F06 editor
selection parameter + `get_state`, F07 `pack_stream_plan`
over the real showcase bytes + retry delay, F08 storage
choice + quota reserve, F09 worker plan stages, F10
mobile initial quality + measured low-quality vertex
count, F11 contrast ratio + keyboard action, F12 typed
refusals (unknown command, hash mismatch), F13
`three_convert` report, F14 shipped React/Vue/Svelte
wrapper files (hashes, createPlayer/dispose), F15
camera-FOV parameter frame-hash change + matrices, F17
active caption cue (real showcase subtitle text) + A/V
sync drift, F19 deterministic evaluate hash + fixture
hash, F20 cache-control + PWA/offline gaps. F16/F18
subjects are produced only to prove they stay zero
(flat-fallback decision / stream-health model).

## How each dimension is real (and its honest limit)

- **D08 import/export (18)**: subject exported into its
  named `rustmotion-web/<kind>` envelope with named loss,
  imported back digest-equal; foreign envelope refused.
  Envelope JSON, not a DCC file round-trip (D42 stays
  blocked-external).
- **D14 security/capability (18)**: grant gate over
  subject mutation — read allowed, ungranted mutation
  refused `capability_denied`, granted mutation executes;
  F12's subject is itself executed bridge refusals, and
  the JS leg executes `decideFetch` /
  `validateMessageOrigin`. Not served-page CSP
  enforcement.
- **D16 observability (18)**: per-kind metric snapshot
  (units/quantity/bytes/digest) emitted from the real
  execution; metric names distinct per workstream.
- **D18 undo/recovery (18)**: payload edit + inverse
  restores digest-equal state; JS leg adds deep-link
  restore and orbit inverse. Not the shipped edit journal.
- **D19 collaboration/diff (18)**: field diff + three-way
  merge over real payloads, conflicting edits refused.
  No collaboration transport is claimed.
- **D20 versioning/migration (15)**: archived old-format
  projects (`tests/fixtures/format-v{1,2,3}`,
  `spinning-cube` v1, `character-walk` v2,
  `fox-dialogue` v3) migrated through shipped
  `Project::migrate_to_v4`, serialized, loaded into
  `WebRuntime`, and evaluated; each workstream asserts
  its aspect (format version, scenes, asset inventory,
  migrated dialogue subtitle reachable, deterministic
  hash, …). F09/F14/F20 have no migration aspect and
  stay zero.
- **D22 integration tests (18)**: re-executing the
  shipped surface from scratch reproduces the subject
  digest; JS leg executes the shipped helpers, and the
  CI Chrome proof (D30, prior-counted) covers the
  exported-bundle browser path.
- **D25 CI gate (2)**: only F19 (matrix) and F20
  (deployment), whose gate the existing `web-wasm` job
  actually is — the test asserts its executed steps
  (wasm build, node list, export-web, Chrome self-test,
  frame-stats) in `ci.yml`. The other 18 workstreams
  share that job; a shared job is not a per-workstream
  gate, so they stay zero.
- **D27 tutorial (18)**: the tutorial below is
  user-runnable against the shipped runtime/pack
  commands; the Rust test executes every step (subject
  production) and asserts this file still contains each
  title, so print and execution cannot drift silently.
  Limit: this file lives in `docs/mega/`; promoting it
  to a user-facing docs location is the coordinator's
  call.
- **D31 native runtime (16)**: the same deterministic
  evaluation core the wasm ABI serves, re-executed
  natively digest/unit-equal. F02 (WebGPU presentation)
  and F14 (framework lifecycle) stay zero; real-display
  verdicts remain the user's.
- **D33 cache/streaming (18)**: bounded
  content-addressed artifact cache — hit serves the real
  artifact, per-kind prefix invalidation, over-cap
  insert refused; JS leg executes the shipped
  `AssetCache` memory path + `planEviction`. No CDN or
  service-worker behaviour is claimed.
- **D35 quality tiers (11)**: distinct authored tier
  plans measured on real subjects — F01 wasm memory
  budget per quality, F02/F03 drawing-buffer widths,
  F05/F15 measured vertex counts at low/standard/high
  runtime quality, F07 resumable chunk counts per
  delivery tier, F08 cache caps under quota reserve,
  F09 off-thread stage counts, F10 initial-quality
  selection per device-class probe, F14 shipped
  `QUALITY_DPR` caps + product-viewer `quality: "high"`,
  F19 backend matrix tiers. Metrics must differ per
  tier (asserted). Tier pixels are not judged; that
  verdict stays human.
- **D37 cost controls (18)**: cost = measured units x
  coefficient, cap enforced. **D38 approval gates (18)**:
  approval scaled by real unit count, destructive always
  gated. **D39 backup/recovery (18)**: checksummed
  snapshot/restore, corruption refused. **D40
  concurrency (18)**: revision-checked store, stale
  writer refused (sequential proof; no concurrent
  execution claim). **D43 asset pipeline (18)**: relink
  scoring by content digest + kind; name-only impostor
  scores 0.5, below threshold.
- **D48 acceptance demo (18)**: executed end-to-end over
  real state — units present, finite positive quantity,
  export/import round-trip digest-equal. Not a rendered
  demo; the user-visible verdict stays human.

## D27 tutorial (user-runnable, executed in CI)

Serve a bundle (`rustmotion export-web
projects/examples/web-showcase --output dist-web --wasm
rm_web.wasm`) or drive the JSON bridge / pack commands
directly, then run each step and check the typed result:

1. F01 — Negotiate the wasm ABI and read the core limits
2. F02 — Probe the backend tier and size the drawing buffer
3. F03 — Force the WebGL2 fallback and read the chain
4. F04 — List the public JS/TS API inventory
5. F05 — Load the showcase, read the subtitle, format a deep link
6. F06 — Set editor selection state and read it back
7. F07 — Plan resumable asset ranges and a retry delay
8. F08 — Choose storage and check the quota reserve
9. F09 — Plan which stages may run in a web worker
10. F10 — Pick the mobile starting quality and measure vertices
11. F11 — Check caption contrast and the keyboard action
12. F12 — Watch unknown commands and bad hashes refused
13. F13 — Convert a Three.js scene and read the loss report
14. F14 — Mount the framework wrappers and dispose on unmount
15. F15 — Orbit by camera parameter and watch the frame hash move
16. F17 — Find the active caption cue and check A/V drift
17. F19 — Evaluate twice and compare the fixture hash
18. F20 — Read cache headers and the PWA/offline gaps

## Counted: 296 cells

- D08 x18: RM-7008, RM-7058, RM-7108, RM-7158, RM-7208,
  RM-7258, RM-7308, RM-7358, RM-7408, RM-7458, RM-7508,
  RM-7558, RM-7608, RM-7658, RM-7708, RM-7808, RM-7908,
  RM-7958.
- D14 x18: RM-7014, RM-7064, RM-7114, RM-7164, RM-7214,
  RM-7264, RM-7314, RM-7364, RM-7414, RM-7464, RM-7514,
  RM-7564, RM-7614, RM-7664, RM-7714, RM-7814, RM-7914,
  RM-7964.
- D16 x18: RM-7016, RM-7066, RM-7116, RM-7166, RM-7216,
  RM-7266, RM-7316, RM-7366, RM-7416, RM-7466, RM-7516,
  RM-7566, RM-7616, RM-7666, RM-7716, RM-7816, RM-7916,
  RM-7966.
- D18 x18: RM-7018, RM-7068, RM-7118, RM-7168, RM-7218,
  RM-7268, RM-7318, RM-7368, RM-7418, RM-7468, RM-7518,
  RM-7568, RM-7618, RM-7668, RM-7718, RM-7818, RM-7918,
  RM-7968.
- D19 x18: RM-7019, RM-7069, RM-7119, RM-7169, RM-7219,
  RM-7269, RM-7319, RM-7369, RM-7419, RM-7469, RM-7519,
  RM-7569, RM-7619, RM-7669, RM-7719, RM-7819, RM-7919,
  RM-7969.
- D20 x15: RM-7020, RM-7070, RM-7120, RM-7170, RM-7220,
  RM-7270, RM-7320, RM-7370, RM-7470, RM-7520, RM-7570,
  RM-7620, RM-7720, RM-7820, RM-7920.
- D22 x18: RM-7022, RM-7072, RM-7122, RM-7172, RM-7222,
  RM-7272, RM-7322, RM-7372, RM-7422, RM-7472, RM-7522,
  RM-7572, RM-7622, RM-7672, RM-7722, RM-7822, RM-7922,
  RM-7972.
- D25 x2: RM-7925, RM-7975.
- D27 x18: RM-7027, RM-7077, RM-7127, RM-7177, RM-7227,
  RM-7277, RM-7327, RM-7377, RM-7427, RM-7477, RM-7527,
  RM-7577, RM-7627, RM-7677, RM-7727, RM-7827, RM-7927,
  RM-7977.
- D31 x16: RM-7031, RM-7131, RM-7181, RM-7231, RM-7281,
  RM-7331, RM-7381, RM-7431, RM-7481, RM-7531, RM-7581,
  RM-7631, RM-7731, RM-7831, RM-7931, RM-7981.
- D33 x18: RM-7033, RM-7083, RM-7133, RM-7183, RM-7233,
  RM-7283, RM-7333, RM-7383, RM-7433, RM-7483, RM-7533,
  RM-7583, RM-7633, RM-7683, RM-7733, RM-7833, RM-7933,
  RM-7983.
- D35 x11: RM-7035, RM-7085, RM-7135, RM-7235, RM-7335,
  RM-7385, RM-7435, RM-7485, RM-7685, RM-7735, RM-7935.
- D37 x18: RM-7037, RM-7087, RM-7137, RM-7187, RM-7237,
  RM-7287, RM-7337, RM-7387, RM-7437, RM-7487, RM-7537,
  RM-7587, RM-7637, RM-7687, RM-7737, RM-7837, RM-7937,
  RM-7987.
- D38 x18: RM-7038, RM-7088, RM-7138, RM-7188, RM-7238,
  RM-7288, RM-7338, RM-7388, RM-7438, RM-7488, RM-7538,
  RM-7588, RM-7638, RM-7688, RM-7738, RM-7838, RM-7938,
  RM-7988.
- D39 x18: RM-7039, RM-7089, RM-7139, RM-7189, RM-7239,
  RM-7289, RM-7339, RM-7389, RM-7439, RM-7489, RM-7539,
  RM-7589, RM-7639, RM-7689, RM-7739, RM-7839, RM-7939,
  RM-7989.
- D40 x18: RM-7040, RM-7090, RM-7140, RM-7190, RM-7240,
  RM-7290, RM-7340, RM-7390, RM-7440, RM-7490, RM-7540,
  RM-7590, RM-7640, RM-7690, RM-7740, RM-7840, RM-7940,
  RM-7990.
- D43 x18: RM-7043, RM-7093, RM-7143, RM-7193, RM-7243,
  RM-7293, RM-7343, RM-7393, RM-7443, RM-7493, RM-7543,
  RM-7593, RM-7643, RM-7693, RM-7743, RM-7843, RM-7943,
  RM-7993.
- D48 x18: RM-7048, RM-7098, RM-7148, RM-7198, RM-7248,
  RM-7298, RM-7348, RM-7398, RM-7448, RM-7498, RM-7548,
  RM-7598, RM-7648, RM-7698, RM-7748, RM-7848, RM-7948,
  RM-7998.

296 counted. If promoted after CI green: 4,516 + 296 =
4,812/10,000 before other Wave 4 domains. No cell
counted here was counted in the fix phase (D13/D15/D44),
Wave 2 (surfaces), or prior phases (D30 untouched).

## Zeroed: 124 cells, with reasons

- F16 WebXR + F18 live streaming, all 21 scope dims
  (42): no XR device, no streaming transport; the
  flat-fallback decision and stream-health model are not
  device/transport proof. Next step: real WebXR device
  and a streaming transport, both user/external.
- D23 golden fixtures x18 (RM-7023..RM-7973 step 50,
  excl. F16/F18): deterministic frame hashes exist, but
  image-golden verdicts are human. Next step: produced
  goldens judged by the user, bound to the hash.
- D46 deprecation x18: the shipped `runtime.state()`
  alias of `getState()` exists in JS + d.ts, but no
  deprecation warning ships in the package, so there is
  no deprecated surface to execute (asserted in both
  test files). Manufacturing one in this module would
  be invented surface. Next step: deprecate a real API
  in shipped JS/d.ts with warning + migration window
  (shared-file edit), then execute it.
- D49 proof artifact x18: no signed/archived proof
  bundle is produced from a green run; an in-test digest
  chain is not that bundle. Next step: CI-produced,
  archived bundle bound to the run.
- D20 x3 (RM-7420 F09, RM-7670 F14, RM-7970 F20): no
  migration aspect for worker plan, framework wrappers,
  or deployment bundle.
- D25 x16 (all except F19/F20, F16/F18): the shared
  web-wasm job is not a per-workstream gate for them.
- D31 x2 (RM-7081 F02 WebGPU presentation, RM-7681 F14
  framework lifecycle): no native-runtime subject.
- D35 x7 (RM-7185 F04, RM-7285 F06, RM-7535 F11,
  RM-7585 F12, RM-7635 F13, RM-7835 F17, RM-7985 F20):
  no distinct authored tier plan of their own; tier
  pixels unjudged everywhere.

42 + 18 + 18 + 18 + 3 + 16 + 2 + 7 = 124, and
296 + 124 = 420 (asserted in
`partition_is_exact_and_kinds_distinct`).

## Limits, stated plainly

- The dimension engines (D08/D14/D16/D18/D19/D33/D37/
  D38/D39/D40/D43) are new code in the Rust file fed
  real per-workstream artifacts; they are not yet wired
  into a shipped host path beyond the tests. D20/D22/
  D25/D27/D31/D35/D48 and the JS leg execute shipped
  surfaces.
- Tier selection is from probe flags; the Chrome proof
  reports whatever tier the runner actually used. No
  WebGPU-pixel, XR, mobile-device, thermal, CDN,
  service-worker, or visual-quality claim is made.
- D19 has no transport, D40 no concurrent execution,
  D39 no real browser storage restore (JS leg covers
  the shipped in-memory AssetCache path), D48 no
  rendered demo verdict.

## Coordinator wiring

1. `crates/rm-session/src/lib.rs`: `pub mod
   adopt_f_wave4;` beside `adopt_f_surfaces`.
2. `.github/workflows/ci.yml` web-wasm job: add
   `web/test/adopt-f-wave4.test.mjs` to the explicit
   `node --test` list.
3. No Cargo.toml/Cargo.lock change expected: rm-session
   already depends on rm-core/rm-web and serde_json.
4. Gates: `cargo fmt --all --check` (new file
   rustfmt'd), `cargo clippy --workspace --all-targets
   -- -D warnings`, `cargo test --workspace`, web
   `node --test` list above, and the existing web-wasm
   Chrome proof. Promote the 296 RM ids only on CI green.
