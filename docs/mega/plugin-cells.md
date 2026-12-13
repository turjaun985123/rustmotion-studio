# Plugin Ecosystem — Phase A write-all cell map

Slice: Plan 2 WS19 (RM-1901..1950) + mapped Plan 3 cells
H06 Plugin SDK (RM-9251..9300) and H07 Marketplace
(RM-9301..9350), with overlaps noted for H02 supply chain,
H13 compatibility matrix, and E19 plugin UI.

**Phase A honesty:** this is write-all-first code on
`mega/plugin`. Nothing here is counted closed in
`PROGRAM_STATUS.md` until the coordinator wires
`crates/rm-plugin` into the workspace and CI verifies it
(Phase B). Statuses below: **M** = modelled in pure logic
with unit tests in this slice, **P** = partial (model done,
host/editor/CLI/MCP wiring or runtime pending), **B** =
blocked (needs hosting, spending, a runtime, or a product
decision), **N** = not applicable with reason.

## What exists already (not re-claimed)

Wave 5 shipped the subprocess plugin host:
`crates/rm-collab/src/plugins.rs` (manifest v1,
read/write/export gate, discovery, registry enable/disable,
timeout, audit), CLI `plugin list|run|enable|disable`,
session/MCP `plugins_list|plugin_enable|plugin_disable|plugin_run`,
editor Plugins tab, `plugins/subtitle-lint/` example,
`docs/PLUGINS.md`. Plan 1 items RM-0952/0954/0955/0958 were
closed there. This slice is the typed SDK layer above that
host; it does not replace the executor.

## What this slice adds

New crate `crates/rm-plugin/` (pure logic, `#![forbid(unsafe_code)]`,
deps: serde/serde_json/sha2/thiserror at workspace pins;
standalone `[workspace]` table until the coordinator wires
it in):

| Module | Contents |
| --- | --- |
| `version.rs` | SemVer, VersionReq (caret/tilde/range, pre-release opt-in), engine/scene/script/MCP/API compat matrix, deprecation window |
| `capability.rs` | Granular scoped capabilities (fs per-path, network per-host, editor/render/asset/agent/script/spawn/clipboard), risk, grant decision, escalation diff, legacy mapping, session-command gate table |
| `contributions.rs` | Declarative commands/panels/inspectors/overlays/agent tools/asset adapters/render hooks/templates, namespacing, activation events |
| `manifest.rs` | Manifest schema v2, publisher-namespaced ids, kind/entry typing, dependencies, license/publisher, legacy v1 migration, accumulating diagnostics |
| `lifecycle.rs` | Install/enable/disable/update/rollback/quarantine/revoke/uninstall state machine, fault budget, install records |
| `registry.rs` | Discovery merge with shadowing, contribution collisions, offline index + search, dependency resolution (fixed-point, cycles, optionals), lockfile + drift, update planning with escalation flags |
| `trust.rs` | SHA-256 file/package digests, signature model + injected verifier, trusted-key policy, revocation list (monotonic), offline verify report |
| `sandbox.rs` | Policy derivation from grants (mounts, network allowlist, env allowlist, budgets), action evaluation, honest enforcement levels |
| `conformance.rs` | SDK conformance suite, marketplace listing gate, permission audit, telemetry allowlist, perf verdict, scaffolding, migration steps |
| `lib.rs` | Error taxonomy (`plugin_*` codes), diagnostics, invariants |

Plus `examples/plugins/` — five manifest-v2 examples
(declarative panel, asset importer, agent tool, render
pass, template pack), embedded as test fixtures.

## Security and compatibility invariants (RM-1950)

1. Deny by default: undeclared capability, contribution,
   host, path, env var, or telemetry field is refused.
2. Declared ≠ granted ≠ used: three separate sets; updates
   that widen declarations are escalation and re-approved;
   commit-update returns to Installed, never auto-enabled.
3. Namespacing: plugin ids are `publisher.name`; every
   contribution id starts with the plugin id. Reserved
   namespaces (`core`, `rustmotion`, `rm`, `system`,
   `builtin`) cannot be claimed.
