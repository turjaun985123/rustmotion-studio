# Remaining Plan 1 + Plan 2 pool after Wave 9 (RM-0001..2000)

Enumerated partition of all 2,000 items: prior-closed
590, Wave 8 firm 484, Wave 8 new-engine 17, Wave 9
counted 754 (569 engine + 185 surface, asserted in
`adopt_plan12_wave9::tests::partition_exact`), and
remaining **155** = blocked-human 64 + external 70 +
zeroed-shared 21. See `adopt-plan12-wave9.md` for the
counted derivation and the unchanged 189-unit ledger
residual. A-H remaining (~526, shared-change 31) is
tracked separately (`remaining-pool-wave7.md`) and is
not in this partition.

## Counts by workstream

| WS | (b) Blocked-human | (c) External | Zeroed-shared | Total |
| --- | ---: | ---: | ---: | ---: |
| P1WS01 | 1 | 0 | 0 | 1 |
| P1WS02 | 1 | 0 | 2 | 3 |
| P1WS03 | 0 | 0 | 0 | 0 |
| P1WS04 | 0 | 0 | 2 | 2 |
| P1WS05 | 1 | 0 | 0 | 1 |
| P1WS06 | 0 | 0 | 0 | 0 |
| P1WS07 | 0 | 1 | 0 | 1 |
| P1WS08 | 1 | 0 | 1 | 2 |
| P1WS09 | 1 | 1 | 0 | 2 |
| P1WS10 | 0 | 2 | 0 | 2 |
| P1WS11 | 0 | 0 | 1 | 1 |
| P1WS12 | 2 | 1 | 0 | 3 |
| P1WS13 | 1 | 3 | 1 | 5 |
| P1WS14 | 2 | 9 | 0 | 11 |
| P1WS15 | 2 | 0 | 2 | 4 |
| P1WS16 | 3 | 0 | 1 | 4 |
| P1WS17 | 4 | 2 | 1 | 7 |
| P1WS18 | 0 | 2 | 0 | 2 |
| P1WS19 | 2 | 0 | 0 | 2 |
| P1WS20 | 2 | 8 | 1 | 11 |
| P2WS01 | 2 | 1 | 0 | 3 |
| P2WS02 | 0 | 0 | 0 | 0 |
| P2WS03 | 0 | 0 | 1 | 1 |
| P2WS04 | 0 | 0 | 0 | 0 |
| P2WS05 | 3 | 0 | 1 | 4 |
| P2WS06 | 1 | 0 | 0 | 1 |
| P2WS07 | 1 | 0 | 0 | 1 |
| P2WS08 | 0 | 0 | 0 | 0 |
| P2WS09 | 2 | 0 | 0 | 2 |
| P2WS10 | 1 | 0 | 0 | 1 |
| P2WS11 | 2 | 0 | 0 | 2 |
| P2WS12 | 2 | 0 | 0 | 2 |
| P2WS13 | 0 | 6 | 1 | 7 |
| P2WS14 | 6 | 3 | 1 | 10 |
| P2WS15 | 1 | 1 | 0 | 2 |
| P2WS16 | 2 | 7 | 0 | 9 |
| P2WS17 | 8 | 0 | 2 | 10 |
| P2WS18 | 2 | 2 | 0 | 4 |
| P2WS19 | 2 | 12 | 1 | 15 |
| P2WS20 | 6 | 9 | 2 | 17 |
| **Total** | **64** | **70** | **21** | **155** |

## Zeroed-shared: 21 (a') items Wave 9 did not close

Each needs the named shared/human/external action;
a module-only claim would be invented surface
(simulated GPU/WASM/browser execution, or editing a
shared file from a wave module).

