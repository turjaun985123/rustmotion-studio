# Adoption Wave 2, Domain F — invented surfaces adopted (93 of 160)

Scope: the 160 cells `docs/mega/fix-f-audit.md` counted
zero as invented-surface in D04/D05/D07/D29 x20 plus
D28/D41/D45/D46 x20 (Web/XR RM-7001..8000). D30 is
prior-counted (Phase G) and not recounted. Counting rule
unchanged: a cell counts only where the real surface
executes in a CI test on a subject genuinely tied to that
workstream, distinct per workstream within a dimension.
**Newly counted: 93. Still zero: 67.** Nothing counts
until the coordinator wires the files and CI is green on
the exact commit; no local build/test was run (CI-only
law), `cargo fmt` on the new Rust files only.

## Files (new only, no shared edits)

- `crates/rm-session/src/adopt_f_surfaces.rs` — D04
  cases, D05 script cases, D28/D41/D45/D46 tests,
  counted/zeroed partition (93 + 67 = 160 asserted).
- `crates/rm-mcp/src/adopt_f_surfaces.rs` — D07: the
  same 17 cases as real MCP tools.
- `crates/rm-cli/src/adopt_f_surfaces.rs` — D29: shipped
  verb handlers executed in-process.
- `web/test/adopt-f.test.mjs` — D45 JS execution leg.
  **Coordinator must add it to the CI web job's explicit
  `node --test` file list** (`.github/workflows/ci.yml`,
  currently `web.test.mjs pack-web.test.mjs
  register-pack.test.mjs write-f.test.mjs`); without that
  edit it does not execute in CI and the D45 JS leg is
  unverified.
- This doc.

## Counted: 93 cells

### D04 command/session — 17 (distinct command each)

F01 RM-7004 `web_pack_abi_inspect` (ABI 2 negotiated),
F02 RM-7054 `web_capabilities` (webgpu tier from probe
flags — selection, not WebGPU proof), F03 RM-7104
`web_pack_tier_inspect` (WebGl2 + canvas2d fallback
chain, `webgpu_proof: false`), F04 RM-7154
`command_registry` category=web (exactly the 7 shipped
web commands), F05 RM-7204 `web_embed_code` (sandboxed
iframe + postMessage control list), F06 RM-7254
`edit_apply_batch` (atomic editor transaction, one undo
step), F07 RM-7304 `asset_list` (fox-dialogue assets
exist, SHA-256 present), F08 RM-7354
`web_pack_embed_inspect` (fingerprinted wasm immutable
cache-control, token redacted), F09 RM-7404
`job_events` (host job/event surface; no web-worker
dispatch claimed), F10 RM-7454 `perf_profiles_inspect`
(device profiles, `measured: false`), F11 RM-7504
`editor_pack_a11y_inspect` (aria + keyboard contract
ok), F12 RM-7554 `security_content_inspect` (network
injection signals + disposition), F14 RM-7654
`plugins_list` (shipped subtitle-lint discovered),
F15 RM-7704 `viewport_pick` (NDC ray + hits), F17
RM-7804 `finish_caption_qa` (fox cues/languages), F19
RM-7904 `proof_golden_inspect` (hamming distance 1),
F20 RM-7954 `web_bundle_plan` (bundle files + tier
order).

### D07 agent/MCP — 17

Same 17 commands executed as MCP tools
(`tools/call`, `isError: false`, typed
`structuredContent`, names asserted against
`tool_definitions()`): RM-7007, RM-7057, RM-7107,
RM-7157, RM-7207, RM-7257, RM-7307, RM-7357, RM-7407,
RM-7457, RM-7507, RM-7557, RM-7657, RM-7707, RM-7807,
RM-7907, RM-7957. MCP tools mirror session commands
1:1 (ADR-002); the transport + catalogue are the
executed surface.

### D05 RMScript — 12 (distinct shipped builtin each)

F01 RM-7005 `parse_json` (ABI batch envelope), F04
RM-7155 `semver_parse`, F05 RM-7205
`set_subtitle_style` (caption style edit applied), F06
RM-7255 `add_node`, F07 RM-7305 `asset_preflight`
(missing-audio problem), F08 RM-7355 `asset_report`
(host query), F11 RM-7505 `contrast_ratio` (21.0), F12
RM-7555 `capability_check` (query ok, network denied),
F15 RM-7705 `node_query`, F17 RM-7805 `caption_cps`
(5.5), F19 RM-7905 `compare_golden`, F20 RM-7955
`delivery_presets` (shipped web/webm preset present).
Builtin names asserted against
`rm_script::all_builtin_names()`.