4. No nested plugins, no project switching through the
   session gate (`plugin_run`, `project_open` unmapped).
5. Trust offline: checksums always verified; unsigned
   remote packages refused; a signature nobody checked
   (`NotChecked`) blocks when policy requires signing;
   revocation lists are monotonic so stale mirrors cannot
   un-revoke.
6. Isolation honesty: `Enforcement::ApiGateOnly` for
   subprocess/native today is labelled not-an-OS-sandbox;
   WASM import confinement is the portable default target
   (RM-1909) and is not claimed until the runtime exists.
7. Compatibility explicit: engine/scene/script/MCP/API
   checked before enable; deprecated APIs load with a
   warning during the window, removed APIs fail with
   migration guidance.
8. Determinism: sorted sets/maps, canonical package
   digest, deterministic lockfile — same inputs, same bytes.

## Plan 2 WS19 — RM-1901..1950

| Item | Status | Evidence / gap |
| --- | --- | --- |
| RM-1901 plugin API (commands/events/adapters/render hooks/panels) | P | contributions.rs declares all five + activation events; host dispatch wiring pending |
| RM-1902 manifest (id/version/compat/capabilities/entry) | M | manifest.rs schema v2 + validation |
| RM-1903 capability declarations (fs/network/render/asset/editor) | M | capability.rs granular scoped model |
| RM-1904 install/enable/disable/update/uninstall lifecycle | M | lifecycle.rs state machine (executor wiring = host) |
| RM-1905 isolation so faults cannot corrupt core | P | fault budget + quarantine + sandbox policy; OS/WASM enforcement pending |
| RM-1906 local registry (dev/offline) | M | registry.rs discovery merge + index; file IO is host |
| RM-1907 curated marketplace/index with signing+compat metadata | P | index + listing gate + trust model; hosting B (no spending) |
| RM-1908 SDK with templates/examples/typed bindings | P | crate API + scaffold_manifest + 5 examples; published SDK package pending |
| RM-1909 WASM plugins as default portable format | P | kind/entry/policy modelled; WASM runtime B (host work) |
| RM-1910 native ABI only where WASM cannot serve | P | native kind + abi_version + approval warning; loader pending |
| RM-1911 editor extension points (panels/inspectors/commands/overlays) | P | declarative contributions validated; editor rendering pending (E19 overlap) |
| RM-1912 renderer extension points (passes/materials/post) | P | render-hook slots + cost classes; renderer execution pending |
| RM-1913 asset importer/derivative extension points | P | asset-adapter contribution; execution pending |
| RM-1914 DCC bridge plugins (Blender etc.) | B | contribution shape ready; bridge plugin itself not built |
| RM-1915 agent-tool extension points, schema + permission checks | M | object-schema requirement + agent_tool capability + approval flag |
| RM-1916 RMScript package support | P | rmscript_package kind/entry/capability; package loader wiring pending |
| RM-1917 template packages (scene/material/rig/camera/preset) | M | template contributions + template-pack example |
| RM-1918 signing + checksum verification | P | checksums computed; signature crypto injected via trait, real verifier wiring pending |
| RM-1919 license/attribution metadata | M | LicenseInfo + listing gate requires SPDX |
| RM-1920 compatibility checks (engine/scene/script/MCP) | M | version.rs compat matrix report |
| RM-1921 API versioning with deprecation windows | M | ApiWindow + CompatibleDeprecated |
| RM-1922 SDK + security model documentation | M | this doc + module docs (merge into docs/PLUGINS.md at wiring) |
| RM-1923 runnable examples (importer/panel/render/agent) | P | 5 manifests validate; runnable binaries blocked on WASM runtime |
| RM-1924 unit/integration/compatibility tests | P | unit tests in-crate; integration after wiring |
| RM-1925 marketplace/registry conformance tests | M | conformance suite + listing gate tests |
| RM-1926 security review + permission auditing | M | audit_permissions (unused grants, ungranted use) |
| RM-1927 performance budgets + profiling | P | budgets + check_usage/check_perf; measured profiling pending |
| RM-1928 dependency management + lockfiles | M | resolver + lockfile + drift |
| RM-1929 distribution (local files/registries/marketplace) | P | source provenance model; fetch/hosting B |
| RM-1930 secure update channels + rollback | P | update planning + escalation + rollback transitions; channel transport B |
| RM-1931 revocation | M | monotonic revocation list + lifecycle Revoke |
| RM-1932 opt-in telemetry, no content leakage | M | field allowlist, drop-on-violation |
| RM-1933 marketplace moderation/review policy | P | listing rules modelled; operations/governance B |
| RM-1934 usage analytics with privacy controls | P | aggregate-only model (downloads, allowlisted events); pipeline B |
| RM-1935 partner integration guidelines | P | contribution/trust contracts are the guideline surface; partner doc pending |
| RM-1936 Three.js migration plugin | B | not built; agent-tool/asset-adapter shape ready |
| RM-1937 Blender bridge example | B | not built (see RM-1914) |
| RM-1938 web embedding plugin example | B | not built; rm-web integration pending |
| RM-1939 render-backend plugin example | P | render-pass example manifest; backend execution pending |
| RM-1940 asset-provider plugin example | P | asset-importer example manifest; execution pending |
| RM-1941 tooling (scaffold/validate/sign/publish) | P | scaffold + validate + conformance modelled; CLI wiring + signing tool pending |
| RM-1942 CLI plugin management | P | v1 CLI exists (Wave 5); v2 commands are wiring |
| RM-1943 MCP tools for approved plugins | P | v1 MCP exists; v2 discovery/control wiring pending |
| RM-1944 community templates + contribution guidelines | P | template pack + scaffold; guidelines doc pending |
| RM-1945 ecosystem governance + compatibility policy | P | policy modelled (listing/deprecation); governance decision B |
| RM-1946 acceptance plugin (editor + renderer) | B | needs editor/renderer contribution wiring first |
| RM-1947 migration guidance across API versions | M | migration_steps + legacy manifest migration |
| RM-1948 support policy (first/third party) | B | product/governance decision, not code |
| RM-1949 public roadmap for extension points | P | this map is the internal roadmap; publishing is coordinator/user call |
| RM-1950 security/compatibility invariants documented | M | invariants section above + lib.rs |

