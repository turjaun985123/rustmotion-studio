# Remaining Plan 1 + Plan 2 pool after Wave 8 (RM-0001..2000)

Enumerated partition of all 2,000 items (asserted in
`adopt_plan12_wave8::tests::partition_exact`):
prior-closed 590, Wave 8 firm 484, Wave 8
new-engine 17, blocked-human 64,
external 70, needs-shared-change 775.
Remaining enumerated: 909.
See `adopt-plan12-wave8.md` for the 189-unit ledger
residual discrepancy (1,221 residual vs 1,410
enumerated remaining before this wave).

## Counts by workstream

| WS | Prior | Firm | Engine | (b) | (c) | (a') | Shared change that closes (a') |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| P1WS01 | 42 | 2 | 0 | 1 | 0 | 5 | rm-mcp tool-schema/deprecation metadata + editor loopback bridge + observability panel (crates/rm-mcp, editor) |
| P1WS02 | 1 | 8 | 0 | 1 | 0 | 40 | new rm-cli verbs/flags (session/build/watch/doctor/bench/schema/types/completions/man) + new rm-sdk crate |
| P1WS03 | 10 | 6 | 1 | 0 | 0 | 33 | rm-core project model/schema (unknown-field preservation, JSON Schema, components, variables, expressions) |
| P1WS04 | 0 | 22 | 0 | 0 | 0 | 28 | rm-core world + rm-render graph/culling/buffers/debug passes |
| P1WS05 | 4 | 22 | 0 | 1 | 0 | 23 | rm-core materials + rm-render post/shader graph/texture pipeline |
| P1WS06 | 0 | 24 | 0 | 0 | 0 | 26 | rm-animation tracks/constraints + rm-core simulation |
| P1WS07 | 0 | 28 | 0 | 0 | 1 | 21 | rm-character/rm-core rig, skinning, facial, crowd |
| P1WS08 | 0 | 11 | 5 | 1 | 0 | 33 | rm-core camera/shot model + editor camera tools |
| P1WS09 | 0 | 16 | 1 | 1 | 1 | 31 | rm-audio graph/effects/resampler/recording boundary |
| P1WS10 | 0 | 18 | 5 | 0 | 2 | 25 | rm-compositor subtitle model/shaping/layout + rm-audio alignment |
| P1WS11 | 0 | 8 | 0 | 0 | 0 | 42 | rm-compositor layer graph/masks/mattes/blend/text animators |
| P1WS12 | 7 | 10 | 0 | 2 | 1 | 30 | editor App/panels/store (selection, timeline, inspector, dashboard, a11y) |
| P1WS13 | 7 | 13 | 0 | 1 | 3 | 26 | editor preview/viewport + rm-render preview passes/streaming |
| P1WS14 | 6 | 10 | 0 | 2 | 9 | 23 | rm-distributed queue/transport/backends + rm-cli/rm-mcp job API |
| P1WS15 | 0 | 11 | 1 | 2 | 0 | 36 | rm-render/rm-core performance instrumentation, buffers, scheduling, baselines |
| P1WS16 | 8 | 14 | 1 | 3 | 0 | 24 | CI workflows + test harness/fixtures (matrix, fuzz targets, chaos, scorecard) |
| P1WS17 | 7 | 26 | 0 | 4 | 2 | 11 | rm-session/rm-mcp security surfaces (quotas, CSP/Tauri scopes, egress, signing hooks) |
| P1WS18 | 0 | 34 | 0 | 0 | 2 | 14 | rm-core assets pipeline (derivatives, cache, remote, browser API) |
| P1WS19 | 5 | 13 | 2 | 2 | 0 | 28 | rm-collab merge/presence/permissions + editor review UI |
| P1WS20 | 5 | 24 | 0 | 2 | 8 | 11 | README/docs/release workflows (installers, channels, marketplace, guides) |
| P2WS01 | 0 | 24 | 0 | 2 | 1 | 23 | skills/rustmotion-control + rm-session agent_* surfaces (routing, evals, recipes, handoff) |
| P2WS02 | 15 | 0 | 0 | 0 | 0 | 35 | rm-script language (types, modules, generics, handles, lifecycle) |
| P2WS03 | 18 | 3 | 0 | 0 | 0 | 29 | rm-script runtime/tooling (scheduler, hot reload, LSP, WASM, replay) |
| P2WS04 | 29 | 2 | 0 | 0 | 0 | 19 | rm-core world nodes (scene refs, text/sprite/audio/rig/particle/environment/terrain rendering) |
| P2WS05 | 35 | 2 | 0 | 3 | 0 | 10 | rm-render WebGPU/WebGL2 tiers + rm-web canvas/worker presentation |
| P2WS06 | 38 | 3 | 0 | 1 | 0 | 8 | rm-core materials + rm-render transmission/anisotropy/graph/shader cache |
| P2WS07 | 31 | 6 | 0 | 1 | 0 | 12 | rm-animation timeline (nested sequences, transitions, retiming, sync) |
| P2WS08 | 44 | 1 | 0 | 0 | 0 | 5 | rm-core rig IK/auto-rig/cloth/ragdoll/preflight wiring |
| P2WS09 | 40 | 0 | 0 | 2 | 0 | 8 | rm-character LOD/compression/import-export/performance capture |
| P2WS10 | 49 | 0 | 0 | 1 | 0 | 0 | rm-core simulation determinism across machines (cross-machine fixture) |
| P2WS11 | 41 | 0 | 0 | 2 | 0 | 7 | editor viewport debug modes/multi-view + rm-render debug passes |
| P2WS12 | 24 | 0 | 0 | 2 | 0 | 24 | editor store/registry/inspector/graph/script panels + a11y |
| P2WS13 | 32 | 5 | 0 | 0 | 6 | 7 | rm-core assets interchange (FBX/USD/video/Blender/derivatives) |
| P2WS14 | 31 | 2 | 0 | 6 | 3 | 8 | rm-web + web JS runtime (WebGPU canvas, workers, wrappers, editor mode) |
| P2WS15 | 43 | 2 | 0 | 1 | 1 | 3 | rm-encoding finishing (HDR luminance, distributed encode, recovery, golden A/V) |
| P2WS16 | 5 | 18 | 0 | 2 | 7 | 18 | rm-distributed pipeline/collab transports, backends, HTTP/webhooks, dashboard |
| P2WS17 | 0 | 10 | 1 | 8 | 0 | 31 | rm-render/rm-core measured performance (profiling, streaming, tiers, baselines) |
| P2WS18 | 5 | 36 | 0 | 2 | 2 | 5 | security/CI/release gates (fuzz, signing, provenance, incident, compatibility) |
| P2WS19 | 3 | 24 | 0 | 2 | 12 | 9 | rm-plugin API/lifecycle/WASM/marketplace/tooling |
| P2WS20 | 5 | 26 | 0 | 6 | 9 | 4 | README/product docs/release/community (positioning, installers, channels, metrics) |