### D29 CLI — 18 (distinct shipped verb each)

F01 RM-7029 `pack web-pack-abi inspect`, F02 RM-7079
`web capabilities`, F03 RM-7129 `pack web-pack-tier
inspect`, F04 RM-7179 `pack list`, F05 RM-7229 `web
embed-code`, F06 RM-7279 `pack editor-pack-layout
apply --dry-run`, F07 RM-7329 `asset preflight`
(fox-dialogue), F08 RM-7379 `asset pack` + `asset
unpack` round trip (project.ron restored), F09 RM-7429
`pack pipeline-queue inspect`, F10 RM-7479 `pack
perf-profiles inspect`, F11 RM-7529 `pack
editor-pack-a11y inspect`, F12 RM-7579 `pack
security-content inspect`, F13 RM-7629 `web
three-convert` (scene JSON -> RON file written), F14
RM-7679 `pack plugin-manifest inspect` (shipped
template-pack manifest shape loaded from disk), F15
RM-7729 `world --pick`, F17 RM-7829 `finish
caption-qa`, F19 RM-7929 `pack proof-golden inspect`,
F20 RM-7979 `export-web` (bundle assembled, wasm copied
byte-identical, manifest hashes every file, ABI 2).
Handlers print JSON and return `()`, so success + file
side effects are asserted, not typed payloads. The
export-web subject passes a stand-in wasm file: bundle
assembly/copying/hashing execute for real, wasm
compilation does not.

### D28 template/preset — 9 (shipped content loaded/used)

F04 RM-7178 `web/examples/plain.html` (createRuntime),
F05 RM-7228 `web/examples/iframe-embed.html`
(embedCode), F10 RM-7478 `social-clip` template
validated via dispatch, F11 RM-7528 `dialogue-scene`
template validated, F13 RM-7628
`web/examples/three-migration.html`, F14 RM-7678
`web/examples/react.tsx` + Vue/Svelte wrappers
(createPlayer + dispose on unmount), F15 RM-7728
`web/examples/product-viewer.html`, F17 RM-7828
`web/examples/captioned-explainer.html`, F20 RM-7978
`finish_profiles` delivery profiles + production
templates loaded. Limit: example/template content is
loaded and checked against the shipped package surface,
not rendered in a browser (that proof is prior-counted
D30).

### D41 plugin boundary — 5 (subtitle-lint through the real host)

F05 RM-7241 caption hook findings name their problems,
F11 RM-7541 readability verdict flips with threshold
(lenient ok, strict not ok), F12 RM-7591 read-only
plugin's `comment_add` callback denied, no comment
written, F14 RM-7691 read-only host refuses
`plugin_run` (`capability_denied`), F17 RM-7841 lint
over the real fox-dialogue cues. The only shipped
runnable plugin is subtitle-lint; workstreams it does
not genuinely serve stay zero.

### D45 API compatibility — 15

Registry leg (Rust): pins for the seven shipped web
commands (category/mutating/journaled/capability +
pack arg schemas) checked by the executed Domain A
`registry_compat_problems` with a drifted-pin negative
control, live `command_registry` dispatch serving every
pinned name, package exports map (`.`, `./player`,
`./worker`) and d.ts declarations pinned. JS leg
(`web/test/adopt-f.test.mjs`, needs the CI list edit
above): each counted workstream executes its pinned
export — F01 RM-7045 `ABI_VERSION`, F02 RM-7095
`selectTierName`/`tierNameFromCode` webgpu, F03 RM-7145
WebGL2 fallback branch, F04 RM-7195 `RustMotionError` +
`createRuntime` canvas guard, F05 RM-7245 `embedCode`,
F06 RM-7295 `parseDeepLink`, F07 RM-7345 `decideFetch`,
F08 RM-7395 `cacheKey`/`planEviction`, F09 RM-7445
`workerSupported`/`workerSource`, F10 RM-7495
`DEFAULT_CACHE_CAP_BYTES`, F11 RM-7545 `formatTime`,
F12 RM-7595 `validateMessageOrigin` + scheme policy,
F14 RM-7695 `createPlayer` export shape, F15 RM-7745
orbit/transform math, F20 RM-7995 `CACHE_VERSION`.

### D46 deprecation — 0

No shipped web surface is deprecated: the rm-web API
inventory is Stable/Experimental only, and no
deprecation marker exists in the JS package, d.ts,
package.json or web registry descriptions. The Rust
test asserts that absence, so a future real deprecation
(with warning + migration window) is what flips these
cells.

## Still zero: 67 cells, with reasons

