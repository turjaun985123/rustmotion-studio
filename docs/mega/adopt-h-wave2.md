# Adoption Wave 2, Domain H — surface-absent cells adopted (83 of 117) + D26 guides (3 of 3)

Scope: the 117 surface-absent cells zeroed in
`docs/mega/fix-h-audit.md` (D04 x18, D05/D06/D07/D29
x20 each, D41 x19; H09/H18 D04 RM-9404/RM-9854 and H08
D41 RM-9391 were prior-counted in Phase B and are not
in scope) plus the 3 D26 cells with no substantive
guide (H02/H07/H08). Base: counted 3,816/10,000
(`PROGRAM_STATUS.md`), Domain H 136/1,000. Nothing here
counts until the coordinator wires the files and CI is
green on the merged commit; this doc is the exact claim
to promote then. No signing, tagging, marketplace
hosting, payment or measured-performance claim is made
anywhere in this wave.

## Files (new only, no shared edits)

- `crates/rm-session/src/adopt_h_surfaces.rs` — D04
  rows (`D04_CASES`), D07 extra rows
  (`D07_EXTRA_CASES`), D05 rows (`D05_CASES`), D41
  plugin-host test, D26 guide inventory test.
- `crates/rm-mcp/src/adopt_h_surfaces.rs` — D07: the
  D04 rows + H09/H18 rows executed as MCP tools.
- `crates/rm-cli/src/adopt_h_surfaces.rs` — D29 verb
  executions (`D29_COUNTED`).
- `editor/src/adoptHWave2.test.tsx` — D06 SSR tests
  over genuinely mounted panels.
- `docs/mega/guide-h02-supply-chain.md`,
  `docs/mega/guide-h07-marketplace.md`,
  `docs/mega/guide-h08-partner-integrations.md` — the
  D26 guides, gated by the inventory test in the
  session file (existence, >=60 lines, subject keyword,
  section structure, referenced tree paths real, no
  signing/marketplace-hosting claim phrases).
- This doc.

## Subject and execution shape

Real subjects: shipped example `projects/examples/
fox-dialogue` (assets, subtitle cues), shipped
`templates/` (6 templates), shipped
`plugins/subtitle-lint/` subprocess plugin, shipped
`projects/examples/scene-graph-showcase` (lamp prefab),
and the real registries themselves. Every counted cell
executes its surface and asserts a typed field, a verb
outcome, a host verdict, or a distinct mounted section.
Surfaces are distinct per workstream within each
dimension, enforced by
`cases_are_distinct_and_registered` (D04/D07 command
names against `COMMAND_REGISTRY`, D05 builtin names
against `rm_script::all_builtin_names()`).

- D04: `SessionManager::dispatch` per workstream
  (security/trust/plugin pack commands, asset reports,
  templates/plugins/examples listing, command registry,
  project validation, a11y contract, redaction).
- D07: `McpServer::handle_line` — `initialize`
  negotiation, `tools/list` catalogue check, then
  `tools/call` per workstream asserting `isError ==
  false` and typed `structuredContent`. MCP tools
  mirror session commands 1:1 (ADR-002); H09
  `approvals_list` and H18 `agent_safety_inspect` are
  D07-only because their D04 cells were prior-counted.
- D05: `script_run` (dry-run) through the session
  script host; the H05 edit-collecting builtin collects
  exactly one edit without mutating the shipped example.
- D29: shipped verb handlers executed in-process
  (`cmd_pack`, `cmd_host` check/bench-judge/
  journal-check, wave5 plugin/template/approvals,
  wave18 asset licenses/matrix, `cmd_migrate`
  dry-run, `cmd_script` check). Handlers print JSON
  events and return `Result<(), CliError>`, so D29
  asserts success on the real subject (plus the
  journal file side effect and the broken-exercise
  exit code), not a typed payload. No `doctor` verb
  ships; `host check` is claimed under its real name.
- D06: Security/Plugin/Trust/Proof/Production/Perf/
  WebRuntime panels are mounted in App.tsx under the
  "packs" bottom tab; Templates/Plugins panels are
  mounted bottom tabs. SSR-rendered with typed data
  mirroring the shipped tree, asserting the distinct
  section per workstream.