Counts: M 17, P 27, B 6 of 50. Nothing counted closed
until wired + CI-green.

## Plan 3 mapped cells

Status key as above. H06/H07 share the SDK substrate;
H07 rows note where marketplace concerns diverge.
Overlaps: H02 (supply chain) — trust.rs digests/signatures/
revocation are the plugin leg; SBOM/provenance of the host
itself is another slice. H13 (compatibility matrix) —
version.rs `check_compat` renders the per-surface matrix.
E19 (plugin UI, RM-6901..6950) — contributions.rs is the
declaration layer; editor rendering belongs to that slice.

### H06 Plugin SDK (RM-9251..RM-9300)

| Cell | Dimension | Status | Evidence / gap |
| --- | --- | --- | --- |
| RM-9251 | D01 User outcome and scope | M | lib.rs invariants + this doc: extend without forking or unbounded host access |
| RM-9252 | D02 Domain model and schema | M | manifest.rs schema v2, capability.rs, contributions.rs, lifecycle.rs |
| RM-9253 | D03 Stable identity and references | M | validate_plugin_id: publisher.name, reserved namespaces; contribution namespacing |
| RM-9254 | D04 Command and session API | P | capability::session_command_capability gate table; session wiring is coordinator/host work |
| RM-9255 | D05 RMScript API | P | PluginKind::RmscriptPackage + Script entry + script_package capability; RMScript loader wiring pending |
| RM-9256 | D06 Editor surface | P | declarative panel/inspector/overlay/command contributions validated; editor rendering of them pending |
| RM-9257 | D07 Agent and MCP tool | P | agent-tool contribution + object-schema requirement; MCP tool registration wiring pending |
| RM-9258 | D08 Import and export | P | asset-adapter contribution (extensions/mode); importer execution is host work |
| RM-9259 | D09 Validation and preflight | M | Manifest::validate accumulates diagnostics; conformance suite |
| RM-9260 | D10 Error taxonomy | M | PluginError::code stable plugin_* taxonomy, retryable() |
| RM-9261 | D11 Determinism | M | BTreeSet/BTreeMap ordering, canonical package_digest, deterministic lockfile JSON |
| RM-9262 | D12 Performance budget | P | sandbox ResourceBudget + check_usage, render-hook cost classes; measured profiling pending |
| RM-9263 | D13 Memory budget | P | memory budget in ResourceBudget; enforcement is runtime/host work |
| RM-9264 | D14 Security and capability | M | granular scoped capabilities, grant decision, sandbox policy derivation + evaluate |
| RM-9265 | D15 Audit and provenance | P | InstallRecord source/manifest hash, permission audit; audit-log emission is host wiring |
| RM-9266 | D16 Observability | P | structured reports (compat/trust/conformance/audit); log/metric emission is host wiring |
| RM-9267 | D17 Accessibility and localization | P | title_i18n (bn example), env locale allowlist; editor a11y of plugin panels pending |
| RM-9268 | D18 Undo and recovery | P | lifecycle rollback/quarantine recovery; session undo integration is host work |
| RM-9269 | D19 Collaboration and diff | P | lockfile drift + contribution collision detection; collaborative registry merge pending |
| RM-9270 | D20 Versioning and migration | M | SemVer/VersionReq, compat matrix, legacy v1 manifest migration, migration_steps |
| RM-9271 | D21 Unit tests | M | unit tests in every module (see counts in report) |
| RM-9272 | D22 Integration tests | B | needs coordinator wiring into session/CLI/editor + CI; Wave 5 subprocess integration already exists in rm-collab |
| RM-9273 | D23 Golden fixtures | P | example manifests embedded as fixtures; golden lockfile/digest fixtures pending CI |
| RM-9274 | D24 Fuzz and property tests | P | malformed-input tests (ids, versions, manifests); property/fuzz harness pending |
| RM-9275 | D25 CI gate | B | crate not yet a workspace member by design; coordinator wires, then CI gate applies |
| RM-9276 | D26 Documentation | M | this doc + module docs; docs/PLUGINS.md remains the Wave 5 host doc (coordinator merges) |
| RM-9277 | D27 Tutorial and example | P | 5 example manifests + scaffold_manifest; runnable WASM tutorial blocked on RM-1909 runtime |
| RM-9278 | D28 Template and preset | M | template-pack kind + template contributions + scaffold templates per kind |
| RM-9279 | D29 CLI surface | B | CLI plugin commands exist for v1 (Wave 5); v2 CLI surface is coordinator wiring |
| RM-9280 | D30 Web runtime surface | B | web plugin loading not modelled beyond kind/entry; rm-web integration pending |
| RM-9281 | D31 Native runtime surface | P | native kind + ABI version + explicit-approval warning; native loader pending (RM-1910) |
| RM-9282 | D32 Distributed worker surface | N | plugins do not run on distributed workers in this design; render hooks run in-process |
| RM-9283 | D33 Cache and streaming | P | index/lockfile are cacheable plain data; package cache eviction is host work |
| RM-9284 | D34 Low-resource fallback | P | declarative/template kinds run with zero code execution on low-resource hosts |
| RM-9285 | D35 Quality tiers | P | render-hook cost classes map to quality tiers; renderer budgeting pending |
| RM-9286 | D36 Opt-in telemetry | M | telemetry field allowlist, drop-on-violation (conformance.rs) |
| RM-9287 | D37 Cost controls | P | approval + budget model; marketplace pricing/cost is out of scope (no spending) |
| RM-9288 | D38 Approval gates | M | requires_explicit_approval for high/critical, command/tool requires_approval flags |
| RM-9289 | D39 Backup and recovery | P | previous_version rollback + lockfile reproducibility; backup of plugin data dirs is host work |
| RM-9290 | D40 Concurrency | P | deterministic merge/resolution; concurrent install locking is host work |
| RM-9291 | D41 Plugin and extension boundary | M | this crate is the extension boundary: capability-scoped, versioned, namespaced |
| RM-9292 | D42 Interoperability and DCC | P | asset adapters + template kinds; Blender/DCC bridge plugin itself pending (RM-1914/1937) |
| RM-9293 | D43 Asset pipeline | P | asset-adapter contributions + license/attribution metadata; derivative execution pending |
| RM-9294 | D44 Data privacy | M | telemetry allowlist, env stripping, scoped fs/network grants (minimization by construction) |
| RM-9295 | D45 API compatibility | M | ApiWindow deprecation window, compat checks across engine/scene/script/MCP |
| RM-9296 | D46 Deprecation | M | CompatibleDeprecated verdict + migration_steps; removal only below min_supported |
| RM-9297 | D47 Release gate | P | conformance + listing + trust reports are the gate inputs; release wiring pending |
| RM-9298 | D48 Acceptance demo | B | acceptance plugin extending editor+renderer (RM-1946) needs editor/renderer wiring |
| RM-9299 | D49 Proof artifact | P | trust/conformance reports are proof artifacts; signed evidence bundle pending verifier wiring |
| RM-9300 | D50 Ownership and runbook | P | this doc is the runbook seed; named owner/support policy is a governance decision (RM-1945/1948) |