## (b) Blocked-human: 64

Signing keys/tagged release, Vega 7 / real-display / browser / device measurements, golden-image and acceptance verdicts, named-owner/support/community decisions. First blocker is the human/hardware verdict even where code exists.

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

Hosting, marketplace/registry, package-manager/container distribution, DCC/provider execution (Blender/FBX/USD), speech/translation/music providers, remote transport/webhooks/object storage, hosted telemetry/forums. Loopback/local shapes already counted are not re-claimed.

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

## (a') Needs shared-file product change: 775

CI-closable only after the named shared change per workstream (table above) ships the missing model/verb/builtin/panel/renderer pass/doc, then a follow-up wave executes it. A new-module claim today would be invented surface. Exact ids per workstream:

### P1WS01 (5) — rm-mcp tool-schema/deprecation metadata + editor loopback bridge + observability panel (crates/rm-mcp, editor)

RM-0038..0040, RM-0043, RM-0048

### P1WS02 (40) — new rm-cli verbs/flags (session/build/watch/doctor/bench/schema/types/completions/man) + new rm-sdk crate

RM-0051, RM-0053..0055, RM-0058..0061, RM-0063, RM-0065, RM-0069..0072, RM-0074..0099

### P1WS03 (33) — rm-core project model/schema (unknown-field preservation, JSON Schema, components, variables, expressions)

RM-0107..0110, RM-0112, RM-0114, RM-0116, RM-0118..0130, RM-0132..0133, RM-0135..0136, RM-0138..0140, RM-0142, RM-0144..0146, RM-0149..0150

### P1WS04 (28) — rm-core world + rm-render graph/culling/buffers/debug passes

RM-0153, RM-0155, RM-0157, RM-0160..0161, RM-0163..0166, RM-0168..0169, RM-0171..0173, RM-0176..0177, RM-0184..0190, RM-0193, RM-0195..0198

### P1WS05 (23) — rm-core materials + rm-render post/shader graph/texture pipeline

RM-0204, RM-0206, RM-0208..0210, RM-0215, RM-0217..0219, RM-0226, RM-0231..0236, RM-0239..0242, RM-0244, RM-0247..0248

### P1WS06 (26) — rm-animation tracks/constraints + rm-core simulation