- D41: the real subprocess plugin host (`plugin_run`
  over a temp-workspace copy of subtitle-lint + fox
  project): normal hosted run with `subtitles_list`
  callback (H06), write-attempt capability denial
  (H01), strict reading-speed findings (H16), and
  disabled-plugin refusal + re-enable (H07).
- D26: three substantive guides (supply chain,
  marketplace, partner integrations) written against
  the real tree, inventory-checked in the session test.

## Counted: 83 surface cells + 3 D26 cells

### D04 command/session API — 16

RM-9004 security_action_inspect, RM-9054 asset_credits,
RM-9104 production_bundle_inspect, RM-9154
command_registry, RM-9204 templates_list, RM-9254
plugin_manifest_inspect, RM-9304 plugins_list, RM-9354
asset_matrix, RM-9454 project_validate, RM-9504
trust_license_inspect, RM-9554 perf_profiles_inspect
(`measured: false`), RM-9604 web_pack_abi_inspect,
RM-9654 asset_import_plan, RM-9704 examples_list,
RM-9754 editor_pack_a11y_inspect, RM-9804
security_redact_inspect.

### D07 agent/MCP tool — 18

The 16 D04 commands through the MCP transport
(RM-9007, RM-9057, RM-9107, RM-9157, RM-9207, RM-9257,
RM-9307, RM-9357, RM-9457, RM-9507, RM-9557, RM-9607,
RM-9657, RM-9707, RM-9757, RM-9807) plus RM-9407
approvals_list (H09) and RM-9857 agent_safety_inspect
(H18).

### D05 RMScript API — 15

RM-9005 capability_check, RM-9055 asset_preflight,
RM-9105 semver_parse, RM-9155 diagnostic_catalog,
RM-9205 instantiate_prefab, RM-9255 is_pure_builtin,
RM-9355 asset_matrix, RM-9455 diagnostic_info, RM-9505
asset_report, RM-9555 compare_golden, RM-9605
script_compatibility, RM-9655 edition_features,
RM-9705 lint_quick_fixes, RM-9755 contrast_ratio,
RM-9905 median_list (metrics aggregation primitive,
labelled generic statistics; no telemetry claim).

### D06 editor surface — 12

RM-9006 SecurityPanel capabilities/telemetry preview,
RM-9106 ProductionPanel delivery presets, RM-9206
TemplatesPanel shipped template, RM-9256 PluginPanel
installed plugin + UI API version, RM-9306 PluginsPanel
installed listing, RM-9356 WebRuntimePanel embed
section, RM-9406 TrustPanel thread counts, RM-9456
ProofPanel diagnostics, RM-9556 PerfPanel supplied
samples, RM-9606 WebRuntimePanel tier/matrix, RM-9756
TrustPanel Bangla coverage, RM-9806 TrustPanel
retention/checklist.

### D29 CLI surface — 18

RM-9029 pack security-action inspect, RM-9079 asset
licenses, RM-9129 pack production-bundle inspect,
RM-9179 pack list, RM-9229 template list, RM-9279 pack
plugin-manifest inspect, RM-9329 plugin list, RM-9379
asset matrix, RM-9429 approvals, RM-9479 host check,
RM-9529 pack trust-license inspect, RM-9579 host
bench-judge (hardware case on software evidence awaits
hardware; no performance claim), RM-9629 pack
web-pack-abi inspect, RM-9679 migrate --dry-run,
RM-9729 script check, RM-9779 pack editor-pack-a11y
inspect, RM-9829 pack security-redact inspect, RM-9879
host journal-check.

### D41 plugin boundary — 4

RM-9041 write-attempt capability denial, RM-9291
hosted run with session callback, RM-9341
disabled-plugin refusal/re-enable, RM-9791 strict
reading-speed findings — all through the real
subprocess host.

### D26 documentation — 3

RM-9076 `guide-h02-supply-chain.md`, RM-9326
`guide-h07-marketplace.md`, RM-9376
`guide-h08-partner-integrations.md`.

## Zeroed: 34 surface cells, with reasons

- D04 RM-9904 (H19 adoption metrics) and RM-9954 (H20
  research): no metrics/research session command ships;
  a generic evidence command would be an invented
  mapping.
- D07 RM-9907, RM-9957: same, no such MCP tool.
- D05 RM-9305 (H07 marketplace), RM-9405 (H09
  governance), RM-9805 (H17 privacy), RM-9855 (H18
  incident), RM-9955 (H20 research): no shipped builtin
  addresses these workstreams.