### H07 Marketplace (RM-9301..RM-9350)

| Cell | Dimension | Status | Evidence / gap |
| --- | --- | --- | --- |
| RM-9301 | D01 User outcome and scope | M | offline index + listing rules; hosting explicitly out of scope (no spending) |
| RM-9302 | D02 Domain model and schema | M | PluginIndex/IndexEntry, Lockfile, RevocationList schemas |
| RM-9303 | D03 Stable identity and references | M | validate_plugin_id: publisher.name, reserved namespaces; contribution namespacing |
| RM-9304 | D04 Command and session API | P | index search/resolve model; session/MCP marketplace tools are wiring |
| RM-9305 | D05 RMScript API | P | PluginKind::RmscriptPackage + Script entry + script_package capability; RMScript loader wiring pending |
| RM-9306 | D06 Editor surface | B | marketplace browsing UI not built; listing metadata model only |
| RM-9307 | D07 Agent and MCP tool | P | search/resolve are agent-callable pure functions; MCP registration pending |
| RM-9308 | D08 Import and export | P | package_location + digest recorded; fetch/import execution is host work |
| RM-9309 | D09 Validation and preflight | M | check_listing gate stricter than install; conformance suite |
| RM-9310 | D10 Error taxonomy | M | PluginError::code stable plugin_* taxonomy, retryable() |
| RM-9311 | D11 Determinism | M | BTreeSet/BTreeMap ordering, canonical package_digest, deterministic lockfile JSON |
| RM-9312 | D12 Performance budget | P | sandbox ResourceBudget + check_usage, render-hook cost classes; measured profiling pending |
| RM-9313 | D13 Memory budget | P | memory budget in ResourceBudget; enforcement is runtime/host work |
| RM-9314 | D14 Security and capability | M | trust policy, trusted-key allowlist, revocation, unsigned-remote refusal |
| RM-9315 | D15 Audit and provenance | M | source provenance, package digest, signature key id recorded per entry |
| RM-9316 | D16 Observability | P | structured reports (compat/trust/conformance/audit); log/metric emission is host wiring |
| RM-9317 | D17 Accessibility and localization | P | title_i18n (bn example), env locale allowlist; editor a11y of plugin panels pending |
| RM-9318 | D18 Undo and recovery | M | rollback via previous_version; lockfile restore reproduces a set |
| RM-9319 | D19 Collaboration and diff | P | lockfile drift + contribution collision detection; collaborative registry merge pending |
| RM-9320 | D20 Versioning and migration | M | SemVer/VersionReq, compat matrix, legacy v1 manifest migration, migration_steps |
| RM-9321 | D21 Unit tests | M | unit tests in every module (see counts in report) |
| RM-9322 | D22 Integration tests | B | end-to-end install-from-index needs host wiring + CI |
| RM-9323 | D23 Golden fixtures | P | example manifests embedded as fixtures; golden lockfile/digest fixtures pending CI |
| RM-9324 | D24 Fuzz and property tests | P | malformed-input tests (ids, versions, manifests); property/fuzz harness pending |
| RM-9325 | D25 CI gate | B | CI gate after coordinator wires the crate |
| RM-9326 | D26 Documentation | M | this doc + module docs; docs/PLUGINS.md remains the Wave 5 host doc (coordinator merges) |
| RM-9327 | D27 Tutorial and example | P | example manifests are listable shapes; publishing tutorial pending hosting decision |
| RM-9328 | D28 Template and preset | M | template-pack kind + template contributions + scaffold templates per kind |
| RM-9329 | D29 CLI surface | B | marketplace CLI pending wiring |
| RM-9330 | D30 Web runtime surface | B | web marketplace surface not built |
| RM-9331 | D31 Native runtime surface | P | native kind + ABI version + explicit-approval warning; native loader pending (RM-1910) |
| RM-9332 | D32 Distributed worker surface | N | index verification is local; no worker surface |
| RM-9333 | D33 Cache and streaming | P | index is a cacheable JSON file; mirror/cache policy is host work |
| RM-9334 | D34 Low-resource fallback | P | declarative/template kinds run with zero code execution on low-resource hosts |
| RM-9335 | D35 Quality tiers | P | render-hook cost classes map to quality tiers; renderer budgeting pending |
| RM-9336 | D36 Opt-in telemetry | M | telemetry allowlist; download counts are aggregate-only in the model |
| RM-9337 | D37 Cost controls | B | paid marketplace/pricing blocked: no spending, no hosting decision |
| RM-9338 | D38 Approval gates | M | listing gate + capability approval before install |
| RM-9339 | D39 Backup and recovery | P | previous_version rollback + lockfile reproducibility; backup of plugin data dirs is host work |
| RM-9340 | D40 Concurrency | P | deterministic merge/resolution; concurrent install locking is host work |
| RM-9341 | D41 Plugin and extension boundary | M | marketplace entries are the same capability-scoped manifests as local plugins |
| RM-9342 | D42 Interoperability and DCC | P | templates/rigs/assets share index shape; DCC partner listings pending |
| RM-9343 | D43 Asset pipeline | M | license/attribution + digest per package; asset relink is rm-core/asset pipeline |
| RM-9344 | D44 Data privacy | M | no content fields in telemetry; analytics aggregate-only (RM-1934 model) |
| RM-9345 | D45 API compatibility | M | ApiWindow deprecation window, compat checks across engine/scene/script/MCP |
| RM-9346 | D46 Deprecation | M | CompatibleDeprecated verdict + migration_steps; removal only below min_supported |
| RM-9347 | D47 Release gate | P | listing+trust+conformance reports gate a release; operations pending |
| RM-9348 | D48 Acceptance demo | B | marketplace acceptance demo needs hosting or a local-index demo wired in editor/CLI |
| RM-9349 | D49 Proof artifact | P | verification report per package; signed index evidence pending verifier |
| RM-9350 | D50 Ownership and runbook | P | moderation/governance policy modelled as listing rules; operators unnamed (RM-1933/1945) |

## Blocked / remaining, honestly

- **Wiring (coordinator):** add `crates/rm-plugin` to the
  workspace, drop its standalone `[workspace]` table,
  switch deps to workspace inheritance if desired, run CI.
  Then session/CLI/MCP/editor surfaces for v2 (RM-1942/43,
  D04/D06/D07/D29) and integration tests (D22).
- **WASM runtime (RM-1909):** no plugin code executes
  through this crate. Choosing/wiring a WASM engine is a
  host decision with binary-size and determinism costs.
- **Signature crypto (RM-1918):** verifier is injected;
  wiring ed25519/minisign/sigstore and key distribution is
  pending. Until then reports say `not_checked`, and
  policy blocks on it.
- **Marketplace hosting/moderation/analytics (RM-1907,
  1933, 1934):** blocked on a hosting/spending decision.
  The offline index + listing gate work without it.
- **DCC/Three.js/web examples (RM-1914, 1936..1938)** and
  the **acceptance plugin (RM-1946)**: need the wiring and
  runtime above first.
- **Governance/support policy (RM-1945, 1948):** user/
  product decisions, recorded here as blocked, not faked.