RM-0252, RM-0254..0255, RM-0258, RM-0262, RM-0264, RM-0266..0269, RM-0271..0275, RM-0277, RM-0283..0286, RM-0290, RM-0292, RM-0295..0296, RM-0298..0299

### P1WS07 (21) — rm-character/rm-core rig, skinning, facial, crowd

RM-0303, RM-0305, RM-0309, RM-0311, RM-0317..0318, RM-0321..0322, RM-0324..0327, RM-0331..0332, RM-0334, RM-0336, RM-0339..0340, RM-0345..0347

### P1WS08 (33) — rm-core camera/shot model + editor camera tools

RM-0353, RM-0355..0356, RM-0359..0366, RM-0368..0369, RM-0372..0375, RM-0377..0380, RM-0384..0389, RM-0392, RM-0395..0399

### P1WS09 (31) — rm-audio graph/effects/resampler/recording boundary

RM-0403..0406, RM-0409, RM-0411..0415, RM-0421..0422, RM-0424..0430, RM-0432, RM-0434..0435, RM-0437..0438, RM-0440..0441, RM-0444..0445, RM-0447..0449

### P1WS10 (25) — rm-compositor subtitle model/shaping/layout + rm-audio alignment

RM-0454, RM-0457..0463, RM-0467..0469, RM-0471..0473, RM-0475..0478, RM-0481, RM-0484, RM-0488, RM-0494, RM-0496..0497, RM-0499

### P1WS11 (42) — rm-compositor layer graph/masks/mattes/blend/text animators

RM-0501..0506, RM-0508, RM-0510..0521, RM-0523, RM-0525..0528, RM-0530..0544, RM-0547..0549

### P1WS12 (30) — editor App/panels/store (selection, timeline, inspector, dashboard, a11y)

RM-0551, RM-0554..0556, RM-0559..0564, RM-0566, RM-0568..0569, RM-0571, RM-0574, RM-0577..0579, RM-0582..0586, RM-0590..0591, RM-0593..0594, RM-0597..0599

### P1WS13 (26) — editor preview/viewport + rm-render preview passes/streaming

RM-0602, RM-0604..0606, RM-0608, RM-0614..0616, RM-0619..0620, RM-0624, RM-0627, RM-0629..0631, RM-0633..0639, RM-0641..0642, RM-0644, RM-0649

### P1WS14 (23) — rm-distributed queue/transport/backends + rm-cli/rm-mcp job API

RM-0651..0653, RM-0663..0664, RM-0666..0667, RM-0670..0674, RM-0677..0681, RM-0683, RM-0691..0692, RM-0694..0696

### P1WS15 (36) — rm-render/rm-core performance instrumentation, buffers, scheduling, baselines

RM-0703..0708, RM-0710..0713, RM-0715, RM-0717..0733, RM-0738..0741, RM-0743..0745, RM-0748

### P1WS16 (24) — CI workflows + test harness/fixtures (matrix, fuzz targets, chaos, scorecard)

RM-0752, RM-0757, RM-0759..0760, RM-0764, RM-0767..0770, RM-0773..0777, RM-0779, RM-0781, RM-0785..0787, RM-0789, RM-0793..0795, RM-0797

### P1WS17 (11) — rm-session/rm-mcp security surfaces (quotas, CSP/Tauri scopes, egress, signing hooks)

RM-0805..0806, RM-0808, RM-0819, RM-0828, RM-0834..0835, RM-0840, RM-0843..0844, RM-0849

### P1WS18 (14) — rm-core assets pipeline (derivatives, cache, remote, browser API)

RM-0852, RM-0858..0859, RM-0869, RM-0871..0872, RM-0874, RM-0877, RM-0879..0880, RM-0882, RM-0891..0892, RM-0899

### P1WS19 (28) — rm-collab merge/presence/permissions + editor review UI

RM-0901..0902, RM-0907, RM-0909, RM-0914..0922, RM-0924, RM-0927, RM-0929, RM-0931..0936, RM-0939..0943, RM-0947

### P1WS20 (11) — README/docs/release workflows (installers, channels, marketplace, guides)

RM-0951, RM-0953, RM-0960, RM-0962, RM-0970..0971, RM-0974, RM-0983, RM-0990, RM-0998, RM-1000

### P2WS01 (23) — skills/rustmotion-control + rm-session agent_* surfaces (routing, evals, recipes, handoff)

RM-1001, RM-1004, RM-1014, RM-1016..1017, RM-1021..1024, RM-1026..1027, RM-1035, RM-1037, RM-1039..1041, RM-1043..1044, RM-1046..1050

### P2WS02 (35) — rm-script language (types, modules, generics, handles, lifecycle)