- RM-0054 (P1WS02) — Add `rustmotion build` for a complete validate-render-mix-encode pipeline. Unblock: shared rm-cli build verb + encode stage execution.
- RM-0096 (P1WS02) — Create an `rm-sdk` crate for typed automation clients. Unblock: new rm-sdk crate in workspace.
- RM-0177 (P1WS04) — Add GPU timestamp queries and CPU phase timings around upload, culling, draw, and readback stages. Unblock: wgpu timestamp queries in rm-render.
- RM-0196 (P1WS04) — Add shader hot-reload support in development mode while keeping production builds immutable. Unblock: renderer shader hot-reload wiring.
- RM-0375 (P1WS08) — Add a shot comparison mode that renders the same frame through multiple cameras. Unblock: multi-camera render in rm-render/editor.
- RM-0537 (P1WS11) — Add GPU and CPU compositor parity tests for blend modes, masks, and effects. Unblock: GPU compositor path for parity.
- RM-0627 (P1WS13) — Add encoder-backed preview for long timelines where frame-by-frame rendering is too slow. Unblock: encoder-backed preview pipeline.
- RM-0732 (P1WS15) — Add GPU timing queries and per-pass breakdowns to the performance overlay. Unblock: wgpu timestamp queries in rm-render.
- RM-0733 (P1WS15) — Add device-selection overrides and a benchmark-derived default adapter choice. Unblock: benchmark on user GPU hardware.
- RM-0789 (P1WS16) — Add renderer comparison tests across CPU and GPU paths with documented differences. Unblock: GPU renderer path for comparison.
- RM-0819 (P1WS17) — Add dependency vulnerability scanning and a documented response policy. Unblock: external vulnerability advisory database.
- RM-0960 (P1WS20) — Rewrite the README around the actual product promise: deterministic, agent-authorable video production. Unblock: README.md rewrite (shared file).
- RM-1134 (P2WS03) — Add WASM compilation of RMScript or engine bindings for the web runtime. Unblock: WASM target build of RMScript.
- RM-1231 (P2WS05) — Add HTML canvas and offscreen-canvas rendering for the web runtime. Unblock: browser canvas/WebGPU execution.
- RM-1610 (P2WS13) — Add video import with proxy generation and frame-rate metadata. Unblock: video asset + decoder import path.
- RM-1667 (P2WS14) — Add a browser editor mode with viewport, scene tree, and basic editing. Unblock: browser editor shell in rm-web/web.
- RM-1840 (P2WS17) — Track native and WASM binary sizes. Unblock: built native/WASM artifacts to measure.
- RM-1841 (P2WS17) — Add WASM memory limits and startup budgets. Unblock: WASM runtime memory/startup measurement.
- RM-1909 (P2WS19) — Add WASM plugins as the default portable extension format. Unblock: WASM plugin runtime execution.
- RM-1951 (P2WS20) — Rewrite product positioning around deterministic, agent-directed 3D production with proof-carrying output. Unblock: README positioning rewrite (shared file).
- RM-1952 (P2WS20) — Rewrite the README with a 3D-first quick start, screenshots, limits, and clear non-goals. Unblock: README rewrite (shared file).

## (b) Blocked-human: 64

Signing keys/tagged release, Vega 7 / real-display /
browser / device measurements, golden-image and
acceptance verdicts, named-owner/support/community
decisions. First blocker is the human/hardware
verdict even where code exists. Unchanged from
Wave 8; unblock is the user's verdict, hardware run,
signing key, or named decision per item.