- D06 RM-9056 (H02), RM-9156 (H04), RM-9506 (H11),
  RM-9656 (H14), RM-9706 (H15), RM-9856 (H18), RM-9906
  (H19), RM-9956 (H20): no mounted editor section.
- D29 RM-9929 (H19), RM-9979 (H20): no metrics/research
  CLI verb ships (and no `doctor` verb exists to claim).
- D41 RM-9091, RM-9141, RM-9191, RM-9241, RM-9441,
  RM-9491, RM-9541, RM-9591, RM-9641, RM-9691, RM-9741,
  RM-9841, RM-9891, RM-9941, RM-9991 (H02/H03/H04/H05/
  H09/H10/H11/H12/H13/H14/H15/H17/H18/H19/H20): only
  one executable plugin ships (subtitle-lint); no
  hosted hook exists for these workstreams, and
  re-running the same plugin under new labels would be
  fake distinctness. The `examples/plugins/` manifests
  are schema examples without executable payloads.

83 counted + 34 zeroed = 117, the full surface-absent
scope; D26 3/3. Partition vs `fix-h-audit.md`: that
audit counted 52 H cells (D01/D26/D34) and zeroed 864,
including these 120; no cell counted there is
recounted here (disjoint dimension sets except D26,
where H02/H07/H08 were explicitly zero). If promoted
after CI green on the fix-H base: 3,816 + 86 =
3,902/10,000; Domain H 136 + 86 = 222/1,000. The
coordinator recomputes against whatever waves merge
first.

## Limits, stated plainly

- D07 tools mirror session commands 1:1 (ADR-002); the
  MCP transport, handshake and catalogue are the
  executed surface.
- D29 verb handlers print JSON and return `()`; success
  on the real subject is asserted, typed payloads are
  not (except journal/exercise side effects). Pack
  verbs are the generic pack runner over real session
  commands, not hand-written per-argument clap trees.
- D06: App.tsx passes real plugins/comments/projectName
  into Plugin/Trust/Production/WebRuntime panels, but
  no capabilities/diagnostics/frame samples into
  Security/Proof/Perf panels — those sections show
  empty states in the shipped app today and are
  asserted with typed props. Pack-panel DispatchButton
  command names (e.g. `security_capability_apply`,
  `plugin_ui_apply`, `trust_privacy_apply`) are not in
  the session registry; dispatch is not claimed, only
  the mounted rendered section. Editor evidence is SSR
  markup, not a running Tauri window or a visual verdict.
- D41 counts four distinct host behaviours of the one
  shipped plugin; it does not claim a plugin ecosystem,
  WASM runtime, OS sandbox, or marketplace.
- D05 H19 `median_list` is a generic statistics
  primitive used as the metrics aggregation surface; no
  telemetry transport, consent UI or adoption dashboard
  is claimed. H12 surfaces report `measured: false` /
  awaiting-hardware; no benchmark number is claimed.
- D26 guides live in docs/mega, not a published
  versioned docs site (same limit as the 17 D26 cells
  counted in the fix phase).

## Coordinator wiring

1. Add `pub mod adopt_h_surfaces;` to
   `crates/rm-session/src/lib.rs` (with the other
   `adopt_*` modules) and to `crates/rm-mcp/src/lib.rs`.
2. Add `mod adopt_h_surfaces;` to
   `crates/rm-cli/src/main.rs` (alphabetical with the
   other `mod` lines). No Cargo.toml/Cargo.lock change:
   all dependencies already exist (`rm-mcp` already
   depends on `rm-session`; the CLI file uses only
   existing crate modules).
3. `editor/src/adoptHWave2.test.tsx` needs no wiring
   (vitest picks up `*.test.tsx`); typecheck covers it.
4. CI gates: `cargo fmt --all --check` (files
   rustfmt'd), `cargo clippy --workspace --all-targets
   -- -D warnings`, `cargo test --workspace`, editor
   typecheck + vitest. Tests write only under
   `std::env::temp_dir()` and clean up; the D41 test
   spawns `python3` for the shipped plugin, exactly as
   the existing Wave 5 collab test does.
5. Promote the 86 RM ids above only on CI green; the
   34 zeroed ids stay zero with the reasons given.