RM-1053, RM-1057..1058, RM-1061..1068, RM-1070..1074, RM-1076, RM-1078, RM-1080..1084, RM-1087..1094, RM-1096..1099

### P2WS03 (29) — rm-script runtime/tooling (scheduler, hot reload, LSP, WASM, replay)

RM-1103..1105, RM-1109..1110, RM-1113, RM-1115..1117, RM-1121, RM-1123..1129, RM-1131, RM-1133..1140, RM-1142, RM-1144, RM-1150

### P2WS04 (19) — rm-core world nodes (scene refs, text/sprite/audio/rig/particle/environment/terrain rendering)

RM-1151, RM-1162, RM-1165, RM-1170..1182, RM-1187..1189

### P2WS05 (10) — rm-render WebGPU/WebGL2 tiers + rm-web canvas/worker presentation

RM-1204, RM-1207, RM-1209, RM-1211..1212, RM-1217, RM-1222, RM-1225, RM-1231, RM-1244

### P2WS06 (8) — rm-core materials + rm-render transmission/anisotropy/graph/shader cache

RM-1262..1263, RM-1268, RM-1270, RM-1277..1278, RM-1285..1286

### P2WS07 (12) — rm-animation timeline (nested sequences, transitions, retiming, sync)

RM-1304..1305, RM-1320..1321, RM-1323, RM-1325, RM-1327, RM-1330, RM-1333, RM-1335..1336, RM-1340

### P2WS08 (5) — rm-core rig IK/auto-rig/cloth/ragdoll/preflight wiring

RM-1364, RM-1369, RM-1376, RM-1378, RM-1395

### P2WS09 (8) — rm-character LOD/compression/import-export/performance capture

RM-1405, RM-1408, RM-1418..1419, RM-1421..1422, RM-1427, RM-1445

### P2WS10 (0) — rm-core simulation determinism across machines (cross-machine fixture)

—

### P2WS11 (7) — editor viewport debug modes/multi-view + rm-render debug passes

RM-1512..1517, RM-1522

### P2WS12 (24) — editor store/registry/inspector/graph/script panels + a11y

RM-1551..1552, RM-1554, RM-1556..1557, RM-1560, RM-1562..1563, RM-1567..1568, RM-1570, RM-1572..1575, RM-1577, RM-1580, RM-1582, RM-1584, RM-1587..1589, RM-1594, RM-1598

### P2WS13 (7) — rm-core assets interchange (FBX/USD/video/Blender/derivatives)

RM-1610..1611, RM-1616, RM-1625..1626, RM-1638, RM-1647

### P2WS14 (8) — rm-web + web JS runtime (WebGPU canvas, workers, wrappers, editor mode)

RM-1655, RM-1660, RM-1667, RM-1677..1679, RM-1683, RM-1685

### P2WS15 (3) — rm-encoding finishing (HDR luminance, distributed encode, recovery, golden A/V)

RM-1730..1731, RM-1745

### P2WS16 (18) — rm-distributed pipeline/collab transports, backends, HTTP/webhooks, dashboard

RM-1751..1753, RM-1758..1761, RM-1763, RM-1766..1769, RM-1771, RM-1782, RM-1784, RM-1787..1788, RM-1791

### P2WS17 (31) — rm-render/rm-core measured performance (profiling, streaming, tiers, baselines)

RM-1805..1809, RM-1811..1821, RM-1826, RM-1829..1841, RM-1849

### P2WS18 (5) — security/CI/release gates (fuzz, signing, provenance, incident, compatibility)

RM-1862, RM-1867, RM-1890, RM-1893, RM-1899

### P2WS19 (9) — rm-plugin API/lifecycle/WASM/marketplace/tooling

RM-1905, RM-1909..1913, RM-1939..1940, RM-1947

### P2WS20 (4) — README/product docs/release/community (positioning, installers, channels, metrics)

RM-1951..1952, RM-1969, RM-1972

## What closes the rest, in order

1. Coordinator ruling on the 189-unit residual
   (instances vs enumerated items/cells), then ledger
   restatement so Plan 1/2, A-H and instances sum.
2. User decisions/hardware: (b) signing/tag, Vega 7
   and real-display/browser verdicts, golden/
   acceptance image verdicts, named owners/support/
   community policy.
3. External: (c) hosting/marketplace/DCC/providers/
   remote transports.
4. Shared-file product work: (a') per-workstream
   changes named above, highest-yield first
   (P1WS02 CLI/SDK, P1WS11 compositor, P1WS15 perf,
   P2WS02/03 RMScript language/runtime, P2WS12
   editor), each followed by an executed-proof wave
   in this shape.