- RM-0050 — Add an MCP observability dashboard for sessions, jobs, and errors.
- RM-0100 — Build a CLI integration-test matrix across platforms and example projects.
- RM-0249 — Add golden-image tests for exposure, transparency, shadows, bloom, and color grading.
- RM-0390 — Add stereoscopic metadata hooks without claiming stereo rendering support.
- RM-0439 — Add voiceover recording support only if the editor can keep capture isolated from render and playback paths.
- RM-0572 — Add accessible focus management, keyboard navigation, and screen-reader labels for core workflows.
- RM-0587 — Add optional touch and pen-friendly transform interactions without degrading desktop precision.
- RM-0648 — Add optional hardware-accelerated display preview using platform-native surfaces.
- RM-0665 — Add GPU worker pools with device labels, driver versions, and benchmark-derived suitability.
- RM-0698 — Add a render dashboard showing jobs, chunks, workers, costs, and integrity status.
- RM-0735 — Add thermal and power-state awareness only where platform APIs expose reliable signals.
- RM-0750 — Document measured baselines, hardware assumptions, and the cost of every quality tier.
- RM-0758 — Add optional hardware-GPU CI lanes when runners with stable drivers are available.
- RM-0782 — Add canary and rollback procedures for editor and render-worker releases.
- RM-0799 — Add a reliability scorecard covering crash rate, render success, corruption, and recovery time.
- RM-0817 — Add signed release artifacts and checksum verification for editor and worker downloads.
- RM-0821 — Sign update manifests and verify signatures before applying updates.
- RM-0845 — Add encrypted-at-rest options for sensitive render artifacts and project bundles.
- RM-0846 — Add key rotation and revocation procedures for signing and worker credentials.
- RM-0926 — Add share links for review builds with expiry, access scope, and revocation.
- RM-0938 — Add notifications or webhooks when review state changes.
- RM-0984 — Add release channels for stable, beta, and nightly builds with clear support expectations.
- RM-0985 — Add signed installers or packages for supported desktop platforms.
- RM-1028 — Add golden tasks that measure whether an agent can complete real production workflows.
- RM-1029 — Add safety evaluations for destructive actions, path escapes, fabricated results, and stale IDs.
- RM-1203 — Implement the primary WebGPU backend with capability-aware feature use.
- RM-1227 — Add frame pacing and presentation behavior for the editor and web runtime.
- RM-1232 — Add worker-based rendering or frame production where browser APIs allow it.
- RM-1296 — Add golden-image tests for materials, lighting, transparency, and post effects.
- RM-1349 — Add a 30-second character-and-camera animation acceptance scene.
- RM-1426 — Add optional performance-capture import with cleanup and retarget reports.
- RM-1434 — Add performance tests for many characters, bones, morphs, and facial channels.
- RM-1458 — Define and test determinism across runs, machines, and simulation caches.
- RM-1540 — Add golden viewport screenshots for core interaction states.
- RM-1541 — Add performance tests for dense scenes and many overlays.
- RM-1595 — Add an acceptance workflow that builds a 30-second 3D short without editing project files by hand.
- RM-1599 — Add a daily-use workflow audit with time-to-task metrics.
- RM-1656 — Implement WebGPU canvas rendering in the browser runtime.
- RM-1659 — Add offscreen-canvas and worker rendering where supported.
- RM-1688 — Add golden web renders for parity checks.
- RM-1689 — Add memory and frame-time tests on representative mobile and desktop devices.
- RM-1695 — Add a web acceptance demo that replaces a Three.js product scene.
- RM-1696 — Add a comparison demo showing native, WebGPU, and WebGL2 output.
- RM-1709 — Add HDR output and tone-mapping presets with explicit device support.
- RM-1798 — Add a production dashboard for jobs, workers, costs, and integrity.
- RM-1799 — Add a multi-user, multi-agent acceptance production.
- RM-1803 — Add CPU and GPU profiling with per-phase breakdowns.
- RM-1804 — Add renderer timestamp queries and pass timing.
- RM-1822 — Maintain editor frame-time budgets during playback, scrubbing, and selection.
- RM-1823 — Add web runtime frame pacing and memory budgets.
- RM-1824 — Add mobile-specific quality and memory tiers.
- RM-1842 — Add thermal/power documentation for sustained workloads.
- RM-1846 — Add a 3D production acceptance benchmark.
- RM-1847 — Add a web playback acceptance benchmark.
- RM-1854 — Add a determinism matrix across native, WebGPU, WebGL2, CPU fallback, and platforms.
- RM-1896 — Add an end-to-end security acceptance scenario with an untrusted project.
- RM-1927 — Add performance budgets and profiling for plugins.
- RM-1946 — Add an acceptance plugin that extends the editor and renderer.
- RM-1954 — Add native installer, portable package, and headless worker installation paths.
- RM-1981 — Add a support policy with supported versions and escalation paths.
- RM-1990 — Add skill evaluations across 3D, rigging, animation, render, and failure scenarios.
- RM-1991 — Add a benchmark showcase comparing Three.js-style scenes and documenting tradeoffs.
- RM-1996 — Add adoption metrics for time-to-first-render, agent success, and crash-free sessions.
- RM-2000 — Make this roadmap executable: every item has an owner, evidence, status, and proof artifact before completion.

