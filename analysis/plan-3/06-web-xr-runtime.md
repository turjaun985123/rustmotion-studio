# Domain F — Web, XR & Real-time Runtime

Range: RM-7001 to RM-8000. 20 workstreams × 50 dimensions. Goal: make RustMotion a credible browser and real-time runtime, not just a native renderer.

| Workstream | Cell range | Major outcome | Proof artifact |
| --- | --- | --- | --- |
| F01 WASM core | RM-7001–RM-7050 | The engine, script runtime, scene model, and math compile to WASM. | WASM build and memory budget report. |
| F02 WebGPU runtime | RM-7051–RM-7100 | Production rendering works in modern browsers with capability-aware features. | WebGPU feature and golden-frame matrix. |
| F03 WebGL2 fallback | RM-7101–RM-7150 | A documented lower-tier renderer preserves core scenes on older browsers. | Fallback comparison report. |
| F04 JS/TS API | RM-7151–RM-7200 | A small, stable API loads and controls scenes without exposing unstable internals. | Typed API reference and integration tests. |
| F05 Embed/player | RM-7201–RM-7250 | A production player supports playback, captions, fullscreen, and embedding. | Embeddable player demo. |
| F06 Browser editor | RM-7251–RM-7300 | A browser editor supports viewport, scene tree, basic editing, and review. | Browser editor acceptance flow. |
| F07 Asset delivery | RM-7301–RM-7350 | glTF, textures, audio, fonts, and manifests load reliably over HTTP. | Asset-delivery integration suite. |
| F08 Storage and caching | RM-7351–RM-7400 | OPFS/IndexedDB caching is versioned, bounded, and invalidated correctly. | Cache lifecycle tests. |
| F09 Web workers | RM-7401–RM-7450 | Expensive parsing, simulation, and rendering work off the main thread where possible. | Worker benchmark and failure tests. |
| F10 Mobile performance | RM-7451–RM-7500 | Mobile quality tiers, memory limits, and thermal behavior are documented. | Mobile device benchmark matrix. |
| F11 Web accessibility | RM-7501–RM-7550 | Player/editor controls are keyboard and screen-reader accessible. | Accessibility audit and fixtures. |
| F12 Security and CSP | RM-7551–RM-7600 | Untrusted scenes, assets, scripts, and embeds have explicit trust boundaries. | CSP and capability test suite. |
| F13 Three.js migration | RM-7601–RM-7650 | Common Three.js scenes map to RMScript with explicit unsupported-feature reports. | Migration fixtures and comparison renders. |
| F14 React/Vue/Svelte adapters | RM-7651–RM-7700 | Framework wrappers own scene lifecycle correctly and avoid leaks. | Adapter test apps and teardown checks. |
| F15 Real-time interaction | RM-7701–RM-7750 | Picking, input, events, and script behavior work at interactive rates. | Interaction acceptance scene. |
| F16 XR and WebXR | RM-7751–RM-7800 | Optional XR hooks have device capability checks and clear quality tiers. | WebXR prototype and limitations report. |
| F17 Web audio/video | RM-7801–RM-7850 | Audio, captions, camera video, and synchronized playback work in browser. | A/V sync and codec tests. |
| F18 Live streaming | RM-7851–RM-7900 | Live preview or review streaming has bounded latency and authenticated access. | Streaming prototype and latency report. |
| F19 Web testing and matrix | RM-7901–RM-7950 | Browser, device, and fallback behavior are tested systematically. | Browser compatibility matrix. |
| F20 Web deployment and observability | RM-7951–RM-8000 | Static hosting, CDN, manifests, errors, and performance are observable. | Deployment runbook and dashboard. |