- D04/D07 x3 each — F13 RM-7604/RM-7607 (no
  Three.js-convert session command/MCP tool; CLI only),
  F16 RM-7754/RM-7757 (no XR command/tool; real device
  needed), F18 RM-7854/RM-7857 (no streaming
  command/tool or transport).
- D05 x8 — F02 RM-7055, F03 RM-7105 (no backend-tier
  builtin, Domain C precedent), F09 RM-7405 (no worker
  builtin), F10 RM-7455 (no device-class builtin), F13
  RM-7605 (no migration builtin), F14 RM-7655
  (framework lifecycle is not RMScript), F16 RM-7755,
  F18 RM-7855. Next step: ship those builtins in
  rm-script, then recount.
- D28 x11 — F01 RM-7028, F02 RM-7078, F03 RM-7128, F06
  RM-7278, F07 RM-7328, F08 RM-7378, F09 RM-7428, F12
  RM-7578, F16 RM-7778, F18 RM-7878, F19 RM-7928: the
  w-f preset names (`wasm-core-default`,
  `webgpu-balanced`, …) are strings; no shipped
  preset/template/example content exists for these
  workstreams. Next step: ship the preset content and
  load it in test.
- D29 x2 — F16 RM-7779, F18 RM-7879: no XR/streaming
  CLI verb ships.
- D41 x15 — F01 RM-7041, F02 RM-7091, F03 RM-7141, F04
  RM-7191, F06 RM-7291, F07 RM-7341, F08 RM-7391, F09
  RM-7441, F10 RM-7491, F13 RM-7641, F15 RM-7741, F16
  RM-7791, F18 RM-7891, F19 RM-7941, F20 RM-7991: the
  only runnable plugin is subtitle-lint; it has no
  genuine hook point for these workstreams and
  `rm-plugin` contributions are manifest models. Next
  step: ship runnable plugins for those hook points.
- D45 x5 — F13 RM-7645 (`convertThreeScene` needs the
  wasm core; no JS execution pin), F16 RM-7795
  (`runtime.enterXr` is pack-inventory only, absent
  from shipped JS/d.ts — asserted in both tests), F17
  RM-7845 (no executed AV export to pin), F18 RM-7895
  (`runtime.streamPreview` likewise unshipped), F19
  RM-7945 (no shipped test/matrix API).
- D46 x20 — RM-7046..RM-7996 step 50: no real
  deprecated surface with shipped warnings exists in
  any F workstream (see above).

93 counted + 67 zeroed = 160, disjoint and exhaustive
(asserted in
`counted_and_zeroed_partition_the_160_cell_scope`).
No cell counted here was counted in the fix phase
(D13/D15/D44) or prior phases (D30 untouched). If
promoted after CI green, the ledger moves by +93 from
whatever base the coordinator holds; `PROGRAM_STATUS.md`
is not edited here.

## Limits, stated plainly

- No WebGPU/XR/browser-pixel claim: tier selection is
  from probe flags (`webgpu_proof: false`), D28 content
  is loaded not rendered, export-web uses a stand-in
  wasm file. Real-browser/device verdicts remain the
  user's (D30 prior-counted, D12/D31 blocked-human).
- D04 F09 `job_events` and D29 F09 pipeline-queue are
  the host job/queue surfaces; no web-worker dispatch
  is claimed. D45 F10/F11/F20 pins are executed exported
  constants/helpers (cache cap, time format, cache
  version), labelled as such.
- D29 handlers return `()`; typed payloads are not
  asserted except through written files.

## Coordinator wiring

1. `crates/rm-session/src/lib.rs`: `pub mod
   adopt_f_surfaces;` (with the other adopt modules).
2. `crates/rm-mcp/src/lib.rs`: `pub mod
   adopt_f_surfaces;`
3. `crates/rm-cli/src/main.rs`: `mod adopt_f_surfaces;`
4. `.github/workflows/ci.yml` web job: add
   `web/test/adopt-f.test.mjs` to the explicit
   `node --test` list.
5. No Cargo.toml/Cargo.lock change expected: all
   dependencies already exist (`rm_script` in rm-session,
   `rm_session` in rm-mcp/rm-cli, `serde_json` in
   rm-cli). No registry change: no commands added, so
   registry parity is unaffected.
6. Gates: `cargo fmt --all --check` (new files
   rustfmt'd), `cargo clippy --workspace --all-targets
   -- -D warnings`, `cargo test --workspace`, web
   `node --test` list above. The D41 test spawns
   `python3` for subtitle-lint, same as existing plugin
   tests. Promote the 93 RM ids only on CI green.