## (c) External service: 70

Marketplace, cloud/distributed backends, plugin
registry, community/support channels, third-party
accounts and services. Unchanged from Wave 8;
unblock is provisioning the named external service/
account, then a follow-up wave executes against it.

- RM-0344 — Add a character preset marketplace format with license and compatibility metadata.
- RM-0446 — Add royalty-free music search integration as an optional external provider, not a core dependency.
- RM-0487 — Add optional speech-to-text integration through a pluggable provider with confidence and provenance.
- RM-0495 — Add automatic caption translation as an explicitly optional external service integration.
- RM-0595 — Add opt-in usage telemetry that records feature events without scene content or user text.
- RM-0625 — Add remote preview clients that receive streams through a documented, authenticated protocol.
- RM-0626 — Add low-latency preview streaming for browser-based review without exposing raw filesystem paths.
- RM-0643 — Add an external-monitor output path with frame pacing and color assumptions documented.
- RM-0661 — Add local, network-filesystem, and object-storage artifact backends behind one interface.
- RM-0662 — Add S3-compatible storage with multipart upload, retries, and server-side checksum validation.
- RM-0675 — Add secret injection scoped to tasks without storing credentials in manifests or logs.
- RM-0676 — Add execution sandboxing and path allowlists for remote workers.
- RM-0682 — Add worker autoscaling hooks driven by queue depth and projected completion time.
- RM-0685 — Add signed webhooks for job state changes with replay protection.
- RM-0686 — Add a stable HTTP API for job submission, status, cancellation, and artifact lookup.
- RM-0689 — Add cloud-render deployment recipes for container and managed-worker environments.
- RM-0693 — Add job approval gates for external upload, high cost, or restricted project content.
- RM-0822 — Use mutually authenticated TLS or signed requests for remote render workers where supported.
- RM-0836 — Add antivirus or content-scanning hooks for shared asset ingestion without making them mandatory.
- RM-0884 — Add download retry, resume, and cache behavior for large remote assets.
- RM-0885 — Add asset source adapters for local folders, project bundles, and optional cloud storage.
- RM-0956 — Add a curated marketplace or index with signing, licensing, and compatibility metadata.
- RM-0972 — Add versioned documentation matched to released binaries and schemas.
- RM-0973 — Add documentation search and offline-readable output.
- RM-0986 — Add container images for headless rendering and CI.
- RM-0987 — Add package-manager distribution where platform conventions justify it.
- RM-0988 — Add an update mechanism that verifies signatures and preserves user projects.
- RM-0992 — Add Blender or DCC bridge examples that exchange normalized assets rather than coupling internals.
- RM-0993 — Add Figma or design-tool import examples for brand kits and motion-graphics tokens.
- RM-1042 — Make the agent estimate remote render cost and request approval before spending.
- RM-1605 — Add optional FBX import through a clearly isolated provider.
- RM-1606 — Add optional USD or USDZ interchange for broader production compatibility.
- RM-1621 — Add a Blender bridge that exchanges normalized scenes and assets without coupling internals.
- RM-1622 — Add DCC bridge examples for other tools through glTF or USD.
- RM-1624 — Export USDZ or web-friendly packages where platform support justifies it.
- RM-1632 — Add remote asset import with checksum, retry, resume, and trust state.
- RM-1662 — Add streaming for large assets and range requests where supported.
- RM-1675 — Add optional authenticated access for private review builds.
- RM-1676 — Add opt-in telemetry with no scene content or user text.
- RM-1744 — Add remote render integration through the plan-1 job API.
- RM-1757 — Add local, network, and object-storage artifact backends.
- RM-1770 — Add scoped secret injection without leaking credentials into manifests or logs.
- RM-1775 — Add autoscaling hooks driven by queue depth and projected completion time.
- RM-1778 — Add signed webhooks with replay protection.
- RM-1779 — Add a stable HTTP API for jobs, status, cancellation, and artifacts.
- RM-1793 — Add share links with expiry, scope, revocation, and watermark options.
- RM-1794 — Add notifications for mentions, approvals, failures, and completed jobs.
- RM-1871 — Sign releases, installers, and update manifests.
- RM-1879 — Use TLS and origin validation for browser-facing services.
- RM-1907 — Add a curated marketplace or index with signing and compatibility metadata.
- RM-1914 — Add DCC bridge plugins for Blender and other interchange tools.
- RM-1918 — Add plugin signing and checksum verification.
- RM-1925 — Add conformance tests for marketplace and registry packages.
- RM-1929 — Add distribution through local files, registries, and optional marketplace.
- RM-1930 — Add secure update channels and rollback.
- RM-1931 — Add revocation for compromised plugins.
- RM-1932 — Add opt-in telemetry with no content leakage.
- RM-1933 — Add marketplace moderation and review policy.
- RM-1934 — Add plugin usage analytics for maintainers with privacy controls.
- RM-1935 — Add partner integration guidelines.
- RM-1937 — Add a Blender bridge plugin example.
- RM-1970 — Version documentation with releases and provide offline-readable output.
- RM-1971 — Add documentation search and cross-linking.
- RM-1973 — Add stable, beta, and nightly release channels.
- RM-1976 — Add container images for headless 3D rendering and CI.
- RM-1977 — Add package-manager distribution where platform conventions justify it.
- RM-1978 — Add signed updates that preserve projects and plugin compatibility.
- RM-1979 — Add crash reporting and diagnostics with explicit consent and redaction.
- RM-1982 — Add community forums or discussion channels with moderation.
- RM-1988 — Add partner integration guidelines and compatibility marks.

