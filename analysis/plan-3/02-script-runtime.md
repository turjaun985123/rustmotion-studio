# Domain B — RMScript & Runtime

Range: RM-3001 to RM-4000. 20 workstreams × 50 dimensions. Goal: make RMScript the durable, inspectable language of the production engine.

| Workstream | Cell range | Major outcome | Proof artifact |
| --- | --- | --- | --- |
| B01 Language grammar | RM-3001–RM-3050 | A precise, teachable grammar for scenes, rigs, animation, and behavior. | Grammar spec, parser conformance suite. |
| B02 Type system | RM-3051–RM-3100 | Units, handles, records, optionals, and interfaces prevent invalid scenes. | Type-check fixtures and diagnostics. |
| B03 Standard library | RM-3101–RM-3150 | Math, collections, data, strings, time, and deterministic randomness are complete. | Stdlib reference and property tests. |
| B04 Scene API | RM-3151–RM-3200 | Scripts can build and mutate 3D scenes with stable IDs. | Scene construction acceptance fixtures. |
| B05 Animation API | RM-3201–RM-3250 | Clips, curves, events, and state machines are scriptable and deterministic. | Animation script conformance suite. |
| B06 Rigging API | RM-3251–RM-3300 | Bones, poses, constraints, skin weights, and IK are safely scriptable. | Rig script fixtures and pose hashes. |
| B07 Asset API | RM-3301–RM-3350 | Scripts load, reference, validate, and package assets through capabilities. | Asset API integration tests. |
| B08 UI and editor API | RM-3351–RM-3400 | Scripts extend the editor through a capability-scoped, typed boundary. | Editor-extension example and sandbox test. |
| B09 Reactive state | RM-3401–RM-3450 | Scene and editor state changes propagate predictably without hidden loops. | Reactive-graph and cycle tests. |
| B10 Event system | RM-3451–RM-3500 | Input, timeline, script, and production events have stable order and ownership. | Event-order golden traces. |
| B11 Deterministic scheduler | RM-3501–RM-3550 | Updates, timers, tasks, and jobs produce reproducible ordering. | Replay and scheduler determinism tests. |
| B12 Sandbox and capabilities | RM-3551–RM-3600 | Scripts cannot escape granted filesystem, network, or render permissions. | Capability-escape security suite. |
| B13 Package manager | RM-3601–RM-3650 | Script libraries are versioned, locked, signed, and reproducible. | Package lock and registry fixtures. |
| B14 Compiler optimization | RM-3651–RM-3700 | Optimizations preserve semantics, determinism, and diagnostics. | Optimizer equivalence tests. |
| B15 VM performance | RM-3701–RM-3750 | Scene and per-frame scripts stay within production budgets. | VM benchmarks and profiles. |
| B16 Debugger | RM-3751–RM-3800 | Breakpoints, stepping, watches, and call stacks work across native and web. | Debugger acceptance scenarios. |
| B17 Profiler | RM-3801–RM-3850 | Script, scene, and renderer costs are attributable to source constructs. | Profile report with source mapping. |
| B18 Language server | RM-3851–RM-3900 | Completion, hover, diagnostics, and navigation work in the editor and IDE. | LSP conformance tests. |
| B19 Testing framework | RM-3901–RM-3950 | Scripts can test scenes, poses, animation, and behavior deterministically. | Self-testing script package. |
| B20 Language evolution and compatibility | RM-3951–RM-4000 | Language changes have versioning, migration, and deprecation discipline. | Multi-version compatibility matrix. |