## What closes the rest, in order

1. Coordinator wiring + CI green for Wave 9
   (`pub mod adopt_plan12_wave9;`), then mount the
   185 surface items in shared files (rm-cli verbs,
   editor panels, rm-script port, web wrappers,
   shipped docs) — no new counting, product parity.
2. Shared renderer/WASM work for the 21 zeroed:
   wgpu timestamp queries (RM-0177, RM-0732), shader
   hot-reload (RM-0196), multi-camera render
   (RM-0375), GPU compositor parity (RM-0537),
   encoder-backed preview (RM-0627), WASM target +
   plugin runtime + budgets (RM-1134, RM-1909,
   RM-1840, RM-1841), browser canvas/editor
   (RM-1231, RM-1667), video import (RM-1610),
   `rustmotion build` verb (RM-0054), rm-sdk crate
   (RM-0096), vuln-scanning service (RM-0819),
   README rewrites (RM-0960, RM-1951, RM-1952),
   GPU benchmark/comparison on user hardware
   (RM-0733, RM-0789).
3. Human verdicts for the 64 blocked (Vega 7,
   real display, signing/tag, golden acceptance,
   owner/community decisions).
4. External provisioning for the 70 (marketplace,
   cloud backends, registry, community channels),
   then an execution wave against the live services.
5. Coordinator ruling on the 189-unit ledger
   residual (restate in enumerated units, or keep
   instances as a separate counted class).
